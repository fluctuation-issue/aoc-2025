fn main() -> aoc_utils::Result<()> {
	let lines = aoc_utils::input::read_lines_to_vec()?;
	let splits = part_1(&lines);
	println!("Part 1: {}", aoc_utils::output::highlight(splits));
	let timelines = part_2(&lines);
	println!("Part 2: {}", aoc_utils::output::highlight(timelines));
	Ok(())
}

fn part_1(lines: &[String]) -> usize {
	let width = lines
		.iter()
		.map(|line| line.len())
		.max()
		.expect("could not retrieve width");
	let mut beams = vec![false; width];
	for (beam, letter) in beams.iter_mut().zip(lines[0].chars()) {
		*beam = letter == 'S';
	}
	let mut splits = 0;
	for line in lines.iter().skip(1) {
		for (position, letter) in line.chars().enumerate() {
			if letter == '^' && beams[position] {
				beams[position] = false;
				if let Some(previous) = position.checked_sub(1) {
					beams[previous] = true;
				}
				if position + 1 < beams.len() {
					beams[position + 1] = true;
				}
				splits += 1;
			}
		}
	}
	splits
}

fn part_2(lines: &[String]) -> usize {
	let width = lines
		.iter()
		.map(|line| line.len())
		.max()
		.expect("could not retrieve width");
	let mut beams = vec![0usize; width];
	for (beam, letter) in beams.iter_mut().zip(lines[0].chars()) {
		*beam = if letter == 'S' { 1 } else { 0 };
	}
	for line in lines.iter().skip(1) {
		for (position, letter) in line.chars().enumerate() {
			if letter == '^' && beams[position] > 0 {
				let positions = beams[position];
				beams[position] = 0;
				if let Some(previous) = position.checked_sub(1) {
					beams[previous] += positions;
				}
				if position + 1 < beams.len() {
					beams[position + 1] += positions;
				}
			}
		}
	}
	beams.into_iter().sum::<usize>()
}

#[cfg(test)]
mod tests {
	use super::{part_1, part_2};

	#[test]
	fn example_part_1() {
		aoc_utils::test::assert_solution_from_example(
			|lines| Ok(part_1(&lines.collect::<Result<Vec<_>, _>>()?)),
			aoc_utils::test::ExampleInputFilePath::Default,
			21,
		)
		.expect("could not run example part 1");
	}

	#[test]
	fn example_part_2() {
		aoc_utils::test::assert_solution_from_example(
			|lines| Ok(part_2(&lines.collect::<Result<Vec<_>, _>>()?)),
			aoc_utils::test::ExampleInputFilePath::Default,
			40,
		)
		.expect("could not run example part 2");
	}
}
