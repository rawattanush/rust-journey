//! Lab 04: Enums, match and Option
//!
//! Questions:
//!   Q1. Shape::area for 3 variants
//!   Q2. Shape::name
//!   Q3. parse_command from text
//!   Q4. describe an Option<i32>
//!   Q5. run a tiny stack machine
//!
//! Replace every `todo!()` with your code, then run:
//!     cargo test -p lab04-enums
//! Tests are in tests/lab04_enums.rs. Don't change them; make them pass.
//! The tracker marks this lab Done automatically when every test passes.

#![allow(unused_variables, unused_mut, unused_imports, dead_code, clippy::all, clippy::pedantic)]

#[derive(Debug, Clone, PartialEq)]
pub enum Shape {
    Circle { r: f64 },
    Rect { w: f64, h: f64 },
    Triangle { a: f64, b: f64, c: f64 },
}

impl Shape {
    /// Q1. Area of each variant (triangle: Heron's formula, s = (a+b+c)/2, area = sqrt(s(s-a)(s-b)(s-c))).
    pub fn area(&self) -> f64 {
        todo!()
    }

    /// Q2. "circle", "rect" or "triangle".
    pub fn name(&self) -> &'static str {
        todo!()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    Push(i64),
    Pop,
    Add,
    Quit,
}

/// Q3. Parse "push 5", "pop", "add", "quit" (ignore case and surrounding spaces). Anything else -> None.
pub fn parse_command(s: &str) -> Option<Command> {
    todo!()
}

/// Q4. None -> "nothing", Some(0) -> "zero", negative -> "negative", otherwise "positive".
pub fn describe(x: Option<i32>) -> String {
    todo!()
}

/// Q5. Run commands on a stack: Push pushes, Pop pops, Add replaces the top two values with their sum
/// (does nothing if fewer than two), Quit stops early. Return the final stack (bottom first).
pub fn run(cmds: &[Command]) -> Vec<i64> {
    todo!()
}
