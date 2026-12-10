//! Operator overloading: arithmetic, compound assignment, negation and indexing.
use std::ops::{Add, AddAssign, Index, IndexMut, Mul, Neg, Sub};

#[derive(Debug, Clone, Copy, PartialEq)]
struct Point {
    x: f64,
    y: f64,
}

impl Add for Point {
    type Output = Point;

    fn add(self, other: Point) -> Point {
        Point {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

impl Sub for Point {
    type Output = Point;

    fn sub(self, other: Point) -> Point {
        Point {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }
}

impl Neg for Point {
    type Output = Point;

    fn neg(self) -> Point {
        Point {
            x: -self.x,
            y: -self.y,
        }
    }
}

/// `point * 2.0`: the right-hand side can be a different type.
impl Mul<f64> for Point {
    type Output = Point;

    fn mul(self, factor: f64) -> Point {
        Point {
            x: self.x * factor,
            y: self.y * factor,
        }
    }
}

/// `2.0 * point`: implemented on `f64`, which is allowed because `Point` is local.
impl Mul<Point> for f64 {
    type Output = Point;

    fn mul(self, point: Point) -> Point {
        point * self
    }
}

impl AddAssign for Point {
    fn add_assign(&mut self, other: Point) {
        self.x += other.x;
        self.y += other.y;
    }
}

/// A grid of characters, indexed by `(column, row)`.
struct Grid {
    width: usize,
    cells: Vec<char>,
}

impl Grid {
    fn new(width: usize, height: usize) -> Grid {
        Grid {
            width,
            cells: vec!['.'; width * height],
        }
    }

    fn show(&self) -> String {
        let mut rows = Vec::new();
        for row in self.cells.chunks(self.width) {
            rows.push(row.iter().collect::<String>());
        }
        rows.join("\n")
    }
}

impl Index<(usize, usize)> for Grid {
    type Output = char;

    fn index(&self, (column, row): (usize, usize)) -> &char {
        assert!(column < self.width, "column {column} is outside the grid");
        &self.cells[row * self.width + column]
    }
}

impl IndexMut<(usize, usize)> for Grid {
    fn index_mut(&mut self, (column, row): (usize, usize)) -> &mut char {
        assert!(column < self.width, "column {column} is outside the grid");
        &mut self.cells[row * self.width + column]
    }
}

fn main() {
    let a = Point { x: 1.0, y: 2.0 };
    let b = Point { x: 0.5, y: -1.0 };
    println!("a + b = {:?}", a + b);
    println!("a - b = {:?}", a - b);
    println!("-a = {:?}", -a);
    println!("a * 3 = {:?}", a * 3.0);
    println!("3 * a = {:?}", 3.0 * a);

    let mut position = Point { x: 0.0, y: 0.0 };
    for step in [a, b, b] {
        position += step;
    }
    println!("after three steps: {position:?}");
    println!("a + b == b + a? {}", a + b == b + a);

    let mut grid = Grid::new(4, 3);
    grid[(0, 0)] = '#';
    grid[(3, 2)] = '@';
    println!("{}", grid.show());
    println!("corner: {}", grid[(3, 2)]);
}
