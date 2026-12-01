use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() {
    let file = File::open("src/input.txt")
        .expect("Cannot open the file make sure it is in the right directory");
    let reader = BufReader::new(file);
    let mut map = HashMap::new();
    for line in reader.lines() {
        let line = line.expect("Failed to read line");
        let value: i32 = line
            .trim()
            .parse()
            .expect("Couldn't Parse the String make sure it contains integers only");
        let reference = map.entry(value).or_insert(0);
        *reference += 1;
    }

    let (mut val1, mut val2, mut val3) = (0, 0, 0);
    let (mut freq1, mut freq2, mut freq3) = (i32::MAX, i32::MAX, i32::MAX);

    for (key, value) in map.iter() {
        if *value < freq1 {
            freq3 = freq2;
            freq2 = freq1;
            freq1 = *value;
            val3 = val2;
            val2 = val1;
            val1 = *key;
        } else if *value < freq2 {
            freq3 = freq2;
            freq2 = *value;
            val3 = val2;
            val2 = *key;
        } else if *value < freq3 {
            freq3 = *value;
            val3 = *key
        }
    }

    println!("Result {}", val1 * val2 * val3);
}
