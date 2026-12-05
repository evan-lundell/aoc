// https://adventofcode.com/2026/day/5
use std::collections::{HashSet, VecDeque};
use std::str::FromStr;

use anyhow::{Context, ensure};

#[derive(Debug, Clone, PartialEq)]
enum Button {
    Append(String),
    Multiply(u64),
    Divide(u64),
    Replace { from: String, to: String },
    ToOctal,
    Backspace,
}

impl Button {
    fn apply(&self, current_value: u64) -> u64 {
        match self {
            Self::Append(number_to_append) => {
                let mut current_value_as_string = current_value.to_string();
                current_value_as_string.push_str(number_to_append);
                current_value_as_string
                    .parse()
                    .expect("unable to parse appended value")
            }
            Self::Backspace => current_value / 10,
            Self::Divide(divisor) => current_value / divisor,
            Self::Multiply(multiplier) => current_value * multiplier,
            Self::Replace { from, to } => current_value
                .to_string()
                .replace(from, to)
                .parse()
                .expect("unable to parse replaced value"),
            Self::ToOctal => format!("{current_value:o}")
                .parse()
                .expect("unable to parse octal value"),
        }
    }
}

impl FromStr for Button {
    type Err = anyhow::Error;

    fn from_str(button_text: &str) -> Result<Self, Self::Err> {
        Ok(match button_text {
            "oct" => Self::ToOctal,
            "bksp" => Self::Backspace,
            _ => {
                if let Some(rest) = button_text.strip_prefix('*') {
                    Self::Multiply(
                        rest.parse()
                            .with_context(|| format!("unable to parse {rest}"))?,
                    )
                } else if let Some(rest) = button_text.strip_prefix('/') {
                    Self::Divide(
                        rest.parse()
                            .with_context(|| format!("unable to parse {rest}"))?,
                    )
                } else if let Some((from, to)) = button_text.split_once("->") {
                    Self::Replace {
                        from: from.to_string(),
                        to: to.to_string(),
                    }
                } else {
                    ensure!(
                        !button_text.is_empty() && button_text.chars().all(|c| c.is_ascii_digit()),
                        "append value '{button_text}' is not a number"
                    );
                    Self::Append(button_text.to_string())
                }
            }
        })
    }
}

fn get_buttons(input: &str) -> anyhow::Result<Vec<Button>> {
    input
        .split(' ')
        .map(|s| s.trim_matches(|c| c == '[' || c == ']'))
        .map(str::parse)
        .collect()
}

fn calculate_all_possible(
    buttons: &[Button],
    max_presses: Option<usize>,
    screen_size: Option<u32>,
) -> HashSet<u64> {
    let mut possible_values = HashSet::from([0]);
    let mut worklist = VecDeque::from([(0, 0)]);
    let value_upper_bound = screen_size.map(|s| 10_u64.pow(s));

    while let Some((value, pressed_count)) = worklist.pop_front() {
        if max_presses.is_some_and(|mp| pressed_count >= mp) {
            continue;
        }
        for b in buttons {
            let new_value = b.apply(value);
            if value_upper_bound.is_none_or(|bound| new_value < bound)
                && possible_values.insert(new_value)
            {
                worklist.push_back((new_value, pressed_count + 1));
            }
        }
    }

    possible_values
}

pub fn part1(input: &str) -> String {
    let buttons = get_buttons(input).expect("failed to parse buttons");
    calculate_all_possible(&buttons, Some(3), None)
        .into_iter()
        .sum::<u64>()
        .to_string()
}

pub fn part2(input: &str) -> String {
    let buttons = get_buttons(input).expect("failed to parse buttons");
    calculate_all_possible(&buttons, None, Some(4))
        .into_iter()
        .sum::<u64>()
        .to_string()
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

    #[test]
    fn test_button_from_str() -> anyhow::Result<()> {
        let cases = [
            ("9", Button::Append("9".to_string())),
            ("*2", Button::Multiply(2)),
            ("/3", Button::Divide(3)),
            (
                "1->8",
                Button::Replace {
                    from: "1".to_string(),
                    to: "8".to_string(),
                },
            ),
            ("oct", Button::ToOctal),
            ("bksp", Button::Backspace),
        ];

        let err_cases = ["", "abc", "*x"];

        for (input, output) in cases {
            let button = input
                .parse::<Button>()
                .with_context(|| format!("failed to parse label {input}"))?;
            assert_eq!(button, output, "wrong button for label {input}");
        }

        for err_case in err_cases {
            assert_eq!(err_case.parse::<Button>().is_err(), true);
        }

        Ok(())
    }
}
