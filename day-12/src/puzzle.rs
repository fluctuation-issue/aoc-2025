pub mod region;

use crate::shape;

#[derive(Clone)]
pub struct Puzzle {
	pub shapes: Vec<shape::Shape>,
	pub regions: Vec<region::Region>,
}

#[derive(Debug)]
pub enum ParsePuzzleError {
	ParseShape(shape::NewShapeError),
	ParseRegion(region::ParseRegionError),
}

impl std::fmt::Display for ParsePuzzleError {
	fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
		match self {
			Self::ParseShape(new_shape_error) => {
				write!(f, "parse puzzle error: shape: {}", new_shape_error,)
			}
			Self::ParseRegion(parse_region_error) => {
				write!(f, "parse puzzle error: region: {}", parse_region_error)
			}
		}
	}
}

impl std::error::Error for ParsePuzzleError {}

impl From<shape::NewShapeError> for ParsePuzzleError {
	fn from(new_shape_error: shape::NewShapeError) -> Self {
		Self::ParseShape(new_shape_error)
	}
}

impl From<region::ParseRegionError> for ParsePuzzleError {
	fn from(parse_region_error: region::ParseRegionError) -> Self {
		Self::ParseRegion(parse_region_error)
	}
}

impl std::str::FromStr for Puzzle {
	type Err = ParsePuzzleError;
	fn from_str(text: &str) -> Result<Self, Self::Err> {
		let mut shapes = Vec::new();
		let mut regions = Vec::new();

		let mut width = 0;
		let mut shape_buffer = String::new();
		let mut is_parsing_regions = false;

		for line in text.split('\n') {
			is_parsing_regions = is_parsing_regions || line.contains('x');
			if is_parsing_regions {
				let new_region = region::Region::from_str(line)?;
				regions.push(new_region);
			} else if line.is_empty() {
				if !shape_buffer.is_empty() {
					let new_shape =
						shape::Shape::new(shape_buffer.chars().map(|letter| letter == '#'), width)?;
					shapes.push(new_shape);
				}

				shape_buffer.clear();
				width = 0;
			} else if !line.contains(':') {
				width = width.max(line.len());
				shape_buffer += line;
			}
		}

		Ok(Self { shapes, regions })
	}
}
