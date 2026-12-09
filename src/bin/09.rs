//! # Day 9: Peaceful Parlor
//!
//! <https://adventofcode.com/2026/day/9>

aoc::solution!(9);

use aoc::{grid::Grid, parse::FromByte, point::Point};

/// One position on the mainboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tile {
    /// `#`: obstacle, no trace passes through.
    Obstruction,
    /// `.`: damaged trace, can be any shape.
    Damaged,
    /// `|`, `-`, `F`, `7`, `L`, or `J`: trace with known shape.
    Trace(Shape),
}

impl FromByte for Tile {
    fn from_byte(byte: u8) -> Option<Self> {
        Some(match byte {
            b'#' => Self::Obstruction,
            b'.' => Self::Damaged,
            b'|' => Self::Trace(Shape::Vertical),
            b'-' => Self::Trace(Shape::Horizontal),
            b'F' => Self::Trace(Shape::DownRight),
            b'7' => Self::Trace(Shape::DownLeft),
            b'L' => Self::Trace(Shape::UpRight),
            b'J' => Self::Trace(Shape::UpLeft),
            _ => return None,
        })
    }
}

/// The shape of a trace, named after the two directions it connects to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    Vertical,   // `|`
    Horizontal, // `-`
    DownRight,  // `F`
    DownLeft,   // `7`
    UpRight,    // `L`
    UpLeft,     // `J`
}

impl Shape {
    const ALL: [Self; 6] = [
        Self::Vertical,
        Self::Horizontal,
        Self::DownRight,
        Self::DownLeft,
        Self::UpRight,
        Self::UpLeft,
    ];

    /// The two directions this shape connects to.
    const fn connections(self) -> [Point; 2] {
        match self {
            Self::Vertical => [Point::UP, Point::DOWN],
            Self::Horizontal => [Point::LEFT, Point::RIGHT],
            Self::DownRight => [Point::DOWN, Point::RIGHT],
            Self::DownLeft => [Point::DOWN, Point::LEFT],
            Self::UpRight => [Point::UP, Point::RIGHT],
            Self::UpLeft => [Point::UP, Point::LEFT],
        }
    }

    /// Check if shape connects to given direction.
    fn connects(self, direction: Point) -> bool {
        self.connections().contains(&direction)
    }

    /// Base plate printing time for the shape.
    const fn base_print_time(self) -> usize {
        match self {
            Self::Vertical => 2,
            Self::Horizontal => 3,
            Self::DownRight => 5,
            Self::DownLeft => 7,
            Self::UpRight => 11,
            Self::UpLeft => 13,
        }
    }
}

/// Compute print time of all traces with a known shape.
fn print_time(grid: &Grid<Tile>) -> Option<usize> {
    grid.iter()
        .map(|(p, &tile)| match tile {
            Tile::Trace(shape) => {
                let position_factor = usize::try_from(1 + p.y + 1000 * p.x).ok()?;
                Some(shape.base_print_time() * position_factor)
            }
            _ => Some(0),
        })
        .sum()
}

/// Whether two neighbouring traces connect.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Link {
    Unknown,
    On,
    Off,
}

/// A mainboard being repaired, optionally into a single loop through every trace.
struct Circuit {
    /// The links of each trace, in the order of [`Point::ORTHOGONAL`]. Links past the edge or into
    /// an obstruction are `Off`.
    links: Grid<[Link; 4]>,
    /// Whether the traces must form a single loop. Without it, only the rule that every trace
    /// links exactly twice applies, which deduces the same shapes as part one.
    single_loop: bool,
    /// For each end of a path of linked traces, the other end. A lone trace is its own other end.
    other_end: Grid<Point>,
    /// The number of links that are on.
    linked: usize,
    /// The number of traces on the mainboard.
    traces: usize,
    /// Traces whose links changed since they were last checked.
    todo: Vec<Point>,
}

impl Circuit {
    /// The circuit with only the links of the known traces set.
    fn new(grid: &Grid<Tile>, single_loop: bool) -> Self {
        let is_trace = |p: Point| grid.get(p).is_some_and(|&tile| tile != Tile::Obstruction);
        let traces: Vec<Point> = grid.points().filter(|&p| is_trace(p)).collect();
        let mut links = grid.same_size([Link::Off; 4]);
        let mut other_end = grid.same_size(Point::ORIGIN);
        for &p in &traces {
            for (i, dir) in Point::ORTHOGONAL.into_iter().enumerate() {
                if is_trace(p + dir) {
                    links[p][i] = Link::Unknown;
                }
            }
            other_end[p] = p;
        }
        let mut circuit = Self {
            links,
            single_loop,
            other_end,
            linked: 0,
            traces: traces.len(),
            // Every trace needs to be checked, also those next to the edge or an obstruction.
            todo: traces,
        };
        for (p, &tile) in grid.iter() {
            if let Tile::Trace(shape) = tile {
                for (i, dir) in Point::ORTHOGONAL.into_iter().enumerate() {
                    let link = if shape.connects(dir) {
                        Link::On
                    } else {
                        Link::Off
                    };
                    circuit.set(p, i, link);
                }
            }
        }
        circuit
    }

    /// Check traces until no more links can be deduced.
    fn solve(&mut self) {
        while let Some(p) = self.todo.pop() {
            self.check(p);
        }
    }

    /// Deduce the unknown links of the trace at `p` given that every trace links exactly twice.
    fn check(&mut self, p: Point) {
        let links = self.links[p];
        let on = links.iter().filter(|&&link| link == Link::On).count();
        let possible = links.iter().filter(|&&link| link != Link::Off).count();
        debug_assert!(
            on <= 2 && possible >= 2,
            "the trace at {p} cannot link exactly twice"
        );
        let fill = match (on, possible) {
            // Linked twice already: the other links are off.
            (2, _) => Link::Off,
            // Only two links can be on: both are.
            (_, 2) => Link::On,
            _ => return,
        };
        for (i, &link) in links.iter().enumerate() {
            if link == Link::Unknown {
                self.set(p, i, fill);
            }
        }
    }

    /// Set the link on side `i` (in the order of [`Point::ORTHOGONAL`]) of the trace at `p`.
    fn set(&mut self, p: Point, i: usize, link: Link) {
        let current = self.links[p][i];
        if current != Link::Unknown {
            debug_assert_eq!(current, link, "link on side {i} of the trace at {p}");
            return;
        }
        let q = p + Point::ORTHOGONAL[i];
        self.links[p][i] = link;
        // `Point::ORTHOGONAL` goes clockwise, so the opposite side is two further.
        self.links[q][(i + 2) % 4] = link;
        self.todo.extend([p, q]);
        if link == Link::On {
            self.linked += 1;
            if self.single_loop {
                self.join(p, q);
            }
        }
    }

    /// Join the paths that end at the newly linked traces `a` and `b`.
    fn join(&mut self, a: Point, b: Point) {
        let (end_a, end_b) = (self.other_end[a], self.other_end[b]);
        if end_a == b {
            // The link closes the loop, which must pass through every trace.
            debug_assert_eq!(self.linked, self.traces, "loop closed at {a} misses traces");
            return;
        }
        self.other_end[end_a] = end_b;
        self.other_end[end_b] = end_a;
        // Linking the ends of the joined path would close a loop that misses traces, unless it is
        // the last path left: no loop closed yet, so the links that are on form `traces - linked`
        // separate paths. (The ends of a path of two traces are linked already.)
        if self.linked + 1 < self.traces
            && let Some(i) = Point::ORTHOGONAL
                .iter()
                .position(|&dir| end_a + dir == end_b)
            && self.links[end_a][i] == Link::Unknown
        {
            self.set(end_a, i, Link::Off);
        }
    }

    /// The shape of the trace at `p`, or `None` while any of its links is unknown.
    fn shape(&self, p: Point) -> Option<Shape> {
        let links = self.links[p];
        Shape::ALL.into_iter().find(|shape| {
            Point::ORTHOGONAL.into_iter().zip(links).all(|(dir, link)| {
                link == if shape.connects(dir) {
                    Link::On
                } else {
                    Link::Off
                }
            })
        })
    }
}

/// Repair as many damaged traces as possible, optionally into a single loop.
fn repair(input: &str, single_loop: bool) -> Option<Grid<Tile>> {
    let mut grid = Grid::<Tile>::parse_symbols(input)?;
    let mut circuit = Circuit::new(&grid, single_loop);
    circuit.solve();
    // Fill all tiles
    for p in grid.points() {
        if grid[p] == Tile::Damaged
            && let Some(shape) = circuit.shape(p)
        {
            grid[p] = Tile::Trace(shape);
        }
    }
    debug_assert!(
        !single_loop || grid.find(&Tile::Damaged).is_none(),
        "a single loop repairs every damaged trace"
    );
    Some(grid)
}

fn part_one(input: &str) -> Option<usize> {
    let grid = repair(input, false)?;
    print_time(&grid)
}

fn part_two(input: &str) -> Option<usize> {
    let grid = repair(input, true)?;
    print_time(&grid)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Examples and their answers live in data/examples/ (git-ignored), never here.

    #[test]
    fn part_one_examples() {
        assert_examples(1, part_one);
    }

    #[test]
    fn part_two_examples() {
        assert_examples(2, part_two);
    }
}
