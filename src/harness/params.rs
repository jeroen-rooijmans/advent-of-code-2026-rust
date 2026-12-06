//! Values a puzzle states besides its input, such as a grid size or a step
//! count, that differ between the examples and the real input.
//!
//! They live in git-ignored `.params` files next to the text they belong to:
//! `data/inputs/DD.params` for the real input, and `data/examples/DD.params`
//! (or `DD-P.params`) for the examples. Each line reads `name = value`; lines
//! without `=` are ignored. In an example file a bare `name` holds for every
//! example, and `name-exampleN` for example N only, taking precedence.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// The parameters for one input. A part that needs them takes them as its
/// second argument: `fn part_two(input: &str, params: &Params)`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Params {
    values: BTreeMap<String, String>,
    /// The file the values come from, named when one is missing.
    source: PathBuf,
}

impl Params {
    /// The value of `name`, without surrounding whitespace. Parse it with
    /// [`ParseExt`](crate::parse::ParseExt), like
    /// `params.get("size").uints_array::<usize, 2>()`.
    ///
    /// # Panics
    ///
    /// When the file has no value for `name`.
    #[track_caller]
    pub fn get(&self, name: &str) -> &str {
        match self.values.get(name) {
            Some(value) => value,
            None => panic!(
                "missing parameter: add `{name} = …` to {}",
                self.source.display()
            ),
        }
    }
}

/// The parameters for the real input, from `path`; none when the file does
/// not exist.
pub(super) fn read_input(path: &Path) -> Result<Params, String> {
    let text = read_optional(path)?;
    let mut values = BTreeMap::new();
    for (name, value) in entries(&text) {
        if values.insert(name.to_owned(), value.to_owned()).is_some() {
            return Err(format!("{}: two values for `{name}`", path.display()));
        }
    }
    Ok(Params {
        values,
        source: path.to_owned(),
    })
}

/// The parameters for each of an example file's `count` examples, from
/// `path`; none when the file does not exist.
pub(super) fn read_examples(path: &Path, count: usize) -> Result<Vec<Params>, String> {
    let text = read_optional(path)?;
    let values =
        parse_examples(&text, count).map_err(|err| format!("{}: {err}", path.display()))?;
    Ok(values
        .into_iter()
        .map(|values| Params {
            values,
            source: path.to_owned(),
        })
        .collect())
}

fn read_optional(path: &Path) -> Result<String, String> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(text),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(String::new()),
        Err(err) => Err(format!("cannot read {}: {err}", path.display())),
    }
}

/// The trimmed `(key, value)` of every line with a `=`.
fn entries(text: &str) -> impl Iterator<Item = (&str, &str)> {
    text.lines()
        .filter_map(|line| line.split_once('='))
        .map(|(key, value)| (key.trim(), value.trim()))
}

/// The values for each of `count` examples: bare names hold for all of them,
/// `name-exampleN` for example N only.
fn parse_examples(text: &str, count: usize) -> Result<Vec<BTreeMap<String, String>>, String> {
    let mut shared = BTreeMap::new();
    let mut own = vec![BTreeMap::new(); count];
    for (key, value) in entries(text) {
        let (values, name) = match example_key(key) {
            Some((name, number)) => {
                if !(1..=count).contains(&number) {
                    return Err(format!(
                        "`{key}` is for example {number}, but the example file has {count}"
                    ));
                }
                (&mut own[number - 1], name)
            }
            None => (&mut shared, key),
        };
        if values.insert(name.to_owned(), value.to_owned()).is_some() {
            return Err(format!("two values for `{key}`"));
        }
    }
    for values in &mut own {
        for (name, value) in &shared {
            values.entry(name.clone()).or_insert_with(|| value.clone());
        }
    }
    Ok(own)
}

/// `(name, example)` for `name-exampleN`.
fn example_key(key: &str) -> Option<(&str, usize)> {
    let (name, number) = key.rsplit_once("-example")?;
    Some((name, number.parse().ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn made_up(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|&(name, value)| (name.to_owned(), value.to_owned()))
            .collect()
    }

    #[test]
    fn bare_names_hold_for_every_example() {
        let text = "size = 7\nsteps = 3\nsteps-example2 = 9\nnot a value\n";
        let values = parse_examples(text, 2).unwrap();
        assert_eq!(values[0], made_up(&[("size", "7"), ("steps", "3")]));
        assert_eq!(values[1], made_up(&[("size", "7"), ("steps", "9")]));
    }

    #[test]
    fn malformed_example_params() {
        let too_far = parse_examples("size-example3 = 1", 2).unwrap_err();
        assert!(too_far.contains("example file has 2"));
        assert!(parse_examples("size = 1\nsize = 2", 1).is_err());
        assert!(parse_examples("size-example1 = 1\nsize-example1 = 2", 1).is_err());
        assert_eq!(example_key("size-exampleX"), None);
    }

    #[test]
    fn missing_file_holds_no_params() {
        let path = Path::new("/no/such/dir/01.params");
        assert_eq!(read_input(path).unwrap().values, BTreeMap::new());
        assert_eq!(read_examples(path, 2).unwrap().len(), 2);
    }

    #[test]
    fn get_trimmed_value() {
        let params = Params {
            values: made_up(&[("start", "3,4")]),
            source: PathBuf::from("01.params"),
        };
        assert_eq!(params.get("start"), "3,4");
    }

    #[test]
    #[should_panic(expected = "missing parameter: add `size = …` to 01.params")]
    fn get_names_the_file_to_fill_in() {
        let params = Params {
            values: BTreeMap::new(),
            source: PathBuf::from("01.params"),
        };
        params.get("size");
    }
}
