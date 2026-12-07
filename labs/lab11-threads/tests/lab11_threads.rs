use lab11_threads::*;

#[test]
fn q1_parallel_sum() {
    let v: Vec<i64> = (1..=1000).collect();
    assert_eq!(parallel_sum(&v, 4), 500_500);
    assert_eq!(parallel_sum(&[], 3), 0);
}

#[test]
fn q2_count_with_mutex() {
    assert_eq!(count_with_mutex(8, 1000), 8000);
}

#[test]
fn q3_pipeline() {
    assert_eq!(pipeline(vec![1, 2, 3]), vec![1, 4, 9]);
}

#[test]
fn q4_word_count_parallel() {
    let m = word_count_parallel(vec!["a b a".into(), "b c".into()]);
    assert_eq!(m["a"], 2);
    assert_eq!(m["b"], 2);
    assert_eq!(m["c"], 1);
}
