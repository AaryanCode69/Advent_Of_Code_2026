use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};
use std::fs::File;
use std::io::{BufRead, BufReader};

const INPUT: &str = "src/input.txt";

const DIRS: [(i32, i32); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

fn read_regions(path: &str) -> Vec<Vec<Vec<char>>> {
    let file =
        File::open(path).expect("Cannot open the file make sure it is in the right directory");
    let reader = BufReader::new(file);
    let mut regions = Vec::new();
    let mut grid: Vec<Vec<char>> = Vec::new();
    for line in reader.lines() {
        let line = line.expect("Failed to read the line");
        if line.trim().is_empty() {
            if !grid.is_empty() {
                regions.push(std::mem::take(&mut grid));
            }
            continue;
        }
        grid.push(line.chars().collect());
    }
    if !grid.is_empty() {
        regions.push(grid);
    }
    regions
}

fn is_valid(x: i32, y: i32, row: i32, col: i32) -> bool {
    if x < 0 || x >= row {
        return false;
    }
    if y < 0 || y >= col {
        return false;
    }

    true
}

fn calculate_min_path_sum(grid: &Vec<Vec<char>>) -> i64 {
    let mut robots: Vec<(usize, usize)> = Vec::new();
    let row = grid.len();
    let col = grid[0].len();

    for i in 0..row {
        for j in 0..col {
            if grid[i][j] == '@' {
                robots.push((i, j));
            }
        }
    }
    let mut result = 0;
    let mut visited: Vec<Vec<bool>> = vec![vec![false; col]; row];
    let row_dist = [0, -1, 0, 1];
    let col_dist = [1, 0, -1, 0];
    for cords in robots {
        let mut queue: VecDeque<(usize, usize, i32)> = VecDeque::new();
        let (curr_row, curr_col) = cords;
        visited[curr_row][curr_col] = true;
        queue.push_back((curr_row, curr_col, 0));

        while let Some(front) = queue.pop_front() {
            let (row, col, distance) = front;
            if grid[row][col] == 'S' {
                result += distance;
                break;
            }
            for i in 0..4 {
                let new_row = row as i32 + row_dist[i];
                let new_col = col as i32 + col_dist[i];

                if is_valid(new_row, new_col, grid.len() as i32, grid[0].len() as i32)
                    && !visited[new_row as usize][new_col as usize]
                    && grid[new_row as usize][new_col as usize] != '#'
                    && grid[new_row as usize][new_col as usize] != '@'
                {
                    visited[new_row as usize][new_col as usize] = true;
                    queue.push_back((new_row as usize, new_col as usize, distance + 1));
                }
            }
        }
    }

    result as i64
}

fn part1(regions: &[Vec<Vec<char>>]) -> i64 {
    let mut result: i64 = 1;
    for grid in regions {
        result *= calculate_min_path_sum(grid);
    }
    result
}

struct Area {
    next: Vec<[usize; 4]>,
    shelter: Vec<bool>,
}

fn build_area(grid: &[Vec<char>], start: (usize, usize)) -> Area {
    let rows = grid.len() as i32;
    let cols = grid[0].len() as i32;
    let open = |r: i32, c: i32| {
        r >= 0
            && r < rows
            && c >= 0
            && c < cols
            && (c as usize) < grid[r as usize].len()
            && grid[r as usize][c as usize] != '#'
    };

    let mut index: HashMap<(usize, usize), usize> = HashMap::new();
    let mut cells = vec![start];
    index.insert(start, 0);
    let mut k = 0;
    while k < cells.len() {
        let (r, c) = cells[k];
        k += 1;
        for (dr, dc) in DIRS {
            let (nr, nc) = (r as i32 + dr, c as i32 + dc);
            if open(nr, nc) {
                let cell = (nr as usize, nc as usize);
                if !index.contains_key(&cell) {
                    index.insert(cell, cells.len());
                    cells.push(cell);
                }
            }
        }
    }

    let mut next = Vec::with_capacity(cells.len());
    let mut shelter = Vec::with_capacity(cells.len());
    for &(r, c) in &cells {
        let mut moves = [0; 4];
        for (d, (dr, dc)) in DIRS.iter().enumerate() {
            let (nr, nc) = (r as i32 + dr, c as i32 + dc);
            moves[d] = if open(nr, nc) {
                index[&(nr as usize, nc as usize)]
            } else {
                index[&(r, c)]
            };
        }
        next.push(moves);
        shelter.push(grid[r][c] == 'S');
    }
    Area { next, shelter }
}

const INF: u32 = u32::MAX;

fn pair_distances(a: &Area, b: &Area) -> Vec<u32> {
    let (na, nb) = (a.next.len(), b.next.len());
    let mut preds: Vec<Vec<usize>> = vec![Vec::new(); na * nb];
    for x in 0..na {
        for y in 0..nb {
            for d in 0..4 {
                let to = a.next[x][d] * nb + b.next[y][d];
                preds[to].push(x * nb + y);
            }
        }
    }

    let mut dist = vec![INF; na * nb];
    let mut queue = VecDeque::new();
    for x in 0..na {
        for y in 0..nb {
            if a.shelter[x] && b.shelter[y] {
                dist[x * nb + y] = 0;
                queue.push_back(x * nb + y);
            }
        }
    }
    while let Some(u) = queue.pop_front() {
        for &p in &preds[u] {
            if dist[p] == INF {
                dist[p] = dist[u] + 1;
                queue.push_back(p);
            }
        }
    }
    dist
}

fn single_distances(a: &Area) -> Vec<u32> {
    let n = a.next.len();
    let mut preds: Vec<Vec<usize>> = vec![Vec::new(); n];
    for x in 0..n {
        for d in 0..4 {
            preds[a.next[x][d]].push(x);
        }
    }
    let mut dist = vec![INF; n];
    let mut queue = VecDeque::new();
    for x in 0..n {
        if a.shelter[x] {
            dist[x] = 0;
            queue.push_back(x);
        }
    }
    while let Some(u) = queue.pop_front() {
        for &p in &preds[u] {
            if dist[p] == INF {
                dist[p] = dist[u] + 1;
                queue.push_back(p);
            }
        }
    }
    dist
}

fn solve_broadcast(grid: &[Vec<char>]) -> i64 {
    let mut robots = Vec::new();
    for (r, row) in grid.iter().enumerate() {
        for (c, &ch) in row.iter().enumerate() {
            if ch == '@' {
                robots.push((r, c));
            }
        }
    }
    let areas: Vec<Area> = robots.iter().map(|&p| build_area(grid, p)).collect();
    let n = areas.len();

    let singles: Vec<Vec<u32>> = areas.iter().map(single_distances).collect();
    let mut pairs: Vec<(usize, usize, usize, Vec<u32>)> = Vec::new();
    for a in 0..n {
        for b in (a + 1)..n {
            let nb = areas[b].next.len();
            pairs.push((a, b, nb, pair_distances(&areas[a], &areas[b])));
        }
    }

    let estimate = |state: &[u16]| -> u32 {
        let mut h = 0;
        for (i, table) in singles.iter().enumerate() {
            h = h.max(table[state[i] as usize]);
        }
        for (a, b, nb, table) in &pairs {
            h = h.max(table[state[*a] as usize * nb + state[*b] as usize]);
        }
        h
    };

    let start: Vec<u16> = vec![0; n];
    let h0 = estimate(&start);
    if h0 == INF {
        panic!("This region can never get all robots into shelters at once");
    }

    let mut best: HashMap<Vec<u16>, u32> = HashMap::new();
    let mut heap = BinaryHeap::new();
    best.insert(start.clone(), 0);
    heap.push(Reverse((h0, 0u32, start)));

    while let Some(Reverse((_, steps, state))) = heap.pop() {
        if steps > best[&state] {
            continue;
        }
        if state
            .iter()
            .enumerate()
            .all(|(i, &t)| areas[i].shelter[t as usize])
        {
            return steps as i64;
        }
        for d in 0..4 {
            let next: Vec<u16> = state
                .iter()
                .enumerate()
                .map(|(i, &t)| areas[i].next[t as usize][d] as u16)
                .collect();
            let h = estimate(&next);
            if h == INF {
                continue;
            }
            let ns = steps + 1;
            if best.get(&next).map_or(true, |&old| ns < old) {
                best.insert(next.clone(), ns);
                heap.push(Reverse((ns + h, ns, next)));
            }
        }
    }
    panic!("No solution found for region");
}

fn part2(regions: &[Vec<Vec<char>>]) -> i64 {
    let mut result: i64 = 1;
    for grid in regions {
        result *= solve_broadcast(grid);
    }
    result
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or_else(|| INPUT.to_string());
    let regions = read_regions(&path);
    println!("Part 1: {}", part1(&regions));
    println!("Part 2: {}", part2(&regions));
}
