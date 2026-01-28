use img_easy::image::Image;
use img_easy::image::codecs::netpbm::PortablePixMapBinaryEncoder;
use img_easy::image::encode::ImageEncoder;
use img_easy::pixel::RgbPixel;

use path_finding::map_2d::{DiagonalNeighboursIndexesProvider, Map, Point};

pub fn parse_coordinates(lines: aoc_utils::input::Lines) -> aoc_utils::Result<Vec<(u64, u64)>> {
	lines
		.map(|line| {
			let line = line?;
			let mut components = line.split(',');
			let x = components.next().ok_or("x is missing")?.parse::<u64>()?;
			let y = components.next().ok_or("y is missing")?.parse::<u64>()?;
			Ok((x, y))
		})
		.collect::<aoc_utils::Result<Vec<_>>>()
}

pub fn translate_by_min(mut coordinates: Vec<(u64, u64)>) -> Vec<(u64, u64)> {
	let min_x = coordinates.iter().map(|c| c.0).min().unwrap();
	let min_y = coordinates.iter().map(|c| c.1).min().unwrap();
	for coordinate in coordinates.iter_mut() {
		coordinate.0 -= min_x;
		coordinate.1 -= min_y;
	}
	coordinates
}

pub fn part_1(coordinates: &[(u64, u64)]) -> u64 {
	coordinates
		.iter()
		.enumerate()
		.flat_map(|(i, lhs)| {
			coordinates.iter().skip(i + 1).map(|rhs| {
				let width = lhs.0.abs_diff(rhs.0) + 1;
				let height = lhs.1.abs_diff(rhs.1) + 1;
				width * height
			})
		})
		.max()
		.expect("did not find largest area")
}

pub fn part_2(coordinates: &[(u64, u64)]) -> u64 {
	let grid = Grid::from_coordinates(coordinates);
	let image = grid.make_image();
	let image_encoder = PortablePixMapBinaryEncoder::new(
		std::fs::File::create("test.ppm").expect("can not create test.ppm"),
	);
	image_encoder
		.encode(&image)
		.expect("can not write test.ppm");
	grid.identify_largest_rectangle_area(coordinates)
}

#[derive(Copy, Clone)]
enum Tile {
	Empty,
	Red,
	Green,
	Blue,
}

struct Grid {
	map: Map<Tile>,
	xs: Vec<u64>,
	ys: Vec<u64>,
}

impl Grid {
	fn from_coordinates(coordinates: &[(u64, u64)]) -> Self {
		let mut xs = coordinates
			.iter()
			.map(|c| c.0)
			.collect::<std::collections::HashSet<u64>>()
			.into_iter()
			.collect::<Vec<_>>();
		xs.sort_unstable();
		let xs = xs;
		let mut ys = coordinates
			.iter()
			.map(|c| c.1)
			.collect::<std::collections::HashSet<u64>>()
			.into_iter()
			.collect::<Vec<_>>();
		ys.sort_unstable();
		let ys = ys;
		eprintln!("xs: {:?}", xs);
		eprintln!("ys: {:?}", ys);
		eprintln!(
			"lengths: {} / {} / {}",
			xs.len(),
			ys.len(),
			xs.len() * ys.len()
		);

		let (width, height) = (xs.len(), ys.len());

		let tiles = vec![Tile::Empty; width * height];
		let map = Map::new(tiles, width);
		let mut grid = Self { map, xs, ys };
		grid.draw_outline(coordinates);
		grid.draw_corners(coordinates);
		grid.fill();
		grid
	}

	fn draw_corners(&mut self, coordinates: &[(u64, u64)]) {
		for &corner in coordinates {
			self[corner] = Tile::Red;
		}
	}

	fn draw_outline(&mut self, coordinates: &[(u64, u64)]) {
		for window in coordinates.windows(2) {
			self.draw_green_line(window[0], window[1]);
		}
		self.draw_green_line(coordinates[coordinates.len() - 1], coordinates[0]);
	}

	fn draw_green_line(&mut self, start: (u64, u64), end: (u64, u64)) {
		if start.0 == end.0 {
			let x = self.convert_to_compressed_x(start.0);
			let start_y = self.convert_to_compressed_y(start.1.min(end.1)) + 1;
			let end_y = self.convert_to_compressed_y(start.1.max(end.1)) - 1;
			for y in start_y..=end_y {
				self.map[Point::new(x, y)] = Tile::Green;
			}
		} else {
			assert!(
				start.1 == end.1,
				"consecutive points must have either same abscissa or ordinate"
			);
			let y = self.convert_to_compressed_y(start.1);
			let start_x = self.convert_to_compressed_x(start.0.min(end.0)) + 1;
			let end_x = self.convert_to_compressed_x(start.0.max(end.0)) - 1;
			for x in start_x..=end_x {
				self.map[Point::new(x, y)] = Tile::Green;
			}
		}
	}

	fn fill(&mut self) {
		let first_non_empty = self
			.map
			.enumerated_tiles()
			.find(|enumerated_tile| matches!(enumerated_tile.tile, Tile::Green))
			.expect("did not find first non empty");
		let mut start = first_non_empty.position;
		while !matches!(self.map[start], Tile::Empty) {
			start.y += 1;
		}

		let mut current = vec![start];
		while !current.is_empty() {
			for &point in &current {
				self.map[point] = Tile::Blue;
			}
			let mut next = std::collections::HashSet::new();
			for &point in &current {
				let candidates = self
					.map
					.make_checked_indexes_provider(DiagonalNeighboursIndexesProvider::new(point))
					.filter(|&p| matches!(self.map[p], Tile::Empty));
				next.extend(candidates);
			}
			current = next.into_iter().collect();
		}
	}

	fn make_image(&self) -> Image<RgbPixel> {
		const RED: RgbPixel = RgbPixel::new(255, 0, 0);
		const GREEN: RgbPixel = RgbPixel::new(0, 255, 0);
		const BLUE: RgbPixel = RgbPixel::new(0, 0, 255);
		const WHITE: RgbPixel = RgbPixel::new(255, 255, 255);
		Image::from_fn(self.xs.len(), self.ys.len(), |position| {
			match self.map[Point::new(position.x, position.y)] {
				Tile::Empty => WHITE,
				Tile::Red => RED,
				Tile::Green => GREEN,
				Tile::Blue => BLUE,
			}
		})
	}

	fn convert_to_compressed_x(&self, x: u64) -> usize {
		self.xs
			.iter()
			.position(|&current_x| current_x == x)
			.unwrap()
	}

	fn convert_to_compressed_y(&self, y: u64) -> usize {
		self.ys
			.iter()
			.position(|&current_y| current_y == y)
			.unwrap_or_else(|| panic!("y not found: {}", y))
	}

	fn identify_largest_rectangle_area(&self, coordinates: &[(u64, u64)]) -> u64 {
		fn compute_area(start: (u64, u64), end: (u64, u64)) -> u64 {
			let width = start.0.abs_diff(end.0) + 1;
			let height = start.1.abs_diff(end.1) + 1;
			width * height
		}

		fn is_candidate(grid: &Grid, start: (u64, u64), end: (u64, u64)) -> bool {
			let lower_x = grid.convert_to_compressed_x(start.0.min(end.0));
			let lower_y = grid.convert_to_compressed_y(start.1.min(end.1));
			let upper_x = grid.convert_to_compressed_x(start.0.max(end.0));
			let upper_y = grid.convert_to_compressed_y(start.1.max(end.1));
			for y in lower_y..=upper_y {
				for x in lower_x..=upper_x {
					if matches!(grid.map[Point::new(x, y)], Tile::Empty) {
						return false;
					}
				}
			}
			true
		}

		let mut largest = 0;
		for (i, &start) in coordinates.iter().enumerate() {
			for &end in &coordinates[i + 1..] {
				if is_candidate(self, start, end) {
					largest = largest.max(compute_area(start, end));
				}
			}
		}
		largest
	}
}

impl std::ops::Index<(u64, u64)> for Grid {
	type Output = Tile;

	fn index(&self, index: (u64, u64)) -> &Self::Output {
		let x = self.convert_to_compressed_x(index.0);
		let y = self.convert_to_compressed_y(index.1);
		&self.map[Point::new(x, y)]
	}
}

impl std::ops::IndexMut<(u64, u64)> for Grid {
	fn index_mut(&mut self, index: (u64, u64)) -> &mut Self::Output {
		let x = self.convert_to_compressed_x(index.0);
		let y = self.convert_to_compressed_y(index.1);
		&mut self.map[Point::new(x, y)]
	}
}

impl std::fmt::Display for Grid {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "{}", self.map)
	}
}

impl std::fmt::Display for Tile {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		f.write_str(match self {
			Self::Empty => " ",
			Self::Red => "#",
			Self::Green => "O",
			Self::Blue => ".",
		})
	}
}
