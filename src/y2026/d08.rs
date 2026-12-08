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

        let seed_str = value_after_colon(lines[0], "seed")?;
        let start_str = value_after_colon(lines[1], "start")?;
        let length_str = value_after_colon(lines[2], "length")?;
        Ok(Self {
            seed: seed_str.to_string(),
            start: start_str
                .parse()
                .with_context(|| format!("unable to parse {start_str} for start"))?,
            length: length_str
                .parse()
                .with_context(|| format!("unable to parse {length_str} for length"))?,
        })
    }
}

fn value_after_colon<'a>(line: &'a str, label: &str) -> Result<&'a str> {
    let (_, value) = line
        .split_once(": ")
        .with_context(|| format!("unable to split {line} to find {label}"))?;
    Ok(value)
}

fn find_password(password_info: &PasswordInfo) -> String {
    let seed_bytes = password_info.seed.as_bytes();
    let mut password = String::new();
    for password_index in 0..password_info.length {
        let mut index = (password_info.start - 1) + password_index;
        loop {
            if let Some(&c) = seed_bytes.get(index) {
                password.push(char::from(c));
                break;
            }

            index = find_previous_index(index, seed_bytes.len());
        }
    }

    password
}

/// Returns the index of the character that the character at the given index is copied from
///
/// All positions in this function are 0-based.
fn find_previous_index(index: usize, original_seed_length: usize) -> usize {
    let index_in_added_chars = index - original_seed_length;
    let n = step_added(index_in_added_chars);

    // Step n's block starts right after the letters added by steps 1..n-1.
    let offset_in_step = index_in_added_chars - total_characters_added(n - 1);

    // Step n reads n letters starting at position n - 1, then writes them reversed,
    // so offset 0 comes from the last letter read and offset n - 1 from the first.
    let read_start = n - 1;
    read_start + (n - 1 - offset_in_step)
}

/// Returns the 1-based step that added the letter at this 0-based index
/// rounding down on the 0-based index gives the largest n with T(n) ≤ index, and adding 1 gives the step that wrote the letter
fn step_added(index_in_added_chars: usize) -> usize {
    ((usize::isqrt(8 * index_in_added_chars + 1) - 1) / 2) + 1
}

fn total_characters_added(n: usize) -> usize {
    (n * (n + 1)) / 2
}

pub fn part1(input: &str) -> String {
    find_password(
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
    find_password(&password_info)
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

    #[test]
    fn test_step_added() {
        assert_eq!(step_added(0), 1);
        assert_eq!(step_added(54), 10);
        assert_eq!(step_added(55), 11);
    }
}
