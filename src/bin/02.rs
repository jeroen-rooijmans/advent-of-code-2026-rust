//! # Day 2: Fulminating Farmland
//!
//! <https://adventofcode.com/2026/day/2>

aoc::solution!(2);

use std::cmp::Reverse;

use aoc::parse::{FromByte, ParseExt};

/// A waypoint defined by a colour. The track repeats these in this order, and the discriminants are the positions in the cycle.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Waypoint {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl FromByte for Waypoint {
    fn from_byte(byte: u8) -> Option<Self> {
        match byte {
            b'r' => Some(Self::Red),
            b'o' => Some(Self::Orange),
            b'y' => Some(Self::Yellow),
            b'g' => Some(Self::Green),
            b'b' => Some(Self::Blue),
            b'v' => Some(Self::Violet),
            _ => None,
        }
    }
}

impl Waypoint {
    // number of waypoints in one cycle of the track
    const CYCLE_LENGTH: usize = 6;

    // every waypoint, in track order
    const ALL: [Self; Self::CYCLE_LENGTH] = [
        Self::Red,
        Self::Orange,
        Self::Yellow,
        Self::Green,
        Self::Blue,
        Self::Violet,
    ];

    /// Distance from `self` to the next waypoint `target`: `(target + (cycle_length - 1) - self) % cycle_length + 1`.
    fn distance_to(self, target: Self) -> usize {
        (target as usize + (Self::CYCLE_LENGTH - 1) - self as usize) % Self::CYCLE_LENGTH + 1
    }
}

fn part_one(input: &str) -> Option<usize> {
    // initial position is on red
    let mut position = Waypoint::Red;

    // calculate distance of each step of the program, add to total distance and update position
    let program = input.symbols::<Waypoint>()?;
    let mut distance = 0;
    for &target in &program {
        distance += position.distance_to(target);
        position = target;
    }
    Some(distance)
}

fn part_two(input: &str) -> Option<usize> {
    // count occurrences of each waypoint in the program
    let mut counts = [0; Waypoint::CYCLE_LENGTH];
    for colour in input.symbols::<Waypoint>()? {
        counts[colour as usize] += 1;
    }

    // initial position is on red
    let mut position = Waypoint::Red;

    // sort waypoints to get the order that maximises travel distance given initial position
    let mut waypoints = Waypoint::ALL;
    waypoints.sort_unstable_by_key(|&waypoint| Reverse(position.distance_to(waypoint)));

    // calculate distance of each step of the optimised program, add to total distance and update position
    let mut distance = 0;
    for target in waypoints {
        let count = counts[target as usize];
        if count > 0 {
            // first move to the waypoint, every extra count adds one full lap
            distance += position.distance_to(target) + (count - 1) * Waypoint::CYCLE_LENGTH;
            position = target;
        }
    }
    Some(distance)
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
