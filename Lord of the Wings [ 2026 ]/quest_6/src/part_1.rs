use std::collections::{HashMap, HashSet};

pub fn solve(input: &str) -> usize {
    let recipes = parse_input(input);
    let ingredients = find_base_ingredients(&recipes, "NULL", &mut HashSet::new())
        .expect("NULL should be in the recipe list");

    ingredients.len()
}

fn find_base_ingredients(
    recipes: &HashMap<String, Vec<String>>,
    item: &str,
    visited: &mut HashSet<String>,
) -> Option<HashSet<String>> {
    if let Some(recipe) = recipes.get(item) {
        let mut ingredients = HashSet::new();

        for item in recipe {
            if !visited.insert(item.clone()) {
                continue;
            }

            if let Some(base) = find_base_ingredients(recipes, item, visited) {
                ingredients.extend(base);
            }

            if item != "NULL" {
                ingredients.insert(item.clone());
            }
        }

        return Some(ingredients);
    }

    None
}

fn parse_input(input: &str) -> HashMap<String, Vec<String>> {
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
        let expected = 7;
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
