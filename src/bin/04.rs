//! # Day 4: Perilous Pier
//!
//! <https://adventofcode.com/2026/day/4>

aoc::solution!(4);

use aoc::parse::{FromByte, ParseExt};

/// A colour on a barcode.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Colour {
    R = 0, // red
    O = 1, // orange
    Y = 2, // yellow
    G = 3, // green
    B = 4, // blue
    V = 5, // violet
    Illegible = 6,
}

impl FromByte for Colour {
    fn from_byte(byte: u8) -> Option<Self> {
        match byte {
            b'r' => Some(Self::R),
            b'o' => Some(Self::O),
            b'y' => Some(Self::Y),
            b'g' => Some(Self::G),
            b'b' => Some(Self::B),
            b'v' => Some(Self::V),
            b'?' => Some(Self::Illegible),
            _ => None,
        }
    }
}

type Barcode = [Colour];

/// Checks if `p` instructions can print a `barcode`: every instruction slot meets at most one legible colour.
///
/// Keeps `p` slots, one per instruction, and walks the barcode. Position `i` is printed by instruction `i % p`,
/// so slot `i % p` stores the first legible colour it sees. A later, different legible colour in the same slot means `p` fails.
fn can_print(barcode: &Barcode, p: usize) -> bool {
    let mut slots = vec![Colour::Illegible; p];
    barcode.iter().enumerate().all(|(i, &colour)| {
        let slot = &mut slots[i % p];
        if *slot == Colour::Illegible {
            *slot = colour;
        }
        colour == Colour::Illegible || colour == *slot
    })
}

/// Sums the fewest instructions over all barcodes: for each barcode, the smallest `p` that `can_print` accepts.
fn part_one(input: &str) -> Option<usize> {
    let barcodes: Vec<Vec<Colour>> = input.lines().map(str::symbols).collect::<Option<_>>()?;
    Some(
        barcodes
            .iter()
            .map(|barcode| {
                (1..barcode.len())
                    .find(|&p| can_print(barcode, p))
                    .unwrap_or(barcode.len())
            })
            .sum(),
    )
}

/// Find the shortest sequence of instructions to print all barcodes combined into one.
fn part_two(input: &str) -> Option<usize> {
    let barcode: Vec<Colour> = input.lines().collect::<String>().symbols()?;
    Some(
        (1..barcode.len())
            .find(|&p| can_print(&barcode, p))
            .unwrap_or(barcode.len()),
    )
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
