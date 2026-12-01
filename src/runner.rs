use crate::paths;
use anyhow::{Context, Result, bail};
use std::fs;
use std::time::Instant;

pub type Solution = fn(&str) -> String;

fn get_functions(year: u32, day: u32) -> Option<(Solution, Solution)> {
    match year {
        2026 => crate::y2026::get_day(day),
        // scaffold: new years are inserted above this line
        _ => None,
    }
}

pub fn run(year: u32, day: u32, part: Option<u32>) -> Result<()> {
    let (part1, part2) = get_functions(year, day)
        .with_context(|| format!("unable to get functions for year {year} day {day}"))?;
    let input_file_path = paths::get_input_file_path(year, day);
    let input = fs::read_to_string(&input_file_path)
        .with_context(|| format!("unable to open input {}", input_file_path.display()))?;
    if input.is_empty() {
        bail!("input {} is empty", input_file_path.display());
    }

    let functions: Vec<(u32, Solution)> = match part {
        Some(1) => vec![(1, part1)],
        Some(2) => vec![(2, part2)],
        None => vec![(1, part1), (2, part2)],
        Some(unsupported_part) => bail!("unsupported part {unsupported_part}"),
    };

    for (part, function) in functions {
        println!("Running year {year}, day {day}, part {part}");
        let start = Instant::now();
        let output = function(&input);
        let duration = start.elapsed();
        println!(
            "Year {}, day {}, part {} finished in {:?}",
            year, day, part, duration
        );
        println!("Answer: {}", output);
    }

    Ok(())
}
