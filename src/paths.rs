use std::path::{Path, PathBuf};

pub fn get_project_root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

pub fn get_input_file_path(year: u32, day: u32) -> PathBuf {
    let padded_day = format!("{:02}", day);
    get_project_root().join(format!("inputs/{year}/d{padded_day}.txt"))
}
