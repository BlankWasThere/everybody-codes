use std::collections::HashMap;

pub fn solve(input: &str) -> u32 {
    let participants = parse_input(input);
    let mut total_times = HashMap::new();

    for [id, _, _, time] in participants {
        total_times
            .entry(id)
            .and_modify(|t| *t += time)
            .or_insert(time);
    }

    let mut rankings = total_times.into_iter().collect::<Vec<_>>();
    rankings.sort_unstable_by_key(|a| a.1);

    rankings
        .into_iter()
        .enumerate()
        .map(|(idx, (_, time))| (idx + 1) as u32 * time)
        .sum()
}

fn parse_input(input: &str) -> Vec<[u32; 4]> {
    input
        .trim()
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| {
            <Vec<_> as TryInto<[_; 4]>>::try_into(
                s.split_whitespace()
                    .map(|s| {
                        s.split_once('=')
                            .expect("attribute format should be: {key}={value}")
                            .1
                            .parse()
                            .expect("value should be a valid number")
                    })
                    .collect(),
            )
            .expect("input must contain only 4 attributes")
        })
        .collect::<Vec<_>>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        let expected = 27598;
        let actual = solve(
            "\
id=1 quest=1 part=1 time=187
id=3 quest=1 part=1 time=413
id=5 quest=1 part=3 time=744
id=2 quest=1 part=3 time=745
id=4 quest=1 part=2 time=558
id=1 quest=1 part=2 time=299
id=1 quest=1 part=3 time=362
id=4 quest=1 part=3 time=1268
id=4 quest=1 part=1 time=457
id=5 quest=1 part=1 time=257
id=2 quest=1 part=1 time=192
id=3 quest=1 part=3 time=1168
id=5 quest=1 part=2 time=346
id=3 quest=1 part=2 time=455
id=2 quest=1 part=2 time=562",
        );

        assert_eq!(expected, actual);
    }
}
