// https://adventofcode.com/2026/day/1
use std::{cmp::Reverse, collections::HashMap};

enum SortDirection {
    Ascending,
    Descending,
}

fn solve(input: &str, direction: SortDirection) -> u64 {
    let mut id_map: HashMap<u64, u32> = HashMap::new();
    for line in input.lines() {
        let id: u64 = line.parse().expect("not a valid number");
        id_map
            .entry(id)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }

    let mut counts: Vec<_> = id_map.iter().collect();
    match direction {
        SortDirection::Ascending => counts.sort_by_key(|entry| entry.1),
        SortDirection::Descending => counts.sort_by_key(|entry| Reverse(entry.1)),
    }

    counts.iter().map(|entry| entry.0).take(3).product()
}

pub fn part1(input: &str) -> String {
    format!("{}", solve(input, SortDirection::Descending))
}

pub fn part2(input: &str) -> String {
    format!("{}", solve(input, SortDirection::Ascending))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let sample_input = "57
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
        let expected_output = "186276";
        assert_eq!(part1(sample_input), expected_output);
    }

    #[test]
    fn test_part2() {
        let sample_input = "57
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
        let expected_output = "193050";
        assert_eq!(part2(sample_input), expected_output);
    }
}
