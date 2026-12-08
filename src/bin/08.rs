//! # Day 8: Word Pass
//!
//! <https://adventofcode.com/2026/day/8>

aoc::solution!(8);

use aoc::parse::ParseExt;

fn part_one(input: &str) -> Option<String> {
    let mut seed = input
        .lines()
        .next()?
        .strip_prefix("Seed: ")?
        .as_bytes()
        .to_vec();
    let [start, length] = input.uints_array::<usize, _>();
    // The puzzle counts letters from 1, so the password starts at index `start - 1`.
    let password_range = (start - 1)..((start - 1) + length);

    // Extend the string step by step until it contains the whole password.
    // Every step makes the string longer, so this loop always ends.
    for n in 1.. {
        if seed.len() >= password_range.end {
            break;
        }
        // Step `n` copies the `n` letters starting at letter `n` to the end, in reverse order.
        // Letters count from 1, so these are the indices `n - 1` to `2n - 2`. Walking that
        // range backwards and pushing each letter appends them reversed. The range lies inside
        // the string from the previous step, so a push never changes a letter that still has
        // to be copied.
        ((n - 1)..(2 * n - 1))
            .rev()
            .for_each(|i| seed.push(seed[i]));
    }

    // The letters are ASCII, so the bytes are always valid UTF-8.
    std::str::from_utf8(&seed[password_range])
        .ok()
        .map(String::from)
}

/// Returns the letter at index `i` (0-based) of the extended string, without building it.
///
/// Every letter past the seed is a copy of a letter at a smaller index. Following those
/// copies back always ends inside the seed, where the letter can be read directly.
fn letter_at(seed: &[u8], mut i: usize) -> u8 {
    while i >= seed.len() {
        // `k` is the index counted from the end of the seed: the first letter after the seed
        // has `k` = 0, so `i` = seed.len() + `k`.
        let k = i - seed.len();

        // Find the step `n` that appended the letter at index `k`. Step `n` appends `n` letters,
        // so steps 1 to `n` together append: T(n) = 1 + 2 + ... + n = n(n + 1)/2 letters.
        // k:     0 |  1   2  |  3   4   5  |  6   7   8   9  | ...
        // step:  1 |    2    |      3      |       4         | ...
        //
        // Step `n` appended the letters at T(n - 1) <= k < T(n), so `n - 1` is the largest
        // whole number `m` with T(m) <= k. Solving the inequality:
        // (1) T(m) <= k
        // (2) m(m + 1)/2 <= k
        // (3) m^2 + m <= 2k
        // (4) m^2 + m - 2k <= 0
        // (5) m = (-b +- sqrt(b^2 - 4ac)) / 2a (quadratic formula)
        // Here a = 1, b = 1 and c = -2k, so:
        // (6) m = (-1 +- sqrt(1^2 - 4*1*-2k)) / 2*1
        // (7) m = (-1 +- sqrt(1 + 8k)) / 2 => m = (sqrt(8k + 1) -1) / 2
        // steps are always positive, so only the positive root matters:
        // (8) m <= (sqrt(8k + 1) - 1) / 2
        //
        // `m` counts steps, so it must be a whole number. Every whole number up to the bound
        // in (8) fits, so the largest one is the bound rounded down, e.g.:
        // For k = 5, the bound is (sqrt(8*5+1)-1)/2 = (sqrt(41)-1)/2 =~ 2.7
        // m = 0, 1 and 2 fit, m = 3 does not. With n = m + 1:
        // (9) n = floor((sqrt(8k + 1) - 1) / 2) + 1 = floor((sqrt(8k + 1) + 1) / 2)
        //
        // To compute the exact root, we would need floats. Using `isqrt` instead gives us the root
        // rounded down. Using it in (9) adds a second, inner floor:
        // (10) n = floor((floor(sqrt(8k + 1)) + 1) / 2)
        // This gives the same n, as the exact root is s plus a fraction below 1. After halving, the
        //  fraction adds less than 0.5, which never pushes the result up to the next whole number
        // after flooring.
        //
        // Finally, adding 1 and flooring is equal to rounding up without adding 1:
        // (11) n = ceil(floor(sqrt(8k+1))/2)
        let n = (8 * k + 1).isqrt().div_ceil(2);

        // `offset` is the position of the letter at `k` among the `n` letters that step `n`
        // appended. The first of them is at `k` = T(n - 1), so `offset` runs from 0 to `n - 1`.
        let offset = k - n * (n - 1) / 2;

        // Step `n` copied the indices `n - 1` to `2n - 2` in reverse order, so its first
        // letter came from index `2n - 2`, its second from `2n - 3`, and so on. The new index
        // is below 2n, a step closer to the seed length.
        i = 2 * n - 2 - offset;
    }
    // i is within the range of the length of seed, so we can identify what letter it points to.
    seed[i]
}

fn part_two(input: &str) -> Option<String> {
    let seed = input.lines().next()?.strip_prefix("Seed: ")?.as_bytes();
    let [start, length] = input.uints_array::<usize, _>();
    // Part two moves the password 100_000_000_000_000 letters further on.
    let start = start + 100_000_000_000_000;

    // A string that long does not fit in memory, so do not build it. Instead, look up each
    // password letter on its own with `letter_at`, which traces it back to the seed. The
    // puzzle counts letters from 1, so the password starts at index `start - 1`.
    Some(
        ((start - 1)..((start - 1) + length))
            .map(|i| char::from(letter_at(seed, i)))
            .collect(),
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
