mod day1;
mod day2;
mod day3;
mod day4;
mod day5;
mod day6;

use console::style;
use humanize_duration::{Truncate, prelude::DurationExt};
use lazy_static::lazy_static;
use std::{
	borrow::Cow,
	time::{Duration, Instant},
};

use crate::progress::using_spinner;

pub trait Day {
	fn part1(&self) -> String;
	fn part2(&self) -> String;
}

lazy_static! {
	static ref DAYS: Vec<fn(String) -> Box<dyn Day>> = vec![
		day1::preprocess,
		day2::preprocess,
		day3::preprocess,
		day4::preprocess,
		day5::preprocess,
		day6::preprocess,
	];
}

pub fn run_day(day: usize, input: String) {
	let (day, elapsed) = using_timed_spinner("Pre-processing input...", || DAYS[day - 1](input));
	println!(
		"{} Input pre-processed (took {})",
		style("✔").green(),
		format_duration(elapsed)
	);

	let (answer, elapsed) = using_timed_spinner("Running part 1...", || day.part1());
	println!("🎯 Part 1 answer: {} (took {})", answer, format_duration(elapsed));

	let (answer, elapsed) = using_timed_spinner("Running part 2...", || day.part2());
	println!("🎯 Part 2 answer: {} (took {})", answer, format_duration(elapsed));
}

fn using_timed_spinner<T>(message: impl Into<Cow<'static, str>>, f: impl FnOnce() -> T) -> (T, Duration) {
	using_spinner(message, || {
		let start = Instant::now();
		let res = f();
		(res, start.elapsed())
	})
}

fn format_duration(duration: Duration) -> String {
	if duration.is_zero() {
		"<100ns".to_string()
	} else {
		duration.human(Truncate::Nano).to_string()
	}
}
