use std::fmt;
use std::path::{Path, PathBuf};
use std::str::FromStr;

/// The event year.
pub const YEAR: u16 = 2026;

/// Number of puzzles in the event. Assumed to be 12, like in 2025.
pub const DAYS: u8 = 12;

/// The repository root.
pub fn root_dir() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// Where inputs, examples, puzzle texts and progress live.
pub fn data_dir() -> PathBuf {
    root_dir().join("data")
}

/// A puzzle day within `1..=DAYS`. Displays zero-padded, like `03`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Day(u8);

impl Day {
    /// # Panics
    ///
    /// When `day` is outside `1..=DAYS`; in a `const` this fails to compile.
    pub const fn new(day: u8) -> Self {
        assert!(1 <= day && day <= DAYS, "day is outside the event");
        Self(day)
    }

    pub const fn try_new(day: u8) -> Option<Self> {
        if 1 <= day && day <= DAYS {
            Some(Self(day))
        } else {
            None
        }
    }

    pub const fn get(self) -> u8 {
        self.0
    }

    pub fn all() -> impl Iterator<Item = Self> {
        (1..=DAYS).map(Self)
    }

    pub const fn next(self) -> Option<Self> {
        Self::try_new(self.0 + 1)
    }

    pub fn url(self) -> String {
        format!("https://adventofcode.com/{YEAR}/day/{}", self.0)
    }

    /// `src/bin/DD.rs`
    pub fn solution_path(self) -> PathBuf {
        root_dir().join(format!("src/bin/{self}.rs"))
    }

    /// `data/inputs/DD.txt` (not committed)
    pub fn input_path(self) -> PathBuf {
        data_dir().join(format!("inputs/{self}.txt"))
    }

    /// `data/examples/DD.txt`, or `data/examples/DD-P.txt` for a part with its
    /// own example, `Some(P)` (not committed)
    pub fn example_path(self, part: Option<u8>) -> PathBuf {
        match part {
            Some(part) => data_dir().join(format!("examples/{self}-{part}.txt")),
            None => data_dir().join(format!("examples/{self}.txt")),
        }
    }

    /// Values the real input needs besides its text: `data/inputs/DD.params`
    /// (not committed)
    pub fn input_params_path(self) -> PathBuf {
        self.input_path().with_extension("params")
    }

    /// Expected answers for [`example_path`](Self::example_path):
    /// `data/examples/DD.answers`, or `data/examples/DD-P.answers` (not committed)
    pub fn example_answers_path(self, part: Option<u8>) -> PathBuf {
        self.example_path(part).with_extension("answers")
    }

    /// Values the examples in [`example_path`](Self::example_path) need
    /// besides their text: `data/examples/DD.params`, or
    /// `data/examples/DD-P.params` (not committed)
    pub fn example_params_path(self, part: Option<u8>) -> PathBuf {
        self.example_path(part).with_extension("params")
    }

    /// `data/puzzles/DD.md` (not committed)
    pub fn puzzle_path(self) -> PathBuf {
        data_dir().join(format!("puzzles/{self}.md"))
    }

    /// `data/progress/DD.toml`: title, solved parts, runtimes; no answers
    pub fn progress_path(self) -> PathBuf {
        data_dir().join(format!("progress/{self}.toml"))
    }

    /// `data/answers/DD.toml`: accepted and rejected answers (not committed)
    pub fn answers_path(self) -> PathBuf {
        data_dir().join(format!("answers/{self}.toml"))
    }
}

impl fmt::Display for Day {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:02}", self.0)
    }
}

/// Error for text that is not a day within the event.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParseDayError(String);

impl fmt::Display for ParseDayError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "expected a day from 1 to {DAYS}, got `{}`", self.0)
    }
}

impl std::error::Error for ParseDayError {}

impl FromStr for Day {
    type Err = ParseDayError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.trim()
            .parse()
            .ok()
            .and_then(Self::try_new)
            .ok_or_else(|| ParseDayError(s.to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_and_display() {
        assert_eq!("3".parse(), Ok(Day::new(3)));
        assert_eq!("03".parse(), Ok(Day::new(3)));
        assert!("0".parse::<Day>().is_err());
        assert!(format!("{}", DAYS + 1).parse::<Day>().is_err());
        assert_eq!(Day::new(3).to_string(), "03");
        assert_eq!(Day::new(DAYS).next(), None);
    }
}
