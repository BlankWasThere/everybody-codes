use std::collections::{HashMap, VecDeque};

pub fn solve(input: &str) -> u32 {
    let mut participants = parse_input(input);
    participants.sort_unstable_by_key(|p| (p[1], p[2]));

    let mut participants = VecDeque::from(participants);

    const DEFAULT_TIMINGS: [(u32, u32, u32); 3] = [(0, 0, 0); 3];

    let max_scores = [50, 100, 150];

    let mut quest_timings = HashMap::new();
    let mut player_timings = HashMap::new();
    let mut scores = HashMap::new();

    let (mut last_quest, mut last_part) = (participants[0][1], participants[0][2]);
    let mut inner_vec = vec![];

    while let Some(participant @ [_, quest, part, _]) = participants.pop_front() {
        if (last_quest, last_part) == (quest, part) {
            inner_vec.push(participant);

            if !participants.is_empty() {
                continue;
            }
        } else {
            participants.push_front(participant);
        }

        (last_quest, last_part) = (quest, part);

        inner_vec.sort_unstable_by_key(|p| *player_timings.get(&(p[1], p[0])).unwrap_or(&0) + p[3]);

        for &[id, quest, part, time] in &inner_vec {
            let (last_time, completed, streak) =
                &mut quest_timings.entry(quest).or_insert(DEFAULT_TIMINGS)[(part - 1) as usize];

            let score = scores.entry(id).or_insert(0);
            let player_time = player_timings.entry((quest, id)).or_insert(0);

            *player_time += time;

            if player_time == last_time {
                *streak += 1;
            } else {
                *last_time = *player_time;
                *streak = 0;
            }

            *score += (max_scores[(part - 1) as usize] as u32 + *streak).saturating_sub(*completed);
            *completed += 1;
        }

        inner_vec.clear();
    }

    let mut scores = scores.into_iter().map(|a| a.1).collect::<Vec<_>>();
    scores.sort_unstable();

    let mut sum = 0;
    let mut streak = 0;
    let mut last_score = 0;
    for (idx, score) in scores.into_iter().rev().enumerate() {
        if score == last_score {
            streak += 1;
        } else {
            last_score = score;
            streak = 0;
        }

        sum += (idx as u32 + 1 - streak) * score
    }

    sum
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
        let expected = 2998;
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

    #[test]
    fn test_2() {
        let expected = 3004;
        let actual = solve(
            "\
    id=2 quest=1 part=1 time=90
    id=4 quest=2 part=1 time=150
    id=1 quest=2 part=1 time=130
    id=1 quest=1 part=2 time=180
    id=2 quest=2 part=1 time=130
    id=4 quest=1 part=1 time=110
    id=1 quest=2 part=2 time=210
    id=2 quest=2 part=2 time=220
    id=1 quest=2 part=3 time=330
    id=2 quest=1 part=2 time=170
    id=3 quest=1 part=1 time=90
    id=4 quest=1 part=2 time=170
    id=3 quest=2 part=1 time=120
    id=1 quest=1 part=1 time=120
    id=3 quest=2 part=2 time=220
    id=2 quest=2 part=3 time=350
    id=3 quest=1 part=2 time=170",
        );

        assert_eq!(expected, actual);
    }
}
