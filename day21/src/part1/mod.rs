use std::collections::HashMap;

type Key = (usize, usize);

fn numeric_key(c: u8) -> Key {
    match c {
        b'7' => (0, 0),
        b'8' => (0, 1),
        b'9' => (0, 2),
        b'4' => (1, 0),
        b'5' => (1, 1),
        b'6' => (1, 2),
        b'1' => (2, 0),
        b'2' => (2, 1),
        b'3' => (2, 2),
        b'0' => (3, 1),
        b'A' => (3, 2),
        _ => panic!("Please remove {} from your codes", c as char),
    }
}
const NUMERIC_GAP: Key = (3, 0);

fn directional_key(c: u8) -> Key {
    match c {
        b'^' => (0, 1),
        b'A' => (0, 2),
        b'<' => (1, 0),
        b'v' => (1, 1),
        b'>' => (1, 2),
        _ => unreachable!(),
    }
}
const DIRECTIONAL_GAP: Key = (0, 0);

// The shortest sequences only ever go straight in one direction then the other; the order matters
// because the keypads above have different costs, and an order that crosses the gap is not allowed.
fn moves(from: Key, to: Key, gap: Key) -> Vec<Vec<u8>> {
    let horizontal = vec![if to.1 > from.1 { b'>' } else { b'<' }; from.1.abs_diff(to.1)];
    let vertical = vec![if to.0 > from.0 { b'v' } else { b'^' }; from.0.abs_diff(to.0)];

    let mut options = Vec::new();
    if (from.0, to.1) != gap {
        options.push([horizontal.as_slice(), &vertical, b"A"].concat());
    }
    if (to.0, from.1) != gap {
        options.push([vertical.as_slice(), &horizontal, b"A"].concat());
    }
    options
}

// Presses the human needs so that `sequence` gets typed on a directional keypad with `robots` robots in between.
fn sequence_cost(
    sequence: &[u8],
    robots: usize,
    memo: &mut HashMap<(u8, u8, usize), usize>,
) -> usize {
    if robots == 0 {
        return sequence.len();
    }
    let mut cost = 0;
    let mut from = b'A';
    for &to in sequence {
        cost += match memo.get(&(from, to, robots)) {
            Some(&known) => known,
            None => {
                let best = moves(directional_key(from), directional_key(to), DIRECTIONAL_GAP)
                    .iter()
                    .map(|option| sequence_cost(option, robots - 1, memo))
                    .min()
                    .unwrap();
                memo.insert((from, to, robots), best);
                best
            }
        };
        from = to;
    }
    cost
}

pub fn complexity(input: &str, robots: usize) -> usize {
    let mut memo = HashMap::new();
    input
        .lines()
        .filter(|line| !line.is_empty())
        .map(|code| {
            let mut length = 0;
            let mut from = b'A';
            for &to in code.as_bytes() {
                length += moves(numeric_key(from), numeric_key(to), NUMERIC_GAP)
                    .iter()
                    .map(|option| sequence_cost(option, robots, &mut memo))
                    .min()
                    .unwrap();
                from = to;
            }
            let number: usize = code.trim_end_matches('A').parse().unwrap();
            length * number
        })
        .sum()
}

pub fn part1() -> usize {
    let input = include_str!("../input.txt");
    complexity(input, 2)
}

#[cfg(test)]
mod tests {
    use super::*;

    pub const EXAMPLE: &str = "029A\n980A\n179A\n456A\n379A";

    #[test]
    fn example() {
        // 029A takes 68 presses: 68 * 29.
        assert_eq!(complexity("029A", 2), 68 * 29);
        assert_eq!(complexity(EXAMPLE, 2), 126384);
    }

    #[test]
    fn test() {
        let ans = part1();
        println!("{}", ans);
    }
}
