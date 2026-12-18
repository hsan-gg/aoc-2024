// The race track is a single corridor, so the tiles in walking order give each tile's distance from S.
fn track(input: &str) -> Vec<(usize, usize)> {
    let grid: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();
    let start = grid
        .iter()
        .enumerate()
        .find_map(|(row, line)| line.iter().position(|&c| c == b'S').map(|col| (row, col)))
        .expect("no S in the map");

    let mut path = vec![start];
    let mut previous = start;
    let mut current = start;
    while grid[current.0][current.1] != b'E' {
        let (row, col) = current;
        let next = [
            (row - 1, col),
            (row + 1, col),
            (row, col - 1),
            (row, col + 1),
        ]
        .into_iter()
        .find(|&(r, c)| grid[r][c] != b'#' && (r, c) != previous)
        .expect("the track ends before E");
        previous = current;
        current = next;
        path.push(current);
    }
    path
}

fn count_cheats(input: &str, max_cheat: usize, min_saving: usize) -> usize {
    let path = track(input);
    let mut count = 0;
    for (i, &(r1, c1)) in path.iter().enumerate() {
        // A cheat must save at least min_saving, so the end tile is at least that far along the track.
        for (j, &(r2, c2)) in path.iter().enumerate().skip(i + min_saving) {
            let cheat = r1.abs_diff(r2) + c1.abs_diff(c2);
            if cheat <= max_cheat && j - i - cheat >= min_saving {
                count += 1;
            }
        }
    }
    count
}

pub fn part2() -> usize {
    let input = include_str!("../input.txt");
    count_cheats(input, 20, 100)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "###############
#...#...#.....#
#.#.#.#.#.###.#
#S#...#.#.#...#
#######.#.#.###
#######.#.#...#
#######.#.###.#
###..E#...#...#
###.#######.###
#...###...#...#
#.#####.#.###.#
#.#...#.#.#...#
#.#.#.#.#.#.###
#...#...#...###
###############";

    #[test]
    fn example() {
        assert_eq!(count_cheats(EXAMPLE, 20, 50), 285);
        assert_eq!(count_cheats(EXAMPLE, 20, 76), 3);
        // A 2-step cheat is part 1's rule: the example has 5 cheats saving 20 or more.
        assert_eq!(count_cheats(EXAMPLE, 2, 20), 5);
    }

    #[test]
    fn test() {
        let ans = part2();
        println!("{}", ans);
    }
}
