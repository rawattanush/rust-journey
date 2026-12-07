//! Lab 07: Generics and traits
//!
//! Questions:
//!   Q1. largest<T>
//!   Q2. Summary for Tweet (override)
//!   Q3. Summary for Article (default method)
//!   Q4. Display for Point<T>
//!   Q5. generic Stack<T>
//!
//! Replace every `todo!()` with your code, then run:
//!     cargo test -p lab07-generics-traits
//! Tests are in tests/lab07_generics_traits.rs. Don't change them; make them pass.
//! The tracker marks this lab Done automatically when every test passes.

#![allow(unused_variables, unused_mut, unused_imports, dead_code, clippy::all, clippy::pedantic)]

use std::fmt;

/// Q1. Largest element of a slice (None if empty).
pub fn largest<T: PartialOrd + Copy>(xs: &[T]) -> Option<T> {
    todo!()
}

pub trait Summary {
    fn author(&self) -> String;
    /// Default method: "(Read more from <author>...)"
    fn summarize(&self) -> String {
        format!("(Read more from {}...)", self.author())
    }
}

pub struct Tweet {
    pub username: String,
    pub content: String,
}

pub struct Article {
    pub title: String,
    pub author: String,
}

/// Q2. Tweet: author is "@<username>", and override summarize as "<username>: <content>".
impl Summary for Tweet {
    fn author(&self) -> String {
        todo!()
    }
    fn summarize(&self) -> String {
        todo!()
    }
}

/// Q3. Article: author is the author field; keep the default summarize.
impl Summary for Article {
    fn author(&self) -> String {
        todo!()
    }
}

pub struct Point<T> {
    pub x: T,
    pub y: T,
}

/// Q4. Print as "(x, y)".
impl<T: fmt::Display> fmt::Display for Point<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

/// Q5. A generic stack.
#[derive(Debug, Default)]
pub struct Stack<T> {
    items: Vec<T>,
}

impl<T> Stack<T> {
    pub fn new() -> Self {
        todo!()
    }
    pub fn push(&mut self, x: T) {
        todo!()
    }
    pub fn pop(&mut self) -> Option<T> {
        todo!()
    }
    pub fn peek(&self) -> Option<&T> {
        todo!()
    }
    pub fn len(&self) -> usize {
        todo!()
    }
    pub fn is_empty(&self) -> bool {
        todo!()
    }
}
