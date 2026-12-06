// https://adventofcode.com/2025/day/1

use anyhow::{Context, bail};
use std::str::FromStr;

const DIAL_SIZE: u32 = 100;
const START_POSITION: u32 = 50;

#[derive(Debug)]
enum Rotation {
    Left(u32),
    Right(u32),
}

struct RotationResult {
    value: u32,
    times_passed_zero: u32,
}

impl FromStr for Rotation {
    type Err = anyhow::Error;

    fn from_str(rotation_string: &str) -> Result<Self, Self::Err> {
        let (rotation_dir_str, rotation_value_str) = rotation_string
            .split_at_checked(1)
            .with_context(|| format!("failed to split '{rotation_string}'"))?;
        let rotation_value = rotation_value_str
            .parse()
            .with_context(|| format!("unable to parse {rotation_value_str}"))?;
        Ok(match rotation_dir_str {
            "L" => Self::Left(rotation_value),
            "R" => Self::Right(rotation_value),
            _ => bail!("invalid rotation direction '{rotation_string}'"),
        })
    }
}

fn rotate_dial(current_value: u32, rotation: &Rotation) -> RotationResult {
    match rotation {
        Rotation::Left(clicks) => {
            let new_value = (DIAL_SIZE + current_value) - (clicks % DIAL_SIZE);
            RotationResult {
                value: new_value % DIAL_SIZE,
                times_passed_zero: (((DIAL_SIZE - current_value) % DIAL_SIZE) + clicks) / DIAL_SIZE,
            }
        }
        Rotation::Right(clicks) => {
            let new_value = current_value + clicks;
            RotationResult {
                value: new_value % DIAL_SIZE,
                times_passed_zero: new_value / DIAL_SIZE,
            }
        }
    }
}

fn dial_results(input: &str) -> impl Iterator<Item = RotationResult> {
    input
        .lines()
        .map(|l| l.parse::<Rotation>().expect("failed to parse rotation"))
        .scan(START_POSITION, |current_position, rotation| {
            let result = rotate_dial(*current_position, &rotation);
            *current_position = result.value;
            Some(result)
        })
}

pub fn part1(input: &str) -> String {
    dial_results(input)
        .filter(|r| r.value == 0)
        .count()
        .to_string()
}

pub fn part2(input: &str) -> String {
    dial_results(input)
        .map(|r| r.times_passed_zero)
        .sum::<u32>()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_INPUT: &str = "\
L168
L30
R48
L5
R160
L55
L1
L99
R14
L82";

    #[test]
    fn test_part1() {
        let expected_output = "3";
        assert_eq!(part1(SAMPLE_INPUT), expected_output);
    }

    #[test]
    fn test_part2() {
        let expected_output = "8";
        assert_eq!(part2(SAMPLE_INPUT), expected_output);
    }

    #[test]
    fn test_empty_string_parse() {
        assert!("".parse::<Rotation>().is_err());
    }

    #[test]
    fn test_invalid_rotation_string() {
        let invalid_strings = ["LR100", "X100", "ABCD", "1234", "L"];
        for invalid_string in invalid_strings {
            assert!(invalid_string.parse::<Rotation>().is_err());
        }
    }
}
