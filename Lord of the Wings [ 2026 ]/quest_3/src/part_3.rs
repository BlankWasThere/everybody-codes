use rayon::prelude::*;

pub fn solve(input: &str) -> u64 {
    let inputs = parse_input(input);
    let mut new_inputs = Vec::with_capacity(inputs.len());

    for (standard, value) in inputs {
        let standard_str = standard.to_string();
        let value_str = value.to_string();

        let standard_str = value_str
            .chars()
            .zip(standard_str.chars().rev().cycle())
            .map(|(_, std)| std)
            .collect::<String>()
            .chars()
            .rev()
            .collect::<String>();

        new_inputs.push((
            standard_str
                .parse::<u64>()
                .unwrap_or_else(|_| panic!("{standard_str:?} is not a valid number")),
            value_str
                .parse::<u64>()
                .unwrap_or_else(|_| panic!("{value_str:?} is not a valid number")),
        ));
    }

    let mut sum = 0;
    for (standard, value) in new_inputs {
        let original = parse_value(standard, value);

        if (0..value)
            .into_par_iter()
            .find_any(|&curr| original == parse_value(standard, curr))
            .is_some()
        {
            continue;
        }

        sum += original;
    }

    sum
}

fn parse_value(mut standard: u64, mut value: u64) -> u64 {
    let mut sum = 0;
    let mut exp = 0;
    while standard > 0 {
        sum += value % 10 * (standard % 10).pow(exp);
        value /= 10;
        standard /= 10;
        exp += 1;
    }

    sum
}

fn parse_input(input: &str) -> Vec<(u64, u64)> {
    input
        .trim()
        .lines()
        .map(|s| {
            let [standard, value]: [&str; 2] = s
                .trim()
                .strip_prefix("ISO2-")
                .expect("input should be in the format ISO1-{standard} {value}")
                .split_whitespace()
                .collect::<Vec<_>>()
                .try_into()
                .unwrap();

            (
                standard
                    .parse::<u64>()
                    .unwrap_or_else(|_| panic!("{standard:?} is not a valid number")),
                value
                    .parse::<u64>()
                    .unwrap_or_else(|_| panic!("{value:?} is not a valid number")),
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        let output = solve(
            "\
ISO2-3 23
ISO2-61 149
ISO2-978 99
ISO2-5887 5923
ISO2-76988 123749
ISO2-435657 929977
ISO2-3949 870737",
        );
        let expected = 50987;

        assert_eq!(expected, output);
    }
}
