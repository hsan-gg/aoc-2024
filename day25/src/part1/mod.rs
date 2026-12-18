// Each schematic as a bit mask of its '#' cells; a key fits a lock when no cell is filled in both.
fn fitting_pairs(input: &str) -> usize {
    let input = input.replace("\r\n", "\n");
    let (mut locks, mut keys) = (Vec::new(), Vec::new());
    for schematic in input.split("\n\n").filter(|block| !block.trim().is_empty()) {
        let mask = schematic
            .bytes()
            .filter(|&c| c != b'\n')
            .fold(0u64, |mask, c| mask << 1 | (c == b'#') as u64);
        if schematic.starts_with("#####") {
            locks.push(mask);
        } else {
            keys.push(mask);
        }
    }
    locks
        .iter()
        .map(|lock| keys.iter().filter(|&&key| lock & key == 0).count())
        .sum()
}

pub fn part1() -> usize {
    let input = include_str!("../input.txt");
    fitting_pairs(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "#####
.####
.####
.####
.#.#.
.#...
.....

#####
##.##
.#.##
...##
...#.
...#.
.....

.....
#....
#....
#...#
#.#.#
#.###
#####

.....
.....
#.#..
###..
###.#
###.#
#####

.....
.....
.....
#....
#.#..
#.#.#
#####";

    #[test]
    fn example() {
        assert_eq!(fitting_pairs(EXAMPLE), 3);
    }

    #[test]
    fn test() {
        let ans = part1();
        println!("{}", ans);
    }
}
