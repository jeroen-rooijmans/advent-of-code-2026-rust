//! Advent of Code 2026.
//!
//! This library holds everything the puzzles in `src/bin/` share:
//!
//! - [`solution!`] turns a puzzle file into a runnable binary; the plumbing
//!   behind it lives in [`harness`].
//! - [`parse`] pulls numbers and blocks out of puzzle text.
//! - Reusable puzzle building blocks (grids, parsing, graph search, …) get
//!   their own module here once a second puzzle needs them.

pub mod harness;
pub mod parse;

pub use harness::{Answer, Day};
