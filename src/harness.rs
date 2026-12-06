//! Plumbing between the puzzle binaries in `src/bin/` and the `xtask` helper.
//!
//! A puzzle only needs [`solution!`](crate::solution). Everything else is
//! public so `xtask` shares paths and the output protocol with the binaries.

mod day;
mod params;
mod report;
mod testing;

use std::hint::black_box;
use std::path::Path;
use std::time::{Duration, Instant};
use std::{fs, io};

pub use day::{DAYS, Day, ParseDayError, YEAR, data_dir, root_dir};
pub use params::Params;
pub use report::{Report, format_duration};
pub use testing::{Example, assert_answer, assert_examples, example, example_answer, examples};

/// When set, a puzzle binary prints [`Report`] lines instead of prose.
pub const MACHINE_OUTPUT_ENV: &str = "AOC_MACHINE_OUTPUT";

/// A `--bench` run repeats a part until it used this much time...
const BENCH_BUDGET: Duration = Duration::from_secs(1);
/// ...or ran this many times.
const BENCH_MAX_RUNS: u32 = 10_000;

/// Turns a puzzle file into a binary that runs `part_one` and `part_two` on
/// the day's input, and gives its tests `assert_examples(part, solve)`,
/// `examples(part)`, `example(part)`, `example_answer(part)` and
/// `assert_answer(answer, expected)` helpers.
///
/// ```ignore
/// aoc::solution!(3);
///
/// fn part_one(input: &str) -> usize { … }
/// fn part_two(_input: &str) -> Option<usize> { None } // not solved yet
///
/// #[cfg(test)]
/// mod tests {
///     use super::*;
///
///     #[test]
///     fn part_one_examples() {
///         assert_examples(1, part_one);
///     }
/// }
/// ```
///
/// Parts may return anything that implements [`Answer`]: `()` or `None` while
/// unsolved, the answer itself once solved.
///
/// Examples live in `data/examples/` (git-ignored), so no puzzle data ends up
/// in the source: `DD-P.txt` when part P has its own, else the shared
/// `DD.txt`. One file can hold several examples, separated by a line that
/// reads exactly `--- example ---`. The matching `.answers` file has a
/// `partP-exampleN = …` line per answer; a bare `partP = …` is example 1.
/// `examples(part)` returns every example with a filled-in answer for `part`,
/// and `assert_examples(part, solve)` checks `solve` against all of them.
/// `example(part)` and `example_answer(part)` give the first example only.
/// Inputs and examples are passed without trailing newlines.
///
/// A part that needs a value the puzzle text gives besides the input, which
/// differs between the examples and the real input, takes [`Params`] as a
/// second argument: `fn part_two(input: &str, params: &Params)`. The values
/// come from `data/inputs/DD.params` and `data/examples/DD.params`
/// (git-ignored), one `name = value` line each; in the example file
/// `name-exampleN = …` holds for example N only.
#[macro_export]
macro_rules! solution {
    ($day:literal) => {
        /// This puzzle's day. A day outside the event fails to compile.
        const DAY: $crate::Day = $crate::Day::new($day);

        fn main() {
            $crate::harness::run(DAY, &part_one, &part_two);
        }

        /// The first example input for `part`: `data/examples/DD-P.txt`,
        /// else `data/examples/DD.txt`.
        #[cfg(test)]
        fn example(part: u8) -> String {
            $crate::harness::example(DAY, part)
        }

        /// The first example's answer for `part`: the `partP = …` line of
        /// `data/examples/DD-P.answers`, else `data/examples/DD.answers`.
        #[cfg(test)]
        #[track_caller]
        fn example_answer(part: u8) -> String {
            $crate::harness::example_answer(DAY, part)
        }

        /// Asserts that a part's `answer` is `expected`; fails while the part
        /// is unsolved.
        #[cfg(test)]
        #[track_caller]
        fn assert_answer(answer: impl $crate::Answer, expected: &str) {
            $crate::harness::assert_answer(&answer, expected);
        }

        /// Every example with a filled-in answer for `part`, from
        /// `data/examples/DD-P.txt`, else `data/examples/DD.txt`.
        #[cfg(test)]
        #[track_caller]
        fn examples(part: u8) -> Vec<$crate::harness::Example> {
            $crate::harness::examples(DAY, part)
        }

        /// Asserts that `solve` gives the expected answer on every example for
        /// `part`; fails while the part is unsolved.
        #[cfg(test)]
        #[track_caller]
        fn assert_examples<M>(part: u8, solve: impl $crate::harness::Part<M>) {
            $crate::harness::assert_examples(DAY, part, &solve);
        }
    };
}

/// A puzzle part: a function `fn(&str) -> A`, or `fn(&str, &Params) -> A` for
/// a part that needs values from a `.params` file. `Marker` only tells the two
/// apart and is always inferred.
pub trait Part<Marker> {
    type Answer: Answer;

    fn solve(&self, input: &str, params: &Params) -> Self::Answer;
}

/// The [`Part`] marker for `fn(&str) -> A`.
pub enum InputOnly {}

/// The [`Part`] marker for `fn(&str, &Params) -> A`.
pub enum WithParams {}

impl<F: Fn(&str) -> A, A: Answer> Part<(InputOnly, A)> for F {
    type Answer = A;

    fn solve(&self, input: &str, _params: &Params) -> A {
        self(input)
    }
}

impl<F: Fn(&str, &Params) -> A, A: Answer> Part<(WithParams, A)> for F {
    type Answer = A;

    fn solve(&self, input: &str, params: &Params) -> A {
        self(input, params)
    }
}

/// A value a puzzle part can return. `()` and `None` mean "not solved yet".
///
/// A solved part returns its answer directly, like `usize`. Returning
/// `Option<T>` is only worth it when the part wants `?` inside; `None` then
/// shows up as "unsolved".
pub trait Answer {
    /// The answer as it would be submitted, or `None` when there is none yet.
    fn to_answer(&self) -> Option<String>;
}

impl Answer for () {
    fn to_answer(&self) -> Option<String> {
        None
    }
}

impl<T: Answer> Answer for Option<T> {
    fn to_answer(&self) -> Option<String> {
        self.as_ref().and_then(Answer::to_answer)
    }
}

macro_rules! answer_via_display {
    ($($ty:ty),* $(,)?) => {$(
        impl Answer for $ty {
            fn to_answer(&self) -> Option<String> {
                Some(self.to_string())
            }
        }
    )*};
}

answer_via_display!(
    u8, u16, u32, u64, u128, usize, i8, i16, i32, i64, i128, isize, char, String, &str,
);

/// Runs both parts on `day`'s input and prints answers and runtimes.
///
/// With `--bench` each solved part is repeated and its mean runtime reported.
pub fn run<M1, M2>(day: Day, part_one: &impl Part<M1>, part_two: &impl Part<M2>) {
    let path = day.input_path();
    let input = read_trimmed(&path).unwrap_or_else(|err| {
        eprintln!("Cannot read {}: {err}", path.display());
        eprintln!("Run `cargo aoc download {}` first.", day.get());
        std::process::exit(1);
    });
    let params = params::read_input(&day.input_params_path()).unwrap_or_else(|err| {
        eprintln!("{err}");
        std::process::exit(1);
    });
    let bench = std::env::args().skip(1).any(|arg| arg == "--bench");
    let machine = std::env::var_os(MACHINE_OUTPUT_ENV).is_some();

    if !machine {
        println!("Day {}", day.get());
    }
    let print = |report: Report| {
        if machine {
            println!("{}", report.to_line());
        } else {
            println!("{report}");
        }
    };
    print(measure(1, &input, &params, part_one, bench));
    print(measure(2, &input, &params, part_two, bench));
}

fn read_trimmed(path: &Path) -> io::Result<String> {
    let text = fs::read_to_string(path)?;
    Ok(text.trim_end_matches('\n').to_owned())
}

fn measure<M>(part: u8, input: &str, params: &Params, solve: &impl Part<M>, bench: bool) -> Report {
    let start = Instant::now();
    let answer = solve.solve(black_box(input), black_box(params));
    let mut elapsed = start.elapsed();
    let answer = answer.to_answer();

    let mut runs = 1;
    if bench && answer.is_some() {
        // The run above was the warm-up; average the ones that follow.
        let mut total = Duration::ZERO;
        runs = 0;
        while runs < BENCH_MAX_RUNS && total < BENCH_BUDGET {
            let start = Instant::now();
            black_box(solve.solve(black_box(input), black_box(params)));
            total += start.elapsed();
            runs += 1;
        }
        elapsed = total / runs;
    }
    Report {
        part,
        answer,
        elapsed,
        runs,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answers() {
        assert_eq!(().to_answer(), None);
        assert_eq!(None::<u64>.to_answer(), None);
        assert_eq!(Some(42_u64).to_answer().as_deref(), Some("42"));
        assert_eq!((-7_i32).to_answer().as_deref(), Some("-7"));
        assert_eq!("abc".to_answer().as_deref(), Some("abc"));
    }
}
