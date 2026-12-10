enum Query {
    Term(String),
    Not(Query),
}

fn main() {
    let _ = Query::Term(String::from("fog"));
}
