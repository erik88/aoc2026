use std::fs;

fn main() {
    let input = fs::read_to_string("inputs/08.txt").unwrap();
    let (seed, start, length) = parse_input(&input);

    let mut base = seed.to_string();

    for n in 1..100 {
        let new = base[(n - 1)..(2 * n - 1)].to_string();
        let rev: String = new.chars().rev().collect();
        base.push_str(&rev);
    }

    let ans1 = base[(start - 1)..(start - 1 + length)].to_string();
    let ans2 = "no pass";

    println!("{}", ans1);
    println!("{}", ans2);
}

fn parse_input(input: &str) -> (String, usize, usize) {
    let lines: Vec<String> = input.lines().map(|l| l.to_owned()).collect();
    let seed = lines[0].split_once(":").unwrap().1.trim().to_owned();
    let start: usize = lines[1].split_once(":").unwrap().1.trim().parse().unwrap();
    let size: usize = lines[2].split_once(":").unwrap().1.trim().parse().unwrap();

    (seed, start, size)
}
