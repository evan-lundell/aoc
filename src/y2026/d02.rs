// https://adventofcode.com/2026/day/2
use std::iter;

const NUMBER_OF_COLORS: usize = 6;

fn match_color_to_position(color: char) -> usize {
    match color {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("unsupported color {color}"),
    }
}

/// Finds the distance between two colors
/// If the colors are the same, the distance wraps all the way around the wheel
fn distance_between(start_position: usize, end_position: usize) -> usize {
    if start_position < end_position {
        end_position - start_position
    } else {
        NUMBER_OF_COLORS - (start_position - end_position)
    }
}

pub fn part1(input: &str) -> String {
    let mut current_color = 0;
    let mut distance_traveled = 0;
    for next in input.chars() {
        let next_color = match_color_to_position(next);
        distance_traveled += distance_between(current_color, next_color);
        current_color = next_color;
    }

    distance_traveled.to_string()
}

pub fn part2(input: &str) -> String {
    let mut counts = [0; NUMBER_OF_COLORS];
    for color in input.chars() {
        counts[match_color_to_position(color)] += 1;
    }

    let mut total_distance = 0;
    let mut previous_color = 0;

    // Iterating over the colors, starting with the first color and then working backwards through the loop
    // This is because a color is always furthest from itself, so we start on the starting value, and then move
    // to the next furthest, so working backwards through the colors
    for current_color in iter::once(0).chain((1..NUMBER_OF_COLORS).rev()) {
        if counts[current_color] == 0 {
            continue;
        }

        // this is the initial move from the previous color to the current color
        total_distance += distance_between(previous_color, current_color);

        // moving to the same color as the current color is always the farthest move, so do that as many times as possible
        total_distance += NUMBER_OF_COLORS * (counts[current_color] - 1);

        // save the current color so the next pass can figure the distance from that color to the next one
        previous_color = current_color;
    }

    total_distance.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = "obbvb";
        let expected_output = "16";
        assert_eq!(part1(input), expected_output);
    }

    #[test]
    fn test_part2() {
        let input = "vrvbvg";
        let expected_output = "33";
        assert_eq!(part2(input), expected_output);
    }
}
