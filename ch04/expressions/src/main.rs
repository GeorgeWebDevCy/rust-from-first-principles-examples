fn main() {
    let x = 5;
    let y = {
        let doubled = x * 2;
        doubled + 1
    };
    println!("y = {y}");

    let temperature = 17;
    let advice = if temperature < 10 {
        "wear a coat"
    } else if temperature < 20 {
        "bring a jumper"
    } else {
        "enjoy the sun"
    };
    println!("{temperature} degrees: {advice}");

    let input = "  42 ";
    let input = input.trim();
    let input: i32 = input.parse().unwrap();
    println!("input + 1 = {}", input + 1);

    let level = 3;
    {
        let level = level * 10;
        println!("inner level = {level}");
    }
    println!("outer level = {level}");
}
