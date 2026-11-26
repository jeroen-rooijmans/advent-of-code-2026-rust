//! # Day 1
//!
//! <https://adventofcode.com/2026/day/1>

aoc::solution!(1);

fn part_one(_input: &str) -> Option<u64> {
    None
}

fn part_two(_input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use aoc::Answer;

    // Examples and their answers live in data/examples/ (git-ignored), never here.

    #[test]
    fn part_one_example() {
        assert_eq!(
            part_one(&example(1)).to_answer(),
            Some(example_answer(1, 1))
        );
    }

    #[test]
    fn part_two_example() {
        assert_eq!(
            part_two(&example(2)).to_answer(),
            Some(example_answer(2, 2))
        );
    }
}
