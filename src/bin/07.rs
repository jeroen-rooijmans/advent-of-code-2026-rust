//! # Day 7: Lava Flows
//!
//! <https://adventofcode.com/2026/day/7>

aoc::solution!(7);

use std::collections::{BTreeMap, HashMap};

use num_rational::Rational64;

use aoc::parse::ParseExt;
use aoc::point::Point;

/// An `Instruction` to locate a position.
/// It can point to an absolute coordinate, describe the position relative to another,
/// or put it exactly in the middle between to other positions.
#[derive(Debug)]
enum Instruction<'a> {
    Absolute(Point),
    Relative(Point, &'a str),
    Between(&'a str, &'a str),
}

/// Parse a line into the name of a position and the instruction to locate it.
fn parse_line(line: &str) -> Option<(&str, Instruction<'_>)> {
    let point = |text: &str| {
        let [x, y] = text.ints_array();
        Point::new(x, y)
    };
    let (name, rest) = line.split_once(" is ")?;
    let instruction = rest
        .strip_prefix("at ")
        .map(|coords| Instruction::Absolute(point(coords)))
        .or_else(|| {
            rest.split_once(" from ")
                .map(|(delta, from)| Instruction::Relative(point(delta), from))
        })
        .or_else(|| {
            rest.strip_prefix("between ")?
                .split_once(" and ")
                .map(|(a, b)| Instruction::Between(a, b))
        })?;
    Some((name, instruction))
}

/// Collect input into the instructions for every position in the input.
fn collect(input: &str) -> Option<HashMap<&str, Vec<Instruction<'_>>>> {
    input
        .lines()
        .try_fold(HashMap::new(), |mut instructions, line| {
            let (name, instruction) = parse_line(line)?;
            instructions
                .entry(name)
                .or_insert_with(Vec::new)
                .push(instruction);
            Some(instructions)
        })
}

/// Locate position `name` with the first of its instructions that resolves.
/// Every position looked up is cached, `None` when it can't be located.
/// `path` holds the positions being located that led to this one.
fn locate<'a>(
    name: &'a str,
    instructions: &HashMap<&'a str, Vec<Instruction<'a>>>,
    found: &mut HashMap<&'a str, Option<Point>>,
    path: &mut Vec<&'a str>,
) -> Option<Point> {
    if path.contains(&name) {
        return None;
    }
    if let Some(&point) = found.get(name) {
        return point;
    }
    let rules = instructions.get(name)?;
    path.push(name);
    let point = rules.iter().find_map(|instruction| match *instruction {
        Instruction::Absolute(point) => Some(point),
        Instruction::Relative(delta, from) => {
            Some(locate(from, instructions, found, path)? + delta)
        }
        Instruction::Between(a, b) => {
            let a = locate(a, instructions, found, path)?;
            let b = locate(b, instructions, found, path)?;
            Some(Point::new(a.x.midpoint(b.x), a.y.midpoint(b.y)))
        }
    });
    path.pop();
    found.insert(name, point);
    point
}

fn part_one(input: &str) -> Option<String> {
    // collect instructions for every position in the input
    let instructions = collect(input)?;
    // recursively locate positions staring at `"SHOVEL"` untill it resolves.
    let shovel = locate(
        "SHOVEL",
        &instructions,
        &mut HashMap::new(),
        &mut Vec::new(),
    )?;
    Some(format!("{},{}", shovel.x, shovel.y))
}

/// A linear equation over unknown positions, as stated by one instruction.
///
/// Each term on the left-hand side is a number, its coefficient, times an
/// unknown position. Multiplying a position by a number scales both of its
/// coordinates, so `2 * B` is `(2 * Bx, 2 * By)`. The unknown positions have no
/// value yet, they are what we solve for, so only their coefficients are stored,
/// keyed by the id of the position they multiply.
///
/// For example, `B is between A and C` gives `2 * B - A - C = (0, 0)`, which is
/// `(-1) * A + 2 * B + (-1) * C = (0, 0)`. With ids A = 0, B = 1 and C = 2 it is
/// stored as `coefficients: {0: -1, 1: 2, 2: -1}` and `rhs: [0, 0]`.
///
/// The x and y coordinates never mix, so one set of coefficients serves both,
/// and `rhs` holds the right-hand side for x and for y. Terms for the same
/// position add up; once they cancel out to zero the position has no entry.
#[derive(Debug)]
struct Equation {
    /// The coefficient for each position id; a missing id has coefficient 0.
    coefficients: BTreeMap<usize, Rational64>,
    /// The right-hand side, for x and y.
    rhs: [Rational64; 2],
}

impl Equation {
    /// The equation with left-hand side terms `(position_id, coefficient)` and
    /// right-hand side `rhs`.
    fn new(terms: &[(usize, i64)], rhs: Point) -> Self {
        let mut equation = Self {
            coefficients: BTreeMap::new(),
            rhs: [rhs.x, rhs.y].map(|n| Rational64::from(i64::from(n))),
        };
        for &(position_id, coefficient) in terms {
            equation.add_term(position_id, coefficient.into());
        }
        equation
    }

    /// Add the term `coefficient * position` to the left-hand side, for the
    /// position with id `position_id`. Terms for the same position add up; when
    /// they sum to zero, the position is removed.
    fn add_term(&mut self, position_id: usize, coefficient: Rational64) {
        let sum = self
            .coefficients
            .get(&position_id)
            .map_or(coefficient, |&current| current + coefficient);
        if sum == Rational64::ZERO {
            self.coefficients.remove(&position_id);
        } else {
            self.coefficients.insert(position_id, sum);
        }
    }

    /// Subtract `factor` times `other` from this equation, on both sides. The
    /// two sides of `other` are equal, so the result is still true. When
    /// `factor` is this equation's coefficient for a position that has
    /// coefficient 1 in `other`, that position cancels out.
    fn subtract(&mut self, other: &Self, factor: Rational64) {
        for (&position_id, &coefficient) in &other.coefficients {
            self.add_term(position_id, -(factor * coefficient));
        }
        for (rhs, &other_rhs) in self.rhs.iter_mut().zip(&other.rhs) {
            *rhs -= factor * other_rhs;
        }
    }

    /// Divide both sides by `divisor`.
    fn divide(&mut self, divisor: Rational64) {
        for coefficient in self.coefficients.values_mut() {
            *coefficient /= divisor;
        }
        for rhs in &mut self.rhs {
            *rhs /= divisor;
        }
    }
}

/// Turn every instruction into an [`Equation`]. Each position name gets an id:
/// 0, 1, 2 and so on, in the order the names are first seen. The returned map
/// gives the id for each name.
///
/// An instruction becomes an equation by writing it as arithmetic on positions,
/// with the positions on the left-hand side and plain numbers on the right:
///
/// - `P is at x,y`: `P = (x, y)`.
/// - `P is dx,dy from Q`: `P = Q + (dx, dy)`, so `P - Q = (dx, dy)`.
/// - `P is between A and B`: `P = (A + B) / 2`, so `2 * P - A - B = (0, 0)`.
///   Multiplying by 2 keeps every coefficient a whole number.
fn equations<'a>(
    instructions: &HashMap<&'a str, Vec<Instruction<'a>>>,
) -> (HashMap<&'a str, usize>, Vec<Equation>) {
    let mut ids = HashMap::new();
    // The id of `name`, handing out the next free id when `name` is new.
    let mut id = |name| {
        let next = ids.len();
        *ids.entry(name).or_insert(next)
    };
    let mut equations = Vec::new();
    for (&name, name_instructions) in instructions {
        let position_id = id(name);
        for instruction in name_instructions {
            equations.push(match *instruction {
                // name = point
                Instruction::Absolute(point) => Equation::new(&[(position_id, 1)], point),
                // name - from = delta
                Instruction::Relative(delta, from) => {
                    Equation::new(&[(position_id, 1), (id(from), -1)], delta)
                }
                // 2 * name - a - b = (0, 0)
                Instruction::Between(a, b) => {
                    Equation::new(&[(position_id, 2), (id(a), -1), (id(b), -1)], Point::ORIGIN)
                }
            });
        }
    }
    (ids, equations)
}

/// Solve `equations` together by Gauss-Jordan elimination.
///
/// The idea is substitution: an equation that contains a position can be used
/// to remove that position from other equations, by subtracting a multiple of
/// it (see [`Equation::subtract`]).
///
/// The equations are taken one at a time and kept as *rows*. Each row is used
/// to solve for one position, its *pivot*: the pivot has coefficient 1 in its
/// own row and appears in no other row. A row in which the pivot is the only
/// position left is *solved*: its right-hand side holds the pivot's
/// coordinates. A position that is not the pivot of any row is not pinned down
/// by the input, and neither is any pivot whose row still contains it.
///
/// For each equation:
///
/// 1. Remove every position that is already the pivot of a row, by
///    subtracting that row times the position's coefficient.
/// 2. Pick a remaining position as the new pivot, the one with the smallest
///    id, and divide the equation by its coefficient so the pivot gets
///    coefficient 1. If no position is left, the equation adds nothing new
///    (a duplicate instruction, for example) and is skipped.
/// 3. Remove the new pivot from every existing row, the same way as in step 1.
/// 4. Store the equation as the row of its pivot.
///
/// For example, with ids in alphabetical order:
///
/// ```text
/// A is at 10,20         A = (10, 20)                    row of A
/// B is between A and C  2 * B - A - C = (0, 0)
///   1. add row A        2 * B - C = (10, 20)
///   2. divide by 2      B - 1/2 * C = (5, 10)           row of B
/// C is +4,-6 from B     C - B = (4, -6)
///   1. add row B        1/2 * C = (9, 4)
///   2. multiply by 2    C = (18, 8)                     row of C
///   3. row B: add 1/2 * row C, so B = (14, 14)
/// D is between C and E  2 * D - C - E = (0, 0)
///   1. add row C        2 * D - E = (18, 8)
///   2. divide by 2      D - 1/2 * E = (9, 4)            row of D, not solved
/// B is -4,+6 from C     B - C = (-4, 6)
///   1. subtract row B, add row C: 0 = (0, 0)            skipped
/// ```
///
/// A, B and C end up solved. D is not: E is not the pivot of any row, because
/// no instruction pins it down.
///
/// Returns the rows, keyed by the id of their pivot.
fn eliminate(equations: Vec<Equation>) -> HashMap<usize, Equation> {
    let mut rows: HashMap<usize, Equation> = HashMap::new();
    for mut equation in equations {
        // Step 1. A pivot appears in no other row, so subtracting one row never
        // brings back another pivot: the coefficients can be collected up front.
        let to_remove: Vec<(usize, Rational64)> = equation
            .coefficients
            .iter()
            .filter(|(position_id, _)| rows.contains_key(position_id))
            .map(|(&position_id, &coefficient)| (position_id, coefficient))
            .collect();
        for (pivot, coefficient) in to_remove {
            equation.subtract(&rows[&pivot], coefficient);
        }
        // Step 2.
        let Some((&pivot, &coefficient)) = equation.coefficients.first_key_value() else {
            // Every term cancelled out: the equation adds nothing new.
            continue;
        };
        equation.divide(coefficient);
        // Step 3.
        for row in rows.values_mut() {
            if let Some(&coefficient) = row.coefficients.get(&pivot) {
                row.subtract(&equation, coefficient);
            }
        }
        // Step 4.
        rows.insert(pivot, equation);
    }
    rows
}

/// No instruction locates `X` itself: `X` only appears as the starting point of
/// one other instruction. Following instructions from `X`, as part one does
/// from `SHOVEL`, finds nothing. Turning instructions around does not help
/// either: that only works for an instruction in which all positions but one
/// are already known, and the positions around `X` are only pinned down by
/// several instructions together.
///
/// So every instruction becomes a linear equation ([`equations`]), and all
/// equations are solved together ([`eliminate`]).
fn part_two(input: &str) -> Option<String> {
    let instructions = collect(input)?;
    let (ids, equations) = equations(&instructions);
    let rows = eliminate(equations);
    // The row whose pivot is `X`; `None` when `X` appears nowhere, or no row
    // has it as its pivot.
    let row = rows.get(ids.get("X")?)?;
    // Any other position left in the row means the instructions don't pin `X`
    // down.
    if row.coefficients.len() != 1 {
        return None;
    }
    // The answer must be whole numbers. `to_integer` alone would silently cut
    // off a fractional part, so check `is_integer` first.
    let [x, y] = row.rhs.map(|r| r.is_integer().then(|| r.to_integer()));
    Some(format!("{},{}", x?, y?))
}

#[cfg(test)]
mod tests {
    use super::*;

    // Examples and their answers live in data/examples/ (git-ignored), never here.

    #[test]
    fn part_one_examples() {
        assert_examples(1, part_one);
    }

    // Part two has no example in the puzzle, so these tests use made-up instructions.

    /// The instructions as one input text, a line each.
    fn input(lines: &[&str]) -> String {
        lines.join("\n")
    }

    #[test]
    fn part_two_follows_a_simple_chain() {
        let input = input(&["P is at -10,4", "Q is -6,+2 from P", "X is between P and Q"]);
        assert_eq!(part_two(&input).as_deref(), Some("-13,5"));
    }

    #[test]
    fn part_two_solves_instructions_together() {
        // As in the real input, `X` is only the starting point of an instruction,
        // and B and C each depend on the other, so following instructions one at
        // a time gets stuck. Solved together: B = (14,14), C = (18,8), D = (16,11).
        let input = input(&[
            "A is at 10,20",
            "B is between A and C",
            "C is +4,-6 from B",
            "D is between B and C",
            "D is +5,-1 from X",
        ]);
        assert_eq!(part_two(&input).as_deref(), Some("11,12"));
    }

    #[test]
    fn part_two_ignores_a_duplicate_instruction() {
        let input = input(&["A is at 10,20", "X is +4,-6 from A", "A is -4,+6 from X"]);
        assert_eq!(part_two(&input).as_deref(), Some("14,14"));
    }

    #[test]
    fn part_two_without_x_is_unsolved() {
        let input = input(&["A is at 1,2", "B is +1,+1 from A"]);
        assert_eq!(part_two(&input), None);
    }

    #[test]
    fn part_two_with_x_not_pinned_down_is_unsolved() {
        // Nothing locates E, so D and X can't be located either.
        let input = input(&["A is at 0,0", "D is between A and E", "X is +1,+1 from D"]);
        assert_eq!(part_two(&input), None);
    }

    #[test]
    fn part_two_with_x_between_whole_numbers_is_unsolved() {
        // X would be at (1/2, 0), which is no answer.
        let input = input(&["A is at 0,0", "B is at 1,0", "X is between A and B"]);
        assert_eq!(part_two(&input), None);
    }

    #[test]
    fn eliminate_solves_the_documented_example() {
        let input = input(&[
            "A is at 10,20",
            "B is between A and C",
            "C is +4,-6 from B",
            "D is between C and E",
            "B is -4,+6 from C",
        ]);
        let instructions = collect(&input).unwrap();
        let (ids, equations) = equations(&instructions);
        let rows = eliminate(equations);
        // The coordinates of `name`, when its row is solved.
        let solved = |name: &str| {
            let row = rows.get(&ids[name])?;
            (row.coefficients.len() == 1).then_some(row.rhs)
        };
        let point = |x: i64, y: i64| Some([Rational64::from(x), Rational64::from(y)]);
        assert_eq!(solved("A"), point(10, 20));
        assert_eq!(solved("B"), point(14, 14));
        assert_eq!(solved("C"), point(18, 8));
        assert_eq!(solved("D"), None);
        assert_eq!(solved("E"), None);
    }
}
