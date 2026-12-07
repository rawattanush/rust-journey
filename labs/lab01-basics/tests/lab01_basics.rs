use lab01_basics::*;

#[test]
fn q1_c_to_f() {
    assert_eq!(c_to_f(0.0), 32.0);
    assert_eq!(c_to_f(100.0), 212.0);
    assert!((c_to_f(-40.0) + 40.0).abs() < 1e-9);
}

#[test]
fn q2_fib() {
    assert_eq!(fib(0), 0);
    assert_eq!(fib(1), 1);
    assert_eq!(fib(10), 55);
    assert_eq!(fib(50), 12_586_269_025);
}

#[test]
fn q3_is_prime() {
    assert!(!is_prime(0) && !is_prime(1));
    assert!(is_prime(2) && is_prime(3) && is_prime(97));
    assert!(!is_prime(91) && !is_prime(100));
}

#[test]
fn q4_sum_of_digits() {
    assert_eq!(sum_of_digits(0), 0);
    assert_eq!(sum_of_digits(1234), 10);
    assert_eq!(sum_of_digits(9_999), 36);
}

#[test]
fn q5_fizzbuzz() {
    let v = fizzbuzz(15);
    assert_eq!(v.len(), 15);
    assert_eq!(v[0], "1");
    assert_eq!(v[2], "Fizz");
    assert_eq!(v[4], "Buzz");
    assert_eq!(v[14], "FizzBuzz");
}
