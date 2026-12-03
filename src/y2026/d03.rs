// https://adventofcode.com/2026/day/3

struct InputGrid {
    grid: Vec<Vec<char>>,
    height: usize,
    width: usize,
}

fn grid(input: &str) -> InputGrid {
    let grid: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();
    let height = grid.len();
    let width = grid[0].len();
    InputGrid {
        grid,
        height,
        width,
    }
}

pub fn part1(input: &str) -> String {
    let InputGrid {
        grid,
        height,
        width,
    } = grid(input);
    let mut squares = 0;
    for row_index in 0..(height - 1) {
        for column_index in 0..(width - 1) {
            if grid[row_index][column_index] != '#' {
                continue;
            }
            for next_index in (column_index + 1)..width {
                if grid[row_index][next_index] != '#' {
                    continue;
                }
                let side_length = next_index - column_index;
                if row_index + side_length >= height {
                    continue;
                }
                if grid[row_index + side_length][column_index] == '#'
                    && grid[row_index + side_length][column_index + side_length] == '#'
                {
                    squares += 1;
                }
            }
        }
    }

    squares.to_string()
}

pub fn part2(_input: &str) -> String {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input1 = "#.#.#
.....
#.#.#
.....
#.#.#";
        let input2 = "#####
#####
#####
#####
#####";
        let expected_output1 = "5";
        let expected_output2 = "30";
        assert_eq!(part1(input1), expected_output1);
        assert_eq!(part1(input2), expected_output2);
    }

    #[test]
    fn test_part2() {
        let expected_output = "";
        assert_eq!(part2(""), expected_output);
    }
}
