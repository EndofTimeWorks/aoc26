use std::collections::HashMap;

use aoc26::*;

fn counts(input: &str) -> Vec<(i64, usize)> {
    // Step 1: count how often each ID appears
    let mut c: HashMap<i64, usize> = HashMap::new();
    for line in input.lines() {
        *c.entry(line.trim().parse().unwrap()).or_default() += 1;
    }
    // most common first, ids break ties so the order is stable
    let mut v: Vec<_> = c.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    v
}

fn problem1(input: &str) -> i64 {
    // Step 2: multiply the three most common IDs
    counts(input).iter().take(3).map(|&(id, _)| id).product()
}

fn problem2(input: &str) -> i64 {
    // Step 2: multiply the three least common IDs
    counts(input).iter().rev().take(3).map(|&(id, _)| id).product()
}

fn main() {
    let input = input(1);
    println!("{}", problem1(&input));
    println!("{}", problem2(&input));
}
