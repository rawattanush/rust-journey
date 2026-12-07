use lab10_smart_pointers::*;
use std::rc::Rc;

#[test]
fn q1_from_slice() {
    use List::*;
    assert_eq!(List::from_slice(&[1, 2]), Cons(1, Box::new(Cons(2, Box::new(Nil)))));
    assert_eq!(List::from_slice(&[]), Nil);
}

#[test]
fn q2_sum() {
    assert_eq!(List::from_slice(&[1, 2, 3, 4]).sum(), 10);
}

#[test]
fn q3_strong_count() {
    assert_eq!(strong_after_clones(0), 1);
    assert_eq!(strong_after_clones(3), 4);
}

#[test]
fn q4_tree_sum() {
    let root = node(1);
    let child = node(2);
    child.borrow_mut().children.push(node(3));
    root.borrow_mut().children.push(Rc::clone(&child));
    root.borrow_mut().children.push(node(4));
    assert_eq!(tree_sum(&root), 10);
}

#[test]
fn q5_limit_tracker() {
    let mock = MockMessenger::default();
    let t = LimitTracker::new(&mock, 100);
    t.set_value(50);
    t.set_value(80);
    t.set_value(100);
    assert_eq!(*mock.sent.borrow(), vec!["Warning: over 75%", "Error: over quota"]);
}
