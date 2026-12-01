const DAY_TEMPLATE: &str = include_str!("../templates/day.rs.tmpl");
const MOD_TEMPLATE: &str = include_str!("../templates/mod.rs.tmpl");

pub fn new_day(year: u32, day: u32) {
    println!("Day file:");
    let new_day_file = replace_placeholders(DAY_TEMPLATE, year, day);
    println!("{new_day_file}");

    println!();
    println!("Mod file:");
    let new_mod_file = replace_placeholders(MOD_TEMPLATE, year, day);
    println!("{new_mod_file}");
}

fn replace_placeholders(text: &str, year: u32, day: u32) -> String {
    let padded_day = format!("{:02}", day);

    text.replace("{{YEAR}}", &year.to_string())
        .replace("{{DAY}}", &day.to_string())
        .replace("{{DAY_PADDED}}", &padded_day)
}
