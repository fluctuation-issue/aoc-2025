use crate::shape::Shape;

pub struct Board(Shape);

#[derive(Debug)]
pub enum NewBoardError {
	WidthNull,
	HeightNull,
}

impl std::fmt::Display for NewBoardError {
	fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
		match self {
			Self::WidthNull => f.write_str("new board error: width is null"),
			Self::HeightNull => f.write_str("new board error: height is null"),
		}
	}
}

impl std::error::Error for NewBoardError {}

impl Board {
	pub fn new(width: usize, height: usize) -> Result<Self, NewBoardError> {
		if width < 1 {
			Err(NewBoardError::WidthNull)
		} else if height < 1 {
			Err(NewBoardError::HeightNull)
		} else {
			Ok(Self(
				Shape::new(std::iter::repeat_n(false, width * height), width).unwrap(),
			))
		}
	}

	pub fn width(&self) -> usize {
		self.0.width()
	}

	pub fn height(&self) -> usize {
		self.0.height()
	}

	pub fn can_apply(&self, shape: &Shape, position: (usize, usize)) -> bool {
		if position.0 + shape.width() > self.0.width() {
			return false;
		}
		if position.1 + shape.height() > self.0.height() {
			return false;
		}

		for shape_y in 0..shape.height() {
			let y = position.1 + shape_y;
			assert!(y < self.0.height());
			for shape_x in 0..shape.width() {
				let x = position.0 + shape_x;
				assert!(x < self.0.width());

				if shape[(shape_x, shape_y)] && self.0[(x, y)] {
					return false;
				}
			}
		}
		true
	}

	pub fn apply(&mut self, shape: &Shape, position: (usize, usize)) {
		if position.0 + shape.width() > self.0.width() {
			return;
		}
		if position.1 + shape.height() > self.0.height() {
			return;
		}

		for shape_y in 0..shape.height() {
			let y = position.1 + shape_y;
			assert!(y < self.0.height());
			for shape_x in 0..shape.width() {
				let x = position.0 + shape_x;
				assert!(x < self.0.width());

				if shape[(shape_x, shape_y)] {
					self.0[(x, y)] = true;
				}
			}
		}
	}

	pub fn unapply(&mut self, shape: &Shape, position: (usize, usize)) {
		if position.0 + shape.width() > self.0.width() {
			return;
		}
		if position.1 + shape.height() > self.0.height() {
			return;
		}

		for shape_y in 0..shape.height() {
			let y = position.1 + shape_y;
			assert!(y < self.0.height());
			for shape_x in 0..shape.width() {
				let x = position.0 + shape_x;
				assert!(x < self.0.width());

				if shape[(shape_x, shape_y)] {
					self.0[(x, y)] = false;
				}
			}
		}
	}
}

impl std::fmt::Display for Board {
	fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
		write!(f, "{}", &self.0)
	}
}
