use super::Day;

pub fn preprocess(input: String) -> Box<dyn Day> {
	Box::new(Day4 { input })
}

struct Day4 {
	input: String,
}
impl Day for Day4 {
	fn part1(&self) -> String {
		let mut total = 0;

		for line in self.input.lines() {
			total += get_instrs_len(line);
		}

		total.to_string()
	}

	fn part2(&self) -> String {
		let barcode = self.input.replace("\n", "").replace("\r", "");

		get_instrs_len(&barcode).to_string()
	}
}

fn char_is_same(a: char, b: char) -> bool {
	a == b || a == '?' || b == '?'
}

fn get_instrs_len(line: &str) -> i32 {
	(1..line.len())
		.find_map(|len| make_instrs(line, len))
		.map(|instrs| instrs.len())
		.unwrap_or(line.len()) as i32
}

fn make_instrs(line: &str, len: usize) -> Option<Vec<char>> {
	let mut instrs = line.chars().take(len).collect::<Vec<char>>();

	for (i, ch) in line.chars().enumerate() {
		let instr = instrs[i % instrs.len()];

		if !char_is_same(ch, instr) {
			return None;
		}

		if instr == '?' && ch != '?' {
			instrs[i % len] = ch;
		}
	}

	Some(instrs)
}
