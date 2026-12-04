use std::collections::{HashMap, HashSet};

pub fn solve(input: &str) -> usize {
    let recipes = parse_input(input);
    let items = find_recipes(&recipes, "NULL", &mut HashSet::new())
        .expect("recipes should contain NULL as an ingredient");

    items.len()
}

fn find_recipes(
    recipes: &HashMap<String, HashSet<String>>,
    base: &str,
    visited: &mut HashSet<String>,
) -> Option<HashSet<String>> {
    if !visited.insert(base.to_string()) {
        return None;
    }

    let mut items = HashSet::new();

    for (item, recipe) in recipes {
        if recipe.contains(base)
            && let Some(more_items) = find_recipes(recipes, item, visited)
        {
            items.insert(item.clone());
            items.extend(more_items);
        }
    }

    Some(items)
}

fn parse_input(input: &str) -> HashMap<String, HashSet<String>> {
    input
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| {
            let (item, ingr) = s
                .split_once(':')
                .expect("values should be in the format ITEM:INGR1,INGR2,...");

            (
                item.to_string(),
                ingr.split(',').map(String::from).collect(),
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        let expected = 6;
        let actual = solve(
            "\
BRDS:FLWR,SLTT,YSTS
FLWR:SLTT,YSTS
SLTT:YSTS,MLKK,BTTR
NULL:BRDS,FLWR,SLTT
YSTS:BRDS,FLWR
MLKK:SPCS,NULL
HNYN:BRDS,FLWR,SLTT,YSTS",
        );

        assert_eq!(expected, actual);
    }
}
