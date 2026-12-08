// https://adventofcode.com/2026/day/7
use anyhow::{Context, Error, Result};
use num_rational::Rational64;
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::fmt;
use std::ops::{Add, Div, Mul, Sub};
use std::str::FromStr;

const LOCATION_INDEX: usize = 0;
const COMMAND_INDEX: usize = 2;
const AT_COORDS_INDEX: usize = 3;
const OFFSET_FROM_INDEX: usize = 4;
const BETWEEN_FIRST_LOCATION_INDEX: usize = 3;
const BETWEEN_SECOND_LOCATION_INDEX: usize = 5;
const SHOVEL: &str = "SHOVEL";
const X: &str = "X";

#[derive(Debug, Clone, PartialEq, Default)]
struct Linear {
    coefs: BTreeMap<usize, Rational64>,
    constant: Rational64,
}

impl Linear {
    fn number(constant: Rational64) -> Self {
        Self {
            constant,
            ..Default::default()
        }
    }

    fn symbol(id: usize) -> Self {
        Self {
            coefs: BTreeMap::from([(id, Rational64::from(1))]),
            constant: Rational64::from_integer(0),
        }
    }

    fn as_number(&self) -> Option<Rational64> {
        if self.coefs.is_empty() {
            Some(self.constant)
        } else {
            None
        }
    }

    fn add_scaled(&mut self, other: &Linear, factor: Rational64) {
        self.constant += other.constant * factor;
        for (id, other_coef) in &other.coefs {
            let coef = self.coefs.entry(*id).or_insert(Rational64::from_integer(0));
            *coef += *other_coef * factor;
        }
        self.coefs
            .retain(|_, coef| *coef != Rational64::from_integer(0));
    }

    fn substitute(&mut self, id: usize, expresson: &Linear) {
        if let Some(c) = self.coefs.remove(&id) {
            self.add_scaled(expresson, c);
        }
    }

    fn solve_eq(self, other: Self) -> Option<(usize, Linear)> {
        let mut difference = self - other;
        let (id, coef) = difference.coefs.pop_first()?;
        Some((id, difference / -coef))
    }
}

impl Add for Linear {
    type Output = Self;

    fn add(mut self, rhs: Self) -> Self::Output {
        self.add_scaled(&rhs, Rational64::from_integer(1));
        self
    }
}

impl Sub for Linear {
    type Output = Self;

    fn sub(mut self, rhs: Self) -> Self::Output {
        self.add_scaled(&rhs, Rational64::from_integer(-1));
        self
    }
}

impl Mul<Rational64> for Linear {
    type Output = Self;

    fn mul(mut self, rhs: Rational64) -> Self::Output {
        for coef in self.coefs.values_mut() {
            *coef *= rhs;
        }
        self.constant *= rhs;
        self
    }
}

impl Div<Rational64> for Linear {
    type Output = Self;

    fn div(mut self, rhs: Rational64) -> Self::Output {
        for coef in self.coefs.values_mut() {
            *coef /= rhs;
        }
        self.constant /= rhs;
        self
    }
}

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

    fn component(self, axis: Axis) -> i64 {
        match axis {
            Axis::X => i64::from(self.x),
            Axis::Y => i64::from(self.y),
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

impl<'a> Command<'a> {
    fn location(&self) -> &'a str {
        match self {
            Self::At { location, .. }
            | Self::From { location, .. }
            | Self::Between { location, .. } => location,
        }
    }

    fn names(&self) -> Vec<&'a str> {
        match self {
            Self::At { location, .. } => vec![location],
            Self::From {
                location,
                from_location,
                ..
            } => vec![location, from_location],
            Self::Between {
                location,
                first_location,
                second_location,
            } => vec![location, first_location, second_location],
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Axis {
    X,
    Y,
}

enum Outcome<'a> {
    Learned { location: &'a str, value: Linear },
    Solved { symbol: usize, value: Linear },
    Nothing,
}

fn parse_commands(input: &str) -> Result<Vec<Command<'_>>> {
    let mut commands = Vec::new();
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
        commands.push(command);
    }

    Ok(commands)
}

fn find_location(location_name: &str, commands: &HashMap<&str, &Command<'_>>) -> Coords {
    let mut command_queue = VecDeque::new();
    command_queue.push_back(&commands[location_name]);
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

    location_map[location_name]
}

fn solve_outcome<'a>(linear1: Linear, linear2: Linear) -> Outcome<'a> {
    linear1
        .solve_eq(linear2)
        .map_or(Outcome::Nothing, |(symbol, value)| Outcome::Solved {
            symbol,
            value,
        })
}

fn examine<'a>(
    command: &Command<'a>,
    axis: Axis,
    known_values: &HashMap<&'a str, Linear>,
) -> Outcome<'a> {
    match command {
        Command::At { location, point } => {
            let value = Linear::number(Rational64::from_integer(point.component(axis)));
            match known_values.get(location) {
                None => Outcome::Learned { location, value },
                Some(known) => solve_outcome(known.clone(), value),
            }
        }
        Command::Between {
            location,
            first_location,
            second_location,
        } => {
            let two_rational = Rational64::from_integer(2);
            match (
                known_values.get(location).cloned(),
                known_values.get(first_location).cloned(),
                known_values.get(second_location).cloned(),
            ) {
                (None, Some(a), Some(b)) => Outcome::Learned {
                    location,
                    value: (a + b) / two_rational,
                },
                (Some(loc), None, Some(b)) => Outcome::Learned {
                    location: first_location,
                    value: loc * two_rational - b,
                },
                (Some(loc), Some(a), None) => Outcome::Learned {
                    location: second_location,
                    value: loc * two_rational - a,
                },
                (Some(loc), Some(a), Some(b)) => solve_outcome(loc, (a + b) / two_rational),
                _ => Outcome::Nothing,
            }
        }
        Command::From {
            location,
            from_location,
            offset,
        } => {
            let offset = Linear::number(Rational64::from_integer(offset.component(axis)));
            match (
                known_values.get(location).cloned(),
                known_values.get(from_location).cloned(),
            ) {
                (None, Some(from)) => Outcome::Learned {
                    location,
                    value: from + offset,
                },
                (Some(loc), None) => Outcome::Learned {
                    location: from_location,
                    value: loc - offset,
                },
                (Some(loc), Some(from)) => solve_outcome(loc, from + offset),
                (None, None) => Outcome::Nothing,
            }
        }
    }
}

fn solve_axis<'a>(commands: &[Command<'a>], axis: Axis) -> HashMap<&'a str, Linear> {
    let mut known_values = HashMap::new();
    let mut next_symbol = 0;
    loop {
        let mut progress = false;
        for command in commands {
            match examine(command, axis, &known_values) {
                Outcome::Learned { location, value } => {
                    known_values.insert(location, value);
                    progress = true;
                }
                Outcome::Solved {
                    symbol,
                    value: solution,
                } => {
                    for value in known_values.values_mut() {
                        value.substitute(symbol, &solution);
                    }
                    progress = true;
                }
                Outcome::Nothing => (),
            }
        }
        if !progress {
            if let Some(loc) = commands
                .iter()
                .flat_map(Command::names)
                .find(|l| !known_values.contains_key(l))
            {
                known_values.insert(loc, Linear::symbol(next_symbol));
                next_symbol += 1;
            } else {
                break;
            }
        }
    }

    known_values
}

fn find_coordinate(location: &str, commands: &[Command<'_>], axis: Axis) -> i32 {
    let known_values = solve_axis(commands, axis);
    let number = known_values
        .get(location)
        .expect("failed to find value")
        .as_number()
        .expect("failed to get number");
    assert!(
        number.is_integer(),
        "{location} is not whole number on this axis"
    );
    i32::try_from(number.to_integer()).expect("failed to convert to i32")
}

pub fn part1(input: &str) -> String {
    let commands = parse_commands(input).expect("failed to parse commands");
    let commands_map = commands
        .iter()
        .map(|c| (c.location(), c))
        .collect::<HashMap<_, _>>();
    find_location(SHOVEL, &commands_map).to_string()
}

pub fn part2(input: &str) -> String {
    let commands = parse_commands(input).expect("failed to parse commands");
    let x_coord = find_coordinate(X, &commands, Axis::X);
    let y_coord = find_coordinate(X, &commands, Axis::Y);
    Coords {
        x: x_coord,
        y: y_coord,
    }
    .to_string()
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
    fn test_linear() {
        let mut x = Linear::symbol(0);
        let mut shovel = x.clone() + Linear::number(Rational64::from_integer(10));
        let a = Linear::number(Rational64::from_integer(0));
        let midpoint = (shovel.clone() + x.clone()) / Rational64::from_integer(2);

        let (answer1_id, answer1_linear) = midpoint
            .clone()
            .solve_eq(a.clone())
            .expect("failed to get answer1");
        let (answer2_id, answer2_linear) = a.solve_eq(midpoint).expect("failed to get answer2");
        x.substitute(answer1_id, &answer1_linear);
        shovel.substitute(answer1_id, &answer1_linear);

        assert_eq!(
            (Linear::symbol(0) + Linear::number(Rational64::from_integer(1)) - Linear::symbol(0))
                .as_number(),
            Some(Rational64::from_integer(1))
        );
        assert_eq!(answer1_id, 0);
        assert_eq!(
            answer1_linear.as_number(),
            Some(Rational64::from_integer(-5))
        );
        assert_eq!(answer2_id, answer1_id);
        assert_eq!(answer2_linear, answer1_linear);
        assert_eq!(x.as_number(), Some(Rational64::from_integer(-5)));
        assert_eq!(shovel.as_number(), Some(Rational64::from_integer(5)));
    }

    #[test]
    fn test_solve_axis() {
        // A is at 5,20
        // B is -3,+30 from A
        // C is at 6,25
        // C is -2,+10 from D
        // D is between C and E
        let commands = [
            Command::From {
                location: "B",
                from_location: "A",
                offset: Coords { x: -3, y: 30 },
            },
            Command::At {
                location: "A",
                point: Coords { x: 5, y: 20 },
            },
            Command::At {
                location: "C",
                point: Coords { x: 6, y: 25 },
            },
            Command::From {
                location: "C",
                from_location: "D",
                offset: Coords { x: -2, y: 10 },
            },
            Command::Between {
                location: "D",
                first_location: "C",
                second_location: "E",
            },
        ];

        // A: 5
        // B: 2
        // C: 6
        // D: 8
        // E: 10
        let known_values = solve_axis(&commands, Axis::X);

        assert_eq!(
            known_values["A"].as_number(),
            Some(Rational64::from_integer(5))
        );
        assert_eq!(
            known_values["B"].as_number(),
            Some(Rational64::from_integer(2))
        );
        assert_eq!(
            known_values["C"].as_number(),
            Some(Rational64::from_integer(6))
        );
        assert_eq!(
            known_values["D"].as_number(),
            Some(Rational64::from_integer(8))
        );
        assert_eq!(
            known_values["E"].as_number(),
            Some(Rational64::from_integer(10))
        );
    }

    #[test]
    fn test_solve_axis_cycle() {
        // A is at 0,0
        // A is between SHOVEL and X
        // SHOVEL is +10,+10 from X
        // G is +0,-0 from H

        let commands = [
            Command::From {
                location: "G",
                from_location: "H",
                offset: Coords { x: 0, y: 0 },
            },
            Command::At {
                location: "A",
                point: Coords { x: 0, y: 0 },
            },
            Command::Between {
                location: "A",
                first_location: "SHOVEL",
                second_location: "X",
            },
            Command::From {
                location: "SHOVEL",
                from_location: "X",
                offset: Coords { x: 10, y: 10 },
            },
        ];

        // X: -5, -5
        // SHOVEL: 5, 5
        // A: 0, 0
        // G: unknown
        // H: unknown
        let known_values = solve_axis(&commands, Axis::Y);

        assert_eq!(
            known_values["X"].as_number(),
            Some(Rational64::from_integer(-5))
        );
        assert_eq!(
            known_values["SHOVEL"].as_number(),
            Some(Rational64::from_integer(5))
        );
        assert_eq!(
            known_values["A"].as_number(),
            Some(Rational64::from_integer(0))
        );
        assert_eq!(known_values["G"].as_number(), None);
        assert_eq!(known_values["H"].as_number(), None);
    }

    #[test]
    fn test_linear_two_symbols() {
        // s0 + s1 = 10
        // s0 - s1 = 2
        let s0 = Linear::symbol(0);
        let s1 = Linear::symbol(1);
        let eq1 = s0.clone() + s1.clone();
        let mut eq2 = s0 - s1;

        // Equation 1 gives s0 = 10 - s1, which still contains a symbol
        let (id0, mut s0_value) = eq1
            .solve_eq(Linear::number(Rational64::from_integer(10)))
            .expect("failed to solve equation 1");
        assert_eq!(id0, 0);
        assert_eq!(s0_value.as_number(), None);

        // Substituting turns equation 2 into 10 - 2*s1 = 2, so s1 = 4
        eq2.substitute(id0, &s0_value);
        let (id1, s1_value) = eq2
            .solve_eq(Linear::number(Rational64::from_integer(2)))
            .expect("failed to solve equation 2");
        assert_eq!(id1, 1);
        assert_eq!(s1_value.as_number(), Some(Rational64::from_integer(4)));

        // Back-substituting s1 into s0's expression gives s0 = 6
        s0_value.substitute(id1, &s1_value);
        assert_eq!(s0_value.as_number(), Some(Rational64::from_integer(6)));
    }

    const PART2_INPUT: &str = "\
A is at 0,0
A is between SHOVEL and X
SHOVEL is +10,+10 from X
G is +0,-0 from H";

    #[test]
    fn test_part2() {
        let expected_output = "-5,-5";
        assert_eq!(part2(PART2_INPUT), expected_output);
    }
}
