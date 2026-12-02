//! Plumbing between the puzzle binaries in `src/bin/` and the `xtask` helper.
//!
//! A puzzle only needs [`solution!`](crate::solution). Everything else is
//! public so `xtask` shares paths and the output protocol with the binaries.

mod day;
mod report;

use std::hint::black_box;
use std::path::Path;
use std::time::{Duration, Instant};
use std::{fs, io};

pub use day::{DAYS, Day, ParseDayError, YEAR, data_dir, root_dir};
pub use report::{Report, format_duration};

/// When set, a puzzle binary prints [`Report`] lines instead of prose.
pub const MACHINE_OUTPUT_ENV: &str = "AOC_MACHINE_OUTPUT";

/// A `--bench` run repeats a part until it used this much time...
const BENCH_BUDGET: Duration = Duration::from_secs(1);
/// ...or ran this many times.
const BENCH_MAX_RUNS: u32 = 10_000;

/// Turns a puzzle file into a binary that runs `part_one` and `part_two` on
/// the day's input, and gives its tests `example(part)`,
/// `example_answer(part)` and `assert_answer(answer, expected)` helpers.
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
///     fn part_one_example() {
///         assert_answer(part_one(&example(1)), &example_answer(1));
///     }
/// }
/// ```
///
/// Parts may return anything that implements [`Answer`]: `()` or `None` while
/// unsolved, the answer itself once solved. `example(part)` loads the
/// example for that part: `data/examples/DD-P.txt` when the part has its own
/// example, else the shared `data/examples/DD.txt`. `example_answer(part)`
/// reads the `partP = …` line from the matching `.answers` file. Both are git-ignored, so no puzzle data ends up in
/// the source. Inputs and examples are passed without trailing newlines.
#[macro_export]
macro_rules! solution {
    ($day:literal) => {
        /// This puzzle's day. A day outside the event fails to compile.
        const DAY: $crate::Day = $crate::Day::new($day);

        fn main() {
            $crate::harness::run(DAY, part_one, part_two);
        }

        /// The example input for `part`: `data/examples/DD-P.txt`, else
        /// `data/examples/DD.txt`.
        #[cfg(test)]
        fn example(part: u8) -> String {
            $crate::harness::example(DAY, part)
        }

        /// The example answer for `part`: the `partP = …` line of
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
    };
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
pub fn run<A: Answer, B: Answer>(
    day: Day,
    part_one: impl Fn(&str) -> A,
    part_two: impl Fn(&str) -> B,
) {
    let path = day.input_path();
    let input = read_trimmed(&path).unwrap_or_else(|err| {
        eprintln!("Cannot read {}: {err}", path.display());
        eprintln!("Run `cargo aoc download {}` first.", day.get());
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
    print(measure(1, &input, part_one, bench));
    print(measure(2, &input, part_two, bench));
}

/// Loads the example input for `part` of `day`: `DD-P.txt` when the part has
/// its own example, else the shared `DD.txt`.
///
/// # Panics
///
/// When neither file can be read.
pub fn example(day: Day, part: u8) -> String {
    let path = day.example_path(own_example(day, part));
    read_trimmed(&path).unwrap_or_else(|err| panic!("cannot read {}: {err}", path.display()))
}

/// The example answer for `part` of `day`: the `partP = …` line of
/// `DD-P.answers` when `DD-P.txt` exists, else of `DD.answers`.
///
/// # Panics
///
/// When the file cannot be read or the answer is not filled in.
#[track_caller]
pub fn example_answer(day: Day, part: u8) -> String {
    let path = day.example_answers_path(own_example(day, part));
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(err) => panic!("cannot read {}: {err}", path.display()),
    };
    let key = format!("part{part}");
    let answer = text
        .lines()
        .filter_map(|line| line.split_once('='))
        .find(|(name, _)| name.trim() == key)
        .map(|(_, answer)| answer.trim())
        .filter(|answer| !answer.is_empty());
    let Some(answer) = answer else {
        panic!(
            "fill in `{key} = <answer>` in {} with the example answer from the puzzle",
            path.display()
        );
    };
    answer.to_owned()
}

/// Asserts that `answer` is `expected`, with a clear message when the part
/// returned no answer yet.
///
/// # Panics
///
/// When the answers differ or `answer` is `()` or `None`.
#[track_caller]
pub fn assert_answer(answer: &impl Answer, expected: &str) {
    match answer.to_answer() {
        Some(answer) => assert_eq!(answer, expected, "wrong answer"),
        None => panic!("no answer yet (part returned `()` or `None`), expected {expected}"),
    }
}

/// `Some(part)` when `DD-P.txt` exists, else `None` for the shared `DD.txt`.
fn own_example(day: Day, part: u8) -> Option<u8> {
    day.example_path(Some(part)).exists().then_some(part)
}

fn read_trimmed(path: &Path) -> io::Result<String> {
    let text = fs::read_to_string(path)?;
    Ok(text.trim_end_matches('\n').to_owned())
}

fn measure<A: Answer>(part: u8, input: &str, solve: impl Fn(&str) -> A, bench: bool) -> Report {
    let start = Instant::now();
    let answer = solve(black_box(input));
    let mut elapsed = start.elapsed();
    let answer = answer.to_answer();

    let mut runs = 1;
    if bench && answer.is_some() {
        // The run above was the warm-up; average the ones that follow.
        let mut total = Duration::ZERO;
        runs = 0;
        while runs < BENCH_MAX_RUNS && total < BENCH_BUDGET {
            let start = Instant::now();
            black_box(solve(black_box(input)));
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

    #[test]
    fn assert_answer_accepts_match() {
        assert_answer(&Some(42_usize), "42");
    }

    #[test]
    #[should_panic(expected = "wrong answer")]
    fn assert_answer_rejects_mismatch() {
        assert_answer(&41_usize, "42");
    }

    #[test]
    #[should_panic(expected = "no answer yet")]
    fn assert_answer_rejects_unsolved() {
        assert_answer(&(), "42");
    }
}
