// A `HashMap` key must implement `Eq` and `Hash`.
use std::collections::HashMap;

#[derive(PartialEq, Eq)]
struct Cell {
    row: u8,
    column: u8,
}

fn main() {
    let mut board = HashMap::new();
    board.insert(Cell { row: 0, column: 0 }, 'X');
}
