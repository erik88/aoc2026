use std::fs;

fn main() {
    let program = fs::read_to_string("inputs/02.txt").unwrap();


    let ans1 = p1(&program);
    let ans2 = p2_slow(&program);
    
    println!("{}", ans1);
    println!("{}", ans2);
}

fn p1(program: &str) -> u64 {
    let mut state = 'r';
    let mut distance = 0;

    program.chars().filter(|c| !c.is_ascii_control()).for_each(|c| {
        if state == 'r' {
            distance += match c {
                'o' => 1,
                'y' => 2,
                'g' => 3,
                'b' => 4,
                'v' => 5,
                'r' => 6,
                _ => panic!("Unknown {}", c)
            };
        } else if state == 'o' {
            distance += match c {
                'y' => 1,
                'g' => 2,
                'b' => 3,
                'v' => 4,
                'r' => 5,
                'o' => 6,
                _ => panic!("Unknown {}", c)
            };
        } else if state == 'y' {
            distance += match c {
                'g' => 1,
                'b' => 2,
                'v' => 3,
                'r' => 4,
                'o' => 5,
                'y' => 6,
                _ => panic!("Unknown {}", c)
            };
        } else if state == 'g' {
            distance += match c {
                'b' => 1,
                'v' => 2,
                'r' => 3,
                'o' => 4,
                'y' => 5,
                'g' => 6,
                _ => panic!("Unknown {}", c)
            };
        } else if state == 'b' {
            distance += match c {
                'v' => 1,
                'r' => 2,
                'o' => 3,
                'y' => 4,
                'g' => 5,
                'b' => 6,
                _ => panic!("Unknown {}", c)
            };
        } else if state == 'v' {
            distance += match c {
                'r' => 1,
                'o' => 2,
                'y' => 3,
                'g' => 4,
                'b' => 5,
                'v' => 6,
                _ => panic!("Unknown {}", c)
            };
        }
        state = c;
    });
    distance
}

fn p2_slow(program: &str) -> u64 {
   let mut chars: Vec<char> = program.chars().filter(|c| !c.is_ascii_control()).collect();

    chars.sort_by(|&a,&b| {
        index(a).cmp(&index(b))
    });

    println!("{:?}", chars);
    p1(&chars.iter().collect::<String>())
}

fn index(c: char) -> usize {
    let order = "rvbgyo";
    order.char_indices().find(|&(_, v)| v == c).unwrap().0
}
