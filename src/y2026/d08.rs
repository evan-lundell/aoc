// https://adventofcode.com/2026/day/8
use std::str::FromStr;

use anyhow::{Context, Error, Result, bail};

#[derive(Debug)]
struct PasswordInfo {
    seed: String,
    start: usize,
    length: usize,
}

impl FromStr for PasswordInfo {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> {
        let lines: Vec<_> = s.lines().collect();
        if lines.len() != 3 {
            bail!("input must contain 3 lines");
        }

        let (_, seed_str) = lines[0]
            .split_once(": ")
            .with_context(|| format!("unable to split {} to find seed", lines[0]))?;
        let (_, start_str) = lines[1]
            .split_once(": ")
            .with_context(|| format!("unable to split {} to find start", lines[1]))?;
        let (_, length_str) = lines[2]
            .split_once(": ")
            .with_context(|| format!("unable to split {} to find length", lines[2]))?;

        Ok(Self {
            seed: seed_str.to_string(),
            start: start_str
                .parse::<usize>()
                .with_context(|| format!("unable to parse {start_str} for start"))?,
            length: length_str
                .parse::<usize>()
                .with_context(|| format!("unable to parse {length_str} for length"))?,
        })
    }
}

fn find_password(password_info: &PasswordInfo) -> String {
    let mut password_vec: Vec<_> = password_info.seed.chars().collect();
    let mut n = 1;
    while password_vec.len() < password_info.start + password_info.length {
        let old_length = password_vec.len();
        password_vec.extend_from_within((n - 1)..((n - 1) + n));
        password_vec[old_length..].reverse();
        n += 1;
    }

    password_vec[(password_info.start - 1)..((password_info.start - 1) + password_info.length)]
        .iter()
        .collect()
}

pub fn part1(input: &str) -> String {
    find_password(
        &input
            .parse::<PasswordInfo>()
            .expect("failed to parse password info from input"),
    )
}

pub fn part2(_input: &str) -> String {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_INPUT: &str = "\
Seed: abcde
Password start: 60
Password length: 8";

    #[test]
    fn test_part1() {
        let expected_output = "dceacbed";
        assert_eq!(part1(SAMPLE_INPUT), expected_output);
    }

    #[test]
    fn test_part2() {
        let expected_output = "";
        assert_eq!(part2(SAMPLE_INPUT), expected_output);
    }
}
