//! Advent of Code 2026.
//!
//! This library holds everything the puzzles in `src/bin/` share:
//!
//! - [`solution!`] turns a puzzle file into a runnable binary; the plumbing
//!   behind it lives in [`harness`].
//! - [`parse`] pulls numbers and blocks out of puzzle text.
//! - [`point`] and [`grid`] hold positions and rectangles of cells.
//! - [`search`] finds shortest paths: [`search::bfs`], [`search::dijkstra`] and
//!   [`search::astar`].
//! - Reusable puzzle building blocks (grids, parsing, graph search, …) get
//!   their own module here once a second puzzle needs them.

pub mod grid;
pub mod harness;
pub mod parse;
pub mod point;
pub mod search;

pub use harness::{Answer, Day, Params};
