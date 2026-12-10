enum Direction {
    North,
    East,
    South,
    West,
}

fn arrow(direction: Direction) -> char {
    match direction {
        Direction::North => '^',
        Direction::East => '>',
        Direction::South => 'v',
    }
}

fn main() {
    println!("{}", arrow(Direction::West));
}
