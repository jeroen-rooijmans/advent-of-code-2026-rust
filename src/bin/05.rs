//! # Day 5: Rhythmic Factory
//!
//! <https://adventofcode.com/2026/day/5>

aoc::solution!(5);

use std::collections::HashSet;

use aoc::parse::{FromStr, ParseExt};

/// Produces a `value` with each decimal digit `from` changed into `to`.
fn replace_digit(value: u64, from: u8, to: u8) -> u64 {
    value
        .to_string()
        .digits::<u8>()
        .map(|d| if d == from { to } else { d })
        .fold(0, |acc, d| acc * 10 + u64::from(d))
}

/// Produces the octal representation of a `value`, read back as a decimal number.
fn octal_digits(value: u64) -> u64 {
    format!("{value:o}")
        .digits::<u64>()
        .fold(0, |acc, d| acc * 10 + d)
}

/// Button on the fancy microwave.
#[derive(Clone, Copy)]
enum Button {
    /// `[A]`
    Append(u8),
    /// `[*A]`
    Mul(u8),
    /// `[/A]`
    Div(u8),
    /// `[A->B]`
    Replace { from: u8, to: u8 },
    /// `[oct]`
    Oct,
    /// `[bksp]`
    Backspace,
}

impl FromStr for Button {
    type Err = String;

    /// Reads one button label: `[A]`, `[*A]`, `[/A]`, `[A->B]`, `[oct]` or `[bksp]`.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s.as_bytes() {
            &[b'[', d @ b'0'..=b'9', b']'] => Self::Append(d - b'0'),
            &[b'[', b'*', d @ b'0'..=b'9', b']'] => Self::Mul(d - b'0'),
            &[b'[', b'/', d @ b'0'..=b'9', b']'] => Self::Div(d - b'0'),
            &[b'[', from @ b'0'..=b'9', b'-', b'>', to @ b'0'..=b'9', b']'] => Self::Replace {
                from: from - b'0',
                to: to - b'0',
            },
            b"[oct]" => Self::Oct,
            b"[bksp]" => Self::Backspace,
            _ => return Err(format!("not a valid button: {s:?}")),
        })
    }
}

/// Fancy microwave that holds a specific cook time.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Microwave {
    value: u64,
}

impl Microwave {
    /// The microwave is initially set at `0`.
    const START: Self = Self { value: 0 };

    /// The microwave after pressing a button.
    fn press(self, button: Button) -> Self {
        let value = match button {
            Button::Append(d) => self.value * 10 + u64::from(d),
            Button::Mul(d) => self.value * u64::from(d),
            Button::Div(d) => self.value / u64::from(d),
            Button::Replace { from, to } => replace_digit(self.value, from, to),
            Button::Oct => octal_digits(self.value),
            Button::Backspace => self.value / 10,
        };
        Self { value }
    }
}

fn part_one(input: &str) -> Option<u64> {
    let buttons = input
        .split_whitespace()
        .map(str::parse)
        .collect::<Result<Vec<Button>, _>>()
        .ok()?;
    let mut seen = HashSet::from([Microwave::START]);
    let mut latest = vec![Microwave::START];
    for _ in 0..3 {
        let mut next = Vec::new();
        for microwave in latest {
            for &button in &buttons {
                let pressed = microwave.press(button);
                if seen.insert(pressed) {
                    next.push(pressed);
                }
            }
        }
        latest = next;
    }
    Some(seen.iter().map(|m| m.value).sum())
}

fn part_two(input: &str) -> Option<u64> {
    let buttons = input
        .split_whitespace()
        .map(str::parse)
        .collect::<Result<Vec<Button>, _>>()
        .ok()?;
    let mut seen = HashSet::from([Microwave::START]);
    let mut latest = vec![Microwave::START];
    loop {
        if latest.is_empty() {
            break;
        }
        let mut next = Vec::new();
        for microwave in latest {
            for &button in &buttons {
                let pressed = microwave.press(button);
                if pressed.value <= 9999 && seen.insert(pressed) {
                    next.push(pressed);
                }
            }
        }
        latest = next;
    }
    Some(seen.iter().map(|m| m.value).sum())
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
