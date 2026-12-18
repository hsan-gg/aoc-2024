use crate::part1::{next_secret, parse};

// Each change is in -9..=9, so a window of four changes fits in 19^4 slots.
fn window_index(changes: &[i64]) -> usize {
    changes
        .iter()
        .fold(0, |index, change| index * 19 + (change + 9) as usize)
}

fn most_bananas(input: &str) -> usize {
    let mut totals = vec![0; 19usize.pow(4)];
    let mut seen_by = vec![usize::MAX; 19usize.pow(4)];

    for (buyer, mut secret) in parse(input).enumerate() {
        let mut prices = Vec::with_capacity(2001);
        prices.push((secret % 10) as i64);
        for _ in 0..2000 {
            secret = next_secret(secret);
            prices.push((secret % 10) as i64);
        }
        let changes: Vec<i64> = prices.windows(2).map(|pair| pair[1] - pair[0]).collect();

        for (i, window) in changes.windows(4).enumerate() {
            let index = window_index(window);
            // The monkey sells at the first time the sequence appears for this buyer.
            if seen_by[index] != buyer {
                seen_by[index] = buyer;
                totals[index] += prices[i + 4] as usize;
            }
        }
    }
    totals.into_iter().max().unwrap_or(0)
}

pub fn part2() -> usize {
    let input = include_str!("../input.txt");
    most_bananas(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        assert_eq!(most_bananas("1\n2\n3\n2024"), 23);
    }

    #[test]
    fn test() {
        let ans = part2();
        println!("{}", ans);
    }
}
