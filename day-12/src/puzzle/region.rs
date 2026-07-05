#[derive(Clone)]
pub struct Region {
	width: usize,
	height: usize,
	shape_counts: Vec<usize>,
}

#[derive(Debug)]
pub enum ParseRegionError {
	SizeMissing,
	ShapeCountsMissing,
	WidthMissing,
	HeightMissing,
	ParseInt(std::num::ParseIntError),
}

impl Region {
	pub fn width(&self) -> usize {
		self.width
	}

	pub fn height(&self) -> usize {
		self.height
	}

	pub fn shape_counts(&self) -> &[usize] {
		&self.shape_counts
	}
}

impl std::fmt::Display for Region {
	fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
		let counts = self
			.shape_counts
			.iter()
			.map(|count| count.to_string())
			.collect::<Vec<_>>()
			.join(", ");
		write!(f, "{}x{}: {}", self.width, self.height, counts)
	}
}

impl std::str::FromStr for Region {
	type Err = ParseRegionError;
	fn from_str(text: &str) -> Result<Self, Self::Err> {
		let mut components = text.split(':');
		let size_text = components
			.next()
			.ok_or(ParseRegionError::SizeMissing)?
			.trim();
		let mut size_components = size_text.split('x');
		let width = size_components
			.next()
			.ok_or(ParseRegionError::WidthMissing)?
			.trim()
			.parse::<usize>()?;
		let height = size_components
			.next()
			.ok_or(ParseRegionError::HeightMissing)?
			.trim()
			.parse::<usize>()?;

		let shape_counts = components
			.next()
			.ok_or(ParseRegionError::ShapeCountsMissing)?
			.trim();
		let shape_counts = shape_counts
			.split_whitespace()
			.map(|s| s.parse::<usize>())
			.collect::<Result<Vec<usize>, _>>()?;
		Ok(Self {
			width,
			height,
			shape_counts,
		})
	}
}

impl std::fmt::Display for ParseRegionError {
	fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
		match self {
			Self::SizeMissing => write!(f, "parse region error: size is missing"),
			Self::ShapeCountsMissing => write!(f, "parse region error: shape counts are missing"),
			Self::WidthMissing => write!(f, "parse region error: width is missing"),
			Self::HeightMissing => write!(f, "parse region error: height is missing"),
			Self::ParseInt(parse_int_error) => write!(
				f,
				"parse region error: parse int error: {}",
				parse_int_error
			),
		}
	}
}

impl std::error::Error for ParseRegionError {}

impl From<std::num::ParseIntError> for ParseRegionError {
	fn from(parse_int_error: std::num::ParseIntError) -> Self {
		Self::ParseInt(parse_int_error)
	}
}
