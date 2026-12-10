//! Chapter 18 exercises: solutions, checked by the tests at the bottom.
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, VecDeque};

// Exercise 1: a concordance.

/// Each word, lower-cased, with the numbers of the lines it appears on.
pub fn concordance(text: &str) -> BTreeMap<String, BTreeSet<usize>> {
    let mut index: BTreeMap<String, BTreeSet<usize>> = BTreeMap::new();
    for (number, line) in text.lines().enumerate() {
        for word in line
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty())
        {
            index
                .entry(word.to_lowercase())
                .or_default()
                .insert(number + 1);
        }
    }
    index
}

// Exercise 2: two numbers that add up to a target.

/// The positions of two different numbers that add up to `target`, in one pass.
pub fn two_sum(numbers: &[i64], target: i64) -> Option<(usize, usize)> {
    let mut seen: HashMap<i64, usize> = HashMap::new();
    for (i, &n) in numbers.iter().enumerate() {
        if let Some(&j) = seen.get(&(target - n)) {
            return Some((j, i));
        }
        seen.insert(n, i);
    }
    None
}

// Exercise 3: anagrams.

/// Groups words that are anagrams of each other. Groups and the words in them
/// are in alphabetical order.
pub fn anagram_groups(words: &[&str]) -> Vec<Vec<String>> {
    let mut groups: BTreeMap<Vec<char>, BTreeSet<String>> = BTreeMap::new();
    for word in words {
        let lower = word.to_lowercase();
        let mut key: Vec<char> = lower.chars().collect();
        key.sort_unstable();
        groups.entry(key).or_default().insert(lower);
    }
    let mut result: Vec<Vec<String>> = groups
        .into_values()
        .map(|group| group.into_iter().collect())
        .collect();
    result.sort();
    result
}

// Exercise 4: recently used items.

/// The most recently used items, newest first, with no repeats and at most
/// `capacity` of them.
pub struct Recent {
    items: VecDeque<String>,
    capacity: usize,
}

impl Recent {
    pub fn new(capacity: usize) -> Recent {
        Recent {
            items: VecDeque::with_capacity(capacity),
            capacity,
        }
    }

    pub fn visit(&mut self, item: &str) {
        if let Some(position) = self.items.iter().position(|existing| existing == item) {
            self.items.remove(position);
        }
        self.items.push_front(item.to_string());
        self.items.truncate(self.capacity);
    }

    pub fn items(&self) -> Vec<&str> {
        self.items.iter().map(String::as_str).collect()
    }
}

// Exercise 5: the most frequent words.

/// The `k` most frequent words, most frequent first, ties alphabetical. Uses a
/// heap of at most `k + 1` entries rather than sorting every word.
pub fn top_k_words(text: &str, k: usize) -> Vec<(String, usize)> {
    let mut counts: HashMap<String, usize> = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word.to_lowercase()).or_default() += 1;
    }
    // Higher count is better; for equal counts, the earlier word is better,
    // hence `Reverse(word)`. The outer `Reverse` makes it a min-heap, so `pop`
    // removes the worst of the entries kept.
    let mut best = BinaryHeap::with_capacity(k + 1);
    for (word, count) in counts {
        best.push(Reverse((count, Reverse(word))));
        if best.len() > k {
            best.pop();
        }
    }
    best.into_sorted_vec()
        .into_iter()
        .map(|Reverse((count, Reverse(word)))| (word, count))
        .collect()
}

// Exercise 6: shortest paths.

/// A road map: each place, with its neighbours and the distance to each.
pub type Graph<'a> = HashMap<&'a str, Vec<(&'a str, u32)>>;

/// The length of the shortest route from `from` to `to`, and the places on it,
/// by Dijkstra's algorithm.
pub fn shortest_path<'a>(
    graph: &Graph<'a>,
    from: &'a str,
    to: &'a str,
) -> Option<(u32, Vec<&'a str>)> {
    let mut distance: HashMap<&str, u32> = HashMap::from([(from, 0)]);
    let mut previous: HashMap<&str, &str> = HashMap::new();
    let mut frontier = BinaryHeap::from([Reverse((0, from))]);

    while let Some(Reverse((so_far, place))) = frontier.pop() {
        if place == to {
            let mut route = vec![to];
            while let Some(&before) = previous.get(route[route.len() - 1]) {
                route.push(before);
            }
            route.reverse();
            return Some((so_far, route));
        }
        if so_far > distance[place] {
            continue; // a shorter way here was already found
        }
        for &(next, length) in graph.get(place).into_iter().flatten() {
            let through_here = so_far + length;
            if distance.get(next).is_none_or(|&best| through_here < best) {
                distance.insert(next, through_here);
                previous.insert(next, place);
                frontier.push(Reverse((through_here, next)));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_a_concordance() {
        let index = concordance("The fog.\nShips in the fog\n\nfog!");
        assert_eq!(index["fog"], BTreeSet::from([1, 2, 4]));
        assert_eq!(index["the"], BTreeSet::from([1, 2]));
        let words: Vec<&String> = index.keys().collect();
        assert_eq!(words, ["fog", "in", "ships", "the"]);
    }

    #[test]
    fn finds_two_numbers() {
        assert_eq!(two_sum(&[2, 7, 11, 15], 9), Some((0, 1)));
        assert_eq!(two_sum(&[3, 2, 4], 6), Some((1, 2)));
        assert_eq!(two_sum(&[3], 6), None);
        assert_eq!(two_sum(&[1, 2], 10), None);
    }

    #[test]
    fn groups_anagrams() {
        let groups = anagram_groups(&[
            "listen", "Silent", "enlist", "google", "stone", "notes", "tones",
        ]);
        assert_eq!(
            groups,
            [
                vec!["enlist", "listen", "silent"],
                vec!["google"],
                vec!["notes", "stone", "tones"],
            ]
        );
    }

    #[test]
    fn keeps_recent_items() {
        let mut recent = Recent::new(3);
        for page in ["home", "search", "book", "search", "cart"] {
            recent.visit(page);
        }
        assert_eq!(recent.items(), ["cart", "search", "book"]);
    }

    #[test]
    fn finds_the_most_frequent_words() {
        let text = "fog ships fog gulls ships fog harbour gulls";
        assert_eq!(
            top_k_words(text, 3),
            [
                (String::from("fog"), 3),
                (String::from("gulls"), 2),
                (String::from("ships"), 2)
            ]
        );
        assert_eq!(top_k_words(text, 0), []);
        assert_eq!(top_k_words("", 2), []);
    }

    #[test]
    fn finds_shortest_paths() {
        let graph: Graph = HashMap::from([
            ("harbour", vec![("market", 4), ("lighthouse", 1)]),
            ("lighthouse", vec![("market", 2), ("cliffs", 7)]),
            ("market", vec![("cliffs", 3)]),
            ("cliffs", vec![]),
        ]);
        assert_eq!(
            shortest_path(&graph, "harbour", "cliffs"),
            Some((6, vec!["harbour", "lighthouse", "market", "cliffs"]))
        );
        assert_eq!(
            shortest_path(&graph, "harbour", "harbour"),
            Some((0, vec!["harbour"]))
        );
        assert_eq!(shortest_path(&graph, "cliffs", "harbour"), None);
    }
}
