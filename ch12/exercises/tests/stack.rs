use ch12_exercises::Stack;

#[test]
fn last_in_first_out() {
    let mut stack = Stack::new();
    stack.push("fog");
    stack.push("ships");
    assert_eq!(stack.peek(), Some(&"ships"));
    assert_eq!(stack.pop(), Some("ships"));
    assert_eq!(stack.pop(), Some("fog"));
    assert_eq!(stack.pop(), None);
}

#[test]
fn length_tracks_pushes_and_pops() {
    let mut stack = Stack::new();
    assert!(stack.is_empty());
    for n in 0..5 {
        stack.push(n);
    }
    stack.pop();
    assert_eq!(stack.len(), 4);
}
