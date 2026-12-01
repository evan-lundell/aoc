use anyhow::{Context, Result, bail};
use std::fs;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;

use crate::paths;

const DAY_TEMPLATE: &str = include_str!("../templates/day.rs.tmpl");
const MOD_TEMPLATE: &str = include_str!("../templates/mod.rs.tmpl");

const MOD_FILE_MOD_MARKER: &str = "// scaffold: new modules are inserted above this line";
const MOD_FILE_GET_DAY_MARKER: &str = "        // scaffold: new days are inserted above this line";
const RUNNER_FILE_YEAR_MARKER: &str = "        // scaffold: new years are inserted above this line";
const MAIN_FILE_MARKER: &str = "// scaffold: new years are inserted above this line";

enum MarkerInsertResult {
    Inserted,
    AlreadyPresent,
}

pub fn new_day(year: u32, day: u32) -> Result<()> {
    let padded_day = format!("{:02}", day);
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

    let mod_file_line_to_insert = format!("pub mod d{padded_day};");
    match insert_above_marker(
        &year_mod_file_path,
        MOD_FILE_MOD_MARKER,
        &mod_file_line_to_insert,
    )? {
        MarkerInsertResult::Inserted => {
            println!("Inserted '{mod_file_line_to_insert}' into mod file")
        }
        MarkerInsertResult::AlreadyPresent => {
            println!("'{mod_file_line_to_insert}' already present in mod file")
        }
    }

    let main_file_line_to_insert = format!("mod y{year};");
    match insert_above_marker(
        &root_path.join("src/main.rs"),
        MAIN_FILE_MARKER,
        &main_file_line_to_insert,
    )? {
        MarkerInsertResult::Inserted => {
            println!("Inserted '{main_file_line_to_insert}' into main file")
        }
        MarkerInsertResult::AlreadyPresent => {
            println!("'{main_file_line_to_insert}' already present in main file")
        }
    }

    let mod_file_get_day_line =
        format!("        {day} => Some((d{padded_day}::part1, d{padded_day}::part2)),");
    match insert_above_marker(
        &year_mod_file_path,
        MOD_FILE_GET_DAY_MARKER,
        &mod_file_get_day_line,
    )? {
        MarkerInsertResult::Inserted => {
            println!("Inserted '{mod_file_get_day_line}' into mod file")
        }
        MarkerInsertResult::AlreadyPresent => {
            println!("'{mod_file_get_day_line}' already present in mod file")
        }
    }

    let runner_file_line = format!("        {year} => crate::y{year}::get_day(day),");
    match insert_above_marker(
        &runner_file_path,
        RUNNER_FILE_YEAR_MARKER,
        &runner_file_line,
    )? {
        MarkerInsertResult::Inserted => {
            println!("Inserted '{runner_file_line}' into runner file")
        }
        MarkerInsertResult::AlreadyPresent => {
            println!("'{runner_file_line}' already present in runner file")
        }
    }

    Ok(())
}

fn replace_placeholders(text: &str, year: u32, day: u32, padded_day: &str) -> String {
    text.replace("{{YEAR}}", &year.to_string())
        .replace("{{DAY}}", &day.to_string())
        .replace("{{DAY_PADDED}}", padded_day)
}

fn insert_above_marker(
    file_path: &Path,
    marker_text: &str,
    line_to_insert: &str,
) -> Result<MarkerInsertResult> {
    let mut file_content = fs::read_to_string(file_path)
        .with_context(|| format!("unable to read file {}", file_path.display()))?;

    if file_content
        .lines()
        .any(|line| line.trim() == line_to_insert.trim())
    {
        return Ok(MarkerInsertResult::AlreadyPresent);
    }

    let position = file_content
        .find(marker_text)
        .with_context(|| format!("marker not found in file {}", file_path.display()))?;
    file_content.insert_str(position, &format!("{line_to_insert}\n"));

    fs::write(file_path, file_content)
        .with_context(|| format!("unable to write to file {}", file_path.display()))?;

    Ok(MarkerInsertResult::Inserted)
}
