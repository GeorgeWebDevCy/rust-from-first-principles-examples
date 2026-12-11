//! Picking the best `k` of many items without sorting them all.
use std::cmp::{Ordering, Reverse};
use std::collections::BinaryHeap;

use crate::index::Document;

/// The `k` greatest items, greatest first, ties in the order `Ord` gives.
///
/// It keeps a min-heap of at most `k` items: each new item either loses to the
/// smallest of them and is dropped, or replaces it. That takes O(n log k) time
/// and O(k) memory, where sorting everything takes O(n log n) and O(n).
///
/// ```
/// use lumen_core::topk::top_k;
///
/// assert_eq!(top_k([5, 1, 9, 3, 7], 3), [9, 7, 5]);
/// assert_eq!(top_k([2, 1], 5), [2, 1]);
/// ```
pub fn top_k<T: Ord>(items: impl IntoIterator<Item = T>, k: usize) -> Vec<T> {
    if k == 0 {
        return Vec::new();
    }
    let mut heap = BinaryHeap::with_capacity(k + 1);
    for item in items {
        if heap.len() < k {
            heap.push(Reverse(item));
        } else if let Some(mut smallest) = heap.peek_mut()
            && item > smallest.0
        {
            // Replacing the top through `PeekMut` moves it down when dropped.
            smallest.0 = item;
        }
    }
    // Ascending order of `Reverse<T>` is descending order of `T`.
    heap.into_sorted_vec()
        .into_iter()
        .map(|Reverse(item)| item)
        .collect()
}

/// A scored document, ordered the way Lumen ranks: a higher score is greater,
/// and of two equal scores the earlier path is greater, so it comes first.
#[derive(Debug, Clone, Copy)]
pub struct Ranked<'d> {
    pub document: &'d Document,
    pub score: f64,
}

impl Ord for Ranked<'_> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.score
            .total_cmp(&other.score)
            .then_with(|| other.document.path().cmp(self.document.path()))
    }
}

impl PartialOrd for Ranked<'_> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Ranked<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Ranked<'_> {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::index::Index;
    use proptest::prelude::*;

    #[test]
    fn ties_go_to_the_earlier_path() {
        let mut index = Index::new();
        let b = index.add("b.txt", String::from("b"));
        let a = index.add("a.txt", String::from("a"));
        let c = index.add("c.txt", String::from("c"));
        let mut items = Vec::new();
        for (id, score) in [(b, 1.0), (a, 1.0), (c, 2.0)] {
            items.push(Ranked {
                document: index.document(id).unwrap(),
                score,
            });
        }
        let best: Vec<&str> = top_k(items, 2).iter().map(|r| r.document.path()).collect();
        assert_eq!(best, ["c.txt", "a.txt"]);
    }

    proptest! {
        #[test]
        fn top_k_agrees_with_sorting(items in prop::collection::vec(any::<i32>(), 0..200), k in 0usize..20) {
            let mut sorted = items.clone();
            sorted.sort_unstable_by(|a, b| b.cmp(a));
            sorted.truncate(k);
            prop_assert_eq!(top_k(items, k), sorted);
        }
    }
}
