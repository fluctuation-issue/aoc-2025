fn main() -> aoc_utils::Result<()> {
	let points = parse_points(aoc_utils::input::read_lines()?)?;
	let mut circuits = connect(&points, 1000);
	circuits.sort_by(|lhs, rhs| rhs.points.len().cmp(&lhs.points.len()));
	let product = circuits
		.iter()
		.take(3)
		.map(|c| c.points.len())
		.product::<usize>();
	println!("Part 1: {}", aoc_utils::output::highlight(product));

	let product =
		find_x_coordinates_product_of_last_connection(&points).expect("did not find last pair");
	println!("Part 2: {}", aoc_utils::output::highlight(product));

	Ok(())
}

#[derive(Eq, PartialEq, Copy, Clone, Debug)]
struct Point {
	x: u64,
	y: u64,
	z: u64,
}

#[derive(Clone, Debug)]
struct Circuit {
	points: Vec<Point>,
}

#[derive(Copy, Clone, Debug)]
struct Connection {
	lhs: usize,
	rhs: usize,
	distance: u64,
}

impl Point {
	fn distance(&self, other: &Self) -> u64 {
		let x = self.x.abs_diff(other.x);
		let y = self.y.abs_diff(other.y);
		let z = self.z.abs_diff(other.z);
		x * x + y * y + z * z
	}
}

fn parse_points(lines: aoc_utils::input::Lines) -> aoc_utils::Result<Vec<Point>> {
	lines
		.map(|line| {
			let line = line?;
			let mut components = line.split(',');
			let x = components.next().ok_or("x missing")?.parse::<u64>()?;
			let y = components.next().ok_or("y missing")?.parse::<u64>()?;
			let z = components.next().ok_or("z missing")?.parse::<u64>()?;
			Ok(Point { x, y, z })
		})
		.collect()
}

fn find_shortest_connections(points: &[Point]) -> Vec<Connection> {
	let mut connections = points
		.iter()
		.enumerate()
		.flat_map(|(i, lhs_point)| {
			points
				.iter()
				.enumerate()
				.skip(i + 1)
				.map(move |(j, rhs_point)| Connection {
					lhs: i,
					rhs: j,
					distance: rhs_point.distance(lhs_point),
				})
		})
		.collect::<Vec<_>>();
	connections.sort_by_key(|connection| connection.distance);
	connections
}

fn connect(points: &[Point], n_shortest_connections: usize) -> Vec<Circuit> {
	let connections = find_shortest_connections(points);
	let indices: Vec<Vec<usize>> = connections.into_iter().take(n_shortest_connections).fold(
		(0..points.len()).map(|i| vec![i]).collect::<Vec<_>>(),
		|mut groups, connection| {
			let lhs_group = groups.iter().position(|g| g.contains(&connection.lhs));
			let rhs_group = groups.iter().position(|g| g.contains(&connection.rhs));

			if let Some((lhs_group, rhs_group)) = lhs_group.zip(rhs_group)
				&& lhs_group != rhs_group
			{
				let (min, max) = (rhs_group.min(lhs_group), rhs_group.max(lhs_group));
				let g = groups.remove(max);
				groups[min].extend(g);
			}

			groups
		},
	);
	indices
		.into_iter()
		.map(|group| Circuit {
			points: group.into_iter().map(|i| points[i]).collect(),
		})
		.collect()
}

fn find_x_coordinates_product_of_last_connection(points: &[Point]) -> Option<u64> {
	let connections = find_shortest_connections(points);
	let mut groups: Vec<Vec<usize>> = (0..points.len()).map(|i| vec![i]).collect::<Vec<_>>();
	for connection in connections {
		let lhs_group = groups.iter().position(|g| g.contains(&connection.lhs));
		let rhs_group = groups.iter().position(|g| g.contains(&connection.rhs));

		if let Some((lhs_group, rhs_group)) = lhs_group.zip(rhs_group)
			&& lhs_group != rhs_group
		{
			let (min, max) = (rhs_group.min(lhs_group), rhs_group.max(lhs_group));
			let g = groups.remove(max);
			groups[min].extend(g);

			if groups.len() == 1 {
				return Some(points[connection.lhs].x * points[connection.rhs].x);
			}
		}
	}
	None
}
