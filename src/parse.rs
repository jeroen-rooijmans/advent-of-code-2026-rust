//! Pulling numbers, blocks and symbols out of puzzle text.
//!
//! Import [`ParseExt`] and call its methods on any `&str` or `String`:
//!
//! ```
//! use aoc::parse::ParseExt;
//!
//! let [x, y, dx, dy] = "pos=7,-2 vel=-1,5".ints_array::<i32, _>();
//! assert_eq!((x, y, dx, dy), (7, -2, -1, 5));
//!
//! let total: u32 = "10-20,30-40".uints::<u32>().sum();
//! assert_eq!(total, 100);
//! ```
//!
//! Numbers are found by scanning for runs of ASCII digits, so the shape of
//! the line does not matter: everything else separates them.
//!
//! Types written as one character, like a colour `r` or a direction `^`,
//! implement [`FromByte`] so [`ParseExt::symbols`] can read a whole text of them.

use std::any::type_name;
use std::fmt::Display;
use std::iter::FusedIterator;
use std::marker::PhantomData;
use std::str::FromStr;

/// A type whose values are each written as one ASCII character, like a colour
/// `r` or a direction `^`. Implement it to read text with
/// [`ParseExt::symbols`].
pub trait FromByte: Sized {
    /// The value `byte` stands for, or `None` when it stands for none.
    fn from_byte(byte: u8) -> Option<Self>;
}

/// Parsing helpers for puzzle text, implemented for `str`.
pub trait ParseExt {
    /// Every integer in the text, in order. A `-` directly before a digit is a
    /// minus sign.
    ///
    /// Note that `"3-5"` gives `3, -5`; use [`uints`](ParseExt::uints) for
    /// ranges.
    ///
    /// ```
    /// use aoc::parse::ParseExt;
    ///
    /// let found: Vec<i64> = "x=-3, y=12".ints().collect();
    /// assert_eq!(found, [-3, 12]);
    /// ```
    ///
    /// # Panics
    ///
    /// While iterating, when a number does not fit in `T`, or is negative
    /// and `T` is unsigned.
    fn ints<T: FromStr<Err: Display>>(&self) -> Ints<'_, T>;

    /// Every unsigned integer in the text, in order. A `-` is a separator,
    /// so ranges like `"3-5"` give `3, 5`.
    ///
    /// ```
    /// use aoc::parse::ParseExt;
    ///
    /// let found: Vec<usize> = "3-5,8-13".uints().collect();
    /// assert_eq!(found, [3, 5, 8, 13]);
    /// ```
    ///
    /// # Panics
    ///
    /// While iterating, when a number does not fit in `T`.
    fn uints<T: FromStr<Err: Display>>(&self) -> Ints<'_, T>;

    /// Exactly `N` integers, as found by [`ints`](ParseExt::ints). The length
    /// can be left to inference with `_`:
    ///
    /// ```
    /// use aoc::parse::ParseExt;
    ///
    /// let [x, y] = "at -4,9".ints_array::<i32, _>();
    /// assert_eq!((x, y), (-4, 9));
    /// ```
    ///
    /// # Panics
    ///
    /// When the text holds more or fewer than `N` numbers, or one does not
    /// fit in `T`.
    #[track_caller]
    fn ints_array<T: FromStr<Err: Display>, const N: usize>(&self) -> [T; N];

    /// Exactly `N` unsigned integers, as found by [`uints`](ParseExt::uints).
    ///
    /// ```
    /// use aoc::parse::ParseExt;
    ///
    /// let [start, end] = "40-73".uints_array::<u64, _>();
    /// assert_eq!((start, end), (40, 73));
    /// ```
    ///
    /// # Panics
    ///
    /// When the text holds more or fewer than `N` numbers, or one does not
    /// fit in `T`.
    #[track_caller]
    fn uints_array<T: FromStr<Err: Display>, const N: usize>(&self) -> [T; N];

    /// The value of every ASCII digit in the text, skipping everything else.
    ///
    /// ```
    /// use aoc::parse::ParseExt;
    ///
    /// let found: Vec<u32> = "a1b23".digits().collect();
    /// assert_eq!(found, [1, 2, 3]);
    /// ```
    fn digits<T: From<u8>>(&self) -> impl DoubleEndedIterator<Item = T>;

    /// The blocks of lines between blank lines.
    ///
    /// ```
    /// use aoc::parse::ParseExt;
    ///
    /// let found: Vec<&str> = "a\nb\n\nc".paragraphs().collect();
    /// assert_eq!(found, ["a\nb", "c"]);
    /// ```
    fn paragraphs(&self) -> impl Iterator<Item = &str>;

    /// Every byte of the text as a `T`, or `None` when any byte is not one,
    /// so a part returning `Option` can use `?`. Whitespace counts too.
    ///
    /// ```
    /// use aoc::parse::{FromByte, ParseExt};
    ///
    /// #[derive(Debug, PartialEq)]
    /// enum Cell {
    ///     Open,
    ///     Wall,
    /// }
    ///
    /// impl FromByte for Cell {
    ///     fn from_byte(byte: u8) -> Option<Self> {
    ///         match byte {
    ///             b'.' => Some(Self::Open),
    ///             b'#' => Some(Self::Wall),
    ///             _ => None,
    ///         }
    ///     }
    /// }
    ///
    /// assert_eq!("#.#".symbols(), Some(vec![Cell::Wall, Cell::Open, Cell::Wall]));
    /// assert_eq!("#?".symbols::<Cell>(), None);
    /// ```
    fn symbols<T: FromByte>(&self) -> Option<Vec<T>>;
}

impl ParseExt for str {
    fn ints<T: FromStr<Err: Display>>(&self) -> Ints<'_, T> {
        Ints::new(self, true)
    }

    fn uints<T: FromStr<Err: Display>>(&self) -> Ints<'_, T> {
        Ints::new(self, false)
    }

    #[track_caller]
    fn ints_array<T: FromStr<Err: Display>, const N: usize>(&self) -> [T; N] {
        array(self, true)
    }

    #[track_caller]
    fn uints_array<T: FromStr<Err: Display>, const N: usize>(&self) -> [T; N] {
        array(self, false)
    }

    fn digits<T: From<u8>>(&self) -> impl DoubleEndedIterator<Item = T> {
        self.bytes()
            .filter(u8::is_ascii_digit)
            .map(|byte| T::from(byte - b'0'))
    }

    fn paragraphs(&self) -> impl Iterator<Item = &str> {
        self.split("\n\n")
    }

    fn symbols<T: FromByte>(&self) -> Option<Vec<T>> {
        self.bytes().map(T::from_byte).collect()
    }
}

/// The numbers in a text, parsed as `T`. Created by [`ParseExt::ints`] and
/// [`ParseExt::uints`].
pub struct Ints<'a, T> {
    texts: NumberTexts<'a>,
    parsed: PhantomData<fn() -> T>,
}

impl<'a, T> Ints<'a, T> {
    fn new(text: &'a str, signed: bool) -> Self {
        Self {
            texts: NumberTexts { rest: text, signed },
            parsed: PhantomData,
        }
    }
}

impl<T: FromStr<Err: Display>> Iterator for Ints<'_, T> {
    type Item = T;

    fn next(&mut self) -> Option<T> {
        self.texts.next().map(parse)
    }
}

impl<T: FromStr<Err: Display>> FusedIterator for Ints<'_, T> {}

/// The text of each number: a run of ASCII digits, with the `-` before it
/// when `signed`.
struct NumberTexts<'a> {
    rest: &'a str,
    signed: bool,
}

impl<'a> Iterator for NumberTexts<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<&'a str> {
        let bytes = self.rest.as_bytes();
        let Some(start) = bytes.iter().position(u8::is_ascii_digit) else {
            self.rest = "";
            return None;
        };
        let end = bytes[start..]
            .iter()
            .position(|byte| !byte.is_ascii_digit())
            .map_or(bytes.len(), |len| start + len);
        let start = if self.signed && start > 0 && bytes[start - 1] == b'-' {
            start - 1
        } else {
            start
        };
        // Both ends sit next to ASCII bytes, so they are char boundaries.
        let text = &self.rest[start..end];
        self.rest = &self.rest[end..];
        Some(text)
    }
}

impl FusedIterator for NumberTexts<'_> {}

#[track_caller]
fn array<T: FromStr<Err: Display>, const N: usize>(text: &str, signed: bool) -> [T; N] {
    let mut texts = NumberTexts { rest: text, signed };
    let numbers: [&str; N] = std::array::from_fn(|_| texts.next().unwrap_or_default());
    // Number texts are never empty, so empty slots mean too few numbers.
    let found = numbers.iter().filter(|number| !number.is_empty()).count() + texts.count();
    assert!(
        found == N,
        "expected {N} numbers, found {found} in {text:?}"
    );
    numbers.map(parse)
}

#[track_caller]
fn parse<T: FromStr<Err: Display>>(text: &str) -> T {
    match text.parse() {
        Ok(number) => number,
        Err(err) => panic!("cannot parse {text:?} as {}: {err}", type_name::<T>()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ints_find_signed_numbers_in_any_text() {
        let found: Vec<i64> = "x=-3, y=12; z=+7 and -0".ints().collect();
        assert_eq!(found, [-3, 12, 7, 0]);
    }

    #[test]
    fn ints_read_dash_before_digit_as_sign() {
        assert_eq!("3-5".ints::<i32>().collect::<Vec<_>>(), [3, -5]);
        assert_eq!("--7".ints::<i32>().collect::<Vec<_>>(), [-7]);
        assert_eq!("a - 2".ints::<i32>().collect::<Vec<_>>(), [2]);
    }

    #[test]
    fn uints_treat_dash_as_separator() {
        let found: Vec<u32> = "3-5,10-12".uints().collect();
        assert_eq!(found, [3, 5, 10, 12]);
        assert_eq!("-4".uints::<usize>().collect::<Vec<_>>(), [4]);
    }

    #[test]
    fn no_numbers_found() {
        assert_eq!("".ints::<i32>().next(), None);
        assert_eq!("no digits - here".ints::<i32>().next(), None);
        assert_eq!("".paragraphs().collect::<Vec<_>>(), [""]);
    }

    #[test]
    fn ints_span_lines_and_non_ascii_text() {
        let found: Vec<u64> = "ä1\n22é\n€333".uints().collect();
        assert_eq!(found, [1, 22, 333]);
    }

    #[test]
    fn ints_fuse() {
        let mut ints = "1".ints::<u8>();
        assert_eq!(ints.next(), Some(1));
        assert_eq!(ints.next(), None);
        assert_eq!(ints.next(), None);
    }

    #[test]
    #[should_panic(expected = "cannot parse \"300\" as u8")]
    fn ints_panic_on_overflow() {
        "300".ints::<u8>().for_each(drop);
    }

    #[test]
    #[should_panic(expected = "cannot parse \"-5\" as u32")]
    fn ints_panic_on_negative_unsigned() {
        "3-5".ints::<u32>().for_each(drop);
    }

    #[test]
    fn arrays_destructure() {
        let [x, y, dx, dy] = "pos=7,-2 vel=-1,5".ints_array::<i32, _>();
        assert_eq!([x, y, dx, dy], [7, -2, -1, 5]);
        let [start, end] = "40-73".uints_array::<u64, _>();
        assert_eq!((start, end), (40, 73));
        let []: [u8; 0] = "none".uints_array();
    }

    #[test]
    #[should_panic(expected = "expected 3 numbers, found 2 in \"1 2\"")]
    fn arrays_panic_on_too_few() {
        let _: [i32; 3] = "1 2".ints_array();
    }

    #[test]
    #[should_panic(expected = "expected 2 numbers, found 4 in \"1 2 3 4\"")]
    fn arrays_panic_on_too_many() {
        let _: [i32; 2] = "1 2 3 4".ints_array();
    }

    #[test]
    fn digits_skip_other_characters() {
        assert_eq!("a1b23\n4".digits::<u8>().collect::<Vec<_>>(), [1, 2, 3, 4]);
        assert_eq!("907".digits::<usize>().rev().collect::<Vec<_>>(), [7, 0, 9]);
    }

    /// Made-up symbols: `<` and `>`.
    #[derive(Debug, PartialEq)]
    enum Turn {
        Left,
        Right,
    }

    impl FromByte for Turn {
        fn from_byte(byte: u8) -> Option<Self> {
            match byte {
                b'<' => Some(Self::Left),
                b'>' => Some(Self::Right),
                _ => None,
            }
        }
    }

    #[test]
    fn symbols_need_every_byte_to_parse() {
        assert_eq!(
            "<>>".symbols(),
            Some(vec![Turn::Left, Turn::Right, Turn::Right])
        );
        assert_eq!("".symbols::<Turn>(), Some(vec![]));
        assert_eq!("<x>".symbols::<Turn>(), None);
        assert_eq!("<\n>".symbols::<Turn>(), None);
    }

    #[test]
    fn paragraphs_split_on_blank_lines() {
        let found: Vec<_> = "a\nb\n\nc\n\nd\ne".paragraphs().collect();
        assert_eq!(found, ["a\nb", "c", "d\ne"]);
        assert_eq!("one\ntwo".paragraphs().collect::<Vec<_>>(), ["one\ntwo"]);
    }
}
