//! The same tree two ways, for the benchmark: linked by `Rc` and `Weak`, and stored
//! in a `Vec` and linked by index. Node `i`'s parent is node `(i - 1) / 4`, so every
//! node has up to four children.
use std::cell::RefCell;
use std::rc::{Rc, Weak};

/// A node owning its children through `Rc`, with a `Weak` link to its parent.
pub struct RcNode {
    pub value: u64,
    pub parent: RefCell<Weak<RcNode>>,
    pub children: RefCell<Vec<Rc<RcNode>>>,
}

/// Builds a tree of `n` nodes from `Rc`s, returning its root.
pub fn rc_tree(n: usize) -> Rc<RcNode> {
    let mut nodes: Vec<Rc<RcNode>> = Vec::with_capacity(n);
    for i in 0..n {
        let node = Rc::new(RcNode {
            value: i as u64,
            parent: RefCell::new(Weak::new()),
            children: RefCell::new(Vec::new()),
        });
        if i > 0 {
            let parent = &nodes[(i - 1) / 4];
            *node.parent.borrow_mut() = Rc::downgrade(parent);
            parent.children.borrow_mut().push(Rc::clone(&node));
        }
        nodes.push(node);
    }
    // Only the root is returned; the tree keeps every other node alive.
    Rc::clone(&nodes[0])
}

/// The sum of every value in the tree under `node`.
pub fn rc_sum(node: &RcNode) -> u64 {
    node.value
        + node
            .children
            .borrow()
            .iter()
            .map(|c| rc_sum(c))
            .sum::<u64>()
}

/// A node in an arena: plain indices instead of pointers.
pub struct ArenaNode {
    pub value: u64,
    pub parent: Option<usize>,
    pub children: Vec<usize>,
}

/// Builds the same tree in one `Vec`. The root is at index 0.
pub fn arena_tree(n: usize) -> Vec<ArenaNode> {
    let mut nodes: Vec<ArenaNode> = Vec::with_capacity(n);
    for i in 0..n {
        let parent = if i > 0 { Some((i - 1) / 4) } else { None };
        nodes.push(ArenaNode {
            value: i as u64,
            parent,
            children: Vec::new(),
        });
        if let Some(parent) = parent {
            nodes[parent].children.push(i);
        }
    }
    nodes
}

/// The sum of every value under `node`, walking the same links as [`rc_sum`].
pub fn arena_sum(nodes: &[ArenaNode], node: usize) -> u64 {
    let below: u64 = nodes[node]
        .children
        .iter()
        .map(|&c| arena_sum(nodes, c))
        .sum();
    nodes[node].value + below
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_trees_hold_the_same_values() {
        let n = 1_000;
        let expected = (n as u64 - 1) * n as u64 / 2;
        assert_eq!(rc_sum(&rc_tree(n)), expected);
        assert_eq!(arena_sum(&arena_tree(n), 0), expected);
    }

    #[test]
    fn parents_are_linked() {
        let root = rc_tree(10);
        let child = Rc::clone(&root.children.borrow()[1]);
        assert_eq!(child.value, 2);
        assert_eq!(child.parent.borrow().upgrade().unwrap().value, 0);
        assert_eq!(arena_tree(10)[9].parent, Some(2));
    }
}
