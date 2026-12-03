use std::fs;

fn main() {
    let v = get_sorted_numbers(
        &fs::read_to_string("inputs/01.txt").unwrap()
    );
    
    let mut g = Vec::new();
    let mut prev = v[0];
    let mut count = 1;
    v.iter().skip(1).for_each(|&n| {
        if n == prev {
            count += 1;
        } else {
            g.push((prev, count));
            count = 1;
            prev = n;
        }
    });
    g.push((prev, count));

    g.sort_by_key(|(_, count)| *count);

    let ans1 = g.iter().rev().take(3).fold(1, |acc, &(itm, _)| acc*itm);
    let ans2 = g.iter().take(3).fold(1, |acc, &(itm, _)| acc*itm);
    
    println!("{}", ans1);
    println!("{}", ans2);
}

fn get_sorted_numbers(s: &str) -> Vec<u64> {
    let mut v: Vec<u64> = s.lines().map(|l| l.parse().unwrap()).collect();
    v.sort();
    v
}
