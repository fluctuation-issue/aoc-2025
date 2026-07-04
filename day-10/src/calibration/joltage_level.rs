use crate::machines::Machine;

use std::collections::HashMap;

pub fn identify_best_presses(machine: Machine) -> u16 {
	let first_passes_cache = FirstPassCache::compute_first_passes_cache(&machine);
	let mut cache = HashMap::new();
	ibp(&mut cache, &first_passes_cache, machine.joltages().to_vec())
		.expect("unable to identify best presses")
}

fn ibp(
	cache: &mut HashMap<Vec<u16>, Option<u16>>,
	first_passes_cache: &[FirstPassCache],
	joltages: Vec<u16>,
) -> Option<u16> {
	match cache.get(&joltages) {
		Some(cached) => *cached,
		None => {
			let computed = ibp_compute(cache, first_passes_cache, joltages.clone());
			cache.insert(joltages, computed);
			computed
		}
	}
}

fn ibp_compute(
	cache: &mut HashMap<Vec<u16>, Option<u16>>,
	first_passes_cache: &[FirstPassCache],
	joltages: Vec<u16>,
) -> Option<u16> {
	if are_joltages_all_zero(&joltages) {
		return Some(0);
	}

	let mut best_presses = Option::<u16>::None;

	for first_pass in first_passes_cache {
		let new_joltages = first_pass.try_apply(joltages.clone());
		let candidate_best_presses = new_joltages.and_then(|mut new_joltages| {
			for j in new_joltages.iter_mut() {
				*j /= 2;
			}
			let half_best_presses = ibp(cache, first_passes_cache, new_joltages)?;
			Some(first_pass.presses + 2 * half_best_presses)
		});

		best_presses = best_presses
			.zip(candidate_best_presses)
			.map(|(lhs, rhs)| lhs.min(rhs))
			.or(candidate_best_presses)
			.or(best_presses);
	}

	best_presses
}

fn are_joltages_all_zero(joltages: &[u16]) -> bool {
	joltages.iter().all(|&j| j == 0)
}

fn are_joltages_all_even(joltages: &[u16]) -> bool {
	joltages.iter().all(|&j| j & 1 == 0)
}

#[derive(Debug)]
struct FirstPassCache {
	joltages: Vec<u16>,
	presses: u16,
}

impl FirstPassCache {
	fn compute_first_passes_cache(machine: &Machine) -> Vec<FirstPassCache> {
		fn button_int_to_bool_vec(int: u64, joltages_count: usize) -> Vec<bool> {
			(0..joltages_count)
				.map(|bit| (int >> bit) & 1 == 1)
				.collect()
		}

		let buttons = machine
			.buttons()
			.iter()
			.map(|&button_int| button_int_to_bool_vec(button_int, machine.joltages().len()))
			.collect::<Vec<_>>();

		let passes_count = 1 << buttons.len();
		let mut result = Vec::new();
		for pass_index in 1..=passes_count {
			let mut joltages = vec![0u16; machine.joltages().len()];
			let mut presses = 0;
			for (i, button) in buttons.iter().enumerate() {
				if (pass_index >> i) & 1 == 1 {
					presses += 1;
					for (&should_increment_joltage, joltage) in
						button.iter().zip(joltages.iter_mut())
					{
						*joltage += if should_increment_joltage { 1 } else { 0 };
					}
				}
			}
			result.push(FirstPassCache { joltages, presses });
		}

		result
	}

	fn try_apply(&self, target: Vec<u16>) -> Option<Vec<u16>> {
		let mut result = target.clone();
		for (joltage, &to_remove) in result.iter_mut().zip(&self.joltages) {
			if *joltage < to_remove {
				return None;
			}
			*joltage -= to_remove;
		}
		Some(result).filter(|j| are_joltages_all_even(j))
	}
}
