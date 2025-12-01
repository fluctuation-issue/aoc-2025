fn main() -> aoc_utils::Result<()> {
	let instructions = parse_instructions(aoc_utils::input::read_lines()?)?;

	let result = part_1(&instructions);
	println!("Part 1: {}", aoc_utils::output::highlight(result));

	let result = part_2(&instructions);
	println!("Part 2: {}", aoc_utils::output::highlight(result));

	Ok(())
}

#[derive(Copy, Clone, Debug)]
enum Direction {
	Left,
	Right,
}

#[derive(Copy, Clone, Debug)]
struct Instruction {
	direction: Direction,
	amount: u32,
}

fn parse_instructions(lines: aoc_utils::input::Lines) -> aoc_utils::Result<Vec<Instruction>> {
	lines
		.map(|line| {
			let line = line?;
			let direction = match &line[0..1] {
				"L" => Direction::Left,
				_ => Direction::Right,
			};
			let amount = line[1..].parse::<u32>()?;
			Ok(Instruction { direction, amount })
		})
		.collect()
}

fn part_1(instructions: &[Instruction]) -> u32 {
	instructions
		.iter()
		.fold((50, 0), |acc, instruction| {
			let new_dial = follow_instruction(acc.0, *instruction, 99);
			(new_dial, acc.1 + if new_dial == 0 { 1 } else { 0 })
		})
		.1
}

fn part_2(instructions: &[Instruction]) -> u32 {
	instructions
		.iter()
		.fold((50, 0), |acc, instruction| {
			let new_dial = follow_instruction(acc.0, *instruction, 99);
			let full_circles = instruction.amount / 100;
			let partial = instruction.amount % 100;
			let did_cross_zero = new_dial == 0
				|| match instruction.direction {
					Direction::Right => acc.0 + partial > 99,
					Direction::Left => acc.0 > 0 && acc.0 < partial,
				};
			let crossed_zeros = acc.1 + full_circles + if did_cross_zero { 1 } else { 0 };
			eprintln!(
				"new dial: {} / crossed zeros: {}\n",
				new_dial, crossed_zeros
			);
			(new_dial, crossed_zeros)
		})
		.1
}

fn follow_instruction(dial: u32, instruction: Instruction, max: u32) -> u32 {
	let new = match instruction.direction {
		Direction::Right => (dial + instruction.amount) % (max + 1),
		Direction::Left => (max + 1 + dial - (instruction.amount % (max + 1))) % (max + 1),
	};
	eprintln!(
		"{}: {}{} => {}",
		dial,
		if matches!(instruction.direction, Direction::Left) {
			"L"
		} else {
			"R"
		},
		instruction.amount,
		new,
	);
	new
}

#[cfg(test)]
mod tests {
	use super::{parse_instructions, part_1, part_2};

	#[test]
	fn example_part_1() {
		aoc_utils::test::assert_solution_from_example(
			|lines| Ok(part_1(&parse_instructions(lines)?)),
			aoc_utils::test::ExampleInputFilePath::Default,
			3,
		)
		.expect("failed to run example part 1");
	}

	#[test]
	fn example_part_2() {
		aoc_utils::test::assert_solution_from_example(
			|lines| Ok(part_2(&parse_instructions(lines)?)),
			aoc_utils::test::ExampleInputFilePath::Default,
			6,
		)
		.expect("failed to run example part 2");
	}
}
