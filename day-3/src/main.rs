use std::fs::File;
use std::io::{BufRead, BufReader};
fn part1() {
    let file = File::open("src/input.txt")
        .expect("Cannot open the file make sure it is in the right directory");
    let reader = BufReader::new(file);
    let mut grid: Vec<String> = Vec::new();
    let mut index_matrix: Vec<Vec<i32>> = Vec::new();
    for line in reader.lines() {
        let line = line.expect("Failed to read line");
        let mut row_indices = Vec::new();

        for (i, c) in line.chars().enumerate() {
            if c == '#' {
                row_indices.push(i as i32);
            }
        }

        index_matrix.push(row_indices);
        grid.push(line);
    }
    let mut result = 0;
    for (i, row) in index_matrix.iter().enumerate() {
        for j in 0..row.len() {
            for k in j + 1..row.len() {
                let diff = (row[k] - row[j]) as usize;
                if i + diff < index_matrix.len() {
                    let row_in_bytes = grid[i + diff].as_bytes();

                    if row_in_bytes[row[j] as usize] == b'#'
                        && row_in_bytes[row[k] as usize] == b'#'
                    {
                        result += 1;
                    }
                }
            }
        }
    }

    println!("{}", result);
}

fn part2() {
    let file = File::open("src/input.txt")
        .expect("Cannot open the file make sure it is in the right directory");
    let reader = BufReader::new(file);

    let mut grid: Vec<Vec<u8>> = Vec::new();
    let mut trees: Vec<Vec<usize>> = Vec::new();

    for line in reader.lines() {
        let line = line.expect("Failed to read line");
        if line.is_empty() {
            continue;
        }
        let bytes = line.into_bytes();
        let mut cols = Vec::new();
        for (i, &ch) in bytes.iter().enumerate() {
            if ch == b'#' {
                cols.push(i);
            }
        }
        trees.push(cols);
        grid.push(bytes);
    }

    let rows = grid.len();
    let mut result: u64 = 0;

    for r in 0..rows {
        for &c in &trees[r] {
            for r2 in r..rows {
                let a = r2 - r;
                if a > c {
                    break;
                }
                for &c2 in &trees[r2] {
                    if c2 <= c {
                        continue;
                    }
                    let b = c2 - c;
                    if r2 + b >= rows {
                        break;
                    }
                    if grid[r2 + b][c2 - a] == b'#' && grid[r + b][c - a] == b'#' {
                        result += 1;
                    }
                }
            }
        }
    }

    println!("{}", result);
}

fn main() {
    part1();
    part2();
}
