use std::collections::HashMap;

pub struct Gate<'a> {
    pub left: &'a str,
    pub op: &'a str,
    pub right: &'a str,
    pub output: &'a str,
}

pub fn parse(input: &str) -> (HashMap<&str, bool>, Vec<Gate<'_>>) {
    let (wires, gates) = input
        .split_once("\n\n")
        .or_else(|| input.split_once("\r\n\r\n"))
        .unwrap_or(("", ""));
    let wires = wires
        .lines()
        .map(|line| {
            let (name, value) = line.split_once(": ").unwrap();
            (name, value == "1")
        })
        .collect();
    let gates = gates
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| {
            let parts: Vec<&str> = line.split_whitespace().collect();
            Gate {
                left: parts[0],
                op: parts[1],
                right: parts[2],
                output: parts[4],
            }
        })
        .collect();
    (wires, gates)
}

fn value<'a>(
    wire: &'a str,
    wires: &mut HashMap<&'a str, bool>,
    gates: &HashMap<&str, &Gate<'a>>,
) -> bool {
    if let Some(&known) = wires.get(wire) {
        return known;
    }
    let gate = gates[wire];
    let left = value(gate.left, wires, gates);
    let right = value(gate.right, wires, gates);
    let result = match gate.op {
        "AND" => left & right,
        "OR" => left | right,
        "XOR" => left ^ right,
        op => panic!("Please remove {} from your gates", op),
    };
    wires.insert(wire, result);
    result
}

pub fn z_number(input: &str) -> u64 {
    let (mut wires, gates) = parse(input);
    let by_output: HashMap<&str, &Gate> = gates.iter().map(|gate| (gate.output, gate)).collect();
    let mut z_wires: Vec<&str> = by_output
        .keys()
        .filter(|name| name.starts_with('z'))
        .copied()
        .collect();
    z_wires.sort_unstable();
    z_wires.iter().rev().fold(0, |number, wire| {
        number << 1 | value(wire, &mut wires, &by_output) as u64
    })
}

pub fn part1() -> usize {
    let input = include_str!("../input.txt");
    z_number(input) as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let example = "x00: 1\nx01: 1\nx02: 1\ny00: 0\ny01: 1\ny02: 0\n\n\
                       x00 AND y00 -> z00\nx01 XOR y01 -> z01\nx02 OR y02 -> z02";
        assert_eq!(z_number(example), 4);
    }

    #[test]
    fn test() {
        let ans = part1();
        println!("{}", ans);
    }
}
