use std::process::Command;

/// Training is repeatable on one machine, but the last digits of the loss can
/// differ between processors, so this checks the shape of the output and that
/// the network learned, not every digit.
#[test]
fn the_network_learns_the_circle() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch30-network"))
        .output()
        .unwrap();
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 10);
    assert!(lines[0].starts_with("epoch   1: loss "));
    let last_loss: f32 = lines[6].rsplit(' ').next().unwrap().parse().unwrap();
    assert!(last_loss < 0.1, "{}", lines[6]);
    let accuracy: f32 = lines[8].rsplit(' ').next().unwrap().parse().unwrap();
    assert!(accuracy > 0.95, "{}", lines[8]);
    assert!(
        lines[9].starts_with("inside the circle at (0, 0), (0.5, 0.5), (0.9, -0.9): [1.000, 0.0")
    );
}
