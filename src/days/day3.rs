use super::Day;
use glam::{IVec2, ivec2};
use std::cmp::min;

pub fn preprocess(input: String) -> Box<dyn Day> {
	Box::new(Day3 {
		size: ivec2(input.lines().next().unwrap().len() as i32, input.lines().count() as i32),
		grid: input.lines().flat_map(|line| line.chars().map(|c| c == '#')).collect(),
	})
}

struct Day3 {
	size: IVec2,
	grid: Vec<bool>,
}
impl Day3 {
	fn all_true(&self, corners: [IVec2; 4]) -> bool {
		corners.iter().all(|&corner| self.grid[self.index(corner)])
	}

	fn index(&self, pos: IVec2) -> usize {
		(pos.y * self.size.x + pos.x) as usize
	}
}
impl Day for Day3 {
	fn part1(&self) -> String {
		let mut squares = 0;

		for x in 0..self.size.x - 1 {
			for y in 0..self.size.y - 1 {
				for size in 1..=min(self.size.x - x, self.size.y - y) - 1 {
					let corners = [
						ivec2(x, y),
						ivec2(x + size, y),
						ivec2(x, y + size),
						ivec2(x + size, y + size),
					];

					if self.all_true(corners) {
						squares += 1;
					}
				}
			}
		}

		squares.to_string()
	}

	fn part2(&self) -> String {
		let mut squares = 0;

		for x in 0..self.size.x - 1 {
			for y in 0..self.size.y - 1 {
				let max_offset1 = min(self.size.x - x, self.size.y - y);

				for offset1 in 1..max_offset1 {
					let max_offset2 = min(self.size.y - 1 - y - offset1, x);

					for offset2 in 0..=max_offset2 {
						let corner1 = ivec2(x, y);
						let corner2 = corner1 + ivec2(offset1, offset2);
						let corner3 = corner2 + ivec2(-offset2, offset1);
						let corner4 = corner3 + ivec2(-offset1, -offset2);

						if self.all_true([corner1, corner2, corner3, corner4]) {
							squares += 1;
						}
					}
				}
			}
		}

		squares.to_string()
	}
}
