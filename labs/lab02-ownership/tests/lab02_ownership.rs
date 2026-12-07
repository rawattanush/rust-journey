use lab02_ownership::*;

#[test]
fn q1_first_word() {
    assert_eq!(first_word("hello world"), "hello");
    assert_eq!(first_word("rust"), "rust");
    assert_eq!(first_word(""), "");
}

#[test]
fn q2_longest_word() {
    assert_eq!(longest_word("the quick brown fox"), "quick");
    assert_eq!(longest_word("aa bb"), "aa");
    assert_eq!(longest_word(""), "");
}

#[test]
fn q3_push_all() {
    let mut v = vec![1];
    push_all(&mut v, &[2, 3]);
    assert_eq!(v, vec![1, 2, 3]);
}

#[test]
fn q4_make_shout() {
    let mut s = String::from("hi");
    make_shout(&mut s);
    assert_eq!(s, "HI!");
}

#[test]
fn q5_take_len() {
    let v = vec!["a".to_string(), "b".to_string()];
    let (back, n) = take_len(v);
    assert_eq!(n, 2);
    assert_eq!(back[1], "b"); // we can still use it: ownership came back
}
