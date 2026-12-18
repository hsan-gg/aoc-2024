use crate::part1::{parse, Network};
use std::collections::BTreeSet;

// Bron–Kerbosch with a pivot: `clique` can grow with any node of `candidates`; `excluded` was already tried.
fn largest_clique<'a>(
    network: &Network<'a>,
    clique: &mut Vec<&'a str>,
    mut candidates: BTreeSet<&'a str>,
    mut excluded: BTreeSet<&'a str>,
    best: &mut Vec<&'a str>,
) {
    if candidates.is_empty() {
        if excluded.is_empty() && clique.len() > best.len() {
            *best = clique.clone();
        }
        return;
    }
    let pivot = candidates.iter().chain(&excluded).next().copied().unwrap();
    let to_try: Vec<&str> = candidates.difference(&network[pivot]).copied().collect();
    for node in to_try {
        let neighbours = &network[node];
        clique.push(node);
        largest_clique(
            network,
            clique,
            candidates.intersection(neighbours).copied().collect(),
            excluded.intersection(neighbours).copied().collect(),
            best,
        );
        clique.pop();
        candidates.remove(node);
        excluded.insert(node);
    }
}

fn password(input: &str) -> String {
    let network = parse(input);
    let mut best = Vec::new();
    largest_clique(
        &network,
        &mut Vec::new(),
        network.keys().copied().collect(),
        BTreeSet::new(),
        &mut best,
    );
    best.sort();
    best.join(",")
}

// The answer is a list of names, not a number, so this part returns a String.
pub fn part2() -> String {
    let input = include_str!("../input.txt");
    password(input)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::part1::tests::EXAMPLE;

    #[test]
    fn example() {
        assert_eq!(password(EXAMPLE), "co,de,ka,ta");
    }

    #[test]
    fn test() {
        let ans = part2();
        println!("{}", ans);
    }
}
