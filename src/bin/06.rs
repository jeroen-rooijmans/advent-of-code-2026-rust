//! # Day 6: Obscured Airfield
//!
//! <https://adventofcode.com/2026/day/6>

aoc::solution!(6);

use std::collections::HashMap;

use aoc::Params;
use aoc::parse::ParseExt;
use aoc::point::Point;
use aoc::search::bfs;

/// Build the light graph from given input.
fn create_graph(input: &str) -> HashMap<u32, Vec<u32>> {
    let mut graph: HashMap<u32, Vec<u32>> = HashMap::new();
    for line in input.lines() {
        let mut lights = line.uints::<u32>();
        let Some(a) = lights.next() else { continue };
        for b in lights {
            // Add connections in both directions
            graph.entry(a).or_default().push(b);
            graph.entry(b).or_default().push(a);
        }
    }
    graph
}

/// Breadth-first walk: the number of steps from the nearest of `starting_ids` to every light.
fn breadth_first_walk(
    graph: &HashMap<u32, Vec<u32>>,
    starting_ids: impl IntoIterator<Item = u32>,
) -> HashMap<u32, usize> {
    bfs(starting_ids, |light| graph[&light].iter().copied())
}

fn part_one(input: &str) -> Option<u32> {
    // build graph of lights.
    let graph = create_graph(input);

    // In a square grid of lights with orthogonal connections, we have:
    // corner nodes with degree of 2,
    // edge nodes a degree of 3,
    // and all other nodes a degree of 4.
    // The middle node is the only light at equal distance from all four corners.
    // In a breadth-first walk, starting from the corners this is also the last
    // light reached, so it has the largest distance.

    // find the four corners
    let corners = graph
        .iter()
        .filter(|(_, wires)| wires.len() == 2)
        .map(|(&light, _)| light);

    let dist = breadth_first_walk(&graph, corners);
    // Find the light with the largest distance
    dist.into_iter()
        .max_by_key(|&(_, d)| d)
        .map(|(light, _)| light)
}

fn part_two(input: &str, params: &Params) -> Option<String> {
    // build graph of lights.
    let graph = create_graph(input);

    // Extract coordinates for lights 1, 2 and 3 from the params.
    let anchors = [1, 2, 3].map(|light| {
        let [x, y] = params.get(&format!("light{light}")).ints_array::<i32, _>();
        (light, Point::new(x, y))
    });
    // Extract target light id params.
    let [target] = params.get("target").uints_array::<u32, _>();

    // find the four corners
    let mut corners = graph
        .iter()
        .filter(|(_, wires)| wires.len() == 2)
        .map(|(&light, _)| light);

    // Our own local frame has corner origin at (0,0), and a neighbouring corner at (s, 0) (s = side-length - 1)
    // Now we can find the distance from both corners to our target, and find the target in our local frame
    let origin = corners.next()?;
    let from_origin = breadth_first_walk(&graph, [origin]);
    let neighbour = corners.min_by_key(|corner| from_origin[corner])?;
    let from_neighbour = breadth_first_walk(&graph, [neighbour]);
    let s = from_origin[&neighbour] as i32;

    // closure to put a given light in our local frame
    let local_position = |light: u32| {
        // steps from light to origin = x + y, steps from light to neighbour = (s - x) + y
        // to_origin - to_neighbour = (x + y) - ((s - x) + y) = x + y - s + x - y = 2x - s =>
        // 2x = to_origin - to_neighbour + s => x = (to_origin - to_neighbour + s) / 2
        // to_origin = x + y => y = to_origin - x
        let to_origin = from_origin[&light] as i32;
        let to_neighbour = from_neighbour[&light] as i32;
        let x = (to_origin - to_neighbour).midpoint(s);
        let y = to_origin - x;
        Point::new(x, y)
    };
    let local_target = local_position(target);

    // Our origin corner could be any one of the four corners, to align it to the puzzle's frame
    // we can check if the vectors between known anchor points correspond in the local frame and the puzzle frame,
    // if not, we can mirror and turn our local frame untill we find alignment.
    let [
        (light1_id, light1_pos),
        (light2_id, light2_pos),
        (light3_id, light3_pos),
    ] = anchors;

    // Vectors from light 1 do not depend on where each frame puts (0,0).
    let from_light1 = |light: u32| local_position(light) - local_position(light1_id);

    // Try 8 ways the square can be put to align with the puzzle:
    // All combinations of `as is` or `mirrored` and 0 to 3 quarter turns
    for mirrored in [false, true] {
        for turns in 0..4 {
            let orient = |mut vector: Point| {
                if mirrored {
                    vector = Point::new(-vector.x, vector.y);
                }
                for _ in 0..turns {
                    vector = vector.rotate_cw();
                }
                vector
            };
            // One vector can match two orientations; the second leaves only one.
            if orient(from_light1(light2_id)) == light2_pos - light1_pos
                && orient(from_light1(light3_id)) == light3_pos - light1_pos
            {
                // With the correct orentation found, we can put the target into the puzzle's frame,
                // using the vector from light1 to target, and light1 position in the puzzle's frame.
                let found = light1_pos + orient(local_target - local_position(light1_id));
                return Some(format!("{},{}", found.x, found.y));
            }
        }
    }
    None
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
