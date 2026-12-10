//! Chapter 3 exercise solutions that are plain functions, with their tests.

/// Exercise 3: convert degrees Celsius to degrees Fahrenheit.
pub fn celsius_to_fahrenheit(celsius: f64) -> f64 {
    celsius * 9.0 / 5.0 + 32.0
}

/// Exercise 3: convert degrees Fahrenheit to degrees Celsius.
pub fn fahrenheit_to_celsius(fahrenheit: f64) -> f64 {
    (fahrenheit - 32.0) * 5.0 / 9.0
}

/// Exercise 4: the mean of the values, or `None` if there are none.
/// Adding in `i64` means the total can't overflow, whatever the `i32` values are.
pub fn average(values: &[i32]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    let mut total: i64 = 0;
    for value in values {
        total += i64::from(*value);
    }
    Some(total as f64 / values.len() as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn exercise_3_known_temperatures() {
        assert!(close(celsius_to_fahrenheit(0.0), 32.0));
        assert!(close(celsius_to_fahrenheit(100.0), 212.0));
        assert!(close(celsius_to_fahrenheit(-40.0), -40.0));
        assert!(close(fahrenheit_to_celsius(98.6), 37.0));
    }

    #[test]
    fn exercise_3_round_trip() {
        for celsius in [-273.15, -40.0, 0.0, 21.5, 1000.0] {
            let back = fahrenheit_to_celsius(celsius_to_fahrenheit(celsius));
            assert!(close(back, celsius), "{celsius} came back as {back}");
        }
    }

    #[test]
    fn exercise_4_average() {
        assert_eq!(average(&[]), None);
        assert_eq!(average(&[90, 72, 85]), Some(82.33333333333333));
        assert_eq!(average(&[-3, 3]), Some(0.0));
        assert_eq!(average(&[i32::MAX, i32::MAX]), Some(2147483647.0));
    }
}
