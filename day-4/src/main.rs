use std::fs::File;
use std::io::{BufRead, BufReader};
fn part1() {
    let file = File::open("src/input.txt")
        .expect("Cannot open the file make sure it is in the right directory");
    let reader = BufReader::new(file);
    let mut result = 0;
    for line in reader.lines() {
        let line = line.expect("Failed to read line");
        let len = line.len();
        let chars: Vec<char> = line.chars().collect();

        for k in 1..len + 1 {
            let mut is_valid_size = true;
            for i in 0..k {
                let mut count = 1;
                let mut first_encounter = chars[i];
                while i + count * k < len {
                    if first_encounter == '?' && chars[i + count * k] != '?' {
                        first_encounter = chars[i + count * k];
                    } else if first_encounter != '?'
                        && chars[i + count * k] != '?'
                        && first_encounter != chars[i + count * k]
                    {
                        is_valid_size = false;
                    }
                    count += 1;
                }
            }

            if is_valid_size {
                result += k;
                break;
            }
        }
    }
    println!("{}", result);
}

fn part2() {
    let file = File::open("src/input.txt")
        .expect("Cannot open the file make sure it is in the right directory");
    let reader = BufReader::new(file);
    let mut result = 0;
    let mut s = String::from("");
    for line in reader.lines() {
        let line = line.expect("Failed to read line");
        s.push_str(&line);
    }
    let len = s.len();
    let chars: Vec<char> = s.chars().collect();

    for k in 1..len + 1 {
        let mut is_valid_size = true;
        for i in 0..k {
            let mut count = 1;
            let mut first_encounter = chars[i];
            while i + count * k < len {
                if first_encounter == '?' && chars[i + count * k] != '?' {
                    first_encounter = chars[i + count * k];
                } else if first_encounter != '?'
                    && chars[i + count * k] != '?'
                    && first_encounter != chars[i + count * k]
                {
                    is_valid_size = false;
                }
                count += 1;
            }
        }

        if is_valid_size {
            result += k;
            break;
        }
    }
    println!("{}", result);
}
fn main() {
    part1();
    part2();
}
