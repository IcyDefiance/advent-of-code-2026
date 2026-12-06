use super::Day;
use itertools::Itertools;
use std::collections::HashMap;

pub fn preprocess(input: String) -> Box<dyn Day> {
	let numbers: Vec<_> = input.lines().map(|line| line.parse::<i32>().unwrap()).collect();

	let sorted_numbers = numbers
		.iter()
		.fold(HashMap::new(), |mut acc, &item| {
			*acc.entry(item).or_insert(0) += 1;
			acc
		})
		.into_iter()
		.sorted_by(|a, b| b.1.cmp(&a.1))
		.map(|(key, _)| key)
		.collect::<Vec<_>>();

	Box::new(Day1 { sorted_numbers })
}

struct Day1 {
	sorted_numbers: Vec<i32>,
}
impl Day for Day1 {
	fn part1(&self) -> String {
		self.sorted_numbers.iter().take(3).product::<i32>().to_string()
	}

	fn part2(&self) -> String {
		self.sorted_numbers.iter().rev().take(3).product::<i32>().to_string()
	}
}
