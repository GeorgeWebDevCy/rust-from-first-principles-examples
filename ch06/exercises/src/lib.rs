//! Chapter 6 exercise solutions, with their tests.
use std::mem;

/// Exercise 2: the longest word, borrowed from the slice, or `None` if it's empty.
pub fn longest(words: &[String]) -> Option<&str> {
    let mut best: Option<&str> = None;
    for word in words {
        let longer = match best {
            Some(current) => word.len() > current.len(),
            None => true,
        };
        if longer {
            best = Some(word);
        }
    }
    best
}

/// Exercise 3: doubles every value in place.
pub fn double_all(values: &mut [i32]) {
    for value in values {
        *value *= 2;
    }
}

/// Exercise 3: limits every value to the range `low..=high`, in place.
pub fn clamp_all(values: &mut [i32], low: i32, high: i32) {
    for value in values {
        *value = (*value).clamp(low, high);
    }
}

/// Exercise 4: removes repeated words, keeping the first of each, without cloning.
pub fn dedupe(words: &mut Vec<String>) {
    let old = mem::take(words);
    for word in old {
        if !words.contains(&word) {
            words.push(word);
        }
    }
}

/// Exercise 5: swaps the largest value to the front.
pub fn largest_to_front(values: &mut [i32]) {
    let mut largest = 0;
    for i in 1..values.len() {
        if values[i] > values[largest] {
            largest = i;
        }
    }
    if !values.is_empty() {
        values.swap(0, largest);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(words: &[&str]) -> Vec<String> {
        let mut out = Vec::new();
        for word in words {
            out.push(word.to_string());
        }
        out
    }

    #[test]
    fn exercise_2_longest() {
        let words = strings(&["fog", "lighthouse", "gulls", "waves"]);
        assert_eq!(longest(&words), Some("lighthouse"));
        assert_eq!(longest(&strings(&["ab", "cd"])), Some("ab"));
        assert_eq!(longest(&[]), None);
        assert_eq!(words.len(), 4);
    }

    #[test]
    fn exercise_3_in_place() {
        let mut values = [3, -1, 50];
        double_all(&mut values);
        assert_eq!(values, [6, -2, 100]);
        clamp_all(&mut values, 0, 10);
        assert_eq!(values, [6, 0, 10]);
    }

    #[test]
    fn exercise_4_dedupe() {
        let mut words = strings(&["the", "fog", "the", "ships", "fog"]);
        dedupe(&mut words);
        assert_eq!(words, ["the", "fog", "ships"]);
    }

    #[test]
    fn exercise_5_largest_to_front() {
        let mut values = [4, 9, 2, 9, 7];
        largest_to_front(&mut values);
        assert_eq!(values, [9, 4, 2, 9, 7]);
        let mut empty: [i32; 0] = [];
        largest_to_front(&mut empty);
        let mut one = [5];
        largest_to_front(&mut one);
        assert_eq!(one, [5]);
    }
}
