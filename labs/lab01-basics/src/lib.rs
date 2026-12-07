//! Lab 01: Basics: functions, loops, control flow
//!
//! Questions:
//!   Q1. c_to_f: Celsius to Fahrenheit
//!   Q2. fib: n-th Fibonacci number (iterative)
//!   Q3. is_prime
//!   Q4. sum_of_digits
//!   Q5. fizzbuzz: build the list as Strings
//!
//! Replace every `todo!()` with your code, then run:
//!     cargo test -p lab01-basics
//! Tests are in tests/lab01_basics.rs. Don't change them; make them pass.
//! The tracker marks this lab Done automatically when every test passes.

#![allow(unused_variables, unused_mut, unused_imports, dead_code, clippy::all, clippy::pedantic)]

/// Q1. Convert Celsius to Fahrenheit: F = C * 9/5 + 32.
pub fn c_to_f(c: f64) -> f64 {
    todo!()
}

/// Q2. Return the n-th Fibonacci number with a loop (fib(0) = 0, fib(1) = 1, fib(10) = 55).
pub fn fib(n: u32) -> u64 {
    todo!()
}

/// Q3. Is `n` prime? (0 and 1 are not.) Only try divisors up to sqrt(n).
pub fn is_prime(n: u64) -> bool {
    todo!()
}

/// Q4. Sum of the decimal digits of n (sum_of_digits(1234) = 10).
pub fn sum_of_digits(n: u64) -> u64 {
    todo!()
}

/// Q5. Return "1", "2", "Fizz", "4", "Buzz", ... up to n as Strings.
pub fn fizzbuzz(n: u32) -> Vec<String> {
    todo!()
}
