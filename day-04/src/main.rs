use path_finding::map_2d::{DiagonalNeighboursIndexesProvider, Map, ParseTileError, Point};

fn main() -> aoc_utils::Result<()> {
	let text = std::fs::read_to_string(aoc_utils::input::input_file_path())?;
	let map = Map::<Tile>::try_from_string_with_default(text.trim(), Tile::Empty)?;
	eprintln!("{}", map);

	let accessible_paper_rolls = identify_removable_paper_rolls(&map).len();
	let all_removable = get_all_removable_paper_rolls_count(map);

	println!(
		"Part 1: {}",
		aoc_utils::output::highlight(accessible_paper_rolls)
	);
	println!(
		"Part 2: {}",
		aoc_utils::output::highlight(all_removable)
	);

	Ok(())
}

fn identify_removable_paper_rolls(map: &Map<Tile>) -> Vec<Point<usize>> {
	map.enumerated_tiles()
		.filter_map(|traversed_tile| {
			if matches!(traversed_tile.tile, Tile::PaperRoll) {
				let indexes_provider = map.make_checked_indexes_provider(
					DiagonalNeighboursIndexesProvider::new(traversed_tile.position),
				);
				let neighbours = map
					.traverse(indexes_provider)
					.filter(|(_, tile)| matches!(tile, Tile::PaperRoll))
					.count();
				if neighbours < 4 {
					Some(traversed_tile.position)
				} else {
					None
				}
			} else {
				None
			}
		})
		.collect()
}

fn get_all_removable_paper_rolls_count(mut map: Map<Tile>) -> usize {
	let mut result = 0;
	while {
		let removable_tiles = identify_removable_paper_rolls(&map);
		result += removable_tiles.len();
		for &tile in &removable_tiles {
			map[tile] = Tile::Empty;
		}
		!removable_tiles.is_empty()
	} {}
	result
}

#[derive(Copy, Clone, Debug)]
enum Tile {
	Empty,
	PaperRoll,
}

impl std::fmt::Display for Tile {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		f.write_str(match self {
			Self::Empty => ".",
			Self::PaperRoll => "@",
		})
	}
}

impl TryFrom<char> for Tile {
	type Error = ParseTileError;

	fn try_from(letter: char) -> Result<Self, Self::Error> {
		match letter {
			'@' => Ok(Self::PaperRoll),
			'.' => Ok(Self::Empty),
			_ => Err(ParseTileError::UnknownTileCharacter(letter)),
		}
	}
}
