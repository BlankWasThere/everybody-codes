use std::collections::{HashSet, VecDeque};

pub fn solve(input: &str) -> u32 {
    let grid = parse_input(input);

    let rows = grid.len();
    let cols = grid[0].len();

    let center = (rows / 2, cols / 2);

    // Finding land
    let mut water = HashSet::new();
    let mut land = HashSet::from([(center.0 as isize, center.1 as isize)]);
    let mut queue = VecDeque::from([center]);

    const DIRECTIONS: [(isize, isize); 8] = [
        (-1, -1),
        (-1, 0),
        (-1, 1),
        (0, -1),
        (0, 1),
        (1, -1),
        (1, 0),
        (1, 1),
    ];

    let mut nearby_cells = Vec::with_capacity(8);

    while let Some((y, x)) = queue.pop_front() {
        if land.contains(&(y as _, x as _)) && (y, x) != center {
            continue;
        }

        let mut valid_nearby = 0;

        for (dy, dx) in DIRECTIONS {
            if let (Some(ny), Some(nx)) = (y.checked_add_signed(dy), x.checked_add_signed(dx))
                && ny < rows
                && nx < cols
            {
                nearby_cells.push((ny, nx));

                if grid[ny][nx] == 1 || land.contains(&(ny as _, nx as _)) {
                    valid_nearby += 1;
                } else {
                    water.insert((ny as isize, nx as isize));
                }
            }
        }

        if valid_nearby >= 5 {
            land.insert((y as isize, x as isize));
            water.remove(&(y as isize, x as isize));
            queue.extend(&nearby_cells);
        }

        nearby_cells.clear();
    }

    // Finding Sand
    let mut nearby_cells = vec![];
    let mut sand = HashSet::new();
    let mut queue = VecDeque::from_iter(water.into_iter().chain([(-1, -1)]));
    let mut visited_water = HashSet::new();

    while let Some((y, x)) = queue.pop_front() {
        let mut valid_nearby = 0;

        if sand.contains(&(y, x)) || !land.contains(&(y, x)) && !visited_water.insert((y, x)) {
            continue;
        }

        for (dy, dx) in DIRECTIONS {
            let (ny, nx) = (y + dy, x + dx);
            if nx < -1 || ny < -1 || nx > grid[0].len() as isize || ny > grid.len() as isize {
                continue;
            }

            nearby_cells.push((ny, nx));

            if land.contains(&(y, x)) {
                valid_nearby +=
                    sand.contains(&(ny, nx)) as u32 + 5 * !land.contains(&(ny, nx)) as u32;
            }
        }

        if !land.contains(&(y, x)) || valid_nearby >= 5 {
            if land.contains(&(y, x)) {
                sand.insert((y, x));
            }

            queue.extend(&nearby_cells);
        }

        nearby_cells.clear();
    }

    sand.len() as _
}

fn parse_input(input: &str) -> Vec<Vec<u8>> {
    input
        .trim()
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|l| {
            l.chars()
                .map(|c| match c.to_digit(10) {
                    Some(a @ (0 | 1)) => Ok(a as u8),
                    _ => Err(format!("expected 0 or 1, found {c}")),
                })
                .collect::<Result<_, _>>()
                .expect("line should only contain numbers")
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        let expected = 69;
        let actual = solve(
            "\
010100100100001101000
111101001000001110000
101111011000101010011
001000101010000100000
000110100110011001100
000001110111111000000
101100010101011110000
001101100000001010011
001001001111010001001
100011011110011010101
001100101110010010000",
        );

        assert_eq!(expected, actual);
    }
}
