use std::collections::VecDeque;
use std::fs;
use std::thread;

const UP: u8 = 1;
const DOWN: u8 = 2;
const LEFT: u8 = 4;
const RIGHT: u8 = 8;

const SHAPES: [(char, u8, u64); 6] = [
    ('|', UP | DOWN, 2),
    ('-', LEFT | RIGHT, 3),
    ('F', DOWN | RIGHT, 5),
    ('7', DOWN | LEFT, 7),
    ('L', UP | RIGHT, 11),
    ('J', UP | LEFT, 13),
];

const ALL_SHAPES: u8 = 0b11_1111;

const DIRS: [(u8, u8, isize, isize); 4] = [
    (UP, DOWN, -1, 0),
    (DOWN, UP, 1, 0),
    (LEFT, RIGHT, 0, -1),
    (RIGHT, LEFT, 0, 1),
];

fn main() {
    let input = fs::read_to_string("src/input.txt").expect("could not read input.txt");
    let grid = parse(&input);
    println!("Part 1: {}", part1(&grid));
    let part2 = thread::Builder::new()
        .stack_size(1 << 28)
        .spawn(move || part2(&grid))
        .unwrap()
        .join()
        .unwrap();
    println!("Part 2: {part2}");
}

fn parse(input: &str) -> Vec<Vec<char>> {
    input
        .lines()
        .map(str::trim_end)
        .filter(|l| !l.is_empty())
        .map(|l| l.chars().collect())
        .collect()
}

fn shape_index(ch: char) -> usize {
    SHAPES
        .iter()
        .position(|s| s.0 == ch)
        .unwrap_or_else(|| panic!("unknown tile {ch:?}"))
}

fn part1(grid: &[Vec<char>]) -> u64 {
    let mut cand: Vec<Vec<Option<u8>>> = grid
        .iter()
        .map(|row| {
            row.iter()
                .map(|&ch| match ch {
                    '#' => None,
                    '.' => Some(ALL_SHAPES),
                    _ => Some(1 << shape_index(ch)),
                })
                .collect()
        })
        .collect();

    let mut queue: VecDeque<(usize, usize)> = VecDeque::new();
    let mut queued: Vec<Vec<bool>> = grid.iter().map(|row| vec![false; row.len()]).collect();
    for (r, row) in grid.iter().enumerate() {
        for (c, &ch) in row.iter().enumerate() {
            if ch == '.' {
                queue.push_back((r, c));
                queued[r][c] = true;
            }
        }
    }

    while let Some((r, c)) = queue.pop_front() {
        queued[r][c] = false;
        let old = cand[r][c].unwrap();
        let new = prune(&cand, r, c, old);
        if new == old {
            continue;
        }
        if new == 0 {
            eprintln!("warning: no shape fits at row {r}, col {c}");
        }
        cand[r][c] = Some(new);

        for &(_, _, dr, dc) in &DIRS {
            if let Some((nr, nc)) = step(grid, r, c, dr, dc)
                && grid[nr][nc] == '.'
                && !queued[nr][nc]
            {
                queue.push_back((nr, nc));
                queued[nr][nc] = true;
            }
        }
    }

    let mut total: u64 = 0;
    for (r, row) in cand.iter().enumerate() {
        for (c, cell) in row.iter().enumerate() {
            if let Some(mask) = *cell
                && mask.count_ones() == 1
            {
                let base = SHAPES[mask.trailing_zeros() as usize].2;
                total += base * (1 + r as u64 + 1000 * c as u64);
            }
        }
    }
    total
}

fn prune(cand: &[Vec<Option<u8>>], r: usize, c: usize, mask: u8) -> u8 {
    let mut keep = 0;
    for (i, &(_, sides, _)) in SHAPES.iter().enumerate() {
        if mask & (1 << i) == 0 {
            continue;
        }
        let fits = DIRS.iter().all(|&(side, opposite, dr, dc)| {
            let uses_side = sides & side != 0;
            let neighbour = step(cand, r, c, dr, dc).and_then(|(nr, nc)| cand[nr][nc]);
            match neighbour {
                None => !uses_side,
                Some(nmask) => SHAPES.iter().enumerate().any(|(j, &(_, nsides, _))| {
                    nmask & (1 << j) != 0 && (nsides & opposite != 0) == uses_side
                }),
            }
        });
        if fits {
            keep |= 1 << i;
        }
    }
    keep
}

fn step<T>(grid: &[Vec<T>], r: usize, c: usize, dr: isize, dc: isize) -> Option<(usize, usize)> {
    let nr = r.checked_add_signed(dr)?;
    let nc = c.checked_add_signed(dc)?;
    (nc < grid.get(nr)?.len()).then_some((nr, nc))
}

const UNKNOWN: u8 = 0;
const ON: u8 = 1;
const OFF: u8 = 2;

enum Undo {
    Edge(usize),
    End(usize, usize, usize),
}

struct Board {
    edges: Vec<(usize, usize)>,
    sides: Vec<[Option<usize>; 4]>,
    state: Vec<u8>,
    on: Vec<u8>,
    unknown: Vec<u8>,
    end: Vec<usize>,
    len: Vec<usize>,
    open: Vec<bool>,
    total: usize,
    trail: Vec<Undo>,
    queue: Vec<usize>,
    disc: Vec<u32>,
    low: Vec<u32>,
    dfs: Vec<(usize, usize, usize)>,
}

impl Board {
    fn new(grid: &[Vec<char>]) -> (Self, usize) {
        let h = grid.len();
        let w = grid.iter().map(Vec::len).max().unwrap_or(0);
        let is_open = |r: usize, c: usize| grid[r].get(c).is_some_and(|&ch| ch != '#');

        let mut open = vec![false; h * w];
        let mut sides = vec![[None; 4]; h * w];
        let mut edges = Vec::new();
        for r in 0..h {
            for c in 0..w {
                if !is_open(r, c) {
                    continue;
                }
                let id = r * w + c;
                open[id] = true;
                if c + 1 < w && is_open(r, c + 1) {
                    sides[id][3] = Some(edges.len());
                    sides[id + 1][2] = Some(edges.len());
                    edges.push((id, id + 1));
                }
                if r + 1 < h && is_open(r + 1, c) {
                    sides[id][1] = Some(edges.len());
                    sides[id + w][0] = Some(edges.len());
                    edges.push((id, id + w));
                }
            }
        }

        let n = h * w;
        let board = Board {
            state: vec![UNKNOWN; edges.len()],
            on: vec![0; n],
            unknown: sides
                .iter()
                .map(|s| s.iter().flatten().count() as u8)
                .collect(),
            end: (0..n).collect(),
            len: vec![1; n],
            total: open.iter().filter(|&&o| o).count(),
            open,
            sides,
            edges,
            trail: Vec::new(),
            queue: Vec::new(),
            disc: vec![0; n],
            low: vec![0; n],
            dfs: Vec::new(),
        };
        (board, w)
    }

    fn set(&mut self, e: usize, v: u8) -> bool {
        if self.state[e] != UNKNOWN {
            return self.state[e] == v;
        }
        let (a, b) = self.edges[e];
        if v == ON {
            if self.on[a] == 2 || self.on[b] == 2 {
                return false;
            }
            let (ea, eb) = (self.end[a], self.end[b]);
            if ea == b {
                if self.len[a] != self.total {
                    return false;
                }
            } else {
                let n = self.len[a] + self.len[b];
                self.trail.push(Undo::End(ea, self.end[ea], self.len[ea]));
                self.trail.push(Undo::End(eb, self.end[eb], self.len[eb]));
                self.end[ea] = eb;
                self.end[eb] = ea;
                self.len[ea] = n;
                self.len[eb] = n;
                self.queue.push(ea);
                self.queue.push(eb);
            }
            self.on[a] += 1;
            self.on[b] += 1;
        }
        self.state[e] = v;
        self.unknown[a] -= 1;
        self.unknown[b] -= 1;
        self.trail.push(Undo::Edge(e));
        self.queue.push(a);
        self.queue.push(b);
        true
    }

    fn undo(&mut self, mark: usize) {
        while self.trail.len() > mark {
            match self.trail.pop().unwrap() {
                Undo::Edge(e) => {
                    let (a, b) = self.edges[e];
                    if self.state[e] == ON {
                        self.on[a] -= 1;
                        self.on[b] -= 1;
                    }
                    self.state[e] = UNKNOWN;
                    self.unknown[a] += 1;
                    self.unknown[b] += 1;
                }
                Undo::End(x, end, len) => {
                    self.end[x] = end;
                    self.len[x] = len;
                }
            }
        }
    }

    fn check(&mut self, x: usize) -> bool {
        let (on, unknown) = (self.on[x], self.unknown[x]);
        if on + unknown < 2 {
            return false;
        }
        if unknown == 0 {
            return true;
        }
        let todo: Vec<usize> = self.sides[x]
            .iter()
            .flatten()
            .copied()
            .filter(|&e| self.state[e] == UNKNOWN)
            .collect();
        if on == 2 {
            return todo.into_iter().all(|e| self.set(e, OFF));
        }
        if on + unknown == 2 {
            return todo.into_iter().all(|e| self.set(e, ON));
        }
        if on == 1 && self.len[x] < self.total {
            let y = self.end[x];
            for e in todo {
                let (a, b) = self.edges[e];
                if (a == y || b == y) && !self.set(e, OFF) {
                    return false;
                }
            }
        }
        true
    }

    fn propagate(&mut self) -> bool {
        while let Some(x) = self.queue.pop() {
            if !self.check(x) {
                self.queue.clear();
                return false;
            }
        }
        true
    }

    fn viable(&mut self) -> bool {
        let Some(root) = (0..self.open.len()).find(|&x| self.open[x]) else {
            return true;
        };
        let Board {
            sides,
            edges,
            state,
            disc,
            low,
            dfs,
            ..
        } = self;
        disc.fill(0);
        dfs.clear();
        let mut time = 1;
        let mut visited = 1;
        let mut root_children = 0;
        disc[root] = time;
        low[root] = time;
        dfs.push((root, usize::MAX, 0));
        while let Some(top) = dfs.last_mut() {
            let (v, parent, d) = *top;
            if d < 4 {
                top.2 += 1;
                let Some(e) = sides[v][d] else { continue };
                if state[e] == OFF {
                    continue;
                }
                let (a, b) = edges[e];
                let u = if a == v { b } else { a };
                if u == parent {
                    continue;
                }
                if disc[u] == 0 {
                    time += 1;
                    visited += 1;
                    disc[u] = time;
                    low[u] = time;
                    if v == root {
                        root_children += 1;
                    }
                    dfs.push((u, v, 0));
                } else {
                    low[v] = low[v].min(disc[u]);
                }
            } else {
                dfs.pop();
                if parent != usize::MAX {
                    low[parent] = low[parent].min(low[v]);
                    if parent != root && low[v] >= disc[parent] {
                        return false;
                    }
                }
            }
        }
        visited == self.total && (root_children <= 1 || self.total < 3)
    }

    fn probe(&mut self) -> bool {
        loop {
            let mut changed = false;
            for e in 0..self.edges.len() {
                if self.state[e] != UNKNOWN {
                    continue;
                }
                for (v, other) in [(ON, OFF), (OFF, ON)] {
                    let mark = self.trail.len();
                    let ok = self.set(e, v) && self.propagate();
                    self.queue.clear();
                    self.undo(mark);
                    if !ok {
                        if !(self.set(e, other) && self.propagate()) {
                            return false;
                        }
                        changed = true;
                        break;
                    }
                }
            }
            if !changed {
                return true;
            }
            if !self.viable() {
                return false;
            }
        }
    }

    fn pick(&self) -> Option<usize> {
        let mut best: Option<(u8, usize)> = None;
        for x in (0..self.open.len()).filter(|&x| self.open[x] && self.unknown[x] > 0) {
            let key = if self.on[x] == 1 {
                self.unknown[x]
            } else {
                10 + self.unknown[x]
            };
            if best.is_none_or(|(k, _)| key < k) {
                best = Some((key, x));
            }
        }
        let (_, x) = best?;
        self.sides[x]
            .iter()
            .flatten()
            .copied()
            .find(|&e| self.state[e] == UNKNOWN)
    }

    fn search(&mut self) -> bool {
        let Some(e) = self.pick() else {
            return true;
        };
        for v in [ON, OFF] {
            let mark = self.trail.len();
            if self.set(e, v) && self.propagate() && self.viable() && self.probe() && self.search()
            {
                return true;
            }
            self.queue.clear();
            self.undo(mark);
        }
        false
    }
}

fn part2(grid: &[Vec<char>]) -> u64 {
    let (mut board, w) = Board::new(grid);

    for (r, row) in grid.iter().enumerate() {
        for (c, &ch) in row.iter().enumerate() {
            if ch == '.' || ch == '#' {
                continue;
            }
            let id = r * w + c;
            let shape_sides = SHAPES[shape_index(ch)].1;
            for (d, &(side, _, _, _)) in DIRS.iter().enumerate() {
                let wanted = shape_sides & side != 0;
                let ok = match board.sides[id][d] {
                    Some(e) => board.set(e, if wanted { ON } else { OFF }),
                    None => !wanted,
                };
                assert!(ok, "the given piece at row {r}, col {c} can't fit");
            }
        }
    }

    board
        .queue
        .extend((0..board.open.len()).filter(|&x| board.open[x]));
    assert!(
        board.propagate() && board.viable() && board.probe() && board.search(),
        "no single loop exists"
    );

    let mut total = 0;
    for (id, s) in board.sides.iter().enumerate() {
        if !board.open[id] {
            continue;
        }
        let used = DIRS
            .iter()
            .zip(s)
            .filter(|(_, e)| e.is_some_and(|e| board.state[e] == ON))
            .fold(0, |acc, (d, _)| acc | d.0);
        let (_, _, cost) = SHAPES.iter().find(|s| s.1 == used).unwrap();
        let (r, c) = (id / w, id % w);
        total += cost * (1 + r as u64 + 1000 * c as u64);
    }
    total
}
