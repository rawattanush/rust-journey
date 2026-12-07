//! Lab 11: Threads, Arc<Mutex> and channels
//!
//! Questions:
//!   Q1. parallel_sum with scoped threads
//!   Q2. Arc<Mutex> counter
//!   Q3. channel pipeline
//!   Q4. parallel word count with merge
//!
//! Replace every `todo!()` with your code, then run:
//!     cargo test -p lab11-threads
//! Tests are in tests/lab11_threads.rs. Don't change them; make them pass.
//! The tracker marks this lab Done automatically when every test passes.

#![allow(unused_variables, unused_mut, unused_imports, dead_code, clippy::all, clippy::pedantic)]

use std::collections::HashMap;
use std::sync::{mpsc, Arc, Mutex};
use std::thread;

/// Q1. Sum `v` using `threads` threads (split into chunks; use std::thread::scope).
pub fn parallel_sum(v: &[i64], threads: usize) -> i64 {
    todo!()
}

/// Q2. Start `threads` threads; each adds 1 to a shared Arc<Mutex<usize>> `per_thread` times. Return the total.
pub fn count_with_mutex(threads: usize, per_thread: usize) -> usize {
    todo!()
}

/// Q3. A producer thread sends every number through an mpsc channel; the receiving side squares them.
/// Return the squares in order.
pub fn pipeline(nums: Vec<i64>) -> Vec<i64> {
    todo!()
}

/// Q4. Count words in each text on its own thread, then merge the maps.
pub fn word_count_parallel(texts: Vec<String>) -> HashMap<String, usize> {
    todo!()
}
