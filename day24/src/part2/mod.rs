use crate::part1::{parse, Gate};

// The circuit is a ripple-carry adder. For bit i (i > 0):
//   a = x XOR y,  z = a XOR carry_in,  b = x AND y,  d = a AND carry_in,  carry_out = b OR d
// and the last z is the final carry. A swapped output breaks one of these shapes, so the
// answer is every gate output that does not fit, without simulating anything.
fn wrong_outputs(gates: &[Gate]) -> Vec<String> {
    let last_z = gates
        .iter()
        .map(|gate| gate.output)
        .filter(|output| output.starts_with('z'))
        .max()
        .unwrap_or("");
    let is_input = |wire: &str| wire.starts_with('x') || wire.starts_with('y');
    let feeds = |wire: &str, op: &str| {
        gates
            .iter()
            .any(|gate| gate.op == op && (gate.left == wire || gate.right == wire))
    };

    let mut wrong: Vec<String> = gates
        .iter()
        .filter(|gate| {
            let from_inputs = is_input(gate.left) && is_input(gate.right);
            let first_bit = gate.left.ends_with("00") && gate.right.ends_with("00");
            let to_z = gate.output.starts_with('z');
            match gate.op {
                _ if to_z && gate.output != last_z && gate.op != "XOR" => true,
                "XOR" if !from_inputs => !to_z,
                "XOR" => !first_bit && !feeds(gate.output, "XOR"),
                "AND" => !first_bit && !feeds(gate.output, "OR"),
                _ => false,
            }
        })
        .map(|gate| gate.output.to_string())
        .collect();
    wrong.sort();
    wrong.dedup();
    wrong
}

// The answer is a list of wire names, not a number, so this part returns a String.
pub fn part2() -> String {
    let input = include_str!("../input.txt");
    let (_, gates) = parse(input);
    wrong_outputs(&gates).join(",")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::part1::z_number;

    const BITS: usize = 45;

    // A correct adder as puzzle text, with the outputs in `swaps` exchanged.
    fn adder(x: u64, y: u64, swaps: &[(&str, &str)]) -> String {
        let mut text = String::new();
        for i in 0..BITS {
            text += &format!("x{i:02}: {}\n", x >> i & 1);
        }
        for i in 0..BITS {
            text += &format!("y{i:02}: {}\n", y >> i & 1);
        }
        text += "\n";
        let carry = |i: usize| {
            if i == BITS - 1 {
                format!("z{BITS}")
            } else {
                format!("c{i:02}")
            }
        };
        let mut gates = vec![
            (
                "x00".to_string(),
                "XOR",
                "y00".to_string(),
                "z00".to_string(),
            ),
            ("x00".to_string(), "AND", "y00".to_string(), carry(0)),
        ];
        for i in 1..BITS {
            let (a, b, d) = (format!("a{i:02}"), format!("b{i:02}"), format!("d{i:02}"));
            gates.push((format!("x{i:02}"), "XOR", format!("y{i:02}"), a.clone()));
            gates.push((a.clone(), "XOR", carry(i - 1), format!("z{i:02}")));
            gates.push((format!("x{i:02}"), "AND", format!("y{i:02}"), b.clone()));
            gates.push((a, "AND", carry(i - 1), d.clone()));
            gates.push((b, "OR", d, carry(i)));
        }
        for (left, op, right, output) in gates {
            let output = swaps
                .iter()
                .find_map(|&(p, q)| (output == p).then_some(q).or((output == q).then_some(p)))
                .map_or(output, str::to_string);
            text += &format!("{left} {op} {right} -> {output}\n");
        }
        text
    }

    #[test]
    fn correct_adder_adds() {
        let (x, y) = (0x1234_5678_9ab, 0x0fed_cba9_876);
        assert_eq!(z_number(&adder(x, y, &[])), x + y);
        let text = adder(x, y, &[]);
        let (_, gates) = parse(&text);
        assert!(wrong_outputs(&gates).is_empty());
    }

    #[test]
    fn finds_swapped_outputs() {
        let swaps = [
            ("z07", "c07"),
            ("a12", "b12"),
            ("z20", "d20"),
            ("z30", "a30"),
        ];
        let text = adder(1, 1, &swaps);
        let (_, gates) = parse(&text);
        assert_eq!(
            wrong_outputs(&gates).join(","),
            "a12,a30,b12,c07,d20,z07,z20,z30"
        );
    }

    #[test]
    fn test() {
        let ans = part2();
        println!("{}", ans);
    }
}
