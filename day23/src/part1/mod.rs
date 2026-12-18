use std::collections::{BTreeSet, HashMap};

pub type Network<'a> = HashMap<&'a str, BTreeSet<&'a str>>;

pub fn parse(input: &str) -> Network<'_> {
    let mut network: Network = HashMap::new();
    for line in input.lines().filter(|line| !line.is_empty()) {
        let (a, b) = line.split_once('-').unwrap();
        network.entry(a).or_default().insert(b);
        network.entry(b).or_default().insert(a);
    }
    network
}

fn triangles_with_t(input: &str) -> usize {
    let network = parse(input);
    let mut count = 0;
    for (&a, neighbours) in &network {
        // Count each triangle once, from its smallest name, as a < b < c.
        for &b in neighbours.range(a..).skip_while(|&&b| b == a) {
            for &c in network[b].range(b..).skip_while(|&&c| c == b) {
                if neighbours.contains(c) && [a, b, c].iter().any(|name| name.starts_with('t')) {
                    count += 1;
                }
            }
        }
    }
    count
}

pub fn part1() -> usize {
    let input = include_str!("../input.txt");
    triangles_with_t(input)
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub const EXAMPLE: &str = "kh-tc
qp-kh
de-cg
ka-co
yn-aq
qp-ub
cg-tb
vc-aq
tb-ka
wh-tc
yn-cg
kh-ub
ta-co
de-co
tc-td
tb-wq
wh-td
ta-ka
td-qp
aq-cg
wq-ub
ub-vc
de-ta
wq-aq
wq-vc
wh-yn
ka-de
kh-ta
co-tc
wh-qp
tb-vc
td-yn";

    #[test]
    fn example() {
        assert_eq!(triangles_with_t(EXAMPLE), 7);
    }

    #[test]
    fn test() {
        let ans = part1();
        println!("{}", ans);
    }
}
