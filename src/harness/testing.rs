//! Test helpers: example inputs and their expected answers from
//! `data/examples/` (git-ignored), and assertions against them.
//!
//! A part's examples live in `DD.txt`, or in `DD-P.txt` when the part has its
//! own. One file can hold several examples, separated by a line that reads
//! exactly `--- example ---`. The matching `.answers` file has a
//! `partP-exampleN = …` line per answer; a bare `partP = …` is example 1.
//! Parameters for the examples come from the `.params` file next to the
//! example file, as described in [`params`](super::params).

use std::collections::BTreeMap;
use std::fs;
use std::mem;

use super::{Answer, Day, Params, Part, params, read_trimmed};

/// The line between two examples in an example file.
const EXAMPLE_SEPARATOR: &str = "--- example ---";

/// One example of a day, with the expected answer for one part.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Example {
    /// The example's position in its file, starting at 1.
    pub number: usize,
    /// The example input, without leading or trailing newlines.
    pub input: String,
    /// The example's values from the `.params` file next to the example file.
    pub params: Params,
    /// The expected answer for the requested part.
    pub answer: String,
}

/// Loads the first example input for `part` of `day`, from `DD-P.txt` when the
/// part has its own examples, else from the shared `DD.txt`.
///
/// # Panics
///
/// When neither file can be read.
pub fn example(day: Day, part: u8) -> String {
    inputs(day, part).swap_remove(0)
}

/// The answer to the first example for `part` of `day`: the `partP = …` or
/// `partP-example1 = …` line of `DD-P.answers` when `DD-P.txt` exists, else of
/// `DD.answers`.
///
/// # Panics
///
/// When a file cannot be read or is malformed, or the answer is not filled in.
#[track_caller]
pub fn example_answer(day: Day, part: u8) -> String {
    let count = inputs(day, part).len();
    let Some(answer) = answers(day, part, count).remove(&1) else {
        panic!(
            "fill in `part{part} = <answer>` in {} with the example answer from the puzzle",
            day.example_answers_path(own_example(day, part)).display()
        );
    };
    answer
}

/// Every example for `part` of `day` with a filled-in answer, in file order.
///
/// # Panics
///
/// When a file cannot be read or is malformed, or no example has an answer
/// for `part`.
#[track_caller]
pub fn examples(day: Day, part: u8) -> Vec<Example> {
    let mut inputs = inputs(day, part);
    let answers = answers(day, part, inputs.len());
    let mut params = example_params(day, part, inputs.len());
    assert!(
        !answers.is_empty(),
        "no example has an answer for part {part}: fill in `part{part} = <answer>` or \
         `part{part}-exampleN = <answer>` in {}",
        day.example_answers_path(own_example(day, part)).display()
    );
    answers
        .into_iter()
        .map(|(number, answer)| Example {
            number,
            input: mem::take(&mut inputs[number - 1]),
            params: mem::take(&mut params[number - 1]),
            answer,
        })
        .collect()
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

/// Asserts that `solve` gives the expected answer on every example for `part`
/// of `day`. Reports every failing example, not just the first.
///
/// # Panics
///
/// When an example fails, or when [`examples`] panics.
#[track_caller]
pub fn assert_examples<M>(day: Day, part: u8, solve: &impl Part<M>) {
    let examples = examples(day, part);
    let failures: Vec<String> = examples
        .iter()
        .filter_map(|example| check(example, &solve.solve(&example.input, &example.params)))
        .collect();
    assert!(
        failures.is_empty(),
        "{} of {} examples failed for part {part}:\n{}",
        failures.len(),
        examples.len(),
        failures.join("\n")
    );
}

/// `None` when `answer` matches `example`, else a line describing the failure.
fn check(example: &Example, answer: &impl Answer) -> Option<String> {
    let Example {
        number,
        answer: expected,
        ..
    } = example;
    match answer.to_answer() {
        Some(answer) if answer == *expected => None,
        Some(answer) => Some(format!(
            "  example {number}: wrong answer {answer}, expected {expected}"
        )),
        None => Some(format!(
            "  example {number}: no answer yet (part returned `()` or `None`), expected {expected}"
        )),
    }
}

/// `Some(part)` when `DD-P.txt` exists, else `None` for the shared `DD.txt`.
fn own_example(day: Day, part: u8) -> Option<u8> {
    day.example_path(Some(part)).exists().then_some(part)
}

/// The example inputs for `part`, in file order; always at least one.
fn inputs(day: Day, part: u8) -> Vec<String> {
    let path = day.example_path(own_example(day, part));
    let text =
        read_trimmed(&path).unwrap_or_else(|err| panic!("cannot read {}: {err}", path.display()));
    split_examples(&text)
}

/// The answers for `part` in the `.answers` file next to the example file,
/// keyed by example number.
#[track_caller]
fn answers(day: Day, part: u8, count: usize) -> BTreeMap<usize, String> {
    let path = day.example_answers_path(own_example(day, part));
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(err) => panic!("cannot read {}: {err}", path.display()),
    };
    match parse_answers(&text, part, count) {
        Ok(answers) => answers,
        Err(err) => panic!("{}: {err}", path.display()),
    }
}

/// The parameters for each of the `count` examples for `part`, from the
/// `.params` file next to the example file; none when it does not exist.
#[track_caller]
fn example_params(day: Day, part: u8, count: usize) -> Vec<Params> {
    let path = day.example_params_path(own_example(day, part));
    match params::read_examples(&path, count) {
        Ok(params) => params,
        Err(err) => panic!("{err}"),
    }
}

/// Splits an example file at separator lines and trims blank lines around
/// each example.
fn split_examples(text: &str) -> Vec<String> {
    let mut examples = vec![String::new()];
    for line in text.lines() {
        if line.trim_end() == EXAMPLE_SEPARATOR {
            examples.push(String::new());
        } else if let Some(example) = examples.last_mut() {
            example.push_str(line);
            example.push('\n');
        }
    }
    examples
        .iter()
        .map(|example| example.trim_matches('\n').to_owned())
        .collect()
}

/// The filled-in answers for `part` in an `.answers` file's text, keyed by
/// example number, checked against the file's `count` examples.
fn parse_answers(text: &str, part: u8, count: usize) -> Result<BTreeMap<usize, String>, String> {
    let mut answers = BTreeMap::new();
    for (key, answer) in text.lines().filter_map(|line| line.split_once('=')) {
        let (key, answer) = (key.trim(), answer.trim());
        let (key_part, number) = parse_key(key)
            .ok_or_else(|| format!("unknown key `{key}`, expected `partP` or `partP-exampleN`"))?;
        if !(1..=count).contains(&number) {
            return Err(format!(
                "`{key}` is for example {number}, but the example file has {count}; \
                 separate examples with a `{EXAMPLE_SEPARATOR}` line"
            ));
        }
        if key_part == part
            && !answer.is_empty()
            && answers.insert(number, answer.to_owned()).is_some()
        {
            return Err(format!("two answers for part {part} example {number}"));
        }
    }
    Ok(answers)
}

/// `(part, example)` for `partP` (example 1) or `partP-exampleN`.
fn parse_key(key: &str) -> Option<(u8, usize)> {
    let rest = key.strip_prefix("part")?;
    let (part, number) = match rest.split_once("-example") {
        Some((part, number)) => (part, number.parse().ok()?),
        None => (rest, 1),
    };
    Some((part.parse().ok()?, number))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_at_separator_lines() {
        assert_eq!(split_examples("a\nb"), ["a\nb"]);
        assert_eq!(
            split_examples("a\n\n--- example ---\n\n  b\nc\n--- example --- \nd"),
            ["a", "  b\nc", "d"]
        );
    }

    #[test]
    fn keys() {
        assert_eq!(parse_key("part1"), Some((1, 1)));
        assert_eq!(parse_key("part2-example3"), Some((2, 3)));
        assert_eq!(parse_key("part1-exmple2"), None);
        assert_eq!(parse_key("param.size"), None);
    }

    #[test]
    fn answers_for_one_part() {
        let text = "part1 = 4\npart1-example2 = 7\npart2 =\npart2-example2 = 9\n";
        let part1 = parse_answers(text, 1, 2).unwrap();
        assert_eq!(part1, BTreeMap::from([(1, "4".into()), (2, "7".into())]));
        let part2 = parse_answers(text, 2, 2).unwrap();
        assert_eq!(part2, BTreeMap::from([(2, "9".into())]));
    }

    #[test]
    fn malformed_answers() {
        let missing_separator = parse_answers("part1-example3 = 1", 1, 2).unwrap_err();
        assert!(missing_separator.contains("example file has 2"));
        assert!(parse_answers("part1 = 1\npart1-example1 = 2", 1, 1).is_err());
        assert!(parse_answers("answer = 1", 1, 1).is_err());
    }

    fn made_up(number: usize, answer: &str) -> Example {
        Example {
            number,
            input: String::new(),
            params: Params::default(),
            answer: answer.to_owned(),
        }
    }

    #[test]
    fn check_describes_failures() {
        assert_eq!(check(&made_up(1, "42"), &42_usize), None);
        let wrong = check(&made_up(2, "42"), &41_usize).unwrap();
        assert!(wrong.contains("example 2: wrong answer 41, expected 42"));
        let missing = check(&made_up(1, "42"), &()).unwrap();
        assert!(missing.contains("no answer yet"));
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
