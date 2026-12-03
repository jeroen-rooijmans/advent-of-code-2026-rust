//! # Day 3: Foggy Forest
//!
//! <https://adventofcode.com/2026/day/3>

use aoc::grid::Grid;
use aoc::point::Point;
use itertools::Itertools;

aoc::solution!(3);

const TREE: u8 = b'#';

/// Whether point `a` and `b` form one side of a square of trees.
///
/// Turning the arrow `b - a` a quarter clockwise gives the step from `a` and `b` to the other
/// two corners. Swapping `a` and `b` turns the arrow around, so it checks the square on the other side.
///
/// `a` and `b` must differ: for `a == b` the step is `(0, 0)`, and a single tree counts as a
/// square.
fn has_square_on_right(a: Point, b: Point, grid: &Grid<u8>) -> bool {
    let to_other_side = (b - a).rotate_cw();
    a != b
        && grid.get(a) == Some(&TREE)
        && grid.get(b) == Some(&TREE)
        && grid.get(a + to_other_side) == Some(&TREE)
        && grid.get(b + to_other_side) == Some(&TREE)
}

/// Counts grid-aligned squares by counting exactly one side of each square: its top side.
///
/// The top side is two trees `a` and `b` on the same row, with `a` left of `b`. The arrow from
/// `a` to `b` is `(d, 0)`, and turned a quarter clockwise it becomes `(0, d)`: the step down to
/// the two bottom corners. So the square lies on the arrow's right-hand side, which is what
/// `has_square_on_right(a, b, ..)` checks. Every square has one top side, so each is counted
/// once.
///
/// `trees` is in reading order, so `chunk_by` splits it into rows, and `array_combinations`
/// gives each pair in a row with `a` left of `b`.
fn part_one(input: &str) -> usize {
    let grid = Grid::parse(input);
    let trees: Vec<Point> = grid.positions(&TREE).collect();
    trees
        .chunk_by(|a, b| a.y == b.y)
        .flat_map(|row| row.iter().array_combinations())
        .filter(|&[&a, &b]| has_square_on_right(a, b, &grid))
        .count()
}

/// Counts squares at any rotation by counting exactly one side of each square.
///
/// Walk around a square clockwise and draw each side as an arrow. Each arrow is the previous
/// one turned a quarter, so exactly one of the four points right and not up: from tree `a` to
/// tree `b` with `b.x > a.x` and `b.y >= a.y`. Only that arrow is counted. The square lies on
/// its right-hand side, which is what `has_square_on_right(a, b, ..)` checks.
///
/// `trees` is in reading order and `b` comes after `a`, so `b.y >= a.y` always holds and only
/// `b.x > a.x` needs checking.
fn part_two(input: &str) -> usize {
    let grid = Grid::parse(input);
    let trees: Vec<Point> = grid.positions(&TREE).collect();
    trees
        .iter()
        .enumerate()
        .map(|(i, &a)| {
            trees[i + 1..]
                .iter()
                .take_while(|b| b.y - a.y <= a.x)
                .filter(|&&b| b.x > a.x && has_square_on_right(a, b, &grid))
                .count()
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    // Examples and their answers live in data/examples/ (git-ignored), never here.

    #[test]
    fn part_one_examples() {
        assert_examples(1, part_one);
    }

    #[test]
    fn part_two_examples() {
        assert_examples(2, part_two);
    }
}
