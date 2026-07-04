use day_10::machines::Machines;

fn main() -> aoc_utils::Result<()> {
	let machines = Machines::try_from(aoc_utils::input::read_lines()?)?;
	day_10::part_1(machines.clone());
	day_10::part_2(machines);
	Ok(())
}
