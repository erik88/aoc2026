use std::fs;

#[derive(Debug, Clone, Copy, PartialEq)]
struct NodeId {
    index: usize,
}

#[derive(Debug)]
struct Adjacency {
    v: Vec<Vec<NodeId>>,
}

impl Adjacency {
    fn neighbours(&self, n: NodeId) -> impl Iterator<Item = NodeId> {
        self.v[n.index].iter().map(|&n| n)
    }

    fn highest_id(&self) -> NodeId {
        let mut highest = 0;
        for (i, _) in self.v.iter().enumerate() {
            if i > highest {
                highest = i;
            }
        }
        NodeId { index: highest }
    }

    fn corners(&self) -> impl Iterator<Item = NodeId> {
        self.v
            .iter()
            .enumerate()
            .filter(|(index, neigh)| neigh.len() == 2)
            .map(|(index, _)| NodeId { index })
    }
}

fn main() {
    let input = fs::read_to_string("inputs/06.test.txt").unwrap();

    let adj = read_adjacency(&input);
    let grid = lay_grid(&adj);

    println!("{:?}", &adj);
    println!("{:?}", &grid);

    let ans1: u64 = 0;
    let ans2: u64 = 0;

    println!("{}\n{}", ans1, ans2);
}

fn lay_grid(adj: &Adjacency) -> Vec<NodeId> {
    let highest = adj.highest_id().index;
    let mut grid: Vec<Option<NodeId>> = vec![None; highest];

    let side_length = (highest as f64).sqrt() as usize;

    build_grid_first_row(adj, &mut grid, side_length);
    build_grid_rest(adj, &mut grid, side_length);

    grid.iter()
        .map(|v| v.unwrap_or(NodeId { index: 0 }))
        .collect()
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
            let prev = if col == 0 {
                None
            } else {
                Some(grid[(row) * side_length + col - 1].unwrap())
            };
        }
    }
}

fn read_adjacency(input: &str) -> Adjacency {
    let mut adj: Vec<Vec<NodeId>> = (0..10).map(|_| Vec::new()).collect();

    input.lines().for_each(|line| {
        let (first, second) = line.split_once("-").unwrap();
        let n1: usize = first.parse().unwrap();
        second.split(",").into_iter().for_each(|n2| {
            let n2: usize = n2.parse().unwrap();
            adj[n1].push(NodeId { index: n2 });
            adj[n2].push(NodeId { index: n1 });
        });
    });

    Adjacency { v: adj }
}
