use lab07_generics_traits::*;

#[test]
fn q1_largest() {
    assert_eq!(largest(&[3, 9, 2]), Some(9));
    assert_eq!(largest(&['a', 'z', 'm']), Some('z'));
    assert_eq!(largest::<i32>(&[]), None);
}

#[test]
fn q2_tweet() {
    let t = Tweet { username: "ferris".into(), content: "hi".into() };
    assert_eq!(t.summarize(), "ferris: hi");
    assert_eq!(t.author(), "@ferris");
}

#[test]
fn q3_article() {
    let a = Article { title: "Rust".into(), author: "Ana".into() };
    assert_eq!(a.summarize(), "(Read more from Ana...)");
}

#[test]
fn q4_point() {
    assert_eq!(Point { x: 1, y: -2 }.to_string(), "(1, -2)");
    assert_eq!(Point { x: 1.5, y: 2.0 }.to_string(), "(1.5, 2)");
}

#[test]
fn q5_stack() {
    let mut s = Stack::new();
    assert!(s.is_empty());
    s.push(1);
    s.push(2);
    assert_eq!(s.peek(), Some(&2));
    assert_eq!(s.pop(), Some(2));
    assert_eq!(s.len(), 1);
}
