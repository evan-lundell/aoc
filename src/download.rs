use std::fs;

use anyhow::{Context, Result, bail};

use crate::paths;

const AOC_SESSION_ENV_VAR: &str = "AOC_SESSION";

fn download_input_file(year: u32, day: u32) -> Result<String> {
    let session = std::env::var(AOC_SESSION_ENV_VAR)
        .with_context(|| format!("unable to get env var {AOC_SESSION_ENV_VAR}"))?
        .trim()
        .to_string();

    let uri = format!("https://adventofcode.com/{year}/day/{day}/input");
    match ureq::get(&uri)
        .header("Cookie", format!("session={session}"))
        .header(
            "User-Agent",
            "aoc-harness/0.1 (+https://github.com/evan-lundell/aoc)",
        )
        .call()
    {
        Ok(mut response) => response
            .body_mut()
            .read_to_string()
            .with_context(|| format!("unable to get body from {uri}")),
        Err(ureq::Error::StatusCode(404)) => {
            bail!("{uri} page not found, puzzle is probably not unlocked")
        }
        Err(ureq::Error::StatusCode(400 | 500)) => {
            bail!(
                "{uri} failed to load, session cookie {AOC_SESSION_ENV_VAR} is probably expired or missing"
            )
        }
        Err(err) => Err(err).with_context(|| format!("error loading page {uri}")),
    }
}

pub fn download_and_write_input_file(year: u32, day: u32) -> Result<()> {
    let input_file_path = paths::get_input_file_path(year, day);
    if fs::metadata(&input_file_path).is_ok_and(|metadata| metadata.len() > 0) {
        println!("Input file for year {year} day {day} already exists and has content");
        return Ok(());
    }

    let input = download_input_file(year, day)?;
    let input_folder_path = input_file_path
        .parent()
        .with_context(|| format!("unable to get parent for {}", input_file_path.display()))?;
    fs::create_dir_all(input_folder_path)
        .with_context(|| format!("unable to create directory {}", input_folder_path.display()))?;
    fs::write(&input_file_path, input.trim_end_matches('\n'))
        .with_context(|| format!("unable to write file {}", input_file_path.display()))?;

    println!("successfully created file {}", input_file_path.display());
    Ok(())
}
