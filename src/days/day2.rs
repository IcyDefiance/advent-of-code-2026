use super::Day;
use phf::{OrderedSet, phf_ordered_set};
use std::collections::HashMap;

pub fn preprocess(input: String) -> Box<dyn Day> {
	Box::new(Day2 { input })
}

struct Day2 {
	input: String,
}
impl Day for Day2 {
	fn part1(&self) -> String {
		let mut distance = 0;
		let mut waypoint = 'r';

		for command in self.input.trim().chars() {
			distance += calc_distance(waypoint, command);
			waypoint = command;
		}

		distance.to_string()
	}

	fn part2(&self) -> String {
		let command_counts = self.input.trim().chars().fold(HashMap::new(), |mut acc, item| {
			*acc.entry(item).or_insert(0) += 1;
			acc
		});

		let mut waypoint = 'r';
		let mut distance = command_counts[&'r'] * COMMANDS.len();
		for command in ['v', 'b', 'g', 'y', 'o'] {
			if command_counts.contains_key(&command) {
				distance += calc_distance(waypoint, command);
				distance += (command_counts[&command] - 1) * COMMANDS.len();
				waypoint = command;
			}
		}

		distance.to_string()
	}
}

static COMMANDS: OrderedSet<char> = phf_ordered_set! { 'r', 'o', 'y', 'g', 'b', 'v' };

fn calc_distance(from: char, to: char) -> usize {
	let from_index = COMMANDS.get_index(&from).unwrap();
	let to_index = COMMANDS.get_index(&to).unwrap();
	if to_index > from_index {
		to_index - from_index
	} else {
		to_index + COMMANDS.len() - from_index
	}
}
