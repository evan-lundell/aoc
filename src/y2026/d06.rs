// https://adventofcode.com/2026/day/6
use anyhow::{Context, Result};
use std::collections::{HashMap, HashSet, VecDeque};
use std::ops::{Add, Sub};
use std::str::FromStr;

#[derive(Default)]
struct Graph {
    adjacency: HashMap<usize, HashSet<usize>>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Coords {
    x: i64,
    y: i64,
}

impl Add for Coords {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl Sub for Coords {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl Graph {
    fn new() -> Self {
        Self::default()
    }

    fn add_edge(&mut self, a: usize, b: usize) {
        self.adjacency.entry(a).or_default().insert(b);
        self.adjacency.entry(b).or_default().insert(a);
    }

    fn degree(&self, light_id: usize) -> usize {
        self.adjacency.get(&light_id).map_or_default(HashSet::len)
    }

    fn remove_light(&mut self, light_id: usize) {
        if let Some(neighbors) = self.adjacency.remove(&light_id) {
            for neighbor_id in neighbors {
                if let Some(neighbor) = self.adjacency.get_mut(&neighbor_id) {
                    neighbor.remove(&light_id);
                }
            }
        }
    }

    fn bfs(&self, start: usize) -> HashMap<usize, usize> {
        let mut queue = VecDeque::new();
        let mut visited = HashSet::new();
        let mut distance_map = HashMap::new();

        visited.insert(start);
        queue.push_back(start);
        distance_map.insert(start, 0);

        while let Some(next) = queue.pop_front() {
            if let Some(neighbors) = self.adjacency.get(&next) {
                for &neighbor in neighbors {
                    if visited.insert(neighbor) {
                        distance_map.insert(neighbor, distance_map[&next] + 1);
                        queue.push_back(neighbor);
                    }
                }
            }
        }

        distance_map
    }

    fn side_length(&self) -> usize {
        self.adjacency.len().isqrt()
    }

    fn corners(&self) -> Vec<usize> {
        self.adjacency
            .keys()
            .copied()
            .filter(|&light_id| self.degree(light_id) == 2)
            .collect()
    }
}

impl FromStr for Graph {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut graph = Self::new();
        for l in s.lines() {
            let (from_str, to_str) = l
                .split_once('-')
                .with_context(|| format!("unable to parse line {l}"))?;
            let from = from_str.parse::<usize>().with_context(|| {
                format!("unable to parse from value '{from_str}' from line {l}")
            })?;
            let to_values = to_str
                .split(',')
                .map(|t| {
                    t.parse::<usize>()
                        .with_context(|| format!("unable to parse to values '{t}' from line {l}"))
                })
                .collect::<Result<Vec<_>>>()?;
            for to in to_values {
                graph.add_edge(from, to);
            }
        }

        Ok(graph)
    }
}

pub fn part1(input: &str) -> String {
    let mut g = input.parse::<Graph>().expect("unable to parse graph");
    while g.adjacency.len() > 9 {
        let light_ids_to_delete: Vec<usize> = g
            .adjacency
            .keys()
            .copied()
            .filter(|&light_id| g.degree(light_id) < 4)
            .collect();
        for id in light_ids_to_delete {
            g.remove_light(id);
        }
    }

    g.adjacency
        .keys()
        .copied()
        .find(|&light_id| g.degree(light_id) == 4)
        .expect("failed to find the middle light")
        .to_string()
}

fn get_coords_from_distances(d1: usize, d2: usize, s: usize) -> Coords {
    Coords {
        x: ((s + d1 - d2) / 2) as i64,
        y: ((d1 + d2 - s) / 2) as i64,
    }
}

fn transform(coords: Coords, swap_axes: bool, reverse_x: bool, reverse_y: bool) -> Coords {
    let mut new_coords = coords;
    if swap_axes {
        new_coords.x = coords.y;
        new_coords.y = coords.x;
    }
    if reverse_x {
        new_coords.x *= -1;
    }
    if reverse_y {
        new_coords.y *= -1;
    }

    new_coords
}

fn find_light_coords(
    light_id: usize,
    input: &str,
    known_coords: &HashMap<usize, Coords>,
) -> String {
    let graph = input.parse::<Graph>().expect("failed to parse graph");
    let steps_per_side = graph.side_length() - 1;
    let corners: Vec<usize> = graph.corners();
    let origin_corner = corners[0];
    let distances_from_origin = graph.bfs(origin_corner);
    let adjacent_corner = corners
        .iter()
        .find(|&c| {
            distances_from_origin
                .get(c)
                .is_some_and(|&distance| distance == steps_per_side)
        })
        .expect("failed to find adjacent corner");
    let distances_from_adjacent_corner = graph.bfs(*adjacent_corner);

    let mut coords_map = HashMap::new();
    for id in [1, 2, 3, light_id] {
        let d1 = distances_from_origin
            .get(&id)
            .expect("failed to find distance from origin");
        let d2 = distances_from_adjacent_corner
            .get(&id)
            .expect("failed to find distance from adjacent corner");
        coords_map.insert(id, get_coords_from_distances(*d1, *d2, steps_per_side));
    }

    let one_to_two_relative = coords_map[&2] - coords_map[&1];
    let one_to_two_actual = known_coords[&2] - known_coords[&1];
    let one_to_three_relative = coords_map[&3] - coords_map[&1];
    let one_to_three_actual = known_coords[&3] - known_coords[&1];
    let one_to_target_relative = coords_map[&light_id] - coords_map[&1];

    for swap_axes in [false, true] {
        for reverse_x in [false, true] {
            for reverse_y in [false, true] {
                if one_to_three_actual
                    == transform(one_to_three_relative, swap_axes, reverse_x, reverse_y)
                    && one_to_two_actual
                        == transform(one_to_two_relative, swap_axes, reverse_x, reverse_y)
                {
                    let transformed_coords = known_coords[&1]
                        + transform(one_to_target_relative, swap_axes, reverse_x, reverse_y);
                    return format!("{},{}", transformed_coords.x, transformed_coords.y);
                }
            }
        }
    }

    String::new()
}

pub fn part2(input: &str) -> String {
    let known_coords = HashMap::from([
        (1, Coords { x: 47, y: 30 }),
        (2, Coords { x: 29, y: 59 }),
        (3, Coords { x: 56, y: 35 }),
    ]);
    find_light_coords(2026, input, &known_coords)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_INPUT: &str = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    #[test]
    fn test_part1() {
        let expected_output = "6";
        assert_eq!(part1(SAMPLE_INPUT), expected_output);
    }

    #[test]
    fn test_find_point() {
        let known_coords = HashMap::from([
            (1, Coords { x: 11, y: 20 }),
            (2, Coords { x: 10, y: 22 }),
            (3, Coords { x: 12, y: 20 }),
        ]);
        let expected_output = "12,22";

        assert_eq!(
            find_light_coords(7, SAMPLE_INPUT, &known_coords),
            expected_output
        );
    }
}
