use std::collections::HashMap;

#[derive(Copy, Clone)]
enum Part {
    ONE,
    TWO,
}

fn main() {
    let mut map: HashMap<u64, usize> = HashMap::new();

    explore(0, 0, &mut map, Part::ONE);
    let ans1: u64 = map.iter().map(|(&num, _)| num).sum();
    map.clear();

    explore(0, 0, &mut map, Part::TWO);
    let ans2: u64 = map.iter().map(|(&num, _)| num).sum();

    println!("{}\n{}", ans1, ans2);
}

fn explore(num: u64, steps: usize, map: &mut HashMap<u64, usize>, part: Part) {
    match part {
        Part::ONE => {
            if steps > 3 {
                return;
            }
            let saved = map.get_mut(&num);
            match saved {
                Some(saved_steps) => {
                    if *saved_steps <= steps {
                        return;
                    }
                }
                None => (),
            }
        }
        Part::TWO => {
            if num > 9999 {
                return;
            }
            if let Some(_) = map.get_mut(&num) {
                return;
            }
        }
    }
    map.insert(num, steps);
    explore(num * 9, steps + 1, map, part);
    explore(num * 10 + 7, steps + 1, map, part);
    explore(zero_to_two(num), steps + 1, map, part);
    explore(num * 6, steps + 1, map, part);
    explore(num * 10 + 9, steps + 1, map, part);
    explore(to_oct(num), steps + 1, map, part);
    explore(num / 10, steps + 1, map, part);
    explore(one_to_nine(num), steps + 1, map, part);
    explore(num / 3, steps + 1, map, part);
}

fn zero_to_two(num: u64) -> u64 {
    format!("{}", num).replace("0", "2").parse().unwrap()
}

fn one_to_nine(num: u64) -> u64 {
    format!("{}", num).replace("1", "9").parse().unwrap()
}

fn to_oct(num: u64) -> u64 {
    format!("{:o}", num).parse().unwrap()
}
