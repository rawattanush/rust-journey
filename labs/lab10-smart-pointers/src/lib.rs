//! Lab 10: Box, Rc and RefCell
//!
//! Questions:
//!   Q1. List::from_slice with Box
//!   Q2. List::sum
//!   Q3. Rc strong count
//!   Q4. tree_sum over Rc<RefCell<Node>>
//!   Q5. LimitTracker with a RefCell mock
//!
//! Replace every `todo!()` with your code, then run:
//!     cargo test -p lab10-smart-pointers
//! Tests are in tests/lab10_smart_pointers.rs. Don't change them; make them pass.
//! The tracker marks this lab Done automatically when every test passes.

#![allow(unused_variables, unused_mut, unused_imports, dead_code, clippy::all, clippy::pedantic)]

use std::cell::RefCell;
use std::rc::Rc;

/// A cons list.
#[derive(Debug, PartialEq)]
pub enum List {
    Cons(i32, Box<List>),
    Nil,
}

impl List {
    /// Q1. Build a list from a slice: [1, 2] -> Cons(1, Cons(2, Nil)).
    pub fn from_slice(xs: &[i32]) -> List {
        todo!()
    }

    /// Q2. Sum of all values.
    pub fn sum(&self) -> i32 {
        todo!()
    }
}

/// Q3. Make an Rc<String>, clone the Rc `n` times (keep the clones alive!), and return Rc::strong_count.
pub fn strong_after_clones(n: usize) -> usize {
    todo!()
}

#[derive(Debug)]
pub struct Node {
    pub val: i32,
    pub children: Vec<Rc<RefCell<Node>>>,
}

pub fn node(val: i32) -> Rc<RefCell<Node>> {
    Rc::new(RefCell::new(Node { val, children: vec![] }))
}

/// Q4. Sum of every value in the tree.
pub fn tree_sum(root: &Rc<RefCell<Node>>) -> i32 {
    todo!()
}

pub trait Messenger {
    fn send(&self, msg: &str);
}

/// A test double that records messages. `send` takes &self, so you need interior mutability.
#[derive(Default)]
pub struct MockMessenger {
    pub sent: RefCell<Vec<String>>,
}

impl Messenger for MockMessenger {
    fn send(&self, msg: &str) {
        todo!()
    }
}

pub struct LimitTracker<'a, T: Messenger> {
    messenger: &'a T,
    max: usize,
}

impl<'a, T: Messenger> LimitTracker<'a, T> {
    pub fn new(messenger: &'a T, max: usize) -> Self {
        LimitTracker { messenger, max }
    }

    /// Q5. Send "Error: over quota" if value >= max, else "Warning: over 75%" if value >= 75% of max,
    /// else send nothing.
    pub fn set_value(&self, value: usize) {
        todo!()
    }
}
