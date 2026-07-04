pub mod machines;

mod calibration;

pub fn part_1(machines: machines::Machines) {
	let mut sum = 0;
	for machine in machines.0 {
		eprintln!("{}", machine);
		let best_presses = calibration::indicator_lights::identify_best_presses(machine);
		eprintln!(
			"best presses: {}",
			aoc_utils::output::highlight_soft(best_presses)
		);
		sum += best_presses;
	}
	println!("Part 1: {}", aoc_utils::output::highlight(sum));
	eprintln!();
}

pub fn part_2(machines: machines::Machines) {
	let mut sum = 0;
	for machine in machines.0 {
		eprintln!("{}", machine);
		let best_presses = calibration::joltage_level::identify_best_presses(machine);
		eprintln!(
			"best presses: {}",
			aoc_utils::output::highlight_soft(best_presses)
		);
		sum += best_presses;
	}
	println!("Part 2: {}", aoc_utils::output::highlight(sum));
}
