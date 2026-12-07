use lab09_iterators_closures::*;

#[test]
fn q1_even_squares() {
    assert_eq!(sum_of_even_squares(&[1, 2, 3, 4]), 20);
    assert_eq!(sum_of_even_squares(&[]), 0);
}

#[test]
fn q2_fibonacci() {
    let v: Vec<u64> = fibonacci().take(10).collect();
    assert_eq!(v, vec![0, 1, 1, 2, 3, 5, 8, 13, 21, 34]);
}

#[test]
fn q3_apply_n() {
    assert_eq!(apply_n(|v| v * 2, 3, 1), 8);
    assert_eq!(apply_n(|v| v + 1, 0, 5), 5);
}

#[test]
fn q4_make_adder() {
    let add5 = make_adder(5);
    assert_eq!(add5(10), 15);
    assert_eq!(add5(-5), 0);
}

#[test]
fn q5_top_words() {
    let t = top_words("b a b c a b", 2);
    assert_eq!(t, vec![("b".to_string(), 3), ("a".to_string(), 2)]);
}
