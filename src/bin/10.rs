//! # Day 10: Icy Expanse
//!
//! <https://adventofcode.com/2026/day/10>

aoc::solution!(10);

use std::collections::HashMap;

use aoc::search::{astar, bfs};
use aoc::{grid::Grid, parse::FromByte, parse::ParseExt, point::Point};

/// One tile of a region.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tile {
    /// `#`: a crystal, never entered.
    Crystal,
    /// `.`: a path.
    Path,
    /// `@`: a robot, standing on a path.
    Robot,
    /// `S`: a shelter.
    Shelter,
}

impl FromByte for Tile {
    fn from_byte(byte: u8) -> Option<Self> {
        Some(match byte {
            b'#' => Self::Crystal,
            b'.' => Self::Path,
            b'@' => Self::Robot,
            b'S' => Self::Shelter,
            _ => return None,
        })
    }
}

/// Distance from `start` to every tile a robot there can reach.
fn distances(grid: &Grid<Tile>, start: Point) -> HashMap<Point, usize> {
    bfs([start], |p| {
        grid.neighbours4(p)
            .filter(move |&q| grid[q] != Tile::Crystal)
    })
}

/// The product, over all regions, of the fewest instructions that move every robot onto its own
/// shelter.
///
/// Every robot has a maze of its own, walled off by crystals, with exactly one shelter in it. So
/// robots never block each other, and each robot goes to the shelter in its maze: a region needs
/// the shortest paths of its robots added up.
fn part_one(input: &str) -> Option<usize> {
    let mut product = 1;
    for region in input.paragraphs() {
        let grid = Grid::<Tile>::parse_symbols(region)?;
        let mut instructions = 0;
        for start in grid.positions(&Tile::Robot) {
            let dist = distances(&grid, start);
            // The only shelter this robot can reach is the one in its own maze.
            instructions += grid
                .positions(&Tile::Shelter)
                .find_map(|shelter| dist.get(&shelter))?;
        }
        product *= instructions;
    }
    Some(product)
}

/// One robot in its own maze: the tiles it can reach, walled off from every other robot by
/// crystals, with exactly one shelter among them. The tiles are numbered from 0.
struct Robot {
    /// For each tile, where each instruction takes the robot, in the order of
    /// [`Point::ORTHOGONAL`]. Facing a crystal, the robot stays where it is.
    moves: Vec<[usize; 4]>,
    /// For each tile, the fewest instructions to the shelter.
    to_shelter: Vec<usize>,
    start: usize,
    shelter: usize,
    /// Where this robot's tile number sits in a [`Group`] state: its lowest bit, and its bits.
    shift: u32,
    mask: u64,
}

impl Robot {
    /// The robot starting at `start`, its tile number placed `shift` bits up in a state.
    fn new(grid: &Grid<Tile>, start: Point, shift: u32) -> Option<Self> {
        let mut tiles: Vec<Point> = distances(grid, start).into_keys().collect();
        tiles.sort_unstable();
        let number: HashMap<Point, usize> =
            tiles.iter().enumerate().map(|(i, &p)| (p, i)).collect();
        let moves: Vec<[usize; 4]> = tiles
            .iter()
            .map(|&p| Point::ORTHOGONAL.map(|dir| *number.get(&(p + dir)).unwrap_or(&number[&p])))
            .collect();
        let shelter = tiles.iter().position(|&p| grid[p] == Tile::Shelter)?;
        // The maze has no one-way steps, so the way back from the shelter is as long.
        let from_shelter = bfs([shelter], |tile| moves[tile]);
        let to_shelter = (0..tiles.len()).map(|tile| from_shelter[&tile]).collect();
        let bits = (tiles.len() - 1).bit_width();
        Some(Self {
            to_shelter,
            start: number[&start],
            shelter,
            shift,
            mask: (1 << bits) - 1,
            moves,
        })
    }

    /// This robot's tile in `state`.
    fn tile(&self, state: u64) -> usize {
        ((state >> self.shift) & self.mask) as usize
    }

    /// The bits of a state with this robot on `tile`.
    fn place(&self, tile: usize) -> u64 {
        (tile as u64) << self.shift
    }
}

/// All robots of a region. A state says where every robot is: the tile numbers of all robots,
/// packed one after another into a `u64`.
struct Group {
    robots: Vec<Robot>,
    /// Every robot on its starting tile.
    start: u64,
    /// Every robot in its shelter.
    goal: u64,
}

impl Group {
    fn parse(region: &str) -> Option<Self> {
        let grid = Grid::<Tile>::parse_symbols(region)?;
        let mut robots: Vec<Robot> = Vec::new();
        for start in grid.positions(&Tile::Robot) {
            let shift = robots.last().map_or(0, |r| r.shift + r.mask.count_ones());
            robots.push(Robot::new(&grid, start, shift)?);
        }
        let used = robots.last().map_or(0, |r| r.shift + r.mask.count_ones());
        assert!(used <= u64::BITS, "the robots' tiles need {used} bits");
        let start = robots
            .iter()
            .map(|r| r.place(r.start))
            .fold(0, |a, b| a | b);
        let goal = robots
            .iter()
            .map(|r| r.place(r.shelter))
            .fold(0, |a, b| a | b);
        Some(Self {
            robots,
            start,
            goal,
        })
    }

    /// Where every robot is after broadcasting instruction `dir` (an index into
    /// [`Point::ORTHOGONAL`]) in `state`.
    fn broadcast(&self, state: u64, dir: usize) -> u64 {
        self.robots
            .iter()
            .map(|r| r.place(r.moves[r.tile(state)][dir]))
            .fold(0, |a, b| a | b)
    }

    /// The fewest instructions still needed from `state` at least: the longest way any robot
    /// still has to its shelter.
    fn estimate(&self, state: u64) -> usize {
        self.robots
            .iter()
            .map(|r| r.to_shelter[r.tile(state)])
            .max()
            .unwrap_or(0)
    }
}

/// The product, over all regions, of the fewest broadcast instructions that get every robot into
/// its own shelter at the same time.
///
/// As in part one, robots never meet and each robot's shelter is fixed. A robot that reaches its
/// shelter early keeps following instructions; only where the robots are after the last
/// instruction counts.
///
/// One instruction moves every robot at once, so the search goes through states: where all robots
/// are together (see [`Group`]). It looks for the fewest instructions from the robots' starting
/// tiles to every robot in its shelter.
///
/// We use A* search, which first tries the states where the instructions so far plus an
/// estimate of the instructions still needed is smallest. The estimate is the longest way any
/// robot still has to its shelter. One instruction moves a robot at most one tile, so the real
/// number is never smaller, and the first time A* reaches the goal it took the fewest
/// instructions.
fn part_two(input: &str) -> Option<usize> {
    let mut product = 1;
    for region in input.paragraphs() {
        let group = &Group::parse(region)?;
        product *= astar(
            [group.start],
            |state| (0..4).map(move |dir| (group.broadcast(state, dir), 1)),
            |state| group.estimate(state),
            |state| state == group.goal,
        )?;
    }
    Some(product)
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
