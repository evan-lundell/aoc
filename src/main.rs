use clap::{Parser, Subcommand};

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
}

fn main() {
    let args = Args::parse();
    match &args.command {
        Commands::New { year, day } => {
            println!("New called with '{year}' and '{day:02}'");
        }
    }
}
