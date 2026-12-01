use anyhow::Result;
use clap::{Parser, Subcommand};

mod paths;
mod runner;
mod scaffold;

mod y2026;
// scaffold: new years are inserted above this line

#[derive(Parser)]
struct Args {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Scaffolds a new question
    New {
        /// The year of the question
        #[arg(value_parser = clap::value_parser!(u32).range(2015..=2099))]
        year: u32,

        /// The day of the question
        #[arg(value_parser = clap::value_parser!(u32).range(1..=25))]
        day: u32,
    },
    /// Runs a day's solution against its input
    Solve {
        /// The year of the question
        #[arg(value_parser = clap::value_parser!(u32).range(2015..=2099))]
        year: u32,

        /// The day of the question
        #[arg(value_parser = clap::value_parser!(u32).range(1..=25))]
        day: u32,

        /// The part of the question (1 or 2). If not specified, both parts will run
        #[arg(short, long, value_parser = clap::value_parser!(u32).range(1..=2))]
        part: Option<u32>,
    },
}

fn main() -> Result<()> {
    let args = Args::parse();
    match args.command {
        Commands::New { year, day } => {
            scaffold::new_day(year, day)?;
        }
        Commands::Solve { year, day, part } => {
            runner::run(year, day, part)?;
        }
    }

    Ok(())
}
