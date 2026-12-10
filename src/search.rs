//! Shortest paths through any graph, with the neighbours of a node given by a closure:
//! [`bfs`] when every step counts one, [`dijkstra`] and [`astar`] when steps have their own cost.
//!
//! ```
//! use aoc::grid::Grid;
//! use aoc::search::bfs;
//!
//! let grid = Grid::parse("..#\n#..");
//! let start = grid.find(&b'.').unwrap();
//! let steps = bfs([start], |p| grid.neighbours4(p).filter(|&q| grid[q] != b'#'));
//! assert_eq!(steps.values().max(), Some(&3));
//! ```
//!
//! Nodes can be anything small that can be copied, compared and hashed: a [`Point`], a number,
//! or several positions packed into one `u64`.
//!
//! [`Point`]: crate::point::Point

use std::cmp::Ordering;
use std::collections::hash_map::Entry;
use std::collections::{BinaryHeap, HashMap, VecDeque};
use std::hash::Hash;

/// The number of steps from the nearest of `starts` to every node reachable from them, the starts
/// themselves included at 0.
///
/// ```
/// use aoc::search::bfs;
///
/// // A line of nodes 0 to 9, walked from both ends.
/// let steps = bfs([0, 9], |n: i32| [n - 1, n + 1].into_iter().filter(|m| (0..10).contains(m)));
/// assert_eq!(steps[&4], 4);
/// assert_eq!(steps[&5], 4);
/// ```
pub fn bfs<N, I>(
    starts: impl IntoIterator<Item = N>,
    mut neighbours: impl FnMut(N) -> I,
) -> HashMap<N, usize>
where
    N: Copy + Eq + Hash,
    I: IntoIterator<Item = N>,
{
    let mut steps = HashMap::new();
    let mut queue = VecDeque::new();
    for start in starts {
        if let Entry::Vacant(entry) = steps.entry(start) {
            entry.insert(0);
            queue.push_back((start, 0));
        }
    }
    while let Some((node, n)) = queue.pop_front() {
        for next in neighbours(node) {
            // The queue is in order of steps, so the first visit is the shortest.
            if let Entry::Vacant(entry) = steps.entry(next) {
                entry.insert(n + 1);
                queue.push_back((next, n + 1));
            }
        }
    }
    steps
}

/// The lowest total cost from any of `starts` to a node where `is_goal` holds, or `None` when no
/// goal can be reached. `neighbours` gives each next node with the cost of the step there.
///
/// Same as [`astar`] with an estimate of 0 everywhere.
///
/// ```
/// use aoc::search::dijkstra;
///
/// // Straight from 0 to 2 costs 5, through 1 only 2 + 2.
/// let edges = |n: u8| match n {
///     0 => vec![(1, 2), (2, 5)],
///     1 => vec![(2, 2)],
///     _ => vec![],
/// };
/// assert_eq!(dijkstra([0], edges, |n| n == 2), Some(4));
/// assert_eq!(dijkstra([0], edges, |n| n == 3), None);
/// ```
pub fn dijkstra<N, I>(
    starts: impl IntoIterator<Item = N>,
    neighbours: impl FnMut(N) -> I,
    is_goal: impl FnMut(N) -> bool,
) -> Option<usize>
where
    N: Copy + Eq + Hash,
    I: IntoIterator<Item = (N, usize)>,
{
    astar(starts, neighbours, |_| 0, is_goal)
}

/// Like [`dijkstra`], but it tries first the nodes that look closest to a goal, so it can skip
/// most of a large graph.
///
/// `estimate` guesses the cost still needed from a node to the nearest goal. The guess must never
/// be more than the real cost, or the answer may come out too large. A guess of 0 is always safe
/// (that is [`dijkstra`]); the closer the guess, the fewer nodes are tried.
///
/// ```
/// use aoc::point::Point;
/// use aoc::search::astar;
///
/// // An open plane: the Manhattan distance is exact, so only nodes on a shortest path are tried.
/// let goal = Point::new(3, 4);
/// let steps = |p: Point| Point::ORTHOGONAL.map(|dir| (p + dir, 1));
/// let estimate = |p: Point| p.manhattan(goal) as usize;
/// assert_eq!(astar([Point::ORIGIN], steps, estimate, |p| p == goal), Some(7));
/// ```
pub fn astar<N, I>(
    starts: impl IntoIterator<Item = N>,
    mut neighbours: impl FnMut(N) -> I,
    mut estimate: impl FnMut(N) -> usize,
    mut is_goal: impl FnMut(N) -> bool,
) -> Option<usize>
where
    N: Copy + Eq + Hash,
    I: IntoIterator<Item = (N, usize)>,
{
    let mut lowest = HashMap::new();
    let mut queue = BinaryHeap::new();
    for start in starts {
        lowest.insert(start, 0);
        queue.push(Queued {
            guess: estimate(start),
            cost: 0,
            node: start,
        });
    }
    while let Some(Queued { cost, node, .. }) = queue.pop() {
        if lowest[&node] < cost {
            // Queued again later with a lower cost, which was tried already.
            continue;
        }
        if is_goal(node) {
            return Some(cost);
        }
        for (next, step) in neighbours(node) {
            let cost = cost + step;
            if lowest.get(&next).is_none_or(|&known| cost < known) {
                lowest.insert(next, cost);
                queue.push(Queued {
                    guess: cost + estimate(next),
                    cost,
                    node: next,
                });
            }
        }
    }
    None
}

/// A node waiting in the queue of [`astar`], with the cost to reach it and its guessed total cost
/// to a goal.
struct Queued<N> {
    guess: usize,
    cost: usize,
    node: N,
}

impl<N> Ord for Queued<N> {
    /// `BinaryHeap` pops the largest first, so the lowest guess counts as largest. On equal
    /// guesses the higher cost goes first: that node is further along, so likely nearer a goal.
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .guess
            .cmp(&self.guess)
            .then(self.cost.cmp(&other.cost))
    }
}

impl<N> PartialOrd for Queued<N> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<N> PartialEq for Queued<N> {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl<N> Eq for Queued<N> {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::Grid;
    use crate::point::Point;

    /// A made-up maze: the shortest way from the top-left to the bottom-right corner is 9 steps.
    const MAZE: &str = "\
..#...
.##.#.
....#.
#.###.
......";

    fn open_neighbours(grid: &Grid<u8>) -> impl FnMut(Point) -> Vec<Point> {
        move |p| grid.neighbours4(p).filter(|&q| grid[q] != b'#').collect()
    }

    #[test]
    fn bfs_counts_steps_around_walls() {
        let grid = Grid::parse(MAZE);
        let steps = bfs([Point::ORIGIN], open_neighbours(&grid));
        assert_eq!(steps[&Point::new(5, 4)], 9);
        assert_eq!(steps[&Point::new(3, 0)], 7);
        assert_eq!(steps.len(), grid.positions(&b'.').count());
    }

    #[test]
    fn bfs_takes_the_nearest_start() {
        let grid = Grid::parse(MAZE);
        let steps = bfs([Point::ORIGIN, Point::new(5, 0)], open_neighbours(&grid));
        assert_eq!(steps[&Point::new(5, 0)], 0);
        assert_eq!(steps[&Point::new(3, 0)], 2);
    }

    #[test]
    fn bfs_ignores_repeated_starts() {
        let steps = bfs([1, 1], |n: u8| (n < 3).then_some(n + 1));
        assert_eq!(steps, HashMap::from([(1, 0), (2, 1), (3, 2)]));
    }

    #[test]
    fn astar_agrees_with_bfs_in_a_maze() {
        let grid = Grid::parse(MAZE);
        let goal = Point::new(5, 4);
        let mut open = open_neighbours(&grid);
        let steps = |p| open(p).into_iter().map(|q| (q, 1)).collect::<Vec<_>>();
        let estimate = |p: Point| p.manhattan(goal) as usize;
        assert_eq!(
            astar([Point::ORIGIN], steps, estimate, |p| p == goal),
            Some(9)
        );
    }

    #[test]
    fn dijkstra_takes_the_cheaper_detour() {
        // 0 -> 3 straight costs 10; 0 -> 1 -> 2 -> 3 costs 3 + 3 + 3.
        let edges = |n: u8| match n {
            0 => vec![(3, 10), (1, 3)],
            1 => vec![(2, 3)],
            2 => vec![(3, 3)],
            _ => vec![],
        };
        assert_eq!(dijkstra([0], edges, |n| n == 3), Some(9));
    }

    #[test]
    fn dijkstra_starts_at_a_goal() {
        assert_eq!(dijkstra([7], |_: u8| [], |n| n == 7), Some(0));
    }

    #[test]
    fn dijkstra_without_reachable_goal() {
        assert_eq!(dijkstra([0], |n: u8| [(n / 2, 1)], |n| n == 1), None);
    }
}
