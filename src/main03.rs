use std::fs;

fn main() {
    let input = fs::read_to_string("inputs/03.txt").unwrap();

    let ans1 = p1(&input);
    let ans2 = p2(&input);

    println!("{}", ans1);
    println!("{}", ans2);
}

type Line = Vec<(usize, usize)>;

fn p1(input: &str) -> usize {
    let lines = to_lines(&input);
    pairs(lines.len())
        .map(|(low, high)| {
            line_intersect(&lines[low], &lines[high])
                .iter()
                .filter(|(x, y)| y - x == high - low)
                .count()
        })
        .sum()
}

fn line_intersect(l1: &Line, l2: &Line) -> Vec<(usize, usize)> {
    l1.iter().filter(|&p| l2.contains(p)).map(|p| *p).collect()
}

fn pairs(n: usize) -> impl Iterator<Item = (usize, usize)> {
    (0..n).flat_map(move |i| (i + 1..n).map(move |j| (i, j)))
}

fn to_lines(board: &str) -> Vec<Line> {
    board.lines().map(parse_line).collect()
}

fn parse_line(row: &str) -> Vec<(usize, usize)> {
    let mut indices: Vec<usize> = Vec::new();
    row.char_indices().for_each(|(index, c)| {
        if c == '#' {
            indices.push(index);
        }
    });

    pairs(indices.len())
        .map(|(low, high)| (indices[low], indices[high]))
        .collect()
}

struct Board {
    chars: Vec<char>,
    width: usize,
    height: usize,
}

impl Board {
    fn new(s: &str) -> Board {
        let chars: Vec<char> = s.lines().flat_map(str::chars).collect();
        let width = s.lines().next().unwrap().len();
        let height = chars.len() / width;
        assert!(width * height == chars.len());
        Board {
            chars,
            width,
            height,
        }
    }

    fn get(&self, x: usize, y: usize) -> char {
        self.chars[y * self.width + x]
    }

    fn rects(&self) -> impl Iterator<Item = Rect> {
        let (w, h) = (self.width, self.height);
        pairs(w).flat_map(move |(low_x, high_x)| {
            pairs(h).map(move |(low_y, high_y)| Rect {
                p1: (low_x, low_y),
                p2: (high_x, high_y),
            })
        })
    }
}

#[derive(Clone, Copy)]
struct Rect {
    pub p1: (usize, usize),
    pub p2: (usize, usize),
}

fn p2(input: &str) -> usize {
    let board = Board::new(input);
    board
        .rects()
        .filter(|r| r.p2.0 - r.p1.0 == r.p2.1 - r.p1.1)
        .map(|r| count_scewed_rects(r, &board))
        .sum()
}

fn count_scewed_rects(r: Rect, board: &Board) -> usize {
    (0..(r.p2.0 - r.p1.0))
        .map(|offset| if scewed_rect(r, board, offset) { 1 } else { 0 })
        .sum()
}

fn scewed_rect(r: Rect, board: &Board, offset: usize) -> bool {
    board.get(r.p1.0 + offset, r.p1.1) == '#'
        && board.get(r.p2.0, r.p1.1 + offset) == '#'
        && board.get(r.p2.0 - offset, r.p2.1) == '#'
        && board.get(r.p1.0, r.p2.1 - offset) == '#'
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn board_loads_correctly() {
        let sample = "\
#..
..#
";
        let b = Board::new(sample);
        assert_eq!(3, b.width);
        assert_eq!(2, b.height);
    }

    #[test]
    fn board_get_correctly() {
        let sample = "\
#..#
..#.
....
.#..
";
        let b = Board::new(sample);
        assert_eq!('#', b.get(0, 0));
        assert_eq!('#', b.get(2, 1));
        assert_eq!('#', b.get(3, 0));
    }
}
