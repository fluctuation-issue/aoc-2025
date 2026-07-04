#[derive(Clone)]
pub struct Machines(pub Vec<Machine>);

#[derive(Clone)]
pub struct Machine {
	goal: u64,
	goal_length: usize,
	buttons: Vec<u64>,
	joltages: Vec<u16>,
}

#[derive(Debug)]
pub enum ParseMachineError {
	Io(std::io::Error),
	ParseInt(std::num::ParseIntError),
	OpenBracketNotFound,
	CloseBracketNotFound,
	UnexpectedGoalLetter(char, usize),
	OpenCurlyBraceNotFound,
	CloseCurlyBraceNotFound,
}

impl From<std::io::Error> for ParseMachineError {
	fn from(io_error: std::io::Error) -> Self {
		Self::Io(io_error)
	}
}

impl From<std::num::ParseIntError> for ParseMachineError {
	fn from(parse_int_error: std::num::ParseIntError) -> Self {
		Self::ParseInt(parse_int_error)
	}
}

impl std::fmt::Display for ParseMachineError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::Io(io_error) => write!(f, "I/O error: {}", io_error),
			Self::ParseInt(parse_int_error) => write!(f, "parse int error: {}", parse_int_error),
			Self::OpenBracketNotFound => write!(f, "open bracket not found"),
			Self::CloseBracketNotFound => write!(f, "close bracket not found"),
			Self::UnexpectedGoalLetter(letter, position) => write!(
				f,
				"unexpected goal letter `{}` found at {}",
				letter, position
			),
			Self::OpenCurlyBraceNotFound => write!(f, "open curly brace not found"),
			Self::CloseCurlyBraceNotFound => write!(f, "close curly brace not found"),
		}
	}
}

impl std::error::Error for ParseMachineError {}

impl TryFrom<aoc_utils::input::Lines> for Machines {
	type Error = ParseMachineError;

	fn try_from(lines: aoc_utils::input::Lines) -> Result<Self, Self::Error> {
		let mut machines = Vec::new();
		for line in lines {
			let line = line?;

			let (goal, goal_length) = Self::try_parse_goal(&line)?;
			let buttons = Self::try_parse_buttons(&line)?;
			let joltages = Self::try_parse_joltages(&line)?;

			machines.push(Machine {
				goal,
				goal_length,
				buttons,
				joltages,
			});
		}
		Ok(Self(machines))
	}
}

impl Machines {
	fn try_parse_goal(line: &str) -> Result<(u64, usize), ParseMachineError> {
		let open_bracket_position = line
			.chars()
			.position(|letter| letter == '[')
			.ok_or(ParseMachineError::OpenBracketNotFound)?;
		let close_bracket_position = line
			.chars()
			.position(|letter| letter == ']')
			.ok_or(ParseMachineError::CloseBracketNotFound)?;
		let goal = line[open_bracket_position + 1..close_bracket_position]
			.chars()
			.enumerate()
			.try_fold(0, |acc, current| match current.1 {
				'.' => Ok(acc),
				'#' => Ok(acc | (1 << current.0)),
				_ => Err(ParseMachineError::UnexpectedGoalLetter(
					current.1, current.0,
				)),
			})?;
		Ok((goal, close_bracket_position - open_bracket_position - 1))
	}

	fn try_parse_buttons(line: &str) -> Result<Vec<u64>, ParseMachineError> {
		let mut buttons = Vec::new();
		let mut open_parenthesis = 0;
		while let Some(new_parenthesis) = line[open_parenthesis + 1..].find('(') {
			if let Some(close_parenthesis) =
				line[open_parenthesis + 1 + new_parenthesis + 1..].find(')')
			{
				let button_text = &line[open_parenthesis + 1 + new_parenthesis + 1
					..open_parenthesis + 1 + new_parenthesis + 1 + close_parenthesis];
				let new_button = button_text.split(',').try_fold(0u64, |acc, word| {
					let bit = word
						.trim()
						.parse::<usize>()
						.map_err(ParseMachineError::from)?;
					Ok::<u64, ParseMachineError>(acc | 1 << bit)
				})?;
				buttons.push(new_button);
			}
			open_parenthesis += new_parenthesis + 1;
		}
		Ok(buttons)
	}

	fn try_parse_joltages(line: &str) -> Result<Vec<u16>, ParseMachineError> {
		let open_curly_brace_position = line
			.chars()
			.position(|letter| letter == '{')
			.ok_or(ParseMachineError::OpenCurlyBraceNotFound)?;
		let close_curly_brace_position = line
			.chars()
			.position(|letter| letter == '}')
			.ok_or(ParseMachineError::CloseCurlyBraceNotFound)?;
		line[open_curly_brace_position + 1..close_curly_brace_position]
			.split(',')
			.map(|word| {
				word.trim()
					.parse::<u16>()
					.map_err(ParseMachineError::from)
			})
			.collect()
	}
}

impl std::fmt::Display for Machine {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		f.write_str("[")?;
		write_lights(f, self.goal, self.goal_length)?;
		f.write_str("]")?;

		for &button in &self.buttons {
			f.write_str(" (")?;
			write_lights(f, button, self.goal_length)?;
			f.write_str(")")?;
		}

		f.write_str(" {")?;
		for (i, joltage) in self.joltages.iter().enumerate() {
			if i > 0 {
				f.write_str(",")?;
			}
			write!(f, "{}", joltage)?;
		}
		f.write_str("}")
	}
}

fn write_lights(f: &mut std::fmt::Formatter<'_>, lights: u64, n_lights: usize) -> std::fmt::Result {
	for bit_index in 0..n_lights {
		f.write_str(if (lights >> bit_index) & 1 == 1 {
			"#"
		} else {
			"."
		})?;
	}
	Ok(())
}

impl Machine {
	pub fn goal(&self) -> u64 {
		self.goal
	}

	pub fn goal_length(&self) -> usize {
		self.goal_length
	}

	pub fn buttons(&self) -> &[u64] {
		&self.buttons
	}

	pub fn joltages(&self) -> &[u16] {
		&self.joltages
	}
}
