use std::ops::{Index, IndexMut};

#[derive(Clone)]
pub struct Grid<T> {
	width: usize,
	height: usize,
	cells: Vec<T>,
}
impl<T: Clone + Default> Grid<T> {
	pub fn new(width: usize, height: usize) -> Self {
		Self {
			width,
			height,
			cells: vec![T::default(); width * height],
		}
	}

	pub fn width(&self) -> usize {
		self.width
	}

	pub fn height(&self) -> usize {
		self.height
	}

	pub fn get(&self, x: usize, y: usize) -> Option<&T> {
		if x < self.width && y < self.height {
			Some(&self.cells[y * self.width + x])
		} else {
			None
		}
	}

	pub fn cells(&self) -> impl Iterator<Item = (usize, usize, &T)> {
		(0..self.height).flat_map(move |y| (0..self.width).map(move |x| (x, y, &self.cells[y * self.width + x])))
	}

	pub fn transform(&self, cb: impl Fn(usize, usize, &T) -> T) -> Grid<T> {
		let mut cells = vec![T::default(); self.width * self.height];

		for y in 0..self.height {
			for x in 0..self.width {
				cells[y * self.width + x] = cb(x, y, &self.cells[y * self.width + x]);
			}
		}

		Grid {
			width: self.width,
			height: self.height,
			cells,
		}
	}

	pub fn rotate_cw(&self) -> Grid<T> {
		self.transform(|x, y, _| self.cells[(self.height - x - 1) * self.width + y].clone())
	}

	pub fn reflect_x(&self) -> Grid<T> {
		self.transform(|x, y, _| self.cells[y * self.width + (self.width - x - 1)].clone())
	}

	pub fn reflect_y(&self) -> Grid<T> {
		self.transform(|x, y, _| self.cells[(self.height - y - 1) * self.width + x].clone())
	}

	pub fn reflect_xy(&self) -> Grid<T> {
		self.transform(|x, y, _| self.cells[(self.height - y - 1) * self.width + (self.width - x - 1)].clone())
	}
}
impl<T> Index<usize> for Grid<T> {
	type Output = [T];

	fn index(&self, row: usize) -> &Self::Output {
		let start = row * self.width;
		let end = start + self.width;
		&self.cells[start..end]
	}
}
impl<T> IndexMut<usize> for Grid<T> {
	fn index_mut(&mut self, row: usize) -> &mut Self::Output {
		let start = row * self.width;
		let end = start + self.width;
		&mut self.cells[start..end]
	}
}
