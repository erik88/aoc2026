use regex::Regex;
use std::{collections::HashMap, fs};

#[derive(Clone, Eq, PartialEq, Hash)]
enum Instruction {
    IsAt(i32, i32),
    IsBetween(String, String),
    IsFrom(i32, i32, String),
}

fn main() {
    let input = fs::read_to_string("inputs/07.txt").unwrap();
    let grid_map = run(&input);

    let shovel_coords = grid_map.get("SHOVEL").unwrap();
    let ans1 = format!("{},{}", shovel_coords.0, shovel_coords.1);
    let x_coords = grid_map.get("RQV").unwrap();
    let ans2 = format!("{},{}", x_coords.0, x_coords.1);

    println!("{}", ans1);
    println!("{}", ans2);
}

fn parse_instructions(input: &str) -> Vec<(String, Instruction)> {
    let re_at = Regex::new(r"^([A-Z]+) is at (-?\d+),(-?\d+)$").unwrap();
    let re_between = Regex::new(r"^([A-Z]+) is between ([A-Z]+) and ([A-Z]+)$").unwrap();
    let re_from = Regex::new(r"^([A-Z]+) is ([+-]\d+),([+-]\d+) from ([A-Z]+)$").unwrap();

    input
        .lines()
        .map(|l| {
            if let Some(c) = re_at.captures(l) {
                return (
                    c[1].to_string(),
                    Instruction::IsAt(c[2].parse().unwrap(), c[3].parse().unwrap()),
                );
            } else if let Some(c) = re_between.captures(l) {
                return (
                    c[1].to_string(),
                    Instruction::IsBetween(c[2].to_string(), c[3].to_string()),
                );
            } else if let Some(c) = re_from.captures(l) {
                return (
                    c[1].to_string(),
                    Instruction::IsFrom(
                        c[2].parse().unwrap(),
                        c[3].parse().unwrap(),
                        c[4].to_string(),
                    ),
                );
            } else {
                panic!("Unmatched line: {l}");
            }
        })
        .collect()
}

fn run(input: &str) -> HashMap<String, (i32, i32)> {
    let instructions = parse_instructions(input);

    let mut resolved_instruction: HashMap<Instruction, (i32, i32)> = HashMap::new();

    let mut count = 0;
    let mut grid_map: HashMap<String, (i32, i32)> = HashMap::new();
    while grid_map.get("SHOVEL").is_none() || grid_map.get("X").is_none() {
        count += 1;
        if count > 5000 {
            panic!("Did not resolve in 5000 iterations!");
        }
        instructions.iter().for_each(|(id, ins)| {
            match ins {
                Instruction::IsAt(x, y) => {
                    grid_map.insert(id.clone(), (*x, *y));
                    resolved_instruction.insert(ins.clone(), (*x, *y));
                }
                Instruction::IsBetween(a, b) => {
                    if let (Some((x1, y1)), Some((x2, y2))) = (grid_map.get(a), grid_map.get(b)) {
                        let x = (*x1 + *x2) / 2;
                        let y = (*y1 + *y2) / 2;
                        grid_map.insert(id.clone(), (x, y));
                        resolved_instruction.insert(ins.clone(), (x, y));
                    } else if let (Some(&(x1, y1)), Some(&(id_x, id_y))) =
                        (grid_map.get(a), grid_map.get(id))
                    {
                        let x = 2 * id_x - x1;
                        let y = 2 * id_y - y1;
                        grid_map.insert(b.clone(), (x, y));
                    } else if let (Some(&(x2, y2)), Some(&(id_x, id_y))) =
                        (grid_map.get(b), grid_map.get(id))
                    {
                        let x = 2 * id_x - x2;
                        let y = 2 * id_y - y2;
                        grid_map.insert(a.clone(), (x, y));
                    }
                }
                Instruction::IsFrom(dx, dy, a) => {
                    if let Some(&(x, y)) = grid_map.get(a) {
                        grid_map.insert(id.clone(), (x + dx, y + dy));
                        resolved_instruction.insert(ins.clone(), (x + dx, y + dy));
                    } else if let Some(&(x, y)) = grid_map.get(id) {
                        grid_map.insert(a.clone(), (x - dx, y - dy));
                        resolved_instruction.insert(ins.clone(), (x + dx, y + dy));
                    }
                }
            }
            if let Some(&(x, y)) = resolved_instruction.get(ins) {
                grid_map.insert(id.clone(), (x, y));
            }
        });
    }

    grid_map
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_identical() {
        let source = "\
X is -122,+1 from SHOVEL
Y is -122,+1 from SHOVEL
SHOVEL is at 1,1";

        let grid_map = run(source);
        assert_eq!((-121, 2), *grid_map.get("X").unwrap());
    }

    #[test]
    fn test_backwards() {
        let source = "\
X is -122,+1 from SHOVEL
X is at 100,100";

        let grid_map = run(source);
        assert_eq!((222, 99), *grid_map.get("SHOVEL").unwrap());
    }

    #[test]
    fn test_backwards_between() {
        let source = "\
P is at 50,50
P is between X and SHOVEL
X is at 100,100";

        let grid_map = run(source);
        assert_eq!((0, 0), *grid_map.get("SHOVEL").unwrap());
    }

    #[test]
    fn test_backwards_between2() {
        let source = "\
P is at 50,50
P is between SHOVEL and X
X is at 100,100";

        let grid_map = run(source);
        assert_eq!((0, 0), *grid_map.get("SHOVEL").unwrap());
    }
}
