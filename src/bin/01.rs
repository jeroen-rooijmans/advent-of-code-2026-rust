//! # Day 1: Dusty Shed
//!
//! <https://adventofcode.com/2026/day/1>

aoc::solution!(1);

use aoc::parse::ParseExt;
use std::{cmp::Reverse, collections::HashMap};

/// Returns the `n` most frequent numbers in `input`, most frequent first.
fn n_most_common(input: &str, n: usize) -> Vec<usize> {
    n_by_frequency(input, n, |&(num, count)| (Reverse(count), num))
}

/// Returns the `n` least frequent numbers in `input`, least frequent first.
fn n_least_common(input: &str, n: usize) -> Vec<usize> {
    n_by_frequency(input, n, |&(num, count)| (count, num))
}

/// Returns the first `n` numbers in `input` when their `(number, count)`
/// pairs are ordered by `key`.
fn n_by_frequency<K: Ord>(input: &str, n: usize, key: impl Fn(&(usize, usize)) -> K) -> Vec<usize> {
    // Count occurences for each number in the input
    let mut counts: HashMap<usize, usize> = HashMap::new();
    for num in input.ints() {
        *counts.entry(num).or_insert(0) += 1;
    }

    // Select the first `n` by key before sorting
    let mut numbers: Vec<_> = counts.into_iter().collect();
    if n < numbers.len() {
        numbers.select_nth_unstable_by_key(n, &key);
        numbers.truncate(n);
    }
    // sort numbers
    numbers.sort_unstable_by_key(&key);
    numbers.into_iter().map(|(num, _)| num).collect()
}

fn part_one(input: &str) -> usize {
    n_most_common(input, 3).iter().product()
}

fn part_two(input: &str) -> usize {
    n_least_common(input, 3).iter().product()
}

#[cfg(test)]
mod tests {
    use super::*;

    // Examples and their answers live in data/examples/ (git-ignored), never here.

    /// Made-up input: 3 appears three times, 2 twice, 1 and 4 once.
    const COUNTS: &str = "4\n3\n2\n3\n1\n2\n3";

    #[test]
    fn find_most_common_n() {
        assert_eq!(n_most_common(COUNTS, 2), [3, 2]);
        assert_eq!(n_most_common(COUNTS, 10), [3, 2, 1, 4]);
    }

    #[test]
    fn find_least_common_n() {
        assert_eq!(n_least_common(COUNTS, 2), [1, 4]);
    }

    #[test]
    fn part_one_example() {
        assert_answer(part_one(&example(1)), &example_answer(1));
    }

    #[test]
    fn part_two_example() {
        assert_answer(part_two(&example(2)), &example_answer(2));
    }
}
