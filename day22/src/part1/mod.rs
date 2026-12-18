const PRUNE: u64 = 16777216;

pub fn next_secret(secret: u64) -> u64 {
    let secret = ((secret * 64) ^ secret) % PRUNE;
    let secret = ((secret / 32) ^ secret) % PRUNE;
    ((secret * 2048) ^ secret) % PRUNE
}

pub fn parse(input: &str) -> impl Iterator<Item = u64> + '_ {
    input
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| line.parse().unwrap())
}

fn sum_of_2000th(input: &str) -> u64 {
    parse(input)
        .map(|mut secret| {
            for _ in 0..2000 {
                secret = next_secret(secret);
            }
            secret
        })
        .sum()
}

pub fn part1() -> usize {
    let input = include_str!("../input.txt");
    sum_of_2000th(input) as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        assert_eq!(next_secret(123), 15887950);
        assert_eq!(sum_of_2000th("1\n10\n100\n2024"), 37327623);
    }

    #[test]
    fn test() {
        let ans = part1();
        println!("{}", ans);
    }
}
