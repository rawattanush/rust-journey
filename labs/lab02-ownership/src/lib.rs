//! Lab 02: Ownership, borrowing and slices
//!
//! Questions:
//!   Q1. first_word: return a slice
//!   Q2. longest_word: borrow and return a slice
//!   Q3. push_all: mutable borrow
//!   Q4. make_shout: change a String in place
//!   Q5. take_len: take ownership and give it back
//!
//! Replace every `todo!()` with your code, then run:
//!     cargo test -p lab02-ownership
//! Tests are in tests/lab02_ownership.rs. Don't change them; make them pass.
//! The tracker marks this lab Done automatically when every test passes.

#![allow(unused_variables, unused_mut, unused_imports, dead_code, clippy::all, clippy::pedantic)]

/// Q1. Return the first word of `s` (everything before the first space). No allocation: return a slice.
pub fn first_word(s: &str) -> &str {
    todo!()
}

/// Q2. Return the longest whitespace-separated word (the first one on ties, "" for empty input).
pub fn longest_word(s: &str) -> &str {
    todo!()
}

/// Q3. Append every element of `src` to `dst` (borrow `dst` mutably, `src` immutably).
pub fn push_all(dst: &mut Vec<i32>, src: &[i32]) {
    todo!()
}

/// Q4. Turn `s` into upper case and add "!" at the end, changing it in place.
pub fn make_shout(s: &mut String) {
    todo!()
}

/// Q5. Take ownership of `v` and give it back together with its length.
pub fn take_len(v: Vec<String>) -> (Vec<String>, usize) {
    todo!()
}
