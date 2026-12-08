// https://adventofcode.com/2026/day/8
use std::str::FromStr;

use anyhow::{Context, Error, Result, bail};

const START_MODIFIER: usize = 100_000_000_000_000;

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

fn find_password_smart(password_info: &PasswordInfo) -> String {
    let mut password: Vec<char> = Vec::new();
    for password_index in 0..password_info.length {
        let mut index = (password_info.start - 1) + password_index;
        loop {
            if let Some(c) = password_info.seed.chars().nth(index) {
                password.push(c);
                break;
            }

            index = find_previous_index(index, password_info.seed.len());
        }
    }

    password.iter().collect()
}

fn find_previous_index(index: usize, original_seed_length: usize) -> usize {
    let index_in_added_chars = index - original_seed_length;
    let n = step_added(index_in_added_chars);
    let total_characters_added = total_characters_added(n);
    let index_in_step = n - (total_characters_added - (index_in_added_chars));
    n + (n - (index_in_step + 1)) - 1
}

fn step_added(index: usize) -> usize {
    // (u64::isqrt((8 * (index + 1) + 1 - 1) as u64) / 2) as usize
    ((usize::isqrt(8 * (index) + 1) - 1) / 2) + 1
}

fn total_characters_added(n: usize) -> usize {
    (n * (n + 1)) / 2
}

pub fn part1(input: &str) -> String {
    find_password_smart(
        &input
            .parse::<PasswordInfo>()
            .expect("failed to parse password info from input"),
    )
}

pub fn part2(input: &str) -> String {
    let mut password_info = input
        .parse::<PasswordInfo>()
        .expect("failed to parse password info from input");
    password_info.start += START_MODIFIER;
    find_password_smart(&password_info)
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
        let expected_output = "edebcaac";
        assert_eq!(part2(SAMPLE_INPUT), expected_output);
    }
}
