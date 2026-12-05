// https://adventofcode.com/2026/day/5
use std::collections::HashSet;

fn execute_command(current_value: u64, command: &str) -> u64 {
    match command {
        s if s.contains('*') => {
            let multiplier = command
                .chars()
                .last()
                .and_then(|c| c.to_digit(10))
                .unwrap_or_default();
            current_value * u64::from(multiplier)
        }
        s if s.contains('/') => {
            let divisor = command
                .chars()
                .last()
                .and_then(|c| c.to_digit(10))
                .unwrap_or(1);
            current_value / u64::from(divisor)
        }
        s if s.contains("->") => {
            let digit_to_be_replaced = command.chars().next().unwrap_or_default().to_string();
            let replacement = command.chars().last().unwrap_or_default().to_string();
            current_value
                .to_string()
                .replace(&digit_to_be_replaced, &replacement)
                .parse::<u64>()
                .unwrap_or_default()
        }
        "oct" => format!("{current_value:o}")
            .parse::<u64>()
            .unwrap_or_default(),
        "bksp" => current_value / 10,
        _ => {
            let mut current_value_as_string = current_value.to_string();
            current_value_as_string.push_str(command);
            current_value_as_string.parse::<u64>().unwrap_or_default()
        }
    }
}

fn get_commands(input: &str) -> Vec<&str> {
    input
        .split(' ')
        .map(|s| s.trim_matches(|c| c == '[' || c == ']'))
        .collect()
}

fn calculate_all_possible(value: u64, commands: &Vec<&str>, possible_values: &mut HashSet<u64>) {
    for c in commands {
        let new_value = execute_command(value, c);
        if new_value < 10_000 && !possible_values.contains(&new_value) {
            possible_values.insert(new_value);
            calculate_all_possible(new_value, commands, possible_values);
        }
    }
}

pub fn part1(input: &str) -> String {
    let commands = get_commands(input);

    let mut final_values = HashSet::new();

    for i in 0..commands.len() {
        let value_after_first_command = execute_command(0, commands[i]);
        final_values.insert(value_after_first_command);
        for j in 0..commands.len() {
            let value_after_second_command =
                execute_command(value_after_first_command, commands[j]);
            final_values.insert(value_after_second_command);
            for k in 0..commands.len() {
                final_values.insert(execute_command(value_after_second_command, commands[k]));
            }
        }
    }

    final_values.iter().sum::<u64>().to_string()
}

pub fn part2(input: &str) -> String {
    let commands = get_commands(input);
    let mut final_values = HashSet::new();
    calculate_all_possible(0, &commands, &mut final_values);

    final_values.iter().sum::<u64>().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_INPUT: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn test_part1() {
        let expected_output = "4268";
        assert_eq!(part1(SAMPLE_INPUT), expected_output);
    }

    #[test]
    fn test_part2() {
        let expected_output = "35332647";
        assert_eq!(part2(SAMPLE_INPUT), expected_output);
    }
}
