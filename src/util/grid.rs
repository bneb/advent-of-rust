//! Fixed-size 2D grid with neighbor lookup and flood fill.

use std::ops::{Index, IndexMut};

pub type Coord = (usize, usize);

const NEIGHBORS4: [(isize, isize); 4] = [(0, -1), (-1, 0), (1, 0), (0, 1)];
const NEIGHBORS8: [(isize, isize); 8] = [
    (-1, -1),
    (0, -1),
    (1, -1),
    (-1, 0),
    (1, 0),
    (-1, 1),
    (0, 1),
    (1, 1),
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grid<T> {
    width: usize,
    height: usize,
    cells: Vec<T>,
}

impl<T: Clone> Grid<T> {
    pub fn new(width: usize, height: usize, value: T) -> Self {
        Self {
            width,
            height,
            cells: vec![value; width * height],
        }
    }
}

impl Grid<char> {
    pub fn from_lines(input: &str) -> Self {
        let rows: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();
        let height = rows.len();
        let width = rows.first().map_or(0, Vec::len);
        assert!(
            rows.iter().all(|row| row.len() == width),
            "all grid rows must have the same width"
        );
        Self {
            width,
            height,
            cells: rows.into_iter().flatten().collect(),
        }
    }
}

impl<T> Grid<T> {
    pub fn from_fn(width: usize, height: usize, mut f: impl FnMut(usize, usize) -> T) -> Self {
        let mut cells = Vec::with_capacity(width * height);
        for y in 0..height {
            for x in 0..width {
                cells.push(f(x, y));
            }
        }
        Self {
            width,
            height,
            cells,
        }
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn contains(&self, x: usize, y: usize) -> bool {
        x < self.width && y < self.height
    }

    pub fn get(&self, x: usize, y: usize) -> Option<&T> {
        self.to_index(x, y).map(|i| &self.cells[i])
    }

    pub fn get_mut(&mut self, x: usize, y: usize) -> Option<&mut T> {
        self.to_index(x, y).map(|i| &mut self.cells[i])
    }

    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.cells.iter()
    }

    pub fn neighbors4(&self, x: usize, y: usize) -> impl Iterator<Item = Coord> + '_ {
        NEIGHBORS4
            .iter()
            .filter_map(move |&(dx, dy)| self.offset(x, y, dx, dy))
    }

    pub fn neighbors8(&self, x: usize, y: usize) -> impl Iterator<Item = Coord> + '_ {
        NEIGHBORS8
            .iter()
            .filter_map(move |&(dx, dy)| self.offset(x, y, dx, dy))
    }

    /// Coordinates of the connected component containing `start`, visiting
    /// only cells accepted by `predicate`.
    pub fn flood_fill(&self, start: Coord, predicate: impl Fn(&T) -> bool) -> Vec<Coord> {
        let (start_x, start_y) = start;
        let Some(start_index) = self.to_index(start_x, start_y) else {
            return Vec::new();
        };
        if !predicate(&self.cells[start_index]) {
            return Vec::new();
        }

        let mut seen = vec![false; self.cells.len()];
        seen[start_index] = true;
        let mut stack = vec![start];
        let mut component = Vec::new();

        while let Some((x, y)) = stack.pop() {
            component.push((x, y));
            for (nx, ny) in self.neighbors4(x, y) {
                let index = self.to_index(nx, ny).expect("neighbor is in bounds");
                if !seen[index] && predicate(&self.cells[index]) {
                    seen[index] = true;
                    stack.push((nx, ny));
                }
            }
        }

        component
    }

    fn to_index(&self, x: usize, y: usize) -> Option<usize> {
        if self.contains(x, y) {
            Some(y * self.width + x)
        } else {
            None
        }
    }

    fn offset(&self, x: usize, y: usize, dx: isize, dy: isize) -> Option<Coord> {
        let nx = x.checked_add_signed(dx)?;
        let ny = y.checked_add_signed(dy)?;
        self.contains(nx, ny).then_some((nx, ny))
    }
}

impl<T> Index<Coord> for Grid<T> {
    type Output = T;

    fn index(&self, (x, y): Coord) -> &T {
        self.get(x, y).expect("grid coordinate out of bounds")
    }
}

impl<T> IndexMut<Coord> for Grid<T> {
    fn index_mut(&mut self, (x, y): Coord) -> &mut T {
        self.get_mut(x, y).expect("grid coordinate out of bounds")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Grid<char> {
        Grid::from_lines("abc\ndef\nghi")
    }

    #[test]
    fn parses_rectangular_rows() {
        let grid = sample();
        assert_eq!((grid.width(), grid.height()), (3, 3));
        assert_eq!(grid.get(1, 2), Some(&'h'));
        assert_eq!(grid.get(3, 2), None);
        assert_eq!(grid[(2, 0)], 'c');
    }

    #[test]
    fn neighbors_stay_in_bounds() {
        let grid = sample();
        assert_eq!(
            grid.neighbors4(0, 0).collect::<Vec<_>>(),
            vec![(1, 0), (0, 1)]
        );

        let mut neighbors = grid.neighbors8(1, 1).collect::<Vec<_>>();
        neighbors.sort();
        assert_eq!(
            neighbors,
            vec![
                (0, 0),
                (0, 1),
                (0, 2),
                (1, 0),
                (1, 2),
                (2, 0),
                (2, 1),
                (2, 2)
            ]
        );
    }

    #[test]
    fn flood_fill_returns_component() {
        let grid = Grid::from_lines("##.\n#..\n.#.");
        let mut component = grid.flood_fill((2, 0), |&c| c == '.');
        component.sort();
        assert_eq!(component, vec![(1, 1), (2, 0), (2, 1), (2, 2)]);
    }

    #[test]
    fn flood_fill_rejects_non_matching_start() {
        let grid = Grid::from_lines("##.\n#..\n.#.");
        assert!(grid.flood_fill((0, 0), |&c| c == '.').is_empty());
        assert!(grid.flood_fill((9, 9), |&c| c == '.').is_empty());
    }
}
