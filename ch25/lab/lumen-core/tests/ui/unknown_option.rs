use lumen_core::Record;

#[derive(Record)]
struct Row {
    #[record(hidden)]
    path: String,
}

fn main() {}
