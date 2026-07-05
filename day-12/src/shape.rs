pub fn generate_all_transformations(shape: Shape) -> Vec<Shape> {
	let shape90 = shape.clone().transform(|s| {
		s.rotate(Rotation {
			amount: RotationAmount::Deg90,
			direction: RotationDirection::Clockwise,
		});
	});
	let shape270 = shape.clone().transform(|s| {
		s.rotate(Rotation {
			amount: RotationAmount::Deg270,
			direction: RotationDirection::Clockwise,
		});
	});
	let mut transformations = [
		shape.clone(),
		shape.clone().transform(Shape::flip_vertically),
		shape.clone().transform(Shape::flip_horizontally),
		shape
			.transform(Shape::flip_horizontally)
			.transform(Shape::flip_vertically),
		shape90.clone(),
		shape90.clone().transform(Shape::flip_vertically),
		shape90.clone().transform(Shape::flip_horizontally),
		shape90
			.transform(Shape::flip_horizontally)
			.transform(Shape::flip_vertically),
		shape270.clone(),
		shape270.clone().transform(Shape::flip_vertically),
		shape270.clone().transform(Shape::flip_horizontally),
		shape270
			.transform(Shape::flip_horizontally)
			.transform(Shape::flip_vertically),
	]
	.into_iter()
	.collect::<std::collections::HashSet<_>>()
	.into_iter()
	.collect::<Vec<_>>();
	transformations.sort();
	transformations
}

#[derive(Eq, PartialEq, Ord, PartialOrd, Hash, Clone, Debug)]
pub struct Shape {
	width: usize,
	height: usize,
	pixels: Vec<bool>,
}

#[derive(Copy, Clone, Debug)]
pub enum NewShapeError {
	Empty,
	InvalidSize,
}

#[derive(Copy, Clone)]
pub struct Rotation {
	pub amount: RotationAmount,
	pub direction: RotationDirection,
}

#[derive(Copy, Clone)]
pub enum RotationAmount {
	Deg90,
	Deg180,
	Deg270,
}

#[derive(Copy, Clone)]
pub enum RotationDirection {
	Clockwise,
	CounterClockwise,
}

impl std::fmt::Display for NewShapeError {
	fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
		match self {
			Self::Empty => f.write_str("new shape error: pixels are empty"),
			Self::InvalidSize => {
				f.write_str("new shape error: pixels count do not match width * height")
			}
		}
	}
}

impl std::error::Error for NewShapeError {}

impl Shape {
	pub fn new<Pixels, Pixel>(pixels: Pixels, width: usize) -> Result<Self, NewShapeError>
	where
		Pixels: std::iter::IntoIterator<Item = Pixel>,
		Pixel: Into<bool>,
	{
		if width < 1 {
			return Err(NewShapeError::Empty);
		}
		let pixels = pixels.into_iter().map(Pixel::into).collect::<Vec<bool>>();
		let height = pixels.len() / width;
		if height < 1 {
			return Err(NewShapeError::Empty);
		}
		if width * height != pixels.len() {
			return Err(NewShapeError::InvalidSize);
		}
		Ok(Self {
			pixels,
			width,
			height,
		})
	}

	pub fn width(&self) -> usize {
		self.width
	}

	pub fn height(&self) -> usize {
		self.height
	}

	pub fn pixels_count(&self) -> usize {
		self.pixels.iter().filter(|&&p| p).count()
	}

	pub fn transform<T>(mut self, transform: T) -> Self
	where
		T: FnOnce(&mut Self),
	{
		transform(&mut self);
		self
	}

	pub fn flip_horizontally(&mut self) {
		for x in 0..self.width / 2 {
			let other_x = self.width - x - 1;
			for y in 0..self.height {
				let buffer = self[(x, y)];
				self[(x, y)] = self[(other_x, y)];
				self[(other_x, y)] = buffer;
			}
		}
	}

	pub fn flip_vertically(&mut self) {
		for y in 0..self.height / 2 {
			let other_y = self.height - y - 1;
			for x in 0..self.width {
				let buffer = self[(x, y)];
				self[(x, y)] = self[(x, other_y)];
				self[(x, other_y)] = buffer;
			}
		}
	}

	pub fn rotate(&mut self, rotation: Rotation) {
		match rotation.direction {
			RotationDirection::Clockwise => self.rotate_clockwise(rotation.amount),
			RotationDirection::CounterClockwise => self.rotate_counter_clockwise(rotation.amount),
		}
	}

	fn rotate_clockwise(&mut self, amount: RotationAmount) {
		match amount {
			RotationAmount::Deg90 => self.rotate_clockwise_deg90(),
			RotationAmount::Deg180 => {
				self.flip_horizontally();
				self.flip_vertically();
			}
			RotationAmount::Deg270 => self.rotate_clockwise_deg270(),
		}
	}

	fn rotate_clockwise_deg90(&mut self) {
		let previous_pixels = self.pixels.clone();
		std::mem::swap(&mut self.width, &mut self.height);
		for new_y in 0..self.height {
			for new_x in 0..self.width {
				self[(new_x, new_y)] =
					previous_pixels[new_y + (self.width - new_x - 1) * self.height];
			}
		}
	}

	fn rotate_clockwise_deg270(&mut self) {
		let previous_pixels = self.pixels.clone();
		std::mem::swap(&mut self.width, &mut self.height);
		for new_y in 0..self.height {
			for new_x in 0..self.width {
				self[(new_x, new_y)] =
					previous_pixels[(self.height - new_y - 1) + new_x * self.height];
			}
		}
	}

	fn rotate_counter_clockwise(&mut self, amount: RotationAmount) {
		let amount = match amount {
			RotationAmount::Deg180 => RotationAmount::Deg180,
			RotationAmount::Deg90 => RotationAmount::Deg270,
			RotationAmount::Deg270 => RotationAmount::Deg90,
		};
		self.rotate_clockwise(amount);
	}
}

impl std::ops::Index<(usize, usize)> for Shape {
	type Output = bool;
	fn index(&self, position: (usize, usize)) -> &Self::Output {
		&self.pixels[position.0 + position.1 * self.width]
	}
}

impl std::ops::IndexMut<(usize, usize)> for Shape {
	fn index_mut(&mut self, position: (usize, usize)) -> &mut Self::Output {
		&mut self.pixels[position.0 + position.1 * self.width]
	}
}

impl std::fmt::Display for Shape {
	fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
		for y in 0..self.height {
			if y > 0 {
				writeln!(f)?;
			}
			for x in 0..self.width {
				let pixel = self[(x, y)];
				if pixel {
					f.write_str("#")?;
				} else {
					f.write_str(".")?;
				}
			}
		}
		Ok(())
	}
}
