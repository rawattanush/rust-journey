//! Lab 03: Structs and methods
//!
//! Questions:
//!   Q1. Rectangle::new and Rectangle::square
//!   Q2. area
//!   Q3. can_hold
//!   Q4. scale (&mut self)
//!   Q5. Counter with a private field
//!
//! Replace every `todo!()` with your code, then run:
//!     cargo test -p lab03-structs
//! Tests are in tests/lab03_structs.rs. Don't change them; make them pass.
//! The tracker marks this lab Done automatically when every test passes.

#![allow(unused_variables, unused_mut, unused_imports, dead_code, clippy::all, clippy::pedantic)]

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rectangle {
    pub width: u32,
    pub height: u32,
}

impl Rectangle {
    /// Q1a. Constructor.
    pub fn new(width: u32, height: u32) -> Self {
        todo!()
    }

    /// Q1b. Associated function: a square of side `size`.
    pub fn square(size: u32) -> Self {
        todo!()
    }

    /// Q2. Area.
    pub fn area(&self) -> u32 {
        todo!()
    }

    /// Q3. True if `other` fits strictly inside self (both sides strictly smaller).
    pub fn can_hold(&self, other: &Rectangle) -> bool {
        todo!()
    }

    /// Q4. Multiply both sides by `factor`, in place.
    pub fn scale(&mut self, factor: u32) {
        todo!()
    }
}

/// Q5. A counter whose field is private: outside code can only use the methods.
#[derive(Debug, Default)]
pub struct Counter {
    count: u32,
}

impl Counter {
    pub fn new() -> Self {
        todo!()
    }

    /// Add one and return the new value.
    pub fn increment(&mut self) -> u32 {
        todo!()
    }

    pub fn get(&self) -> u32 {
        todo!()
    }

    pub fn reset(&mut self) {
        todo!()
    }
}
