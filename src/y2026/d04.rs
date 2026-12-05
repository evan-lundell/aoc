// https://adventofcode.com/2026/day/4

fn are_sequences_equal(instructions: &[char], sequence: &[char]) -> bool {
    let mut instructions_iter = instructions.iter();
    let mut sequence_iter = sequence.iter();

    loop {
        match (instructions_iter.next(), sequence_iter.next()) {
            (_, None) => return true,
            (Some(&c1), Some(&c2)) if c1 == '?' || c2 == '?' || c1 == c2 => (),
            _ => return false,
        }
    }
}

fn calculate_barcode_cost(barcode: &str) -> usize {
    let barcode_trimmed: Vec<char> = barcode.trim_matches('?').chars().collect();
    if barcode_trimmed.is_empty() {
        return 1;
    }

    let mut sequence_size = 1;

    loop {
        let mut start_index = sequence_size;
        let mut end_index = (start_index + sequence_size).min(barcode_trimmed.len());
        let mut matches = true;
        let mut instructions = barcode_trimmed[0..sequence_size].to_vec();
        while start_index < end_index {
            let sequence = barcode_trimmed[start_index..end_index].to_vec();
            for i in 0..sequence.len().min(instructions.len()) {
                if instructions[i] == '?' && sequence[i] != '?' {
                    instructions[i] = sequence[i];
                }
            }
            if !are_sequences_equal(&instructions, &sequence) {
                matches = false;
                break;
            }
            start_index = end_index;
            end_index = (start_index + sequence_size).min(barcode_trimmed.len());
        }

        if matches {
            break;
        }
        sequence_size += 1;
    }

    sequence_size
}

pub fn part1(input: &str) -> String {
    input
        .lines()
        .map(calculate_barcode_cost)
        .sum::<usize>()
        .to_string()
}

pub fn part2(input: &str) -> String {
    calculate_barcode_cost(&input.replace('\n', "")).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
        let expected_output = "16";
        assert_eq!(part1(input), expected_output);
    }

    #[test]
    fn test_part2() {
        let input = "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";
        let expected_output = "16";
        assert_eq!(part2(input), expected_output);
    }
}
