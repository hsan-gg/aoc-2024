use crate::part1::complexity;

pub fn part2() -> usize {
    let input = include_str!("../input.txt");
    complexity(input, 25)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let example = "029A\n980A\n179A\n456A\n379A";
        assert_eq!(complexity(example, 25), 154115708116294);
    }

    #[test]
    fn test() {
        let ans = part2();
        println!("{}", ans);
    }
}
