//! # Day 11: Sprawling Warehouse
//!
//! <https://adventofcode.com/2026/day/11>

aoc::solution!(11);

use std::ops::RangeInclusive;

const PI: i64 = 2026;

#[derive(Debug)]
enum Operator {
    /// `acc = acc + X`
    Add(i64),
    /// `acc = X - acc`
    SubFrom(i64),
}

impl Operator {
    /// Runs the operator on `acc` and returns the new value.
    fn apply(&self, acc: i64) -> i64 {
        match *self {
            Self::Add(x) => acc + x,
            Self::SubFrom(x) => x - acc,
        }
    }

    /// Reversing the operator: given the value of `acc` after the operator ran,
    /// returns the value `acc` had before it ran.
    fn undo(&self, acc: i64) -> i64 {
        match *self {
            // new = old + x => old = new - X
            Self::Add(x) => acc - x,
            // new = x - old => old = x - new
            Self::SubFrom(x) => x - acc,
        }
    }

    /// Reverses the operator for every value in `range` at once.
    fn undo_range(&self, range: &RangeInclusive<i64>) -> RangeInclusive<i64> {
        let start = self.undo(*range.start());
        let end = self.undo(*range.end());
        // `X - acc` reverses the order of a range. The lowest value comes out highest,
        // so we make sure the ranges are in the correct order again.
        start.min(end)..=start.max(end)
    }
}

#[derive(Debug)]
enum Conditional {
    /// `if acc < Y`
    IsSmallerThan(i64),
    /// `if acc > Y`
    IsLargerThan(i64),
}

impl Conditional {
    /// Whether the condition is true for this value of `acc`.
    fn holds(&self, acc: i64) -> bool {
        match *self {
            Self::IsSmallerThan(y) => acc < y,
            Self::IsLargerThan(y) => acc > y,
        }
    }

    /// The part of `range` where the condition is true, empty when there is none.
    fn true_part(&self, range: &RangeInclusive<i64>) -> RangeInclusive<i64> {
        let (&low, &high) = (range.start(), range.end());
        match *self {
            // acc < y, so the highest value allowed is `y - 1`
            Self::IsSmallerThan(y) => low..=high.min(y - 1),
            // acc > y, so the lowest value allowed is `y + 1`
            Self::IsLargerThan(y) => low.max(y + 1)..=high,
        }
    }

    /// The part of `range` where the condition is false, empty when there is none.
    fn false_part(&self, range: &RangeInclusive<i64>) -> RangeInclusive<i64> {
        let (&low, &high) = (range.start(), range.end());
        match *self {
            // acc >= y
            Self::IsSmallerThan(y) => low.max(y)..=high,
            // acc <= y
            Self::IsLargerThan(y) => low..=high.min(y),
        }
    }
}

#[derive(Debug)]
struct Instruction {
    operator: Operator,
    conditional: Option<Conditional>,
}

impl Instruction {
    /// Runs the instruction on `acc`. If the condition is false, the instruction is skipped
    /// and `acc` is returned unchanged.
    fn run(&self, acc: i64) -> i64 {
        if self.conditional.as_ref().is_none_or(|c| c.holds(acc)) {
            self.operator.apply(acc)
        } else {
            acc
        }
    }

    /// Returns the ranges of values `acc` could have had before this instruction,
    /// given a range of values `acc` has after it. There can be zero, one or two.
    fn undo_range(&self, range: &RangeInclusive<i64>) -> Vec<RangeInclusive<i64>> {
        // The old values, if the instruction ran
        let ran = self.operator.undo_range(range);
        let Some(condition) = &self.conditional else {
            // No condition, so the instruction always ran
            return vec![ran];
        };
        [
            // The instruction ran: keep the old values for which the condition was true.
            // The condition is checked on the old value, before the instruction runs.
            condition.true_part(&ran),
            // The instruction was skipped, so `acc` did not change: keep the values
            // for which the condition was false.
            condition.false_part(range),
        ]
        .into_iter()
        // Either part can be empty, if no value fits; drop those.
        .filter(|part| !part.is_empty())
        .collect()
    }
}

/// Parse single line of the logistics software into an `Instruction`.
fn parse(line: &str) -> Option<Instruction> {
    let words: Vec<&str> = line.split_whitespace().collect();
    let (operator, rest) = match words.as_slice() {
        ["acc", "=", "acc", "+", x, rest @ ..] => (Operator::Add(x.parse().ok()?), rest),
        ["acc", "=", x, "-", "acc", rest @ ..] => (Operator::SubFrom(x.parse().ok()?), rest),
        _ => return None,
    };
    let conditional = match rest {
        [] => None,
        ["if", "acc", "<", y] => Some(Conditional::IsSmallerThan(y.parse().ok()?)),
        ["if", "acc", ">", y] => Some(Conditional::IsLargerThan(y.parse().ok()?)),
        _ => return None,
    };
    Some(Instruction {
        operator,
        conditional,
    })
}

fn part_one(input: &str) -> Option<i64> {
    input
        .lines()
        .map(parse)
        .try_fold(PI, |acc, instruction| Some(instruction?.run(acc)))
}

/// Sorts ranges and joins touching and overlapping ranges, e.g. `1..=5` and `6..=9` into `1..=9`.
///
/// Without this, many instructions double the number of ranges, Joining them keeps the list tractable.
fn merge(mut ranges: Vec<RangeInclusive<i64>>) -> Vec<RangeInclusive<i64>> {
    ranges.sort_unstable_by_key(|range| *range.start());
    let mut merged: Vec<RangeInclusive<i64>> = Vec::new();
    for range in ranges {
        match merged.last_mut() {
            // Combine if `range` starts right after (or inside) previous range
            Some(last) if *range.start() <= *last.end() + 1 => {
                *last = *last.start()..=*last.end().max(range.end());
            }
            _ => merged.push(range),
        }
    }
    merged
}

/// Counts every strating value (location ID) that makes the program end at `2026`.
///
/// Runs the program backwards: start from 2026 and undo the instructions from last to first,
/// keeping track of every value `acc` could have had at that point. One value can come from
/// two earlier values (the instruction ran, or it was skipped), so single values grow too
/// fast to store. The values come in runs of consecutive numbers, so store those runs as ranges.
fn part_two(input: &str) -> Option<usize> {
    let instructions: Vec<Instruction> = input.lines().map(parse).collect::<Option<_>>()?;
    // Start at the end: after the last instruction, `acc` must be 2026.
    let mut ranges = vec![RangeInclusive::new(PI, PI)];
    // Walk through the instructions backward. Each step replaces every range with
    // the ranges that could have produced it one instruction earlier.
    for instruction in instructions.iter().rev() {
        let previous = ranges
            .iter()
            .flat_map(|range| instruction.undo_range(range))
            .collect();
        ranges = merge(previous);
    }
    // We are left with ranges of all the starting values (location IDs) that end up as 2026.
    // We sum the amount of values each range holds.
    Some(ranges.into_iter().map(Iterator::count).sum())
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
