use std::collections::HashMap;
use std::fs;

fn main() {
    let colors = ['r', 'o', 'y', 'g', 'b', 'v'];
    let content = fs::read_to_string("src/input.txt").expect("Invalid File Path");

    let mut freq: HashMap<char, i64> = HashMap::new();
    for c in content.trim().chars() {
        *freq.entry(c).or_insert(0) += 1;
    }

    let mut pos: usize = 0;
    let mut i: usize = 0;
    let mut result: i64 = 0;

    for _ in 0..6 {
        let count = *freq.get(&colors[i]).unwrap_or(&0);
        if count > 0 {
            let mut gap = (i + 6 - pos) % 6;
            if gap == 0 {
                gap = 6;
            }
            result += gap as i64 + 6 * (count - 1);
            pos = i;
        }
        i = (i + 5) % 6;
    }

    println!("{}", result);
}
