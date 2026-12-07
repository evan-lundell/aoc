// https://adventofcode.com/2026/day/6
use anyhow::{Context, Result};
use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet, VecDeque};
use std::fmt;
use std::ops::{Add, Sub};
use std::str::FromStr;

const LIGHTS_IN_3X3_GRID: usize = 9;

#[derive(Debug, Clone, Copy)]
struct Orientation {
    swap_axes: bool,
    reverse_x: bool,
    reverse_y: bool,
}

impl Orientation {
    fn apply(self, coords: Coords) -> Coords {
        let new_coords = if self.swap_axes {
            Coords {
                x: coords.y,
                y: coords.x,
            }
        } else {
            coords
        };
        Coords {
            x: if self.reverse_x {
                -new_coords.x
            } else {
                new_coords.x
            },
            y: if self.reverse_y {
                -new_coords.y
            } else {
                new_coords.y
            },
        }
    }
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

impl fmt::Display for Coords {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{},{}", self.x, self.y)
    }
}

#[derive(Default)]
struct Graph {
    adjacency: HashMap<usize, HashSet<usize>>,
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
        let mut distance_map = HashMap::new();

        queue.push_back(start);
        distance_map.insert(start, 0);

        while let Some(next) = queue.pop_front() {
            if let Some(neighbors) = self.adjacency.get(&next) {
                let current_distance = distance_map[&next];
                for &neighbor in neighbors {
                    if let Entry::Vacant(entry) = distance_map.entry(neighbor) {
                        entry.insert(current_distance + 1);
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

    // Layers are peeled away until the grid is 3x3. Then, the only light with 4 neighbors is the center
    while g.adjacency.len() > LIGHTS_IN_3X3_GRID {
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
        x: i64::try_from((s + d1 - d2) / 2).expect("x coordinate doesn't fit in i64"),
        y: i64::try_from((d1 + d2 - s) / 2).expect("y coordinate doesn't fit in i64"),
    }
}

fn find_orientation(
    move_one_relative: Coords,
    move_one_actual: Coords,
    move_two_relative: Coords,
    move_two_actual: Coords,
) -> Option<Orientation> {
    for swap_axes in [false, true] {
        for reverse_x in [false, true] {
            for reverse_y in [false, true] {
                let orientation = Orientation {
                    swap_axes,
                    reverse_x,
                    reverse_y,
                };
                if move_one_actual == orientation.apply(move_one_relative)
                    && move_two_actual == orientation.apply(move_two_relative)
                {
                    return Some(orientation);
                }
            }
        }
    }

    None
}

fn find_light_coords(
    light_id: usize,
    input: &str,
    known_coords: &HashMap<usize, Coords>,
) -> Option<Coords> {
    let graph = input.parse::<Graph>().expect("failed to parse graph");
    let steps_per_side = graph.side_length() - 1;
    let corners = graph.corners();
    let origin_corner = corners[0];
    let distances_from_origin = graph.bfs(origin_corner);
    let adjacent_corner = corners
        .into_iter()
        .find(|c| {
            distances_from_origin
                .get(c)
                .is_some_and(|&distance| distance == steps_per_side)
        })
        .expect("failed to find adjacent corner");
    let distances_from_adjacent_corner = graph.bfs(adjacent_corner);

    let mut coords_map = HashMap::new();
    for id in [1, 2, 3, light_id] {
        let d1 = distances_from_origin[&id];
        let d2 = distances_from_adjacent_corner[&id];
        coords_map.insert(id, get_coords_from_distances(d1, d2, steps_per_side));
    }

    let one_to_two_relative = coords_map[&2] - coords_map[&1];
    let one_to_two_actual = known_coords[&2] - known_coords[&1];
    let one_to_three_relative = coords_map[&3] - coords_map[&1];
    let one_to_three_actual = known_coords[&3] - known_coords[&1];
    let one_to_target_relative = coords_map[&light_id] - coords_map[&1];

    let orientation = find_orientation(
        one_to_two_relative,
        one_to_two_actual,
        one_to_three_relative,
        one_to_three_actual,
    )?;
    Some(known_coords[&1] + orientation.apply(one_to_target_relative))
}

pub fn part2(input: &str) -> String {
    let known_coords = HashMap::from([
        (1, Coords { x: 47, y: 30 }),
        (2, Coords { x: 29, y: 59 }),
        (3, Coords { x: 56, y: 35 }),
    ]);
    find_light_coords(2026, input, &known_coords)
        .expect("failed to find coordinates")
        .to_string()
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
        assert_eq!(
            find_light_coords(7, SAMPLE_INPUT, &known_coords),
            Some(Coords { x: 12, y: 22 })
        );
    }
}
