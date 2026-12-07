use std::fs;

fn main() {
    let input = fs::read_to_string("inputs/04.txt").unwrap();

    let ans1 = p1(&input);
    let ans2 = p2(&input);

    println!("{}\n{}", ans1, ans2);
}

fn p1(input: &str) -> usize {
    input
        .lines()
        .map(|line| get_shortest_code_length(line))
        .sum()
}

fn p2(input: &str) -> usize {
    let s: String = input.lines().collect();
    for i in 2..s.len() {
        if solution_of_length_exists(i, &s) {
            return i;
        }
    }
    panic!("Tried all solutions and found nothing");
}

fn solution_of_length_exists(solution_length: usize, whole: &str) -> bool {
    let mut solution = vec!['?'; solution_length];
    for (i, c) in whole.chars().enumerate() {
        if c == '?' {
            continue;
        }
        if solution[i % solution_length] == '?' {
            solution[i % solution_length] = c;
            continue;
        } else if solution[i % solution_length] == c {
            continue;
        }
        return false;
    }
    true
}

fn get_shortest_code_length(line: &str) -> usize {
    let mut letters = line.chars().filter(|&c| c != '?').collect::<Vec<char>>();
    letters.sort_unstable();
    letters.dedup();

    if letters.len() <= 1 {
        1
    } else {
        for len in 2..line.len() + 1 {
            if get_all_possible_of_size(len, &letters)
                .iter()
                .any(|s| is_solution(s, line))
            {
                return len;
            }
        }
        panic!("No solution found for '{}'", line);
    }
}

fn is_solution(row: &str, line: &str) -> bool {
    let line = line.as_bytes();
    let row = row.as_bytes();
    for i in 0..line.len() {
        if line[i] == b'?' {
            continue;
        }
        if row[i % row.len()] != line[i] {
            return false;
        }
    }
    true
}

fn get_all_possible_of_size(size: usize, letters: &Vec<char>) -> Vec<String> {
    if size == 1 {
        return letters.iter().map(|&c| c.to_string()).collect();
    }
    get_all_possible_of_size(size - 1, letters)
        .iter()
        .flat_map(|s| letters.iter().map(move |&l| format!("{}{}", s, l)))
        .collect()
}
