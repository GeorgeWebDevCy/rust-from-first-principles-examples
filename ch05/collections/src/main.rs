use std::mem;

fn main() {
    let pair = (String::from("left"), String::from("right"));
    let left = pair.0;
    println!("{left} and {}", pair.1);

    let mut names = vec![
        String::from("Ada"),
        String::from("Grace"),
        String::from("Linus"),
        String::from("Margaret"),
    ];
    let last = names.pop();
    let first = names.remove(0);
    println!("{first}, {last:?}, left: {names:?}");

    let old = mem::replace(&mut names[0], String::from("Barbara"));
    println!("replaced {old}; now {names:?}");

    for name in names {
        println!("hello {name}");
    }
}
