//! Generic functions, structs and enums, and what the compiler makes of them.
use std::any::type_name;
use std::fmt::Debug;
use std::mem::size_of;

/// The largest item, or `None` for an empty slice.
fn largest<T: PartialOrd>(items: &[T]) -> Option<&T> {
    let mut best = items.first()?;
    for item in items {
        if item > best {
            best = item;
        }
    }
    Some(best)
}

/// A generic struct: two values of the same type.
#[derive(Debug)]
struct Pair<T> {
    first: T,
    second: T,
}

/// Methods for every `Pair<T>`, whatever `T` is.
impl<T> Pair<T> {
    fn new(first: T, second: T) -> Self {
        Pair { first, second }
    }

    fn swap(self) -> Pair<T> {
        Pair {
            first: self.second,
            second: self.first,
        }
    }
}

/// Methods only for pairs whose items can be compared.
impl<T: PartialOrd> Pair<T> {
    fn larger(&self) -> &T {
        if self.second > self.first {
            &self.second
        } else {
            &self.first
        }
    }
}

/// Methods only for `Pair<f64>`.
impl Pair<f64> {
    fn mean(&self) -> f64 {
        (self.first + self.second) / 2.0
    }
}

/// A generic enum: a binary search tree of any ordered type.
#[derive(Debug)]
enum Tree<T> {
    Empty,
    Node(Box<Tree<T>>, T, Box<Tree<T>>),
}

impl<T: Ord> Tree<T> {
    fn new() -> Self {
        Tree::Empty
    }

    fn insert(self, value: T) -> Self {
        match self {
            Tree::Empty => Tree::Node(Box::new(Tree::Empty), value, Box::new(Tree::Empty)),
            Tree::Node(left, here, right) => {
                if value < here {
                    Tree::Node(Box::new(left.insert(value)), here, right)
                } else if value > here {
                    Tree::Node(left, here, Box::new(right.insert(value)))
                } else {
                    Tree::Node(left, here, right)
                }
            }
        }
    }

    fn contains(&self, value: &T) -> bool {
        match self {
            Tree::Empty => false,
            Tree::Node(left, here, right) => {
                if value < here {
                    left.contains(value)
                } else if value > here {
                    right.contains(value)
                } else {
                    true
                }
            }
        }
    }
}

impl<T: Debug> Tree<T> {
    /// The values in order, by visiting the left subtree, the node, then the right.
    fn in_order(&self, out: &mut Vec<String>) {
        if let Tree::Node(left, here, right) = self {
            left.in_order(out);
            out.push(format!("{here:?}"));
            right.in_order(out);
        }
    }
}

/// Prints the concrete type the compiler chose for `T` in this copy of the function.
fn show<T: Debug>(value: T) {
    println!("show::<{}>({value:?})", type_name::<T>());
}

fn main() {
    println!("{:?}", largest(&[3, 9, 4]));
    println!("{:?}", largest(&["fog", "ships", "harbour"]));
    println!("{:?}", largest(&[2.5, -1.0]));
    println!("{:?}", largest::<char>(&[]));

    let pair = Pair::new("left", "right");
    println!("{:?}", pair.swap());
    println!("larger of 3 and 8: {}", Pair::new(3, 8).larger());
    println!("mean: {}", Pair::new(2.0, 5.0).mean());

    let mut tree = Tree::new();
    for word in ["lumen", "fog", "ships", "anchor", "fog"] {
        tree = tree.insert(word);
    }
    let mut words = Vec::new();
    tree.in_order(&mut words);
    println!("in order: {}", words.join(", "));
    println!("contains \"ships\"? {}", tree.contains(&"ships"));

    // Turbofish: naming a type argument the compiler can't infer.
    let parsed = "42".parse::<u8>();
    println!("{parsed:?}");
    let empty = Vec::<String>::new();
    println!("{} strings", empty.len());

    // Monomorphisation: one copy of `show` and of `Pair` per type used.
    show(7);
    show("seven");
    show(vec![7u8]);
    println!(
        "Pair<u8> is {} bytes, Pair<u64> is {}",
        size_of::<Pair<u8>>(),
        size_of::<Pair<u64>>()
    );
}
