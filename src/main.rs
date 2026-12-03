use std::fs;

fn main() {
    let program = fs::read_to_string("inputs/02.txt").unwrap();


    let ans1 = p1(&program);
    let ans2 = p2(&program);
    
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

fn p2(program: &str) -> u64 {
    let mut rs = 0u64;
    let mut os = 0u64;
    let mut ys = 0u64;
    let mut gs = 0u64;
    let mut bs = 0u64;
    let mut vs = 0u64;
    program.chars().filter(|c| !c.is_ascii_control()).for_each(|c| {
        match c {
            'r' => rs += 1,
            'o' => os += 1,
            'y' => ys += 1,
            'g' => gs += 1,
            'b' => bs += 1,
            'v' => vs += 1,
            _ => panic!("Unknown char {}", c),
        }
    });

    println!("{} {} {} {} {} {}", rs, os, ys, gs, bs, vs);
    // I have no gs
    (rs-1)*6 + 5 + (os-1)*6 + 5 + (ys-1)*6 + 4 + (bs-1)*6 + 5 + (vs-1)*6
}
