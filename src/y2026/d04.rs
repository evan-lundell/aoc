// https://adventofcode.com/2026/day/4

fn can_print_with(barcode: &[char], size: usize) -> bool {
    let mut instructions = barcode[0..size].to_vec();
    for sequence in barcode.chunks(size).skip(1) {
        for (instruction, &color) in instructions.iter_mut().zip(sequence) {
            if *instruction == '?' {
                *instruction = color;
            } else if color != '?' && *instruction != color {
                return false;
            }
        }
    }

    true
}

fn calculate_barcode_cost(barcode: &str) -> usize {
    let barcode_trimmed: Vec<char> = barcode.trim_matches('?').chars().collect();
    if barcode_trimmed.is_empty() {
        return 1;
    }

    (1..=barcode_trimmed.len())
        .find(|&sequence_size| can_print_with(&barcode_trimmed, sequence_size))
        .expect("the full barcode length always works")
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
