use super::Day;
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
		let mut distance = command_counts[&'r'] * 6;
		for command in ['v', 'b', 'g', 'y', 'o'] {
			if command_counts.contains_key(&command) {
				distance += calc_distance(waypoint, command);
				distance += (command_counts[&command] - 1) * 6;
				waypoint = command;
			}
		}

		distance
	}
}

fn command_index(command: char) -> i32 {
	match command {
		'r' => 0,
		'o' => 1,
		'y' => 2,
		'g' => 3,
		'b' => 4,
		'v' => 5,
		_ => panic!("Unknown command"),
	}
}

fn calc_distance(from: char, to: char) -> i32 {
	let from_index = command_index(from);
	let to_index = command_index(to);
	let distance = to_index - from_index;
	if to_index > from_index { distance } else { distance + 6 }
}
