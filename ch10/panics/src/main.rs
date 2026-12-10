fn average(values: &[f64]) -> f64 {
    assert!(!values.is_empty(), "average of an empty slice");
    values.iter().sum::<f64>() / values.len() as f64
}

fn main() {
    let config = "retries=3";
    let (_, value) = config
        .split_once('=')
        .expect("the config above contains '='");
    let retries: u32 = value.parse().expect("the value above is a number");
    println!("retries: {retries}");
    println!("average: {}", average(&[2.0, 4.0, 9.0]));

    let scores = [10, 20, 30];
    let position: usize = match std::env::args().nth(1) {
        Some(text) => text.parse().unwrap_or(0),
        None => 1,
    };
    println!("score {position}: {}", scores[position]);
    println!("done");
}
