fn part1() {
    let password_start = 1514;
    let password_length = 16;
    let mut seed = String::from("bdmwrvhq");
    let mut n = 1;
    while seed.len() < password_start + password_length {
        let sub_offset: String = seed.chars().skip(n - 1).take(n).collect();
        let reversed: String = sub_offset.chars().rev().collect();
        seed.push_str(&reversed);
        n += 1;
    }
    let result: String = seed
        .chars()
        .skip(password_start - 1)
        .take(password_length)
        .collect();
    println!("Part1 : {result}");
}

fn part2() {
    let seed = "bdmwrvhq".as_bytes();
    let password_start: u64 = 100000000000000 + 1514;
    let password_length: u64 = 16;
    let mut result = String::new();

    for pos in password_start..password_start + password_length {
        let mut p = pos;
        while p > seed.len() as u64 {
            let mut n: u64 = 1;
            let mut len = seed.len() as u64;
            while len + n < p {
                len += n;
                n += 1;
            }
            let i = p - len - 1;
            p = 2 * n - 1 - i;
        }
        result.push(seed[(p - 1) as usize] as char);
    }
    println!("Part2 : {result}");
}

fn main() {
    part1();
    part2();
}
