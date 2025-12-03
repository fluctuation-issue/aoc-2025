fn main() -> aoc_utils::Result<()> {
	let ranges = parse_ranges()?;
	part_1(&ranges);
	part_2(&ranges);

	Ok(())
}

fn parse_ranges() -> aoc_utils::Result<Vec<(u64, u64)>> {
	Ok(aoc_utils::input::read_single_line()?
		.ok_or("line missing")?
		.split(',')
		.map(|text| {
			let mut components = text.split('-');
			let start = components
				.next()
				.expect("start missing")
				.parse::<u64>()
				.expect("start invalid number");
			let end = components
				.next()
				.expect("end missing")
				.parse::<u64>()
				.expect("end invalid number");
			(start, end)
		})
		.collect::<Vec<_>>())
}

fn part_1(ranges: &[(u64, u64)]) {
	let mut part_1_result = 0;
	for range in ranges {
		let mut invalid = Vec::new();
		for n in range.0..=range.1 {
			if !is_id_valid(n) {
				invalid.push(n);
				part_1_result += n;
			}
		}
		eprintln!("{} {}: {:?}", range.0, range.1, invalid);
	}
	println!("Part 1: {}", aoc_utils::output::highlight(part_1_result));
}

fn part_2(ranges: &[(u64, u64)]) {
	let mut part_2_result = 0;
	for range in ranges {
		let mut invalid = Vec::new();
		for n in range.0..=range.1 {
			if !is_id_valid_second_rule(n) {
				invalid.push(n);
				part_2_result += n;
			}
		}
		eprintln!("{} {}: {:?}", range.0, range.1, invalid);
	}
	println!("Part 2: {}", aoc_utils::output::highlight(part_2_result));
}

fn is_id_valid(id: u64) -> bool {
	let id_text = id.to_string();
	if !id_text.len().is_multiple_of(2) {
		true
	} else {
		let half = id_text.len() / 2;
		id_text[..half] != id_text[half..]
	}
}

fn is_id_valid_second_rule(id: u64) -> bool {
	fn is_word_pattern_repetition(word: &str, chunk_size: usize) -> bool {
		for i in 1..word.len() / chunk_size {
			if word[..chunk_size] != word[i * chunk_size..(i + 1) * chunk_size] {
				return false;
			}
		}
		true
	}

	let id_text = id.to_string();
	let mut sequence_length = 1;
	while sequence_length < id_text.len() {
		if id_text.len().is_multiple_of(sequence_length)
			&& is_word_pattern_repetition(&id_text, sequence_length)
		{
			return false;
		}
		sequence_length += 1;
	}
	true
}
