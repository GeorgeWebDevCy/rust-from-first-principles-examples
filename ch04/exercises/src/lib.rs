//! Chapter 4 exercise solutions, with their tests.

/// Exercise 1: "Fizz" for multiples of 3, "Buzz" for 5, "FizzBuzz" for both.
pub fn fizzbuzz(n: u32) -> String {
    match (n % 3, n % 5) {
        (0, 0) => String::from("FizzBuzz"),
        (0, _) => String::from("Fizz"),
        (_, 0) => String::from("Buzz"),
        _ => n.to_string(),
    }
}

/// Exercise 2: how many Collatz steps it takes for `n` to reach 1.
pub fn collatz_steps(mut n: u64) -> u32 {
    let mut steps = 0;
    while n != 1 {
        n = if n.is_multiple_of(2) {
            n / 2
        } else {
            3 * n + 1
        };
        steps += 1;
    }
    steps
}

/// Exercise 3: a letter grade for a score from 0 to 100.
pub fn grade(score: u32) -> char {
    match score {
        90..=100 => 'A',
        80..=89 => 'B',
        70..=79 => 'C',
        60..=69 => 'D',
        0..=59 => 'F',
        _ => '?',
    }
}

/// Exercise 4: the positions of the first two values that add up to `target`.
pub fn find_pair(values: &[i32], target: i32) -> Option<(usize, usize)> {
    for i in 0..values.len() {
        for j in i + 1..values.len() {
            if values[i] + values[j] == target {
                return Some((i, j));
            }
        }
    }
    None
}

/// Exercise 5: greatest common divisor, with a loop.
pub fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        let remainder = a % b;
        a = b;
        b = remainder;
    }
    a
}

/// Exercise 5: greatest common divisor, recursively.
pub fn gcd_recursive(a: u64, b: u64) -> u64 {
    if b == 0 { a } else { gcd_recursive(b, a % b) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exercise_1_fizzbuzz() {
        let first: Vec<String> = (1..=15).map(fizzbuzz).collect();
        assert_eq!(
            first.join(" "),
            "1 2 Fizz 4 Buzz Fizz 7 8 Fizz Buzz 11 Fizz 13 14 FizzBuzz"
        );
    }

    #[test]
    fn exercise_2_collatz() {
        assert_eq!(collatz_steps(1), 0);
        assert_eq!(collatz_steps(6), 8);
        assert_eq!(collatz_steps(27), 111);
    }

    #[test]
    fn exercise_3_grades() {
        assert_eq!(grade(100), 'A');
        assert_eq!(grade(90), 'A');
        assert_eq!(grade(89), 'B');
        assert_eq!(grade(60), 'D');
        assert_eq!(grade(0), 'F');
        assert_eq!(grade(101), '?');
    }

    #[test]
    fn exercise_4_pairs() {
        assert_eq!(find_pair(&[3, 9, 4, 7], 11), Some((2, 3)));
        assert_eq!(find_pair(&[5, 5], 10), Some((0, 1)));
        assert_eq!(find_pair(&[1, 2, 3], 100), None);
        assert_eq!(find_pair(&[], 0), None);
    }

    #[test]
    fn exercise_5_gcd() {
        assert_eq!(gcd(48, 18), 6);
        assert_eq!(gcd(17, 5), 1);
        assert_eq!(gcd(0, 9), 9);
        for (a, b) in [(48, 18), (270, 192), (1071, 462), (7, 0)] {
            assert_eq!(gcd(a, b), gcd_recursive(a, b));
        }
    }
}
