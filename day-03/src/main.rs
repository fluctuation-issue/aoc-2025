fn main() -> aoc_utils::Result<()> {
	let all_digits = parse_all_digits()?;

	part_1(&all_digits);
	part_2(&all_digits);

	Ok(())
}

fn part_1(all_digits: &[Vec<u64>]) {
	let mut part_1_sum = 0;
	for digits in all_digits {
		eprintln!("{:?}", digits);

		let first_max = digits[..digits.len() - 1]
			.iter()
			.copied()
			.enumerate()
			.max_by(|lhs, rhs| lhs.1.cmp(&rhs.1).then_with(|| rhs.0.cmp(&lhs.0)))
			.unwrap();
		let second_max = digits[first_max.0 + 1..]
			.iter()
			.copied()
			.enumerate()
			.max_by(|lhs, rhs| lhs.1.cmp(&rhs.1).then_with(|| rhs.0.cmp(&lhs.0)))
			.unwrap();
		let max = first_max.1 * 10 + second_max.1;
		eprintln!("first max at index {}: {}", first_max.0, first_max.1);
		eprintln!("second max at index {}: {}", second_max.0, second_max.1);
		eprintln!("max: {}", max);
		part_1_sum += max;
	}

	println!("Part 1: {}", aoc_utils::output::highlight(part_1_sum));
}

fn part_2(all_digits: &[Vec<u64>]) {
	let mut sum = 0;
	for digits in all_digits {
		let max = get_max_joltage_twelve(digits);
		eprintln!("max: {}", max);
		sum += max;
	}

	println!("Part 2: {}", aoc_utils::output::highlight(sum));
}

fn parse_all_digits() -> aoc_utils::Result<Vec<Vec<u64>>> {
	let lines = aoc_utils::input::read_lines()?;
	lines
		.map(|line| {
			let line = line?;
			let digits = line
				.chars()
				.filter_map(|letter| letter.to_digit(10).map(u64::from))
				.collect::<Vec<_>>();
			Ok(digits)
		})
		.collect::<Result<_, _>>()
}

fn get_max_joltage_twelve(digits: &[u64]) -> u64 {
	let mut digits_slice = digits;
	let mut result = 0;
	for i in (0..12).rev() {
		let max = digits_slice[..digits_slice.len() - i]
			.iter()
			.copied()
			.enumerate()
			.max_by(|lhs, rhs| lhs.1.cmp(&rhs.1).then_with(|| rhs.0.cmp(&lhs.0)))
			.unwrap();
		digits_slice = &digits_slice[max.0 + 1..];
		result = result * 10 + max.1;
	}
	result
}
