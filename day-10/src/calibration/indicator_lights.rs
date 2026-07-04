use crate::machines::Machine;

use std::collections::BinaryHeap;

pub fn identify_best_presses(machine: Machine) -> usize {
	let mut heap = BinaryHeap::new();
	let mut best_presses = usize::MAX;
	heap.push(State {
		lights: 0,
		n_diffs: n_diffs_from_goal(&machine, 0),
		presses: 0,
	});

	while let Some(state) = heap.pop() {
		if state.lights == machine.goal() {
			best_presses = state.presses;

			heap.retain(|state| state.presses < best_presses);
		} else if state.presses < best_presses {
			for &button in machine.buttons() {
				heap.push(State {
					lights: state.lights ^ button,
					n_diffs: n_diffs_from_goal(&machine, state.lights ^ button),
					presses: state.presses + 1,
				})
			}
		}
	}
	best_presses
}

fn n_diffs_from_goal(machine: &Machine, lights: u64) -> usize {
	(0..machine.goal_length()).fold(0, |acc, bit| {
		acc + if (machine.goal() >> bit) & 1 != (lights >> bit) & 1 {
			1
		} else {
			0
		}
	})
}

#[derive(Copy, Clone, Eq, PartialEq, Hash)]
struct State {
	lights: u64,
	n_diffs: usize,
	presses: usize,
}

impl std::cmp::Ord for State {
	fn cmp(&self, other: &Self) -> std::cmp::Ordering {
		other
			.presses
			.cmp(&self.presses)
			.then_with(|| other.n_diffs.cmp(&self.n_diffs))
	}
}

impl std::cmp::PartialOrd for State {
	fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
		Some(self.cmp(other))
	}
}
