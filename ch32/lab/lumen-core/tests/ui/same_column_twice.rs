use lumen_core::Record;

#[derive(Record)]
struct Row {
    path: String,
    #[record(rename = "path")]
    title: String,
}

fn main() {}
