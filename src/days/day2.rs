use super::Day;
use phf::{Map, phf_map};
use std::collections::HashMap;

pub fn preprocess(input: &str) -> Box<dyn Day> {
	Box::new(Day2 {
		input: input.trim().to_string(),
	})
}

struct Day2 {
	input: String,
}
impl Day for Day2 {
	fn part1(&self) -> i32 {
		let mut distance = 0;
		let mut waypoint = 'r';

		for command in self.input.chars() {
			distance += calc_distance(waypoint, command);
			waypoint = command;
		}

		distance
	}

	fn part2(&self) -> i32 {
		let command_counts = self.input.chars().fold(HashMap::new(), |mut acc, item| {
			*acc.entry(item).or_insert(0) += 1;
			acc
		});

		let mut waypoint = 'r';
		let mut distance = command_counts[&'r'] * COMMANDS.len() as i32;
		for command in ['v', 'b', 'g', 'y', 'o'] {
			if command_counts.contains_key(&command) {
				distance += calc_distance(waypoint, command);
				distance += (command_counts[&command] - 1) * COMMANDS.len() as i32;
				waypoint = command;
			}
		}

		distance
	}
}

static COMMANDS: Map<char, i32> = phf_map! {
	'r' => 0,
	'o' => 1,
	'y' => 2,
	'g' => 3,
	'b' => 4,
	'v' => 5,
};

fn calc_distance(from: char, to: char) -> i32 {
	let from_index = COMMANDS[&from];
	let to_index = COMMANDS[&to];
	let distance = to_index - from_index;
	if to_index > from_index {
		distance
	} else {
		distance + COMMANDS.len() as i32
	}
}
