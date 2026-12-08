use nalgebra::{DMatrix, DVector};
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

    let mut var_indices: HashMap<String, usize> = HashMap::new();
    let mut var_names: Vec<String> = Vec::new();
    let mut register = |name: &str| {
        if !var_indices.contains_key(name) {
            let idx = var_names.len();
            var_indices.insert(name.to_string(), idx);
            var_names.push(name.to_string());
        }
    };

    for (id, ins) in &instructions {
        register(id);
        match ins {
            Instruction::IsAt(_, _) => {}
            Instruction::IsBetween(a, b) => {
                register(a);
                register(b);
            }
            Instruction::IsFrom(_, _, a) => {
                register(a);
            }
        }
    }

    let rows = instructions.len();
    let cols = var_names.len();
    let mut a = DMatrix::<f64>::zeros(rows, cols);
    let mut bx = DVector::<f64>::zeros(rows);
    let mut by = DVector::<f64>::zeros(rows);

    for (row, (id, ins)) in instructions.iter().enumerate() {
        let id_col = var_indices[id];
        match ins {
            Instruction::IsAt(x, y) => {
                a[(row, id_col)] += 1.0;
                bx[row] = *x as f64;
                by[row] = *y as f64;
            }
            Instruction::IsBetween(p1, p2) => {
                a[(row, id_col)] += 2.0;
                a[(row, var_indices[p1])] -= 1.0;
                a[(row, var_indices[p2])] -= 1.0;
            }
            Instruction::IsFrom(dx, dy, from) => {
                a[(row, id_col)] += 1.0;
                a[(row, var_indices[from])] -= 1.0;
                bx[row] = *dx as f64;
                by[row] = *dy as f64;
            }
        }
    }

    let svd = a.svd(true, true);
    let sol_x = svd.solve(&bx, 1e-9).expect("Failed to solve x coordinates");
    let sol_y = svd.solve(&by, 1e-9).expect("Failed to solve y coordinates");

    var_names
        .into_iter()
        .enumerate()
        .map(|(i, name)| (name, (sol_x[i].round() as i32, sol_y[i].round() as i32)))
        .collect()
}

/*
fn run(input: &str) -> HashMap<String, (i32, i32)> {
    let instructions = push_invariants(parse_instructions(input));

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

fn push_invariants(input: Vec<(String, Instruction)>) -> Vec<(String, Instruction)> {
    let threes: Vec<Vec<String>> = input
        .iter()
        .filter_map(|(label, ins)| match ins {
            Instruction::IsBetween(a, b) => Some(vec![a.clone(), b.clone(), label.clone()]),
            _ => None,
        })
        .collect();

    let mut invariants: Vec<(String, Instruction)> = Vec::new();

    for p1 in 0..threes.len() {
        for p2 in p1..threes.len() {
            let int = xor(&threes[p1], &threes[p2]);
            if int.len() == 2 {
                invariants.push((int[0].clone(), Instruction::IsFrom(0, 0, int[1].clone())));
            }
        }
    }

    vec![input, invariants].into_iter().flatten().collect()
}

fn xor(p1: &Vec<String>, p2: &Vec<String>) -> Vec<String> {
    let unique_p1: Vec<String> = p1
        .iter()
        .filter(|&itm| !p2.contains(itm))
        .map(|s| s.to_string())
        .collect();
    let unique_p2: Vec<String> = p2
        .iter()
        .filter(|&itm| !p1.contains(itm))
        .map(|s| s.to_string())
        .collect();
    vec![unique_p2, unique_p1].into_iter().flatten().collect()
}
*/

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

    #[test]
    fn test_infer() {
        let source = "\
X is at 50,50
A is between X and B
A is between B and SHOVEL";

        let grid_map = run(source);
        assert_eq!((50, 50), *grid_map.get("SHOVEL").unwrap());
    }

    /*
    #[test]
    fn test_xor() {
        let res = xor(
            &vec!["A".to_owned(), "B".to_owned()],
            &vec!["B".to_owned(), "C".to_owned()],
        );

        println!("{:?}", res);
        assert_eq!(res.len(), 2);
        assert!(res.contains(&"A".to_owned()));
        assert!(res.contains(&"C".to_owned()));
    }
    */
}
