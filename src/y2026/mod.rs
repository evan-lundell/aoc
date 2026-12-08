// 2026
use crate::runner::Solution;

pub mod d01;
pub mod d02;
pub mod d03;
pub mod d04;
pub mod d05;
pub mod d06;
pub mod d07;
pub mod d08;
// scaffold: new modules are inserted above this line

pub fn get_day(day: u32) -> Option<(Solution, Solution)> {
    match day {
        1 => Some((d01::part1, d01::part2)),
        2 => Some((d02::part1, d02::part2)),
        3 => Some((d03::part1, d03::part2)),
        4 => Some((d04::part1, d04::part2)),
        5 => Some((d05::part1, d05::part2)),
        6 => Some((d06::part1, d06::part2)),
        7 => Some((d07::part1, d07::part2)),
        8 => Some((d08::part1, d08::part2)),
        // scaffold: new days are inserted above this line
        _ => None,
    }
}
