use regex::Regex;
use std::collections::{HashSet, VecDeque};
use std::fs;

fn press(input: &str, value: i64) -> i64 {
    let mut result = 0;
    let re = Regex::new(r"\[(?:(?P<kw>oct|bksp)|(?P<op>[*/])?(?P<a>-?\d+)(?:->(?P<b>-?\d+))?)\]")
        .unwrap();

    for caps in re.captures_iter(input) {
        let kw = caps.name("kw").map(|m| m.as_str());
        let op = caps.name("op").map(|m| m.as_str());
        let a = caps.name("a").and_then(|m| m.as_str().parse::<i64>().ok());
        let b = caps.name("b").and_then(|m| m.as_str().parse::<i64>().ok());

        match (kw, op, a, b) {
            // Pattern: [oct]
            (Some("oct"), None, None, None) => {
                // Your [oct] operations here
                result = format!("{:o}", value)
                    .trim()
                    .parse()
                    .expect("Unable to parse string make sure its i64 only");
            }

            // Pattern: [bksp]
            (Some("bksp"), None, None, None) => {
                // Your [bksp] operations here
                result = value / 10;
            }

            // Pattern: [A]
            (None, None, Some(a), None) => {
                if value == 0 {
                    result = a;
                } else {
                    result = value * 10 + a;
                }
            }

            // Pattern: [*A]
            (None, Some("*"), Some(a), None) => {
                result = value * a;
            }

            // Pattern: [/A]
            (None, Some("/"), Some(a), None) => {
                result = value / a;
            }

            // Pattern: [A->B]
            (None, None, Some(a), Some(b)) => {
                result = value
                    .to_string()
                    .replace(&a.to_string(), &b.to_string())
                    .parse::<i64>()
                    .unwrap();
            }

            // Rejects invalid combinations (e.g., [*1->2]) or i64 overflow
            _ => {
                eprintln!("Invalid or out-of-range pattern: {}", &caps[0]);
            }
        }
    }

    result
}

fn bounded_press(input: &str, value: i64) -> i64 {
    let mut result = 0;
    let re = Regex::new(r"\[(?:(?P<kw>oct|bksp)|(?P<op>[*/])?(?P<a>-?\d+)(?:->(?P<b>-?\d+))?)\]")
        .unwrap();

    for caps in re.captures_iter(input) {
        let kw = caps.name("kw").map(|m| m.as_str());
        let op = caps.name("op").map(|m| m.as_str());
        let a = caps.name("a").and_then(|m| m.as_str().parse::<i64>().ok());
        let b = caps.name("b").and_then(|m| m.as_str().parse::<i64>().ok());

        match (kw, op, a, b) {
            // Pattern: [oct]
            (Some("oct"), None, None, None) => {
                // Your [oct] operations here
                result = format!("{:o}", value)
                    .trim()
                    .parse()
                    .expect("Unable to parse string make sure its i64 only");
            }

            // Pattern: [bksp]
            (Some("bksp"), None, None, None) => {
                // Your [bksp] operations here
                result = value / 10;
            }

            // Pattern: [A]
            (None, None, Some(a), None) => {
                if value == 0 {
                    result = a;
                } else {
                    result = value * 10 + a;
                }
            }

            // Pattern: [*A]
            (None, Some("*"), Some(a), None) => {
                result = value * a;
            }

            // Pattern: [/A]
            (None, Some("/"), Some(a), None) => {
                result = value / a;
            }

            // Pattern: [A->B]
            (None, None, Some(a), Some(b)) => {
                result = value
                    .to_string()
                    .replace(&a.to_string(), &b.to_string())
                    .parse::<i64>()
                    .unwrap();
            }

            // Rejects invalid combinations (e.g., [*1->2]) or i64 overflow
            _ => {
                eprintln!("Invalid or out-of-range pattern: {}", &caps[0]);
            }
        }
    }

    if result.to_string().len() > 4 {
        return value;
    }

    result
}

fn part1() {
    let content = fs::read_to_string("src/input.txt").expect("Invalid File Path");
    let instructions: Vec<&str> = content.split_whitespace().collect();
    let len = instructions.len();

    let mut set = HashSet::new();
    set.insert(0);

    for i in 0..len {
        let a = press(instructions[i], 0);
        set.insert(a);
        for j in 0..len {
            let b = press(instructions[j], a);
            set.insert(b);
            for k in 0..len {
                let c = press(instructions[k], b);
                set.insert(c);
            }
        }
    }

    let result: i64 = set.iter().sum();

    println!("{}", result);
}

fn part2() {
    let content = fs::read_to_string("src/input.txt").expect("Invalid File Path");
    let buttons: Vec<&str> = content.split_whitespace().collect();

    let mut seen: HashSet<i64> = HashSet::new();
    let mut queue: VecDeque<i64> = VecDeque::new();
    seen.insert(0);
    queue.push_back(0);

    while let Some(value) = queue.pop_front() {
        for &button in &buttons {
            let next = bounded_press(button, value);
            if seen.insert(next) {
                queue.push_back(next);
            }
        }
    }

    let result: i64 = seen.iter().sum();
    println!("{}", result);
}

fn main() {
    part1();
    part2();
}
