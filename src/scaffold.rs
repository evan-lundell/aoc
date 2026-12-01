use anyhow::{Context, Result, bail};
use std::fs;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;

const DAY_TEMPLATE: &str = include_str!("../templates/day.rs.tmpl");
const MOD_TEMPLATE: &str = include_str!("../templates/mod.rs.tmpl");

pub fn new_day(year: u32, day: u32) -> Result<()> {
    let padded_day = format!("{:02}", day);
    let root_path = Path::new(env!("CARGO_MANIFEST_DIR"));

    let year_folder_path = root_path.join(format!("src/y{year}"));
    let year_mod_file_path = year_folder_path.join("mod.rs");
    let day_file_path = year_folder_path.join(format!("d{padded_day}.rs"));
    let input_folder_path = root_path.join(format!("inputs/{year}"));
    let input_file_path = input_folder_path.join(format!("d{padded_day}.txt"));

    if day_file_path.exists() {
        bail!("{} already exists", day_file_path.display());
    }

    fs::create_dir_all(&year_folder_path)
        .with_context(|| format!("unable to create directory {}", year_folder_path.display()))?;
    fs::create_dir_all(&input_folder_path)
        .with_context(|| format!("unable to create directory {}", input_folder_path.display()))?;

    if !year_mod_file_path.exists() {
        let mod_file_contents = replace_placeholders(MOD_TEMPLATE, year, day, &padded_day);
        fs::write(&year_mod_file_path, &mod_file_contents).with_context(|| {
            format!("unable to create mod file {}", year_mod_file_path.display())
        })?;
        print!("Mod file {} created", year_mod_file_path.display());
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

    Ok(())
}

fn replace_placeholders(text: &str, year: u32, day: u32, padded_day: &str) -> String {
    text.replace("{{YEAR}}", &year.to_string())
        .replace("{{DAY}}", &day.to_string())
        .replace("{{DAY_PADDED}}", padded_day)
}
