use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() {
    let file = File::open("src/input.txt")
        .expect("Cannot open the file make sure it is in the right directory");
    let reader = BufReader::new(file);
    let mut acc = 2026;
    for line in reader.lines() {
        let line = line.expect("Failed to read the line");
        let tokens: Vec<&str> = line.split_whitespace().collect();
        match tokens.as_slice() {
            ["acc", "=", "acc", "+", n] => {
                acc += n.parse::<i64>().unwrap();
            }
            ["acc", "=", n, "-", "acc"] => {
                acc = n.parse::<i64>().unwrap() - acc;
            }
            ["acc", "=", "acc", "+", n, "if", "acc", "<", limit] => {
                if acc < limit.parse().unwrap() {
                    acc += n.parse::<i64>().unwrap();
                }
            }
            ["acc", "=", "acc", "+", n, "if", "acc", ">", limit] => {
                if acc > limit.parse().unwrap() {
                    acc += n.parse::<i64>().unwrap();
                }
            }
            ["acc", "=", n, "-", "acc", "if", "acc", "<", limit] => {
                if acc < limit.parse().unwrap() {
                    acc = n.parse::<i64>().unwrap() - acc;
                }
            }
            ["acc", "=", n, "-", "acc", "if", "acc", ">", limit] => {
                if acc > limit.parse().unwrap() {
                    acc = n.parse::<i64>().unwrap() - acc;
                }
            }
            _ => panic!("Unknown pattern: {line}"),
        }
    }
    println!("Part 1 : {acc}");
    println!("Part 2 : {}", part2(2026));
}

fn part2(target: i64) -> i64 {
    let file = File::open("src/input.txt")
        .expect("Cannot open the file make sure it is in the right directory");
    let lines: Vec<String> = BufReader::new(file)
        .lines()
        .map(|l| l.expect("Failed to read the line"))
        .collect();

    let mut ranges = vec![(target, target)];

    for line in lines.iter().rev() {
        let tokens: Vec<&str> = line.split_whitespace().collect();
        let (is_add, n, cond): (bool, i64, Option<(&str, i64)>) = match tokens.as_slice() {
            ["acc", "=", "acc", "+", n] => (true, n.parse().unwrap(), None),
            ["acc", "=", n, "-", "acc"] => (false, n.parse().unwrap(), None),
            ["acc", "=", "acc", "+", n, "if", "acc", op, limit] => (
                true,
                n.parse().unwrap(),
                Some((*op, limit.parse().unwrap())),
            ),
            ["acc", "=", n, "-", "acc", "if", "acc", op, limit] => (
                false,
                n.parse().unwrap(),
                Some((*op, limit.parse().unwrap())),
            ),
            _ => panic!("Unknown pattern: {line}"),
        };

        let (run, skip) = match cond {
            None => ((i64::MIN, i64::MAX), None),
            Some(("<", y)) => ((i64::MIN, y - 1), Some((y, i64::MAX))),
            Some((">", y)) => ((y + 1, i64::MAX), Some((i64::MIN, y))),
            _ => panic!("Unknown condition: {line}"),
        };

        let mut prev = Vec::new();
        for &(lo, hi) in &ranges {
            let undone = if is_add {
                (lo - n, hi - n)
            } else {
                (n - hi, n - lo)
            };
            if let Some(r) = intersect(undone, run) {
                prev.push(r);
            }
            if let Some(s) = skip {
                if let Some(r) = intersect((lo, hi), s) {
                    prev.push(r);
                }
            }
        }
        ranges = merge(prev);
    }

    ranges.iter().map(|(lo, hi)| hi - lo + 1).sum()
}

fn intersect(a: (i64, i64), b: (i64, i64)) -> Option<(i64, i64)> {
    let lo = a.0.max(b.0);
    let hi = a.1.min(b.1);
    (lo <= hi).then_some((lo, hi))
}

fn merge(mut v: Vec<(i64, i64)>) -> Vec<(i64, i64)> {
    v.sort();
    let mut out: Vec<(i64, i64)> = Vec::new();
    for r in v {
        match out.last_mut() {
            Some(last) if r.0 <= last.1.saturating_add(1) => last.1 = last.1.max(r.1),
            _ => out.push(r),
        }
    }
    out
}
