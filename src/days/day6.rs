use std::collections::{HashMap, HashSet};

use crate::util::grid::Grid;

use super::Day;
use chumsky::prelude::*;
use petgraph::graphmap::UnGraphMap;

pub fn preprocess(input: String) -> Box<dyn Day> {
	let connections = connections_parser().parse(&input).unwrap();

	let graph = make_graph(&connections);
	let graph_width = (graph.nodes().count() as f64).sqrt() as i32;

	let corner = graph
		.nodes()
		.find(|&node| graph.edges(node).count() == 2)
		.expect("No corners in graph");

	let manhattan_a = manhattan_distances(&graph, corner);

	let nearest_corners = manhattan_a
		.keys()
		.cloned()
		.filter(|&node| manhattan_a[&node] == graph_width - 1 && graph.edges(node).count() == 2)
		.collect::<Vec<_>>();
	assert!(nearest_corners.len() == 2);

	let manhattan_b = manhattan_distances(&graph, nearest_corners[0]);
	let manhattan_c = manhattan_distances(&graph, nearest_corners[1]);

	let mut grid = Grid::new(graph_width as usize, graph_width as usize);

	for node in graph.nodes() {
		let dist_a = manhattan_a[&node];
		let dist_b = manhattan_b[&node];
		let dist_c = manhattan_c[&node];
		let x = (dist_a - dist_b + graph_width - 1) / 2;
		let y = (dist_a - dist_c + graph_width - 1) / 2;
		grid[y as usize][x as usize] = node;
	}

	Box::new(Day6 { grid })
}

struct Day6 {
	grid: Grid<i32>,
}
impl Day for Day6 {
	fn part1(&self) -> String {
		self.grid[self.grid.height() / 2][self.grid.width() / 2].to_string()
	}

	fn part2(&self) -> String {
		let reqs = [(47, 30), (29, 59), (56, 35)];
		let target = 2026;

		let mut grids = vec![self.grid.clone(), self.grid.rotate_cw()];
		grids = grids
			.into_iter()
			.flat_map(|g| vec![g.clone(), g.reflect_x(), g.reflect_y(), g.reflect_xy()])
			.collect();

		for grid in grids {
			let pos = |id: i32| {
				grid.cells()
					.find(|&(_, _, &v)| v == id)
					.map(|(x, y, _)| (x as i32, y as i32))
					.unwrap()
			};

			let (x1, y1) = pos(1);
			let offset = (reqs[0].0 - x1, reqs[0].1 - y1);

			let is_match = reqs.iter().enumerate().all(|(node, &(x, y))| {
				let (x, y) = (x - offset.0, y - offset.1);
				grid.get(x as usize, y as usize) == Some(&(node as i32 + 1))
			});

			if is_match {
				return grid
					.cells()
					.find(|&(_, _, &v)| v == target)
					.map(|(x, y, _)| format!("{},{}", x + offset.0 as usize, y + offset.1 as usize))
					.expect("No transform matched the requirements");
			}
		}

		panic!("No transform matched the requirements");
	}
}

fn manhattan_distances(graph: &UnGraphMap<i32, ()>, start: i32) -> HashMap<i32, i32> {
	let mut queue = HashSet::from([start]);
	let mut distances = HashMap::from([(start, 0)]);
	let mut depth = 1;

	loop {
		queue = queue
			.into_iter()
			.flat_map(|node| graph.neighbors(node))
			.filter(|n| !distances.contains_key(n))
			.collect();

		if queue.is_empty() {
			break;
		}

		distances.extend(queue.iter().map(|&node| (node, depth)));

		depth += 1;
	}

	distances
}

fn make_graph(connections: &Vec<(i32, Vec<i32>)>) -> UnGraphMap<i32, ()> {
	let mut graph = UnGraphMap::<i32, ()>::new();

	for (node, neighbors) in connections {
		graph.add_node(*node);

		for &neighbor in neighbors {
			graph.add_node(neighbor);
			graph.add_edge(*node, neighbor, ());
		}
	}

	graph
}

fn connections_parser<'src>() -> impl Parser<'src, &'src str, Vec<(i32, Vec<i32>)>> {
	let int = text::int(10).map(|s: &str| s.parse::<i32>().unwrap());

	group((int, just('-'), int.separated_by(just(',')).collect()))
		.map(|(node, _, rest): (i32, _, Vec<i32>)| (node, rest))
		.separated_by(text::newline())
		.allow_trailing()
		.collect()
}
