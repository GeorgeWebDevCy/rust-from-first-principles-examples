struct Noisy {
    name: String,
}

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("  drop {}", self.name);
    }
}

fn noisy(name: &str) -> Noisy {
    Noisy {
        name: String::from(name),
    }
}

fn consume(item: Noisy) {
    println!("consume has {}", item.name);
}

fn main() {
    let _a = noisy("a");
    {
        let _b = noisy("b");
        println!("end of inner block");
    }
    let c = noisy("c");
    consume(c);
    println!("back in main");
    let d = noisy("d");
    drop(d);
    let _ = noisy("ignored");
    let _e = noisy("e");
    let list = [noisy("list 1"), noisy("list 2")];
    println!("{} items; end of main", list.len());
}
