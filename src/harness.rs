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
/// the day's input, and gives its tests `example(n)` and
/// `example_answer(n, part)` helpers.
///
/// ```ignore
/// aoc::solution!(3);
///
/// fn part_one(input: &str) -> Option<u64> { … }
/// fn part_two(input: &str) -> Option<u64> { … }
/// ```
///
/// Parts may return anything that implements [`Answer`]. `example(n)` loads
/// `data/examples/DD-n.txt`, or `data/examples/DD.txt` when that file does not
/// exist. `example_answer(n, part)` reads the expected answer from the
/// matching `.answers` file. Both are git-ignored, so no puzzle data ends up in
/// the source. Inputs and examples are passed without trailing newlines.
#[macro_export]
macro_rules! solution {
    ($day:literal) => {
        /// This puzzle's day. A day outside the event fails to compile.
        const DAY: $crate::Day = $crate::Day::new($day);

        fn main() {
            $crate::harness::run(DAY, part_one, part_two);
        }

        /// Loads example `n`: `data/examples/DD-n.txt`, else `data/examples/DD.txt`.
        #[cfg(test)]
        fn example(n: u8) -> String {
            $crate::harness::example(DAY, n)
        }

        /// The expected answer to `part` for example `n`, from
        /// `data/examples/DD-n.answers`, else `data/examples/DD.answers`.
        #[cfg(test)]
        #[track_caller]
        fn example_answer(n: u8, part: u8) -> String {
            $crate::harness::example_answer(DAY, n, part)
        }
    };
}

/// A value a puzzle part can return. `()` and `None` mean "not solved yet".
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

/// Loads example `n` for `day`: `DD-n.txt`, falling back to `DD.txt`.
///
/// # Panics
///
/// When neither file can be read.
pub fn example(day: Day, n: u8) -> String {
    let path = day.example_path(example_number(day, n));
    read_trimmed(&path).unwrap_or_else(|err| panic!("cannot read {}: {err}", path.display()))
}

/// The expected answer to `part` for example `n` of `day`: the `partP = …`
/// line of `DD-n.answers` when `DD-n.txt` exists, else of `DD.answers`.
///
/// # Panics
///
/// When the file cannot be read or the answer is not filled in.
#[track_caller]
pub fn example_answer(day: Day, n: u8, part: u8) -> String {
    let path = day.example_answers_path(example_number(day, n));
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

/// `Some(n)` when `DD-n.txt` exists, else `None` for the shared `DD.txt`.
fn example_number(day: Day, n: u8) -> Option<u8> {
    day.example_path(Some(n)).exists().then_some(n)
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
}
