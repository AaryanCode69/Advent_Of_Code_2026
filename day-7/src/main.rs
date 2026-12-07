use std::collections::{BTreeMap, HashMap};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::ops::{Add, Div, Mul, Neg, Sub};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Frac {
    n: i128,
    d: i128,
}

fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

impl Frac {
    fn new(n: i128, d: i128) -> Frac {
        let g = gcd(n, d).max(1);
        let s = if d < 0 { -1 } else { 1 };
        Frac {
            n: s * n / g,
            d: s * d / g,
        }
    }
    fn int(n: i64) -> Frac {
        Frac { n: n as i128, d: 1 }
    }
    fn is_zero(self) -> bool {
        self.n == 0
    }
}

impl Add for Frac {
    type Output = Frac;
    fn add(self, o: Frac) -> Frac {
        Frac::new(self.n * o.d + o.n * self.d, self.d * o.d)
    }
}

impl Sub for Frac {
    type Output = Frac;
    fn sub(self, o: Frac) -> Frac {
        self + (-o)
    }
}

impl Mul for Frac {
    type Output = Frac;
    fn mul(self, o: Frac) -> Frac {
        Frac::new(self.n * o.n, self.d * o.d)
    }
}

impl Div for Frac {
    type Output = Frac;
    fn div(self, o: Frac) -> Frac {
        Frac::new(self.n * o.d, self.d * o.n)
    }
}

impl Neg for Frac {
    type Output = Frac;
    fn neg(self) -> Frac {
        Frac {
            n: -self.n,
            d: self.d,
        }
    }
}

impl std::fmt::Display for Frac {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        if self.d == 1 {
            write!(f, "{}", self.n)
        } else {
            write!(f, "{}/{}", self.n, self.d)
        }
    }
}

#[derive(Debug)]
enum Rule {
    Fixed(i64, i64),
    Offset(String, i64, i64),
    Between(String, String),
}

fn parse_pair(s: &str) -> (i64, i64) {
    let (a, b) = s.split_once(',').expect("expected 'x,y'");
    let x = a.trim().parse().expect("bad x number");
    let y = b.trim().parse().expect("bad y number");
    (x, y)
}

fn parse_line(line: &str) -> (String, Rule) {
    let (name, rest) = line.split_once(" is ").expect("line has no ' is '");
    let name = name.trim().to_string();

    let rule = if let Some(coords) = rest.strip_prefix("at ") {
        let (x, y) = parse_pair(coords);
        Rule::Fixed(x, y)
    } else if let Some(pair) = rest.strip_prefix("between ") {
        let (a, b) = pair.split_once(" and ").expect("bad 'between' line");
        Rule::Between(a.trim().to_string(), b.trim().to_string())
    } else if let Some((offset, from)) = rest.split_once(" from ") {
        let (dx, dy) = parse_pair(offset);
        Rule::Offset(from.trim().to_string(), dx, dy)
    } else {
        panic!("unknown instruction: {line}");
    };

    (name, rule)
}

#[derive(Debug, Clone)]
struct Row {
    coef: BTreeMap<usize, Frac>,
    x: Frac,
    y: Frac,
}

fn add_coef(coef: &mut BTreeMap<usize, Frac>, col: usize, v: Frac) {
    let new = *coef.get(&col).unwrap_or(&Frac::int(0)) + v;
    if new.is_zero() {
        coef.remove(&col);
    } else {
        coef.insert(col, new);
    }
}

fn subtract_scaled(target: &mut Row, src: &Row, f: Frac) {
    for (&col, &v) in &src.coef {
        add_coef(&mut target.coef, col, -(f * v));
    }
    target.x = target.x - f * src.x;
    target.y = target.y - f * src.y;
}

struct Solver {
    ids: HashMap<String, usize>,
    rows: Vec<Row>,
    pivot_of: HashMap<usize, usize>,
}

impl Solver {
    fn new() -> Solver {
        Solver {
            ids: HashMap::new(),
            rows: Vec::new(),
            pivot_of: HashMap::new(),
        }
    }

    fn id(&mut self, name: &str) -> usize {
        let next = self.ids.len();
        *self.ids.entry(name.to_string()).or_insert(next)
    }

    fn add(&mut self, name: &str, rule: &Rule) {
        let p = self.id(name);
        let mut row = Row {
            coef: BTreeMap::new(),
            x: Frac::int(0),
            y: Frac::int(0),
        };

        match rule {
            Rule::Fixed(x, y) => {
                add_coef(&mut row.coef, p, Frac::int(1));
                row.x = Frac::int(*x);
                row.y = Frac::int(*y);
            }
            Rule::Offset(from, dx, dy) => {
                let q = self.id(from);
                add_coef(&mut row.coef, p, Frac::int(1));
                add_coef(&mut row.coef, q, Frac::int(-1));
                row.x = Frac::int(*dx);
                row.y = Frac::int(*dy);
            }
            Rule::Between(a, b) => {
                let a = self.id(a);
                let b = self.id(b);
                add_coef(&mut row.coef, p, Frac::int(2));
                add_coef(&mut row.coef, a, Frac::int(-1));
                add_coef(&mut row.coef, b, Frac::int(-1));
            }
        }

        self.insert(row, name);
    }

    fn insert(&mut self, mut row: Row, name: &str) {
        while let Some((&col, &f)) = row.coef.iter().find(|(c, _)| self.pivot_of.contains_key(c)) {
            let src = self.rows[self.pivot_of[&col]].clone();
            subtract_scaled(&mut row, &src, f);
        }

        let Some((&col, &lead)) = row.coef.iter().next() else {
            if !row.x.is_zero() || !row.y.is_zero() {
                panic!("instruction for {name} contradicts the others");
            }
            return;
        };

        for v in row.coef.values_mut() {
            *v = *v / lead;
        }
        row.x = row.x / lead;
        row.y = row.y / lead;

        for other in self.rows.iter_mut() {
            if let Some(&g) = other.coef.get(&col) {
                subtract_scaled(other, &row, g);
            }
        }

        self.pivot_of.insert(col, self.rows.len());
        self.rows.push(row);
    }

    fn position(&self, name: &str) -> Option<(Frac, Frac)> {
        let col = *self.ids.get(name)?;
        let row = &self.rows[*self.pivot_of.get(&col)?];
        if row.coef.len() == 1 {
            Some((row.x, row.y))
        } else {
            None
        }
    }
}

fn main() {
    let file = File::open("src/input.txt")
        .expect("Cannot open the file make sure it is in the right directory");
    let reader = BufReader::new(file);

    let mut solver = Solver::new();

    for line in reader.lines() {
        let line = line.expect("Failed to read line");
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let (name, rule) = parse_line(line);
        solver.add(&name, &rule);
    }

    for target in ["SHOVEL", "X"] {
        match solver.position(target) {
            Some((x, y)) => println!("{target}: {x},{y}"),
            None => println!("{target}: can't be pinned down from these instructions"),
        }
    }
}
