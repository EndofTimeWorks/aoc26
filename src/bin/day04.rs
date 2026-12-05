use aoc26::*;

fn period(line: &str) -> i64 {
    // Step 1: the printer repeats its instructions, so a period p works when every
    // position with the same index mod p agrees on its color. ? matches anything
    let b = line.as_bytes();
    (1..=b.len())
        .find(|&p| {
            (0..p).all(|r| {
                let mut known = b.iter().skip(r).step_by(p).filter(|&&c| c != b'?');
                match known.next() {
                    Some(first) => known.all(|c| c == first),
                    None => true,
                }
            })
        })
        .unwrap_or(1) as i64
}

fn problem1(input: &str) -> i64 {
    // Step 2: add up the shortest instruction list for each barcode
    input.lines().map(|l| period(l.trim())).sum()
}

fn problem2(input: &str) -> i64 {
    // Step 1: the newlines were noise, so the whole input is one long barcode
    period(&input.lines().map(str::trim).collect::<String>())
}

fn main() {
    let input = input(4);
    println!("{}", problem1(&input));
    println!("{}", problem2(&input));
}

