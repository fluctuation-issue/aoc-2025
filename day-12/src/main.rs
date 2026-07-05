use std::str::FromStr;

use day_12::board::Board;
use day_12::puzzle::{region::Region, Puzzle};
use day_12::shape::Shape;

fn main() -> aoc_utils::Result {
	let input = std::fs::read_to_string(aoc_utils::input::input_file_path())?;
	let puzzle = Puzzle::from_str(input.trim())?;
	part_1(puzzle);

	Ok(())
}

fn part_1(puzzle: Puzzle) {
	let shapes = puzzle
		.shapes
		.iter()
		.cloned()
		.map(day_12::shape::generate_all_transformations)
		.collect::<Vec<_>>();

	let mut fitting = 0;
	for region in &puzzle.regions {
		let fits = does_region_fit(&shapes, region.clone());
		eprintln!("{}: {}", region, fits);
		fitting += if fits { 1 } else { 0 };
	}
	println!("Part 1: {}", aoc_utils::output::highlight(fitting));
	eprintln!();
}

fn does_region_fit(shapes: &[Vec<Shape>], region: Region) -> bool {
	fn helper(
		shapes: &[Vec<Shape>],
		board: &mut Board,
		remaining_shape_counts: &mut [usize],
	) -> bool {
		if remaining_shape_counts.iter().all(|&count| count < 1) {
			eprintln!("can apply:\n{}", board);
			return true;
		}

		let next_shape_index = remaining_shape_counts
			.iter()
			.position(|&c| c > 0)
			.expect("did not find next shape to apply");

		remaining_shape_counts[next_shape_index] -= 1;
		for shape in &shapes[next_shape_index] {
			for y in 0..board.height() - shape.height() + 1 {
				for x in 0..board.width() - shape.width() + 1 {
					if !board.can_apply(shape, (x, y)) {
						continue;
					}
					board.apply(shape, (x, y));

					if helper(shapes, board, remaining_shape_counts) {
						return true;
					}
					board.unapply(shape, (x, y));
				}
			}
		}
		remaining_shape_counts[next_shape_index] += 1;

		false
	}

	let mut board = Board::new(region.width(), region.height()).unwrap();
	let mut remaining_shape_counts = region.shape_counts().to_vec();
	!should_discard_region_using_min_space(shapes, &region)
		&& helper(shapes, &mut board, &mut remaining_shape_counts)
}

fn should_discard_region_using_min_space(shapes: &[Vec<Shape>], region: &Region) -> bool {
	let region_area = region.width() * region.height();
	let shape_areas = shapes
		.iter()
		.map(|shape_variants| shape_variants[0].pixels_count())
		.collect::<Vec<_>>();
	let total_shape_areas = region
		.shape_counts()
		.iter()
		.enumerate()
		.fold(0, |acc, current| acc + shape_areas[current.0] * current.1);
	region_area < total_shape_areas
}
