use super::Day;
use chumsky::prelude::*;
use std::collections::HashSet;

pub fn preprocess(input: String) -> Box<dyn Day> {
	Box::new(Day5 {
		btns: buttons_parser().parse(&input).unwrap(),
	})
}

struct Day5 {
	btns: Vec<Btn>,
}
impl Day5 {
	fn search(&self, max_len: Option<usize>) -> i32 {
		let mut visited = HashSet::from([0]);
		let mut frontier = vec![0];
		let mut depth = 0;

		while !frontier.is_empty() && max_len.map_or(true, |m| depth < m) {
			frontier = frontier
				.iter()
				.flat_map(|&t| self.btns.iter().map(move |&b| press_btn(t, b)))
				.filter(|&t| t < 10000 && !visited.contains(&t))
				.collect();
			visited.extend(&frontier);
			depth += 1;
		}

		visited.iter().sum()
	}
}
impl Day for Day5 {
	fn part1(&self) -> String {
		self.search(Some(3)).to_string()
	}

	fn part2(&self) -> String {
		self.search(None).to_string()
	}
}

fn press_btn(time: i32, button: Btn) -> i32 {
	match button {
		Btn::Num(n) => time * 10 + n,
		Btn::Mul(n) => time * n,
		Btn::Div(n) => time / n,
		Btn::Replace(a, b) => time.to_string().replace(a, &b.to_string()).parse::<i32>().unwrap(),
		Btn::Oct => format!("{:o}", time).parse::<i32>().unwrap(),
		Btn::Bksp => time / 10,
	}
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Btn {
	Num(i32),
	Mul(i32),
	Div(i32),
	Replace(char, char),
	Oct,
	Bksp,
}

fn buttons_parser<'src>() -> impl Parser<'src, &'src str, Vec<Btn>> {
	let num =
		group((just("["), text::int(10), just("]"))).map(|(_, n, _): (_, &str, _)| Btn::Num(n.parse::<i32>().unwrap()));
	let mul = group((just("[*"), text::int(10), just("]")))
		.map(|(_, n, _): (_, &str, _)| Btn::Mul(n.parse::<i32>().unwrap()));
	let div = group((just("[/"), text::int(10), just("]")))
		.map(|(_, n, _): (_, &str, _)| Btn::Div(n.parse::<i32>().unwrap()));
	let replace = group((just("["), one_of('0'..='9'), just("->"), one_of('0'..='9'), just("]")))
		.map(|(_, n, _, m, _): (_, char, _, char, _)| Btn::Replace(n, m));
	let oct = just("[oct]").map(|_| Btn::Oct);
	let bksp = just("[bksp]").map(|_| Btn::Bksp);

	let button = choice((num, mul, div, replace, oct, bksp));

	button.padded().repeated().collect::<Vec<Btn>>()
}
