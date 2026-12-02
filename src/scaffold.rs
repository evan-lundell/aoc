use anyhow::{Context, Result, bail};
use std::fs;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;

use crate::download;
use crate::paths;

const DAY_TEMPLATE: &str = include_str!("../templates/day.rs.tmpl");
const MOD_TEMPLATE: &str = include_str!("../templates/mod.rs.tmpl");

const MOD_FILE_MOD_MARKER: &str = "// scaffold: new modules are inserted above this line";
const MOD_FILE_GET_DAY_MARKER: &str = "        // scaffold: new days are inserted above this line";
const RUNNER_FILE_YEAR_MARKER: &str = "        // scaffold: new years are inserted above this line";
const MAIN_FILE_MARKER: &str = "// scaffold: new years are inserted above this line";

pub fn new_day(year: u32, day: u32) -> Result<()> {
    let padded_day = format!("{day:02}");
    let root_path = paths::get_project_root();

    let year_folder_path = root_path.join(format!("src/y{year}"));
    let year_mod_file_path = year_folder_path.join("mod.rs");
    let day_file_path = year_folder_path.join(format!("d{padded_day}.rs"));
    let input_file_path = paths::get_input_file_path(year, day);
    let input_folder_path = input_file_path
        .parent()
        .with_context(|| format!("unable to get parent for {}", input_file_path.display()))?;
    let runner_file_path = root_path.join("src/runner.rs");

    if day_file_path.exists() {
        bail!("{} already exists", day_file_path.display());
    }

    fs::create_dir_all(&year_folder_path)
        .with_context(|| format!("unable to create directory {}", year_folder_path.display()))?;
    fs::create_dir_all(input_folder_path)
        .with_context(|| format!("unable to create directory {}", input_folder_path.display()))?;

    if !year_mod_file_path.exists() {
        let mod_file_contents = replace_placeholders(MOD_TEMPLATE, year, day, &padded_day);
        fs::write(&year_mod_file_path, &mod_file_contents).with_context(|| {
            format!("unable to create mod file {}", year_mod_file_path.display())
        })?;
        println!("Mod file {} created", year_mod_file_path.display());
    }

    let mut day_file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&day_file_path)
        .with_context(|| format!("unable to open file {}", day_file_path.display()))?;

    let day_file_contents = replace_placeholders(DAY_TEMPLATE, year, day, &padded_day);
    day_file
        .write_all(day_file_contents.as_bytes())
        .with_context(|| format!("unable to write file {}", day_file_path.display()))?;
    println!("File {} created", day_file_path.display());

    if input_file_path.exists() {
        println!(
            "File {} already exists, skipping creation",
            input_file_path.display()
        );
    } else {
        fs::write(&input_file_path, "")
            .with_context(|| format!("unable to create file {}", input_file_path.display()))?;
        println!("Input file {} created", input_file_path.display());
    }

    insert_above_marker(
        &year_mod_file_path,
        MOD_FILE_MOD_MARKER,
        &format!("pub mod d{padded_day};"),
    )?;

    insert_above_marker(
        &root_path.join("src/main.rs"),
        MAIN_FILE_MARKER,
        &format!("mod y{year};"),
    )?;

    insert_above_marker(
        &year_mod_file_path,
        MOD_FILE_GET_DAY_MARKER,
        &format!("        {day} => Some((d{padded_day}::part1, d{padded_day}::part2)),"),
    )?;

    insert_above_marker(
        &runner_file_path,
        RUNNER_FILE_YEAR_MARKER,
        &format!("        {year} => crate::y{year}::get_day(day),"),
    )?;

    if let Err(err) = download::download_and_write_input_file(year, day) {
        eprintln!(
            "Downloading the input for year {year} day {day} failed with the following error: {err:#}\nRun `cargo input {year} {day}` to try again."
        );
    }

    Ok(())
}

fn replace_placeholders(text: &str, year: u32, day: u32, padded_day: &str) -> String {
    text.replace("{{YEAR}}", &year.to_string())
        .replace("{{DAY}}", &day.to_string())
        .replace("{{DAY_PADDED}}", padded_day)
}

fn insert_above_marker(file_path: &Path, marker_text: &str, line_to_insert: &str) -> Result<()> {
    let mut file_content = fs::read_to_string(file_path)
        .with_context(|| format!("unable to read file {}", file_path.display()))?;

    let line_to_insert_trimmed = line_to_insert.trim();
    if file_content
        .lines()
        .any(|line| line.trim() == line_to_insert_trimmed)
    {
        println!(
            "'{}' already present in {}",
            line_to_insert_trimmed,
            file_path.display()
        );
        return Ok(());
    }

    let position = file_content
        .find(marker_text)
        .with_context(|| format!("marker not found in file {}", file_path.display()))?;
    file_content.insert_str(position, &format!("{line_to_insert}\n"));

    fs::write(file_path, file_content)
        .with_context(|| format!("unable to write to file {}", file_path.display()))?;

    println!(
        "Inserted '{}' into {}",
        line_to_insert_trimmed,
        file_path.display()
    );
    Ok(())
}
