use day_09::{parse_coordinates, translate_by_min, part_1, part_2};

fn main() -> aoc_utils::Result<()> {
	let coordinates = parse_coordinates(aoc_utils::input::read_lines()?)?;
	let coordinates = translate_by_min(coordinates);
	eprintln!("coordinates translated by min: {:?}", coordinates);

	let largest_area = part_1(&coordinates);
	println!("Part 1: {}", aoc_utils::output::highlight(largest_area));

	let largest_area = part_2(&coordinates);
	println!("Part 2: {}", aoc_utils::output::highlight(largest_area));

	Ok(())
}
