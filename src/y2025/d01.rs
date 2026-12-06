// https://adventofcode.com/2025/day/1

use anyhow::{Context, bail};
use std::str::FromStr;

enum Rotation {
    Left(u32),
    Right(u32),
}

impl FromStr for Rotation {
    type Err = anyhow::Error;

    fn from_str(rotation_string: &str) -> Result<Self, Self::Err> {
        let (rotation_dir_str, rotation_value_str) = rotation_string.split_at(1);
        let rotation_value = rotation_value_str
            .parse::<u32>()
            .with_context(|| format!("unable to parse {rotation_value_str}"))?;
        Ok(match rotation_dir_str {
            "L" => Self::Left(rotation_value),
            "R" => Self::Right(rotation_value),
            _ => bail!("invalid rotation value '{rotation_dir_str}'"),
        })
    }
}

pub fn part1(_input: &str) -> String {
    todo!()
}

pub fn part2(_input: &str) -> String {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_INPUT: &str = "\
L68
L30
R48
L5
R60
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
        let expected_output = "";
        assert_eq!(part2(SAMPLE_INPUT), expected_output);
    }
}
