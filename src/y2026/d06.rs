// https://adventofcode.com/2026/day/6
use anyhow::{Context, Result};
use std::collections::HashMap;
use std::str::FromStr;

#[derive(Default)]
struct Graph {
    adjacency: HashMap<usize, Vec<usize>>,
}

impl Graph {
    fn new() -> Self {
        Self::default()
    }

    fn add_node(&mut self, node: usize) {
        self.adjacency.entry(node).or_default();
    }

    fn add_edge(&mut self, a: usize, b: usize) {
        self.add_node(a);
        self.add_node(b);

        self.adjacency.get_mut(&a).unwrap().push(b);
        self.adjacency.get_mut(&b).unwrap().push(a);
    }

    fn neighbors(&self, node: usize) -> Option<&[usize]> {
        self.adjacency.get(&node).map(Vec::as_slice)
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
    let g = input.parse::<Graph>().expect("unable to parse graph");
    String::new()
}

pub fn part2(_input: &str) -> String {
    todo!()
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
    fn test_part2() {
        let expected_output = "";
        assert_eq!(part2(SAMPLE_INPUT), expected_output);
    }
}
