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

fn squares(input_grid: InputGrid, count_rotated: bool) -> i32 {
    let InputGrid {
        grid,
        height,
        width,
    } = input_grid;
    let mut squares = 0;
    for row_index in 0..(height - 1) {
        for column_index in 0..width {
            if grid[row_index][column_index] != '#' {
                continue;
            }

            // grid[row_index][column_index] is a potential top left, try to find top right
            for next_index in (column_index + 1)..width {
                if grid[row_index][next_index] != '#' {
                    continue;
                }

                // grid[row_index][column_index] is potential top right, check bottom left and bottom right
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

            // rotated squares cannot have a "top left" corner at the edge of a row or on the bottom 2 rows
            if !count_rotated
                || column_index == 0
                || column_index == width - 1
                || row_index >= height - 2
            {
                continue;
            }

            let max_shift = std::cmp::min(height - 2 - row_index, column_index);
            for units_shifted in 1..=max_shift {
                for next_index in (column_index + 1)..width {
                    if grid[row_index + units_shifted][next_index] != '#' {
                        continue;
                    }
                    let side_length = next_index - (column_index - units_shifted);
                    if side_length + row_index >= height
                        || side_length + (column_index - units_shifted) >= width
                    {
                        continue;
                    }
                    if grid[(row_index + side_length) - units_shifted][column_index - units_shifted]
                        == '#'
                        && grid[row_index + side_length][next_index - units_shifted] == '#'
                    {
                        squares += 1;
                    }
                }
            }
        }
    }

    squares
}

pub fn part1(input: &str) -> String {
    squares(grid(input), false).to_string()
}

pub fn part2(input: &str) -> String {
    squares(grid(input), true).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const ONE_NORMAL_ONE_ROTATED: &str = "#...#
.....
.....
.....
#...#";

    const ZERO_NORMAL_ONE_ROTATED: &str = ".#...
....#
.....
#....
...#.";

    const FIVE_NORMAL_SIX_ROTATED: &str = "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";

    const NINETYONE_NORMAL_ONEHUNDREDNINETYSIX_ROTATED: &str = "#######
#######
#######
#######
#######
#######
#######";

    #[test]
    fn test_part1_one_normal_one_rotated() {
        assert_eq!(part1(ONE_NORMAL_ONE_ROTATED), "1");
    }

    #[test]
    fn test_part1_zero_normal_one_rotated() {
        assert_eq!(part1(ZERO_NORMAL_ONE_ROTATED), "0");
    }

    #[test]
    fn test_part1_five_normal_six_rotated() {
        assert_eq!(part1(FIVE_NORMAL_SIX_ROTATED), "5");
    }

    #[test]
    fn test_part1_ninteyone_normal_onehundredninetysix_rotated() {
        assert_eq!(part1(NINETYONE_NORMAL_ONEHUNDREDNINETYSIX_ROTATED), "91");
    }

    #[test]
    fn test_part2_one_normal_one_rotated() {
        assert_eq!(part2(ONE_NORMAL_ONE_ROTATED), "1");
    }

    #[test]
    fn test_part2_zero_normal_one_rotated() {
        assert_eq!(part2(ZERO_NORMAL_ONE_ROTATED), "1");
    }

    #[test]
    fn test_part2_five_normal_six_rotated() {
        assert_eq!(part2(FIVE_NORMAL_SIX_ROTATED), "6");
    }

    #[test]
    fn test_part2_ninteyone_normal_onehundredninetysix_rotated() {
        assert_eq!(part2(NINETYONE_NORMAL_ONEHUNDREDNINETYSIX_ROTATED), "196");
    }
}
