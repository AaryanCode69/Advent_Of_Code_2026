use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;
use std::fs::File;
use std::io::{BufRead, BufReader};
fn part1() {
    let file = File::open("src/input.txt")
        .expect("Cannot open the file make sure it is in the right directory");
    let mut graph: HashMap<u32, HashSet<u32>> = HashMap::new();
    let reader = BufReader::new(file);
    for line in reader.lines() {
        let line = line.expect("Failed to read line");
        if line.is_empty() {
            continue;
        }

        let (left, right) = line.split_once('-').unwrap();
        let a: u32 = left.parse().unwrap();

        for part in right.split(',') {
            let b: u32 = part.trim().parse().unwrap();
            graph.entry(a).or_default().insert(b);
            graph.entry(b).or_default().insert(a);
        }
    }
    let mut queue: VecDeque<u32> = VecDeque::new();

    for (&key, value) in &graph {
        if value.len() < 4 {
            queue.push_back(key);
        }
    }
    let mut result = 0;
    let mut queued = HashSet::new();
    while let Some(value) = queue.pop_front() {
        let neighbors: Vec<u32> = graph[&value].iter().copied().collect();
        for n in neighbors {
            if queued.contains(&n) {
                continue;
            }
            let set = graph.get_mut(&n).unwrap();
            set.remove(&value);
            if set.len() < 4 {
                queue.push_back(n);
                queued.insert(n);
            }
        }
        result = value;
    }
    println!("{}", result);
}

fn part2() {
    let input = fs::read_to_string("src/input.txt")
        .expect("Cannot open the file make sure it is in the right directory");

    let mut graph: HashMap<u32, HashSet<u32>> = HashMap::new();
    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let (left, right) = line.split_once('-').unwrap();
        let a: u32 = left.trim().parse().unwrap();
        for part in right.split(',') {
            let b: u32 = part.trim().parse().unwrap();
            graph.entry(a).or_default().insert(b);
            graph.entry(b).or_default().insert(a);
        }
    }
    let deg = |id: u32| graph[&id].len();

    let mut placed: HashSet<u32> = HashSet::new();
    let corner = *graph
        .keys()
        .find(|&&id| deg(id) == 2)
        .expect("no corner found");
    let second = *graph[&corner].iter().next().unwrap();
    let mut first_row = vec![corner, second];
    placed.insert(corner);
    placed.insert(second);

    while deg(*first_row.last().unwrap()) != 2 {
        let last = *first_row.last().unwrap();
        let next = *graph[&last]
            .iter()
            .find(|&&nb| !placed.contains(&nb) && deg(nb) < 4)
            .unwrap();
        first_row.push(next);
        placed.insert(next);
    }
    let n = first_row.len();

    let mut grid: Vec<Vec<u32>> = vec![first_row];
    for r in 1..n {
        let row: Vec<u32> = grid[r - 1]
            .iter()
            .map(|&above| {
                *graph[&above]
                    .iter()
                    .find(|&&nb| !placed.contains(&nb))
                    .unwrap()
            })
            .collect();
        for &id in &row {
            placed.insert(id);
        }
        grid.push(row);
    }

    let mut pos: HashMap<u32, (i64, i64)> = HashMap::new();
    for (r, row) in grid.iter().enumerate() {
        for (c, &id) in row.iter().enumerate() {
            pos.insert(id, (r as i64, c as i64));
        }
    }

    let anchors = [(1u32, (47i64, 30i64)), (2, (29, 59)), (3, (56, 35))];
    let target_id = 2026;

    for swap in [false, true] {
        for sx in [1i64, -1] {
            for sy in [1i64, -1] {
                let turn = |(r, c): (i64, i64)| {
                    let (u, v) = if swap { (c, r) } else { (r, c) };
                    (sx * u, sy * v)
                };

                let (id0, (tx, ty)) = anchors[0];
                let (ax, ay) = turn(pos[&id0]);
                let (ox, oy) = (tx - ax, ty - ay);
                let place = |id: u32| {
                    let (x, y) = turn(pos[&id]);
                    (x + ox, y + oy)
                };

                if anchors.iter().all(|&(id, t)| place(id) == t) {
                    let (x, y) = place(target_id);
                    println!("{},{}", x, y);
                    return;
                }
            }
        }
    }
    println!("No orientation fits the three anchors");
}

fn main() {
    part1();
    part2();
}
