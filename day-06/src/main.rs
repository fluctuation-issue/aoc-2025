fn main() -> aoc_utils::Result<()> {
	let text = std::fs::read_to_string(aoc_utils::input::input_file_path())?;
	part_1(text.clone());
	part_2(text);

	Ok(())
}

fn part_1(text: String) {
	let mut lines = text.trim().split('\n').collect::<Vec<_>>();
	let operators_line = lines.pop().expect("operator line is missing");
	let operators = operators_line.split_whitespace().collect::<Vec<_>>();
	let numbers = lines
		.into_iter()
		.map(|line| {
			line.split_whitespace()
				.map(|component| component.parse::<u128>().unwrap())
				.collect::<Vec<_>>()
		})
		.collect::<Vec<_>>();
	let mut total = 0;
	for (i, operator) in operators.iter().enumerate() {
		let current = match *operator {
			"*" => numbers.iter().map(|n| n[i]).product::<u128>(),
			"+" => numbers.iter().map(|n| n[i]).sum::<u128>(),
			_ => panic!(),
		};
		eprintln!("\t{}", current);
		total += current;
	}
	println!("Part 1: {}", aoc_utils::output::highlight(total));
}

fn part_2(text: String) {
	let lines = text.trim().split('\n').collect::<Vec<_>>();
	let operators_line = text
		.trim()
		.rsplit('\n')
		.next()
		.expect("operator line is missing");
	let operators = operators_line
		.chars()
		.enumerate()
		.filter(|(_, operator)| matches!(operator, '*' | '+'))
		.collect::<Vec<_>>();

	let mut total = 0;

	for (i, operator) in operators.iter().enumerate() {
		let (first_column, operator) = operator;
		let last_column = if i + 1 < operators.len() {
			operators[i + 1].0 - 1
		} else {
			lines.iter().map(|line| line.len()).max().unwrap()
		};
		let coefficients = (*first_column..last_column).map(|column| {
			let mut result = 0u128;
			for line in &lines[..lines.len() - 1] {
				let letter = line.chars().nth(column).unwrap_or(' ');
				if letter == ' ' {
					continue;
				}
				let digit = letter.to_digit(10).unwrap();
				result *= 10;
				result += digit as u128;
			}
			result
		});
		let current = match operator {
			'*' => coefficients.product::<u128>(),
			'+' => coefficients.sum::<u128>(),
			_ => panic!(),
		};
		total += current;

		eprintln!("op {} f {} l {} {}", operator, first_column, last_column, current);
	}
	println!("Part 2: {}", aoc_utils::output::highlight(total));
}
