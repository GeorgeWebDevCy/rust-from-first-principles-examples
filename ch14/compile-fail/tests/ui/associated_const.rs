trait Scorer {
    const NAME: &'static str;

    fn score(&self, count: usize) -> f64;
}

fn choose(fast: bool) -> Box<dyn Scorer> {
    todo!("{fast}")
}

fn main() {}
