// https://adventofcode.com/2026/day/3

struct Grid {
    cells: Vec<Vec<char>>,
    height: usize,
    width: usize,
}

impl Grid {
    pub fn parse(input: &str) -> Self {
        let cells: Vec<Vec<_>> = input.lines().map(|line| line.chars().collect()).collect();
        let height = cells.len();
        let width = cells[0].len();
        Self {
            cells,
            height,
            width,
        }
    }

    pub fn get(&self, row: usize, col: usize) -> Option<char> {
        self.cells.get(row).and_then(|r| r.get(col)).copied()
    }
}

fn is_marked(grid: &Grid, row: usize, col: usize) -> bool {
    grid.get(row, col) == Some('#')
}

// Counts the number of squares a grid, where a square is four marked corners. Squares can be upright (ex: (1,1), (1,3), (3,1), (3,3))
// or rotated (ex: (0,1), (1,0), (2,1), (1, 2)). Units shifted represents the max number a cells a marked cell can shift to make a square
fn count_squares_with_shift(grid: &Grid, units_shifted: usize) -> usize {
    let mut squares = 0;
    for row_index in 0..(grid.height - 1 - units_shifted) {
        for col_index in units_shifted..grid.width {
            if !is_marked(grid, row_index, col_index) {
                continue;
            }

            let left_col = col_index - units_shifted;
            squares += ((col_index + 1)..grid.width)
                .filter(|&next_index| {
                    let side_length = next_index - left_col;
                    is_marked(grid, row_index + units_shifted, next_index)
                        && is_marked(grid, (row_index + side_length) - units_shifted, left_col)
                        && is_marked(grid, row_index + side_length, next_index - units_shifted)
                })
                .count();
        }
    }

    squares
}

pub fn part1(input: &str) -> String {
    count_squares_with_shift(&Grid::parse(input), 0).to_string()
}

pub fn part2(input: &str) -> String {
    let grid = Grid::parse(input);
    (0..=(grid.height.min(grid.width)) - 2)
        .map(|units_shifted| count_squares_with_shift(&grid, units_shifted))
        .sum::<usize>()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const ONE_UPRIGHT_ONE_ROTATED: &str = "\
#...#
.....
.....
.....
#...#";

    const ZERO_UPRIGHT_ONE_ROTATED: &str = "\
.#...
....#
.....
#....
...#.";

    const FIVE_UPRIGHT_SIX_ROTATED: &str = "\
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";

    const NINETYONE_UPRIGHT_ONEHUNDREDNINETYSIX_ROTATED: &str = "\
#######
#######
#######
#######
#######
#######
#######";

    const ZERO_UPRIGHT_ZERO_ROTATED: &str = "\
.....
....#
.....
#....
...#.";

    #[test]
    fn test_part1_one_upright_one_rotated() {
        assert_eq!(part1(ONE_UPRIGHT_ONE_ROTATED), "1");
    }

    #[test]
    fn test_part1_zero_upright_one_rotated() {
        assert_eq!(part1(ZERO_UPRIGHT_ONE_ROTATED), "0");
    }

    #[test]
    fn test_part1_five_upright_six_rotated() {
        assert_eq!(part1(FIVE_UPRIGHT_SIX_ROTATED), "5");
    }

    #[test]
    fn test_part1_ninetyone_upright_onehundredninetysix_rotated() {
        assert_eq!(part1(NINETYONE_UPRIGHT_ONEHUNDREDNINETYSIX_ROTATED), "91");
    }

    #[test]
    fn test_part1_zero_upright_zero_rotated() {
        assert_eq!(part1(ZERO_UPRIGHT_ZERO_ROTATED), "0");
    }

    #[test]
    fn test_part2_one_upright_one_rotated() {
        assert_eq!(part2(ONE_UPRIGHT_ONE_ROTATED), "1");
    }

    #[test]
    fn test_part2_zero_upright_one_rotated() {
        assert_eq!(part2(ZERO_UPRIGHT_ONE_ROTATED), "1");
    }

    #[test]
    fn test_part2_five_upright_six_rotated() {
        assert_eq!(part2(FIVE_UPRIGHT_SIX_ROTATED), "6");
    }

    #[test]
    fn test_part2_ninetyone_upright_onehundredninetysix_rotated() {
        assert_eq!(part2(NINETYONE_UPRIGHT_ONEHUNDREDNINETYSIX_ROTATED), "196");
    }

    #[test]
    fn test_part2_zero_upright_zero_rotated() {
        assert_eq!(part2(ZERO_UPRIGHT_ZERO_ROTATED), "0");
    }
}
