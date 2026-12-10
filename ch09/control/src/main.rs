fn parse_pair(text: &str) -> Result<(i32, i32), String> {
    let Some((left, right)) = text.split_once(',') else {
        return Err(format!("no comma in {text:?}"));
    };
    let Ok(x) = left.trim().parse::<i32>() else {
        return Err(format!("bad x: {left:?}"));
    };
    let Ok(y) = right.trim().parse::<i32>() else {
        return Err(format!("bad y: {right:?}"));
    };
    Ok((x, y))
}

fn main() {
    let mut stack = vec![1, 2, 3];
    while let Some(top) = stack.pop() {
        print!("{top} ");
    }
    println!("(stack now empty: {})", stack.is_empty());

    for input in ["3, 4", "3;4", "x, 4"] {
        println!("{input:?} -> {:?}", parse_pair(input));
    }

    let reply: Result<u32, String> = Ok(200);
    if let Ok(code @ 200..=299) = reply {
        println!("success: {code}");
    }

    let grades = ['A', 'C', 'F', 'B'];
    let passes = grades.iter().filter(|g| matches!(g, 'A'..='C')).count();
    println!("{passes} passes");
}
