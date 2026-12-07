use lab08_lifetimes::*;

#[test]
fn q1_longest() {
    assert_eq!(longest("hello", "hi"), "hello");
    assert_eq!(longest("ab", "cd"), "ab");
}

#[test]
fn q2_split_first_word() {
    assert_eq!(split_first_word("  get key  1"), ("get", "key  1"));
    assert_eq!(split_first_word("one"), ("one", ""));
}

#[test]
fn q3_next_token() {
    let mut t = Tokenizer::new("  set  x 10 ");
    assert_eq!(t.next_token(), Some("set"));
    assert_eq!(t.next_token(), Some("x"));
    assert_eq!(t.next_token(), Some("10"));
    assert_eq!(t.next_token(), None);
}

#[test]
fn q4_iterator() {
    let v: Vec<&str> = Tokenizer::new("a bb ccc").collect();
    assert_eq!(v, vec!["a", "bb", "ccc"]);
}

#[test]
fn q5_lines_containing() {
    let text = String::from("rust is fast\npython is easy\nrust is safe");
    let found;
    {
        let word = String::from("rust");
        found = lines_containing(&text, &word);
    } // `word` is dropped here, `found` must still be valid
    assert_eq!(found, vec!["rust is fast", "rust is safe"]);
}
