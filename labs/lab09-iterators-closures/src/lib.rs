//! Lab 09: Iterators and closures
//!
//! Questions:
//!   Q1. sum_of_even_squares with an iterator chain
//!   Q2. Fibonacci iterator
//!   Q3. apply_n with Fn
//!   Q4. make_adder returning a closure
//!   Q5. top_words
//!
//! Replace every `todo!()` with your code, then run:
//!     cargo test -p lab09-iterators-closures
//! Tests are in tests/lab09_iterators_closures.rs. Don't change them; make them pass.
//! The tracker marks this lab Done automatically when every test passes.

#![allow(unused_variables, unused_mut, unused_imports, dead_code, clippy::all, clippy::pedantic)]

use std::collections::HashMap;

/// Q1. Sum of squares of the even numbers. One iterator chain, no `for` loop.
pub fn sum_of_even_squares(v: &[i64]) -> i64 {
    todo!()
}

/// Q2. An endless Fibonacci iterator: 0, 1, 1, 2, 3, 5, ...
pub struct Fibonacci {
    a: u64,
    b: u64,
}

pub fn fibonacci() -> Fibonacci {
    Fibonacci { a: 0, b: 1 }
}

impl Iterator for Fibonacci {
    type Item = u64;
    fn next(&mut self) -> Option<u64> {
        todo!()
    }
}

/// Q3. Apply `f` to `x` n times: apply_n(|v| v * 2, 3, 1) == 8.
pub fn apply_n<F: Fn(i64) -> i64>(f: F, n: usize, x: i64) -> i64 {
    todo!()
}

/// Q4. Return a closure that adds `n` to its argument.
pub fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x: i32| -> i32 { todo!() }
}

/// Q5. The `n` most common lower-case words, sorted by count (high first), then alphabetically.
pub fn top_words(text: &str, n: usize) -> Vec<(String, usize)> {
    todo!()
}
