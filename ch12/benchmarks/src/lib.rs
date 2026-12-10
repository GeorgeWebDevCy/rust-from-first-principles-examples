//! Chapter 12: two ways to find a value in a sorted slice.

/// Checks every element in turn.
pub fn contains_linear(values: &[u32], target: u32) -> bool {
    values.contains(&target)
}

/// Halves the search range each step; needs `values` to be sorted.
pub fn contains_binary(values: &[u32], target: u32) -> bool {
    values.binary_search(&target).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_agree() {
        let values: Vec<u32> = (0..100).map(|n| n * 3).collect();
        for target in 0..300 {
            assert_eq!(
                contains_linear(&values, target),
                contains_binary(&values, target),
                "target {target}"
            );
        }
    }
}
