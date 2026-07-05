use day_11::{Node, Nodes};

fn main() -> aoc_utils::Result {
	let nodes = Nodes::try_from(aoc_utils::input::read_lines()?)?;
	let nodes = Vec::from(nodes);

	part_1(&nodes);
	part_2(&nodes);

	Ok(())
}

fn part_1(nodes: &[Node]) {
	use std::collections::HashMap;

	fn find_paths_to_out(
		cache: &mut HashMap<String, usize>,
		nodes: &[Node],
		node_name: String,
	) -> usize {
		if let Some(&cached) = cache.get(&node_name) {
			return cached;
		}
		let computed = compute_paths_to_out(cache, nodes, node_name.clone());
		cache.insert(node_name, computed);
		computed
	}

	fn compute_paths_to_out(
		cache: &mut HashMap<String, usize>,
		nodes: &[Node],
		node_name: String,
	) -> usize {
		let mut result = 0;
		let node = match nodes.iter().find(|n| n.name() == node_name) {
			Some(n) => n,
			None => return 0,
		};
		for child in node.outputs() {
			result += find_paths_to_out(cache, nodes, child.clone());
		}
		result
	}

	let mut cache = HashMap::new();
	cache.insert(String::from("out"), 1);

	let paths_count = find_paths_to_out(&mut cache, nodes, String::from("you"));

	for (k, v) in cache {
		eprintln!("{}: {}", k, v);
	}

	println!("Part 1: {}", aoc_utils::output::highlight(paths_count));
	eprintln!();
}

fn part_2(nodes: &[Node]) {
	use std::collections::HashMap;

	#[derive(Default, Copy, Clone, Eq, PartialEq, Hash)]
	struct Criteria {
		fft_meet: bool,
		dac_meet: bool,
	}

	fn find_paths_to_out(
		cache: &mut HashMap<(String, Criteria), usize>,
		criteria: &mut Criteria,
		nodes: &[Node],
		node_name: String,
	) -> usize {
		if let Some(&cached) = cache.get(&(node_name.clone(), *criteria)) {
			return cached;
		}
		let computed = compute_paths_to_out(cache, criteria, nodes, node_name.clone());
		cache.insert((node_name, *criteria), computed);
		computed
	}

	fn compute_paths_to_out(
		cache: &mut HashMap<(String, Criteria), usize>,
		criteria: &mut Criteria,
		nodes: &[Node],
		node_name: String,
	) -> usize {
		if node_name == "out" {
			return if criteria.fft_meet && criteria.dac_meet {
				1
			} else {
				0
			};
		}

		let mut result = 0;

		let criteria_backup = *criteria;

		if node_name == "fft" {
			criteria.fft_meet = true;
		} else if node_name == "dac" {
			criteria.dac_meet = true;
		}

		let node = match nodes.iter().find(|n| n.name() == node_name) {
			Some(n) => n,
			None => return 0,
		};
		for child in node.outputs() {
			result += find_paths_to_out(cache, criteria, nodes, child.clone());
		}

		*criteria = criteria_backup;

		result
	}

	let mut cache = HashMap::new();
	let mut criteria = Criteria::default();

	let paths_count = find_paths_to_out(&mut cache, &mut criteria, nodes, String::from("svr"));

	for ((n, c), v) in cache {
		eprintln!(
			"{} fft {} dac {}: {}",
			n,
			if c.fft_meet { "[X]" } else { "[ ]" },
			if c.dac_meet { "[X]" } else { "[ ]" },
			v
		);
	}

	println!("Part 2: {}", aoc_utils::output::highlight(paths_count));
}
