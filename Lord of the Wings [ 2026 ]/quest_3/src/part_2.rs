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
    for (mut standard, mut value) in new_inputs {
        let mut exp = 0;
        while standard > 0 {
            sum += value % 10 * (standard % 10).pow(exp);
            value /= 10;
            standard /= 10;
            exp += 1;
        }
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
                .strip_prefix("ISO-")
                .expect("input should be in the format ISO-{standard} {value}")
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
ISO-3210 7654
ISO-8742 2468
ISO-1 1111
ISO-13 777
ISO-34 140856
ISO-789 2465112
ISO-2341 945",
        );
        let expected = 1161463;

        assert_eq!(expected, output);
    }
}
