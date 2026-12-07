//! Lab 08: Lifetimes
//!
//! Questions:
//!   Q1. longest<'a>
//!   Q2. split_first_word
//!   Q3. Tokenizer<'a>::next_token
//!   Q4. Iterator for Tokenizer
//!   Q5. lines_containing
//!
//! Replace every `todo!()` with your code, then run:
//!     cargo test -p lab08-lifetimes
//! Tests are in tests/lab08_lifetimes.rs. Don't change them; make them pass.
//! The tracker marks this lab Done automatically when every test passes.

#![allow(unused_variables, unused_mut, unused_imports, dead_code, clippy::all, clippy::pedantic)]

/// Q1. Return the longer of two strings (the first on ties). Add the lifetime yourself!
pub fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    todo!()
}

/// Q2. Split into (first word, rest with leading spaces trimmed). Both borrow from `s`.
pub fn split_first_word(s: &str) -> (&str, &str) {
    todo!()
}

/// A zero-copy tokenizer: every token borrows from the original input.
pub struct Tokenizer<'a> {
    rest: &'a str,
}

impl<'a> Tokenizer<'a> {
    pub fn new(input: &'a str) -> Self {
        Tokenizer { rest: input }
    }

    /// Q3. Return the next whitespace-separated token, or None at the end.
    pub fn next_token(&mut self) -> Option<&'a str> {
        todo!()
    }
}

/// Q4. Make Tokenizer an Iterator so `for tok in Tokenizer::new("a b")` works.
impl<'a> Iterator for Tokenizer<'a> {
    type Item = &'a str;
    fn next(&mut self) -> Option<Self::Item> {
        todo!()
    }
}

/// Q5. Return the lines of `text` that contain `word`. The result borrows from `text`, not from `word`.
pub fn lines_containing<'a>(text: &'a str, word: &str) -> Vec<&'a str> {
    todo!()
}
