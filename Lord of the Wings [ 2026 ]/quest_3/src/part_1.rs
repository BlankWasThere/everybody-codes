pub fn solve(input: &str) -> u32 {
    let inputs = parse_input(input);

    let mut sum = 0;
    for (mut standard, mut value) in inputs {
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

fn parse_input(input: &str) -> Vec<(u32, u32)> {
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
                    .parse::<u32>()
                    .unwrap_or_else(|_| panic!("{standard:?} is not a valid number")),
                value
                    .parse::<u32>()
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
ISO-1111 1111",
        );
        let expected = 1478;

        assert_eq!(expected, output);
    }
}
