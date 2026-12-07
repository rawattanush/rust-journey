//! Lab 05: Vec, String and HashMap
//!
//! Questions:
//!   Q1. word_frequencies
//!   Q2. median
//!   Q3. mode
//!   Q4. pig_latin
//!   Q5. group_anagrams
//!
//! Replace every `todo!()` with your code, then run:
//!     cargo test -p lab05-collections
//! Tests are in tests/lab05_collections.rs. Don't change them; make them pass.
//! The tracker marks this lab Done automatically when every test passes.

#![allow(unused_variables, unused_mut, unused_imports, dead_code, clippy::all, clippy::pedantic)]

use std::collections::HashMap;

/// Q1. Count words (lower-case; a word is a run of letters/digits/apostrophes).
pub fn word_frequencies(text: &str) -> HashMap<String, usize> {
    todo!()
}

/// Q2. Median (average of the two middle values for even length). None for empty input.
pub fn median(v: &[i32]) -> Option<f64> {
    todo!()
}

/// Q3. Most frequent value (smallest one on ties). None for empty input.
pub fn mode(v: &[i32]) -> Option<i32> {
    todo!()
}

/// Q4. Pig latin: "first" -> "irst-fay", but words starting with a vowel get "-hay": "apple" -> "apple-hay".
pub fn pig_latin(word: &str) -> String {
    todo!()
}

/// Q5. Group words that are anagrams. Sort each group, and sort the groups by their first word.
pub fn group_anagrams(words: &[&str]) -> Vec<Vec<String>> {
    todo!()
}
