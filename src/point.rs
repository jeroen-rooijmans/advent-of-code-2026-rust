//! Positions and steps on a grid: [`Point`].
//!
//! The y axis points down, like rows of text, so [`Point::UP`] is `(0, -1)`:
//!
//! ```
//! use aoc::point::Point;
//!
//! let p = Point::new(2, 3) + Point::RIGHT * 2;
//! assert_eq!(p, Point::new(4, 3));
//! assert_eq!(Point::UP.rotate_cw(), Point::RIGHT);
//! assert_eq!(p.manhattan(Point::new(1, 1)), 5);
//! ```

use std::cmp::Ordering;
use std::fmt;
use std::ops::{Add, AddAssign, Mul, Neg, Sub, SubAssign};

/// A position, or a step between positions. `x` grows to the right and `y`
/// grows down.
///
/// Points sort in reading order: by `y` first, then by `x`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

impl Point {
    /// `(0, 0)`.
    pub const ORIGIN: Self = Self::new(0, 0);
    /// One step up: `(0, -1)`.
    pub const UP: Self = Self::new(0, -1);
    /// One step down: `(0, 1)`.
    pub const DOWN: Self = Self::new(0, 1);
    /// One step left: `(-1, 0)`.
    pub const LEFT: Self = Self::new(-1, 0);
    /// One step right: `(1, 0)`.
    pub const RIGHT: Self = Self::new(1, 0);
    /// The four orthogonal steps, clockwise from [`UP`](Self::UP).
    pub const ORTHOGONAL: [Self; 4] = [Self::UP, Self::RIGHT, Self::DOWN, Self::LEFT];
    /// The four diagonal steps, clockwise from up-right.
    pub const DIAGONAL: [Self; 4] = [
        Self::new(1, -1),
        Self::new(1, 1),
        Self::new(-1, 1),
        Self::new(-1, -1),
    ];
    /// All eight steps to a neighbouring point, clockwise from [`UP`](Self::UP).
    pub const ALL: [Self; 8] = [
        Self::UP,
        Self::new(1, -1),
        Self::RIGHT,
        Self::new(1, 1),
        Self::DOWN,
        Self::new(-1, 1),
        Self::LEFT,
        Self::new(-1, -1),
    ];

    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    /// The Manhattan distance to `other`: `|dx| + |dy|`.
    pub const fn manhattan(self, other: Self) -> i32 {
        (self.x - other.x).abs() + (self.y - other.y).abs()
    }

    /// This step turned a quarter clockwise, as seen on screen: up becomes
    /// right, right becomes down.
    #[must_use]
    pub const fn rotate_cw(self) -> Self {
        Self::new(-self.y, self.x)
    }

    /// This step turned a quarter counter-clockwise, as seen on screen: up
    /// becomes left, left becomes down.
    #[must_use]
    pub const fn rotate_ccw(self) -> Self {
        Self::new(self.y, -self.x)
    }
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

impl Ord for Point {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.y, self.x).cmp(&(other.y, other.x))
    }
}

impl PartialOrd for Point {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Add for Point {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y)
    }
}

impl AddAssign for Point {
    fn add_assign(&mut self, other: Self) {
        *self = *self + other;
    }
}

impl Sub for Point {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self::new(self.x - other.x, self.y - other.y)
    }
}

impl SubAssign for Point {
    fn sub_assign(&mut self, other: Self) {
        *self = *self - other;
    }
}

impl Neg for Point {
    type Output = Self;

    fn neg(self) -> Self {
        Self::new(-self.x, -self.y)
    }
}

impl Mul<i32> for Point {
    type Output = Self;

    fn mul(self, factor: i32) -> Self {
        Self::new(self.x * factor, self.y * factor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arithmetic() {
        let mut p = Point::new(3, -2);
        assert_eq!(p + Point::new(1, 5), Point::new(4, 3));
        assert_eq!(p - Point::new(1, 5), Point::new(2, -7));
        assert_eq!(-p, Point::new(-3, 2));
        assert_eq!(p * 3, Point::new(9, -6));
        p += Point::RIGHT;
        assert_eq!(p, Point::new(4, -2));
        p -= Point::UP;
        assert_eq!(p, Point::new(4, -1));
    }

    #[test]
    fn manhattan_is_symmetric() {
        let (a, b) = (Point::new(-2, 7), Point::new(4, 3));
        assert_eq!(a.manhattan(b), 10);
        assert_eq!(b.manhattan(a), 10);
        assert_eq!(a.manhattan(a), 0);
    }

    #[test]
    fn rotations_walk_the_orthogonal_steps() {
        for (i, step) in Point::ORTHOGONAL.into_iter().enumerate() {
            assert_eq!(step.rotate_cw(), Point::ORTHOGONAL[(i + 1) % 4]);
            assert_eq!(step.rotate_ccw(), Point::ORTHOGONAL[(i + 3) % 4]);
        }
        for (i, step) in Point::DIAGONAL.into_iter().enumerate() {
            assert_eq!(step.rotate_cw(), Point::DIAGONAL[(i + 1) % 4]);
        }
        let p = Point::new(5, -3);
        assert_eq!(p.rotate_cw().rotate_ccw(), p);
        assert_eq!(p.rotate_cw().rotate_cw(), -p);
    }

    #[test]
    fn all_is_orthogonal_and_diagonal_interleaved() {
        for i in 0..4 {
            assert_eq!(Point::ALL[2 * i], Point::ORTHOGONAL[i]);
            assert_eq!(Point::ALL[2 * i + 1], Point::DIAGONAL[i]);
        }
    }

    #[test]
    fn sorts_in_reading_order() {
        let mut points = [Point::new(0, 1), Point::new(5, 0), Point::new(1, 0)];
        points.sort();
        assert_eq!(
            points,
            [Point::new(1, 0), Point::new(5, 0), Point::new(0, 1)]
        );
    }

    #[test]
    fn displays_as_pair() {
        assert_eq!(Point::new(-1, 2).to_string(), "(-1, 2)");
    }
}
