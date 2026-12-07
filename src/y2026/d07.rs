// https://adventofcode.com/2026/day/7
use anyhow::{Context, Error, Result};
use std::collections::{HashMap, VecDeque};
use std::fmt;
use std::ops::Add;
use std::str::FromStr;

const LOCATION_INDEX: usize = 0;
const COMMAND_INDEX: usize = 2;
const AT_COORDS_INDEX: usize = 3;
const OFFSET_FROM_INDEX: usize = 4;
const BETWEEN_FIRST_LOCATION_INDEX: usize = 3;
const BETWEEN_SECOND_LOCATION_INDEX: usize = 5;
const SHOVEL: &str = "SHOVEL";

#[derive(Debug, Clone, Copy)]
struct Coords {
    x: i32,
    y: i32,
}

impl FromStr for Coords {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> {
        let (x_str, y_str) = s
            .split_once(',')
            .with_context(|| format!("failed to split '{s}'"))?;

        Ok(Self {
            x: x_str
                .parse::<i32>()
                .with_context(|| format!("failed to parse x value '{x_str}'"))?,
            y: y_str
                .parse::<i32>()
                .with_context(|| format!("failed to parse y value '{y_str}'"))?,
        })
    }
}

impl fmt::Display for Coords {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{},{}", self.x, self.y)
    }
}

impl Coords {
    fn midpoint(self, other_coords: Self) -> Self {
        Self {
            x: self.x.midpoint(other_coords.x),
            y: self.y.midpoint(other_coords.y),
        }
    }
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

enum Command<'a> {
    At {
        location: &'a str,
        point: Coords,
    },
    From {
        location: &'a str,
        from_location: &'a str,
        offset: Coords,
    },
    Between {
        location: &'a str,
        first_location: &'a str,
        second_location: &'a str,
    },
}

fn parse_commands(input: &str) -> Result<HashMap<&str, Command<'_>>> {
    let mut commands = HashMap::new();
    for line in input.lines() {
        let split: Vec<_> = line.split(' ').collect();
        let location = split[LOCATION_INDEX];
        let command = match split[COMMAND_INDEX] {
            "at" => Command::At {
                location,
                point: split[AT_COORDS_INDEX].parse().with_context(|| {
                    format!("failed to parse coords {}", split[AT_COORDS_INDEX])
                })?,
            },
            "between" => Command::Between {
                location,
                first_location: split[BETWEEN_FIRST_LOCATION_INDEX],
                second_location: split[BETWEEN_SECOND_LOCATION_INDEX],
            },
            _ => Command::From {
                location,
                from_location: split[OFFSET_FROM_INDEX],
                offset: split[COMMAND_INDEX]
                    .parse()
                    .with_context(|| format!("failed to parse coords {}", split[COMMAND_INDEX]))?,
            },
        };
        commands.insert(location, command);
    }

    Ok(commands)
}

fn find_shovel(commands: &HashMap<&str, Command<'_>>) -> Coords {
    let mut command_queue = VecDeque::new();
    command_queue.push_back(&commands[SHOVEL]);
    let mut location_map: HashMap<&str, Coords> = HashMap::new();

    while let Some(command) = command_queue.pop_front() {
        match command {
            Command::At { location, point } => {
                location_map.insert(location, *point);
            }
            Command::From {
                location,
                from_location,
                offset,
            } => {
                if let Some(from_location_coords) = location_map.get(from_location).copied() {
                    let offset_location = from_location_coords + *offset;
                    location_map.insert(location, offset_location);
                } else {
                    command_queue.push_front(command);
                    command_queue.push_front(&commands[from_location]);
                }
            }
            Command::Between {
                location,
                first_location,
                second_location,
            } => {
                let first_location_lookup = location_map.get(first_location).copied();
                let second_location_lookup = location_map.get(second_location).copied();
                if let (Some(first_location_coords), Some(second_location_coords)) =
                    (first_location_lookup, second_location_lookup)
                {
                    location_map.insert(
                        location,
                        first_location_coords.midpoint(second_location_coords),
                    );
                } else {
                    command_queue.push_front(command);
                    if first_location_lookup.is_none() {
                        command_queue.push_front(&commands[first_location]);
                    }
                    if second_location_lookup.is_none() {
                        command_queue.push_front(&commands[second_location]);
                    }
                }
            }
        }
    }

    location_map[SHOVEL]
}

pub fn part1(input: &str) -> String {
    find_shovel(&parse_commands(input).expect("failed to parse commands")).to_string()
}

pub fn part2(_input: &str) -> String {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_INPUT: &str = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    #[test]
    fn test_part1() {
        let expected_output = "10185,13797";
        assert_eq!(part1(SAMPLE_INPUT), expected_output);
    }

    #[test]
    fn test_part2() {
        let expected_output = "";
        assert_eq!(part2(SAMPLE_INPUT), expected_output);
    }
}
