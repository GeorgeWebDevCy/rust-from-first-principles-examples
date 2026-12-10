struct Counter {
    count: u32,
}

impl Counter {
    fn reset(&self) {
        self.count = 0;
    }
}

fn main() {
    let counter = Counter { count: 3 };
    counter.reset();
    println!("{}", counter.count);
}
