use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::fs;

const INF: u64 = u64::MAX;

type Point = (u64, u64);
type Edge = (Point, Point, u64);

#[derive(Default)]
struct Room {
    recursive: Vec<Vec<u8>>,
    mundane: Vec<Vec<u8>>,
}

#[derive(Default)]
struct Graph {
    points: Vec<Point>,
    ids: HashMap<Point, usize>,
    adj: Vec<Vec<(usize, u64)>>,
}

impl Graph {
    fn vertex(&mut self, p: Point) -> usize {
        if let Some(&id) = self.ids.get(&p) {
            return id;
        }

        let id = self.points.len();

        self.points.push(p);
        self.ids.insert(p, id);
        self.adj.push(Vec::new());

        id
    }

    fn add_edge(&mut self, u: usize, v: usize, weight: u64) {
        self.adj[u].push((v, weight));
        self.adj[v].push((u, weight));
    }

    fn connect(&mut self, a: Point, b: Point, weight: u64) {
        let u = self.vertex(a);
        let v = self.vertex(b);

        self.add_edge(u, v, weight);
    }

    fn connect_neighbors(&mut self, block_size: u64) {
        for u in 0..self.points.len() {
            let (r, c) = self.points[u];

            if r % block_size == block_size - 1 {
                if let Some(&v) = self.ids.get(&(r + 1, c)) {
                    self.add_edge(u, v, 1);
                }
            }

            if c % block_size == block_size - 1 {
                if let Some(&v) = self.ids.get(&(r, c + 1)) {
                    self.add_edge(u, v, 1);
                }
            }
        }
    }

    fn dijkstra(&self, source: usize) -> Vec<u64> {
        let mut dist = vec![INF; self.points.len()];
        let mut heap = BinaryHeap::new();

        dist[source] = 0;
        heap.push(Reverse((0u64, source)));

        while let Some(Reverse((cost, u))) = heap.pop() {
            if cost != dist[u] {
                continue;
            }

            for &(v, weight) in &self.adj[u] {
                let next = cost + weight;

                if next < dist[v] {
                    dist[v] = next;
                    heap.push(Reverse((next, v)));
                }
            }
        }

        dist
    }

    fn compress(&self, size: u64) -> Vec<Edge> {
        let boundary: Vec<usize> = self
            .points
            .iter()
            .enumerate()
            .filter_map(|(id, &(r, c))| {
                if r == 0 || c == 0 || r == size - 1 || c == size - 1 {
                    Some(id)
                } else {
                    None
                }
            })
            .collect();

        let mut edges = Vec::new();

        for (i, &u) in boundary.iter().enumerate() {
            let dist = self.dijkstra(u);

            for &v in &boundary[i + 1..] {
                if dist[v] != INF {
                    edges.push((self.points[u], self.points[v], dist[v]));
                }
            }
        }

        edges
    }
}

fn parse(input: &str) -> HashMap<u8, Room> {
    let mut rooms = HashMap::new();
    let mut current = None;

    for line in input.lines().map(str::trim) {
        if line.is_empty() {
            continue;
        }

        if let Some(name) = line
            .strip_prefix("Room \"")
            .and_then(|s| s.strip_suffix("\":"))
        {
            let name = name.as_bytes()[0];

            rooms.insert(name, Room::default());
            current = Some(name);
        } else {
            let room = rooms.get_mut(&current.unwrap()).unwrap();

            if line.starts_with('#') || line.starts_with('.') {
                room.mundane.push(line.as_bytes().to_vec());
            } else {
                room.recursive.push(line.as_bytes().to_vec());
            }
        }
    }

    rooms
}

fn mundane_summary(grid: &[Vec<u8>]) -> Vec<Edge> {
    let mut graph = Graph::default();

    for (r, row) in grid.iter().enumerate() {
        for (c, &cell) in row.iter().enumerate() {
            if cell == b'.' {
                graph.vertex((r as u64, c as u64));
            }
        }
    }

    graph.connect_neighbors(1);
    graph.compress(grid.len() as u64)
}

fn recursive_summary(
    grid: &[Vec<u8>],
    summaries: &HashMap<u8, Vec<Edge>>,
    child_size: u64,
) -> Vec<Edge> {
    let mut graph = Graph::default();

    for (r, row) in grid.iter().enumerate() {
        for (c, &name) in row.iter().enumerate() {
            let row_offset = r as u64 * child_size;
            let col_offset = c as u64 * child_size;

            for &(a, b, weight) in &summaries[&name] {
                let p = (row_offset + a.0, col_offset + a.1);

                let q = (row_offset + b.0, col_offset + b.1);

                graph.connect(p, q, weight);
            }
        }
    }

    graph.connect_neighbors(child_size);

    let size = grid.len() as u64 * child_size;

    graph.compress(size)
}

fn main() {
    let input = fs::read_to_string("src/input.txt").expect("Failed to read input.txt");

    let rooms = parse(&input);

    let mut summaries: HashMap<u8, Vec<Edge>> = rooms
        .iter()
        .map(|(&name, room)| (name, mundane_summary(&room.mundane)))
        .collect();

    let mut size = rooms[&b'T'].mundane.len() as u64;
    let recursive_size = rooms[&b'T'].recursive.len() as u64;

    for _ in 0..9 {
        let mut next = HashMap::new();

        for (&name, room) in &rooms {
            let summary = recursive_summary(&room.recursive, &summaries, size);

            next.insert(name, summary);
        }

        summaries = next;
        size *= recursive_size;
    }

    let answer = summaries[&b'T']
        .iter()
        .filter(|&&(a, b, _)| (a.1 == 0 && b.1 == size - 1) || (b.1 == 0 && a.1 == size - 1))
        .map(|&(_, _, distance)| distance)
        .min()
        .expect("No path found");

    println!("{}", answer);
}
