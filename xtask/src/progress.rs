//! Per-day progress, split over two files so that no answer is ever committed:
//!
//! - `data/progress/DD.toml` (committed): the puzzle title, which parts are
//!   solved and benchmarked runtimes, so the README table can be rebuilt on any
//!   machine.
//! - `data/answers/DD.toml` (git-ignored): accepted and rejected answers.
//!   `cargo aoc download` restores the accepted ones from the puzzle page.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use anyhow::{Context, Result};
use aoc::Day;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Progress {
    pub title: Option<String>,
    pub part1: Part,
    pub part2: Part,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Part {
    /// Recorded as solved in `data/progress/`; see [`Part::is_solved`].
    pub solved: bool,
    /// Mean runtime of the latest `--bench` run.
    pub bench_nanos: Option<u64>,
    /// The accepted answer.
    pub answer: Option<String>,
    /// Rejected answers, by the hint that came with them.
    pub too_low: Vec<String>,
    pub too_high: Vec<String>,
    pub wrong: Vec<String>,
}

/// How an answer compares to what is known about a part.
#[derive(Debug, PartialEq, Eq)]
pub enum Check {
    Correct,
    Wrong(String),
    Unknown,
}

/// `data/progress/DD.toml`. It is committed, so it must never hold an answer.
#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
struct Public {
    #[serde(skip_serializing_if = "is_default")]
    title: Option<String>,
    #[serde(skip_serializing_if = "is_default")]
    part1: PublicPart,
    #[serde(skip_serializing_if = "is_default")]
    part2: PublicPart,
}

#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
struct PublicPart {
    #[serde(skip_serializing_if = "is_default")]
    solved: bool,
    #[serde(skip_serializing_if = "is_default")]
    bench_nanos: Option<u64>,
}

/// `data/answers/DD.toml`, git-ignored.
#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
struct Private {
    #[serde(skip_serializing_if = "is_default")]
    part1: Answers,
    #[serde(skip_serializing_if = "is_default")]
    part2: Answers,
}

#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
struct Answers {
    #[serde(skip_serializing_if = "is_default")]
    answer: Option<String>,
    #[serde(skip_serializing_if = "is_default")]
    too_low: Vec<String>,
    #[serde(skip_serializing_if = "is_default")]
    too_high: Vec<String>,
    #[serde(skip_serializing_if = "is_default")]
    wrong: Vec<String>,
}

impl Progress {
    pub fn load(day: Day) -> Result<Self> {
        let public = read(&day.progress_path())?;
        let private = read(&day.answers_path())?;
        Ok(Self::join(public, private))
    }

    pub fn save(&self, day: Day) -> Result<()> {
        let (public, private) = self.split();
        write(&day.progress_path(), &public)?;
        write(&day.answers_path(), &private)
    }

    fn join(public: Public, private: Private) -> Self {
        let part = |public: PublicPart, private: Answers| Part {
            solved: public.solved,
            bench_nanos: public.bench_nanos,
            answer: private.answer,
            too_low: private.too_low,
            too_high: private.too_high,
            wrong: private.wrong,
        };
        Self {
            title: public.title,
            part1: part(public.part1, private.part1),
            part2: part(public.part2, private.part2),
        }
    }

    fn split(&self) -> (Public, Private) {
        let public = |part: &Part| PublicPart {
            solved: part.is_solved(),
            bench_nanos: part.bench_nanos,
        };
        let private = |part: &Part| Answers {
            answer: part.answer.clone(),
            too_low: part.too_low.clone(),
            too_high: part.too_high.clone(),
            wrong: part.wrong.clone(),
        };
        (
            Public {
                title: self.title.clone(),
                part1: public(&self.part1),
                part2: public(&self.part2),
            },
            Private {
                part1: private(&self.part1),
                part2: private(&self.part2),
            },
        )
    }

    pub fn part(&self, part: u8) -> &Part {
        if part == 1 { &self.part1 } else { &self.part2 }
    }

    pub fn part_mut(&mut self, part: u8) -> &mut Part {
        if part == 1 {
            &mut self.part1
        } else {
            &mut self.part2
        }
    }

    pub fn stars(&self) -> usize {
        [&self.part1, &self.part2]
            .into_iter()
            .filter(|part| part.is_solved())
            .count()
    }
}

fn is_default<T: Default + PartialEq>(value: &T) -> bool {
    *value == T::default()
}

fn read<T: DeserializeOwned + Default>(path: &Path) -> Result<T> {
    match fs::read_to_string(path) {
        Ok(text) => {
            toml::from_str(&text).with_context(|| format!("Cannot parse {}", path.display()))
        }
        Err(err) if err.kind() == ErrorKind::NotFound => Ok(T::default()),
        Err(err) => Err(err).with_context(|| format!("Cannot read {}", path.display())),
    }
}

/// Writes `value`, but does not create a file just to leave it empty.
fn write<T: Serialize + Default + PartialEq>(path: &Path, value: &T) -> Result<()> {
    if is_default(value) && !path.exists() {
        return Ok(());
    }
    fs::create_dir_all(path.parent().expect("progress files live in a directory"))?;
    fs::write(path, toml::to_string(value)?)
        .with_context(|| format!("Cannot write {}", path.display()))
}

impl Part {
    /// Solved here (an accepted answer is known) or on another machine.
    pub fn is_solved(&self) -> bool {
        self.solved || self.answer.is_some()
    }

    pub fn check(&self, answer: &str) -> Check {
        if let Some(accepted) = &self.answer {
            return if accepted == answer {
                Check::Correct
            } else {
                Check::Wrong(format!("expected {accepted}"))
            };
        }
        let rejected = [&self.too_low, &self.too_high, &self.wrong];
        if rejected.into_iter().flatten().any(|wrong| wrong == answer) {
            return Check::Wrong("rejected before".to_owned());
        }
        let Ok(answer) = answer.parse::<i128>() else {
            return Check::Unknown;
        };
        let numbers = |answers: &[String]| -> Vec<i128> {
            answers.iter().filter_map(|a| a.parse().ok()).collect()
        };
        if let Some(low) = numbers(&self.too_low).into_iter().max()
            && answer <= low
        {
            return Check::Wrong(format!("too low, like {low}"));
        }
        if let Some(high) = numbers(&self.too_high).into_iter().min()
            && answer >= high
        {
            return Check::Wrong(format!("too high, like {high}"));
        }
        Check::Unknown
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_answers() {
        let part = Part {
            too_low: vec!["100".into()],
            too_high: vec!["500".into(), "900".into()],
            wrong: vec!["abc".into(), "250".into()],
            ..Part::default()
        };
        assert_eq!(part.check("300"), Check::Unknown);
        assert_eq!(part.check("250"), Check::Wrong("rejected before".into()));
        assert_eq!(part.check("abc"), Check::Wrong("rejected before".into()));
        assert_eq!(part.check("50"), Check::Wrong("too low, like 100".into()));
        assert_eq!(part.check("600"), Check::Wrong("too high, like 500".into()));

        let solved = Part {
            answer: Some("300".into()),
            ..part
        };
        assert_eq!(solved.check("300"), Check::Correct);
        assert_eq!(solved.check("301"), Check::Wrong("expected 300".into()));
    }

    #[test]
    fn answers_stay_out_of_the_committed_file() {
        let progress = Progress {
            title: Some("Snow & Ice".into()),
            part1: Part {
                solved: true,
                bench_nanos: Some(1234),
                answer: Some("424242".into()),
                too_low: vec!["99".into()],
                ..Part::default()
            },
            part2: Part::default(),
        };
        let (public, private) = progress.split();
        let public_text = toml::to_string(&public).unwrap();
        let private_text = toml::to_string(&private).unwrap();
        assert_eq!(
            public_text,
            "title = \"Snow & Ice\"\n\n[part1]\nsolved = true\nbench_nanos = 1234\n"
        );
        assert!(private_text.contains("424242") && private_text.contains("99"));

        let public = toml::from_str(&public_text).unwrap();
        let private = toml::from_str(&private_text).unwrap();
        assert_eq!(Progress::join(public, private), progress);
        assert_eq!(toml::from_str::<Public>("").unwrap(), Public::default());
    }

    #[test]
    fn solved_without_known_answers() {
        let public = toml::from_str("[part2]\nsolved = true").unwrap();
        let progress = Progress::join(public, Private::default());
        assert_eq!(progress.stars(), 1);
        assert_eq!(progress.part2.check("1"), Check::Unknown);
    }
}
