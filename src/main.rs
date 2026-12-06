use anyhow::Result;
use clap::{Args, Parser, Subcommand};

mod download;
mod paths;
mod runner;
mod scaffold;

mod y2025;
mod y2026;
// scaffold: new years are inserted above this line

#[derive(Parser)]
struct AocArgs {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Args)]
struct PuzzleArgs {
    /// The year of the question
    #[arg(value_parser = clap::value_parser!(u32).range(2015..=2099))]
    year: u32,

    /// The day of the question
    #[arg(value_parser = clap::value_parser!(u32).range(1..=25))]
    day: u32,
}

#[derive(Subcommand)]
enum Commands {
    /// Scaffolds a new question
    New(PuzzleArgs),
    /// Runs a day's solution against its input
    Solve {
        #[command(flatten)]
        puzzle_args: PuzzleArgs,

        /// The part of the question (1 or 2). If not specified, both parts will run
        #[arg(short, long, value_parser = clap::value_parser!(u32).range(1..=2))]
        part: Option<u32>,
    },
    /// Fetches the input for the given year and day. Requires `AOC_SESSION` env var to be set
    Fetch(PuzzleArgs),
}

fn main() -> Result<()> {
    let args = AocArgs::parse();
    match args.command {
        Commands::New(puzzle_args) => {
            scaffold::new_day(puzzle_args.year, puzzle_args.day)?;
        }
        Commands::Solve { puzzle_args, part } => {
            runner::run(puzzle_args.year, puzzle_args.day, part)?;
        }
        Commands::Fetch(puzzle_args) => {
            download::download_and_write_input_file(puzzle_args.year, puzzle_args.day)?;
        }
    }

    Ok(())
}
