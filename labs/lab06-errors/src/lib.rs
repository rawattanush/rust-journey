//! Lab 06: Error handling: Result, ? and your own error type
//!
//! Questions:
//!   Q1. Display for ParseError
//!   Q2. parse_pair returns Result
//!   Q3. parse_port chains errors
//!   Q4. sum_all with ?
//!   Q5. safe_div with Option
//!
//! Replace every `todo!()` with your code, then run:
//!     cargo test -p lab06-errors
//! Tests are in tests/lab06_errors.rs. Don't change them; make them pass.
//! The tracker marks this lab Done automatically when every test passes.

#![allow(unused_variables, unused_mut, unused_imports, dead_code, clippy::all, clippy::pedantic)]

use std::fmt;
use std::num::ParseIntError;

#[derive(Debug, PartialEq)]
pub enum ParseError {
    MissingEquals,
    EmptyKey,
    BadNumber(String),
}

/// Q1. Messages: "missing '='", "empty key", "bad number: <value>".
impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

impl std::error::Error for ParseError {}

/// Q2. Parse "key = value" (trim both parts). No '=' -> MissingEquals; empty key -> EmptyKey.
pub fn parse_pair(line: &str) -> Result<(String, String), ParseError> {
    todo!()
}

/// Q3. Parse "port = 8080" into 8080 using parse_pair and `?`. A value that isn't a u16 -> BadNumber(value).
pub fn parse_port(line: &str) -> Result<u16, ParseError> {
    todo!()
}

/// Q4. Sum comma-separated integers like "1, 2, 3". Use `?` to return the first parse error.
pub fn sum_all(s: &str) -> Result<i64, ParseIntError> {
    todo!()
}

/// Q5. Integer division that returns None for division by zero or overflow (i32::MIN / -1).
pub fn safe_div(a: i32, b: i32) -> Option<i32> {
    todo!()
}
