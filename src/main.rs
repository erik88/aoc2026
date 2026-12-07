use std::fs;

const TEST: bool = false;

enum Rotation {
    None,
    R90,
    R180,
    R270,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct NodeId {
    index: usize,
}

#[derive(Debug)]
struct Adjacency {
    v: Vec<Vec<NodeId>>,
}

struct OffsetGrid {
    mirrored: bool,
    rotation: Rotation,
    offset_x: i32,
    offset_y: i32,
    grid: Vec<NodeId>,
    side_length: i32,
}

impl OffsetGrid {
    fn new(grid: Vec<NodeId>) -> OffsetGrid {
        let side_length = (grid.len() as f64).sqrt() as i32;
        assert!((side_length * side_length) as usize == grid.len());
        OffsetGrid {
            mirrored: false,
            rotation: Rotation::None,
            offset_x: 0,
            offset_y: 0,
            side_length,
            grid,
        }
    }

    fn anti_rotate_xy(&self, (x, y): (i32, i32)) -> (i32, i32) {
        match self.rotation {
            Rotation::None => (x, y),
            Rotation::R270 => (self.side_length - y - 1, x),
            Rotation::R180 => (self.side_length - x - 1, self.side_length - y - 1),
            Rotation::R90 => (y, self.side_length - x - 1),
        }
    }

    fn rotate_xy(&self, (x, y): (i32, i32)) -> (i32, i32) {
        match self.rotation {
            Rotation::None => (x, y),
            Rotation::R90 => (self.side_length - y - 1, x),
            Rotation::R180 => (self.side_length - x - 1, self.side_length - y - 1),
            Rotation::R270 => (y, self.side_length - x - 1),
        }
    }

    fn mirror_xy(&self, (x, y): (i32, i32)) -> (i32, i32) {
        if self.mirrored {
            (self.side_length - x - 1, y)
        } else {
            (x, y)
        }
    }

    fn set_offset_to_put_item_at(&mut self, node: NodeId, to_x: i32, to_y: i32) {
        let i = self.grid.iter().position(|&n| n == node).unwrap() as i32;
        let x = i % self.side_length;
        let y = i / self.side_length;

        let (x, y) = self.mirror_xy(self.rotate_xy((x, y)));

        self.offset_x = to_x - x;
        self.offset_y = to_y - y;
    }

    fn get(&self, x: i32, y: i32) -> Option<NodeId> {
        let y = y - self.offset_y;
        let x = x - self.offset_x;
        let (posx, posy) = self.anti_rotate_xy(self.mirror_xy((x, y)));
        if posx < 0 || posx >= self.side_length || posy < 0 || posy >= self.side_length {
            return None;
        }
        Some(self.grid[(posy * self.side_length + posx) as usize])
    }

    fn get_coordinates(&self, node: NodeId) -> Option<(i32, i32)> {
        let i = self.grid.iter().position(|&n| n == node)? as i32;
        let x = i % self.side_length;
        let y = i / self.side_length;
        let (x, y) = self.mirror_xy(self.rotate_xy((x, y)));
        return Some((x + self.offset_x, y + self.offset_y));
    }
}

impl Adjacency {
    fn neighbours(&self, n: NodeId) -> impl Iterator<Item = NodeId> {
        self.v[n.index].iter().map(|&n| n)
    }

    fn count_nodes(&self) -> usize {
        self.v.iter().filter(|v| v.len() > 0).count()
    }

    fn corners(&self) -> impl Iterator<Item = NodeId> {
        self.v
            .iter()
            .enumerate()
            .filter(|(_, neigh)| neigh.len() == 2)
            .map(|(index, _)| NodeId { index })
    }
}

fn main() {
    let input = fs::read_to_string(if TEST {
        "inputs/06.test.txt"
    } else {
        "inputs/06.txt"
    })
    .unwrap();

    let adj = read_adjacency(&input);
    let grid = lay_grid(&adj);

    let ans1: u64 = grid[grid.len() / 2].index as u64;

    let mut coord2026: Option<(i32, i32)> = None;
    let mut og = OffsetGrid::new(grid);
    for (rotation, mirrored) in vec![
        (Rotation::None, false),
        (Rotation::None, true),
        (Rotation::R90, false),
        (Rotation::R90, true),
        (Rotation::R180, false),
        (Rotation::R180, true),
        (Rotation::R270, false),
        (Rotation::R270, true),
    ] {
        og.rotation = rotation;
        og.mirrored = mirrored;
        og.set_offset_to_put_item_at(NodeId { index: 1 }, 47, 30);
        if (
            Some(NodeId { index: 1 }),
            Some(NodeId { index: 2 }),
            Some(NodeId { index: 3 }),
        ) == (og.get(47, 30), og.get(29, 59), og.get(56, 35))
        {
            coord2026 = og.get_coordinates(NodeId { index: 2026 });
        }
    }

    let coord2026 = coord2026.unwrap();
    let ans2 = format!("{},{}", coord2026.0, coord2026.1);

    println!("{}\n{}", ans1, ans2);
}

fn lay_grid(adj: &Adjacency) -> Vec<NodeId> {
    let count_nodes = adj.count_nodes();
    let mut grid: Vec<Option<NodeId>> = vec![None; count_nodes];

    let side_length = (count_nodes as f64).sqrt() as usize;

    build_grid_first_row(adj, &mut grid, side_length);
    build_grid_rest(adj, &mut grid, side_length);

    grid.iter().map(|v| v.unwrap()).collect()
}

// Fixes a corner and goes along a random border
// Lays out grid[0..1..2..3...etc]
fn build_grid_first_row(adj: &Adjacency, grid: &mut Vec<Option<NodeId>>, side_length: usize) {
    let first_corner = adj.corners().next().unwrap();

    let mut prev: Option<NodeId> = None;
    let mut current = first_corner;
    for gridindex in 0..side_length {
        grid[gridindex] = Some(current);

        let next = adj
            .neighbours(current)
            .filter(|&n| Some(n) != prev && adj.neighbours(n).count() < 4)
            .next();

        prev = Some(current);
        if let Some(next) = next {
            current = next;
        } else {
            break;
        }
    }
}

fn build_grid_rest(adj: &Adjacency, grid: &mut Vec<Option<NodeId>>, side_length: usize) {
    for row in 1..side_length {
        for col in 0..side_length {
            let above = grid[(row - 1) * side_length + col].unwrap();

            let current = adj
                .neighbours(above)
                .find(|&a| !grid.contains(&Some(a)))
                .unwrap();

            grid[row * side_length + col] = Some(current);
        }
    }
}

fn read_adjacency(input: &str) -> Adjacency {
    let mut adj: Vec<Vec<NodeId>> = vec![];

    input.lines().for_each(|line| {
        let (first, second) = line.split_once("-").unwrap();
        let n1: usize = first.parse().unwrap();
        second.split(",").into_iter().for_each(|n2| {
            let n2: usize = n2.parse().unwrap();
            let needed_size = n1.max(n2) + 1;
            if adj.len() < needed_size {
                adj.resize_with(needed_size, Vec::new);
            }
            adj[n1].push(NodeId { index: n2 });
            adj[n2].push(NodeId { index: n1 });
        });
    });

    Adjacency { v: adj }
}

#[cfg(test)]
mod test {
    use super::*;
    fn sample_grid() -> OffsetGrid {
        OffsetGrid::new((1..=4).map(|id| NodeId { index: id }).collect())
    }

    #[test]
    fn test_get() {
        let grid = sample_grid();
        assert_eq!(Some(NodeId { index: 3 }), grid.get(0, 1));
    }

    #[test]
    fn test_mirror() {
        let mut grid = sample_grid();
        grid.mirrored = true;
        assert_eq!(Some(NodeId { index: 4 }), grid.get(0, 1));
    }

    #[test]
    fn test_offset() {
        let mut grid = sample_grid();
        grid.set_offset_to_put_item_at(NodeId { index: 3 }, 10, 10);
        assert_eq!(None, grid.get(1, 1));
        assert_eq!(Some(NodeId { index: 1 }), grid.get(10, 9));
        assert_eq!(Some(NodeId { index: 2 }), grid.get(11, 9));
        assert_eq!(Some(NodeId { index: 3 }), grid.get(10, 10));
        assert_eq!(Some(NodeId { index: 4 }), grid.get(11, 10));
    }

    #[test]
    fn test_rotate() {
        let mut grid = sample_grid();
        grid.rotation = Rotation::R90;
        assert_eq!(Some(NodeId { index: 2 }), grid.get(1, 1));
        assert_eq!(Some(NodeId { index: 4 }), grid.get(0, 1));

        grid.rotation = Rotation::R270;
        assert_eq!(Some(NodeId { index: 1 }), grid.get(0, 1));
        assert_eq!(Some(NodeId { index: 4 }), grid.get(1, 0));

        grid.rotation = Rotation::R180;
        assert_eq!(Some(NodeId { index: 1 }), grid.get(1, 1));
        assert_eq!(Some(NodeId { index: 4 }), grid.get(0, 0));
    }

    #[test]
    fn test_mirror_plus_offset() {
        let mut grid = sample_grid();
        grid.mirrored = true;
        grid.set_offset_to_put_item_at(NodeId { index: 4 }, 5, 15);
        assert_eq!(Some(NodeId { index: 4 }), grid.get(5, 15));
        assert_eq!(Some(NodeId { index: 1 }), grid.get(6, 14));
    }

    #[test]
    fn test_get_coordinates() {
        let mut grid = sample_grid();
        grid.set_offset_to_put_item_at(NodeId { index: 4 }, 5, 15);
        assert_eq!(Some((5, 15)), grid.get_coordinates(NodeId { index: 4 }));
    }
}
