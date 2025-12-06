fn main() -> aoc_utils::Result<()> {
	let puzzle = Puzzle::parse(aoc_utils::input::read_lines()?)?;
	for r in &puzzle.ranges {
		eprintln!("{:?}", r);
	}
	eprintln!("{:?}", puzzle.ingredients);

	let fresh_ingredients = part_1(puzzle.clone());
	println!(
		"Part 1: {}",
		aoc_utils::output::highlight(fresh_ingredients)
	);

	let all_fresh = part_2(puzzle);
	println!("Part 2: {}", aoc_utils::output::highlight(all_fresh));

	Ok(())
}

#[derive(Clone)]
struct Puzzle {
	ranges: Vec<std::ops::RangeInclusive<u64>>,
	ingredients: Vec<u64>,
}

impl Puzzle {
	fn parse(lines: aoc_utils::input::Lines) -> aoc_utils::Result<Self> {
		let mut ranges = Vec::new();
		let mut ingredients = Vec::new();
		let mut is_parsing_ranges = true;
		for line in lines {
			let line = line?;
			if line.is_empty() {
				is_parsing_ranges = false;
			} else if is_parsing_ranges {
				let mut components = line.split('-');
				let start = components.next().ok_or("start missing")?.parse::<u64>()?;
				let end = components.next().ok_or("end missing")?.parse::<u64>()?;
				ranges.push(start..=end);
			} else {
				let ingredient = line.parse::<u64>()?;
				ingredients.push(ingredient);
			}
		}
		Ok(Self {
			ranges,
			ingredients,
		})
	}
}

fn part_1(puzzle: Puzzle) -> usize {
	puzzle
		.ingredients
		.iter()
		.filter(|ingredient| puzzle.ranges.iter().any(|range| range.contains(ingredient)))
		.count()
}

fn part_2(puzzle: Puzzle) -> u64 {
	let mut r = puzzle.ranges.clone();
	r.sort_by(|lhs, rhs| {
		lhs.start()
			.cmp(rhs.start())
			.then_with(|| lhs.end().cmp(rhs.end()))
	});
	let mut i = 0;
	while i + 1 < r.len() {
		if r[i].contains(r[i + 1].start()) {
			let upper = r[i].end().max(r[i + 1].end());
			r[i] = *r[i].start()..=*upper;
			r.remove(i + 1);
		} else {
			i += 1;
		}
	}
	r.into_iter()
		.map(|current_range| current_range.end() + 1 - current_range.start())
		.sum::<u64>()
}

#[cfg(test)]
mod tests {
	use super::{Puzzle, part_1, part_2};

	#[test]
	fn part_1_example() {
		aoc_utils::test::assert_solution_from_example(
			|lines| Ok(part_1(Puzzle::parse(lines)?)),
			aoc_utils::test::ExampleInputFilePath::Default,
			3,
		)
		.expect("could not run part 1 for example");
	}

	#[test]
	fn part_2_example() {
		aoc_utils::test::assert_solution_from_example(
			|lines| Ok(part_2(Puzzle::parse(lines)?)),
			aoc_utils::test::ExampleInputFilePath::Default,
			14,
		)
		.expect("could not run part 2 for example");
	}
}
