// https://adventofcode.com/2026/day/1
use std::collections::HashMap;

fn sorted_counts(input: &str) -> Vec<(u64, u32)> {
    let mut id_map = HashMap::new();
    for line in input.lines() {
        let id: u64 = line.parse().expect("not a valid number");
        *id_map.entry(id).or_default() += 1;
    }

    let mut counts: Vec<(u64, u32)> = id_map.into_iter().collect();
    counts.sort_unstable_by_key(|&(_, count)| count);

    counts
}

pub fn part1(input: &str) -> String {
    sorted_counts(input)
        .into_iter()
        .rev()
        .take(3)
        .map(|(id, _)| id)
        .product::<u64>()
        .to_string()
}

pub fn part2(input: &str) -> String {
    sorted_counts(input)
        .into_iter()
        .take(3)
        .map(|(id, _)| id)
        .product::<u64>()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_INPUT: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn test_part1() {
        let expected_output = "186276";
        assert_eq!(part1(SAMPLE_INPUT), expected_output);
    }

    #[test]
    fn test_part2() {
        let expected_output = "193050";
        assert_eq!(part2(SAMPLE_INPUT), expected_output);
    }
}
