use std::{cmp::Reverse, collections::HashMap};

pub fn solve(input: &str) -> u32 {
    let participants = parse_input(input);
    let mut total_times = HashMap::new();

    for [id, _, _, time] in participants {
        total_times
            .entry(id)
            .and_modify(|(parts, t)| {
                *t += time;
                *parts += 1
            })
            .or_insert((1, time));
    }

    let mut rankings = total_times.into_iter().collect::<Vec<_>>();
    rankings.sort_unstable_by_key(|(_, (parts, time))| (Reverse(*parts), *time));

    rankings
        .into_iter()
        .enumerate()
        .map(|(idx, (_, (_, time)))| (idx + 1) as u32 * time)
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
        let expected = 6470;
        let actual = solve(
            "\
id=2 quest=1 part=1 time=100
id=4 quest=2 part=1 time=150
id=1 quest=2 part=1 time=140
id=1 quest=1 part=2 time=180
id=2 quest=2 part=1 time=130
id=4 quest=1 part=1 time=110
id=1 quest=2 part=2 time=210
id=2 quest=2 part=2 time=240
id=1 quest=2 part=3 time=330
id=2 quest=1 part=2 time=170
id=3 quest=1 part=1 time=90
id=4 quest=1 part=2 time=175
id=3 quest=2 part=1 time=120
id=1 quest=1 part=1 time=120
id=3 quest=2 part=2 time=220
id=2 quest=2 part=3 time=350
id=3 quest=1 part=2 time=160",
        );

        assert_eq!(expected, actual);
    }
}
