use lab05_collections::*;

#[test]
fn q1_word_frequencies() {
    let m = word_frequencies("The cat and the hat. THE end");
    assert_eq!(m["the"], 3);
    assert_eq!(m["cat"], 1);
    assert_eq!(m.len(), 5);
}

#[test]
fn q2_median() {
    assert_eq!(median(&[]), None);
    assert_eq!(median(&[3, 1, 2]), Some(2.0));
    assert_eq!(median(&[4, 1, 2, 3]), Some(2.5));
}

#[test]
fn q3_mode() {
    assert_eq!(mode(&[]), None);
    assert_eq!(mode(&[1, 2, 2, 3]), Some(2));
    assert_eq!(mode(&[5, 4, 5, 4]), Some(4));
}

#[test]
fn q4_pig_latin() {
    assert_eq!(pig_latin("first"), "irst-fay");
    assert_eq!(pig_latin("apple"), "apple-hay");
}

#[test]
fn q5_group_anagrams() {
    let g = group_anagrams(&["eat", "tea", "tan", "ate", "nat", "bat"]);
    assert_eq!(g, vec![vec!["ate", "eat", "tea"], vec!["bat"], vec!["nat", "tan"]]);
}
