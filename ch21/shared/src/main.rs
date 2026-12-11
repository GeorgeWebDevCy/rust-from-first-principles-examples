//! `Rc`: several owners of one value, counted at run time.
use std::rc::Rc;

#[derive(Debug)]
struct Style {
    font: String,
    size: u32,
}

/// Each paragraph shares the same style, rather than owning a copy.
struct Paragraph {
    text: String,
    style: Rc<Style>,
}

impl Drop for Style {
    fn drop(&mut self) {
        println!("dropping the {} style", self.font);
    }
}

fn main() {
    let body = Rc::new(Style {
        font: String::from("Serif"),
        size: 11,
    });
    println!("owners: {}", Rc::strong_count(&body));

    // Cloning an Rc copies the pointer and adds one to the count.
    let first = Paragraph {
        text: String::from("Fog over the harbour."),
        style: Rc::clone(&body),
    };
    let second = Paragraph {
        text: String::from("The ships go out."),
        style: Rc::clone(&body),
    };
    println!("owners: {}", Rc::strong_count(&body));
    println!("same style: {}", Rc::ptr_eq(&first.style, &second.style));
    for paragraph in [&first, &second] {
        println!(
            "{:?} in {} {}",
            paragraph.text, paragraph.style.font, paragraph.style.size
        );
    }

    // The value is dropped when the last owner goes.
    drop(first);
    drop(body);
    println!("owners: {}", Rc::strong_count(&second.style));
    drop(second);
    println!("all owners gone");

    // `make_mut` clones only if the value is shared: clone on write.
    let mut a = Rc::new(vec![1, 2, 3]);
    let b = Rc::clone(&a);
    Rc::make_mut(&mut a).push(4);
    println!("a = {a:?}, b = {b:?}");
    Rc::make_mut(&mut a).push(5); // `a` is the only owner now: no clone
    println!("a = {a:?}, owners of a: {}", Rc::strong_count(&a));

    // `Rc<str>`: shared, immutable text in one allocation.
    let name: Rc<str> = Rc::from("harbour");
    let copies: Vec<Rc<str>> = (0..3).map(|_| Rc::clone(&name)).collect();
    println!(
        "{} copies of {name:?}, {} owners",
        copies.len(),
        Rc::strong_count(&name)
    );
}
