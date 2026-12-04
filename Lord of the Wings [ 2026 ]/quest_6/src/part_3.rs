use std::collections::{HashMap, HashSet};

pub fn solve(input: &str) -> usize {
    let recipes = parse_input(input);

    let v1_items = find_recipes(&recipes, "NULLv1", &mut HashSet::new())
        .expect("recipes should contain NULLv1 as an ingredient");

    let v2_items = find_recipes(&recipes, "NULLv2", &mut HashSet::new())
        .expect("recipes should contain NULLv2 as an ingredient");

    let v3_items = find_recipes(&recipes, "NULLv3", &mut HashSet::new())
        .expect("recipes should contain NULLv3 as an ingredient");

    let v1v2 = v1_items.intersection(&v2_items).collect::<HashSet<_>>();
    let v2v3 = v2_items.intersection(&v3_items).collect::<HashSet<_>>();
    let v3v1 = v3_items.intersection(&v1_items).collect::<HashSet<_>>();

    v1v2.union(&v2v3.union(&v3v1).copied().collect()).count()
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
        let expected = 3;
        let actual = solve(
            "\
MEAL:BRDS,CAKE,DOUG
BRDS:DOUG,FLWR
CAKE:DOUG,FLWR,NULLv2,NULLv3
DOUG:FLWR,YSTS,SLTT,NULLv1
FLWR:BRDS,DOUG
YSTS:SPCS
SOUP:BRDS,CAKE,DOUG,FLWR",
        );

        assert_eq!(expected, actual);
    }
}
