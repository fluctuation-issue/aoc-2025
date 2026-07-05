use std::str::FromStr;

pub struct Nodes(Vec<Node>);

pub struct Node {
	name: String,
	outputs: Vec<String>,
}

#[derive(Eq, PartialEq, Copy, Clone, Debug)]
pub enum ParseNodeError {
	NameMissing,
	OutputsMissing,
}

impl Node {
	pub fn name(&self) -> &str {
		&self.name
	}

	pub fn outputs(&self) -> &[String] {
		&self.outputs
	}
}

impl std::fmt::Display for Node {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		let outputs = self.outputs.clone().join(", ");
		write!(f, "{} -> {}", self.name, outputs)
	}
}

impl std::fmt::Display for ParseNodeError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::NameMissing => f.write_str("parse node error: name is missing"),
			Self::OutputsMissing => f.write_str("parse node error: outputs are missing"),
		}
	}
}

impl std::error::Error for ParseNodeError {}

impl std::str::FromStr for Node {
	type Err = ParseNodeError;

	fn from_str(text: &str) -> Result<Self, Self::Err> {
		let mut components = text
			.split(':')
			.filter_map(|s| Some(s.trim()).filter(|s| !s.is_empty()));
		let name = components.next().ok_or(ParseNodeError::NameMissing)?;
		let name = String::from(name);
		let outputs = components.next().ok_or(ParseNodeError::OutputsMissing)?;
		let outputs = outputs
			.split_whitespace()
			.map(String::from)
			.collect::<Vec<_>>();
		Ok(Self { name, outputs })
	}
}

impl TryFrom<aoc_utils::input::Lines> for Nodes {
	type Error = Box<dyn std::error::Error>;
	fn try_from(lines: aoc_utils::input::Lines) -> Result<Self, Self::Error> {
		let nodes = lines
			.map(|line| {
				let line = line?;
				Ok(Node::from_str(&line)?)
			})
			.collect::<Result<Vec<Node>, Box<dyn std::error::Error>>>()?;
		Ok(Self(nodes))
	}
}

impl From<Nodes> for Vec<Node> {
	fn from(nodes: Nodes) -> Self {
		nodes.0
	}
}
