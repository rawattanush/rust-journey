//! Lab 12: Trait objects (dyn) and dynamic dispatch
//!
//! Questions:
//!   Q1. Shape for Circle and Square
//!   Q2. total_area over Vec<Box<dyn Shape>>
//!   Q3. largest_name
//!   Q4. Pipeline of boxed closures
//!
//! Replace every `todo!()` with your code, then run:
//!     cargo test -p lab12-trait-objects
//! Tests are in tests/lab12_trait_objects.rs. Don't change them; make them pass.
//! The tracker marks this lab Done automatically when every test passes.

#![allow(unused_variables, unused_mut, unused_imports, dead_code, clippy::all, clippy::pedantic)]

pub trait Shape {
    fn area(&self) -> f64;
    fn name(&self) -> String;
}

pub struct Circle {
    pub r: f64,
}

pub struct Square {
    pub side: f64,
}

/// Q1. Implement Shape for Circle ("circle") and Square ("square").
impl Shape for Circle {
    fn area(&self) -> f64 {
        todo!()
    }
    fn name(&self) -> String {
        todo!()
    }
}

impl Shape for Square {
    fn area(&self) -> f64 {
        todo!()
    }
    fn name(&self) -> String {
        todo!()
    }
}

/// Q2. Sum of areas of a mixed list.
pub fn total_area(shapes: &[Box<dyn Shape>]) -> f64 {
    todo!()
}

/// Q3. Name of the shape with the biggest area (None if empty).
pub fn largest_name(shapes: &[Box<dyn Shape>]) -> Option<String> {
    todo!()
}

/// Q4. A pipeline of steps stored as boxed closures.
#[derive(Default)]
pub struct Pipeline {
    steps: Vec<Box<dyn Fn(i64) -> i64>>,
}

impl Pipeline {
    pub fn new() -> Self {
        Pipeline { steps: Vec::new() }
    }

    /// Add a step (any closure). Returns self so calls can be chained.
    pub fn add_step(mut self, f: impl Fn(i64) -> i64 + 'static) -> Self {
        todo!()
    }

    /// Run every step in order.
    pub fn run(&self, x: i64) -> i64 {
        todo!()
    }
}
