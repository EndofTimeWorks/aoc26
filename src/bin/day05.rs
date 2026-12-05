use aoc26::*;

use std::collections::HashSet;

/// push one button on the screen value. numbers get big so u128
fn press(button: &str, v: u128) -> u128 {
    let b = button.trim_matches(['[', ']']);
    if let Some(a) = b.strip_prefix('*') {
        v * a.parse::<u128>().unwrap()
    } else if let Some(a) = b.strip_prefix('/') {
        v / a.parse::<u128>().unwrap()
    } else if let Some((a, to)) = b.split_once("->") {
        v.to_string().replace(a, to).parse().unwrap()
    } else if b == "oct" {
        format!("{v:o}").parse().unwrap()
    } else if b == "bksp" {
        v / 10
    } else if v == 0 {
        b.parse().unwrap()
    } else {
        format!("{v}{b}").parse().unwrap()
    }
}

fn problem1(input: &str) -> i64 {
    // Step 1: grow the set of reachable values one press at a time, three rounds.
    // Everything reachable in fewer presses stays in the set, so "at most" is free
    let buttons: Vec<&str> = input.split_whitespace().collect();
    let mut seen: HashSet<u128> = HashSet::from([0]);
    let mut frontier = vec![0u128];
    for _ in 0..3 {
        let mut next = Vec::new();
        for &v in &frontier {
            for b in &buttons {
                let n = press(b, v);
                if seen.insert(n) {
                    next.push(n);
                }
            }
        }
        frontier = next;
    }

    // Step 2: each distinct value counts once
    seen.iter().sum::<u128>() as i64
}

fn problem2(input: &str) -> i64 {
    // Step 1: same search with no press limit. The screen only holds four digits
    // and a button that would overflow does nothing, so there are at most 10000
    // values and the search ends once nothing new turns up
    let buttons: Vec<&str> = input.split_whitespace().collect();
    let mut seen: HashSet<u128> = HashSet::from([0]);
    let mut frontier = vec![0u128];
    while !frontier.is_empty() {
        let mut next = Vec::new();
        for &v in &frontier {
            for b in &buttons {
                let n = press(b, v);
                if n < 10_000 && seen.insert(n) {
                    next.push(n);
                }
            }
        }
        frontier = next;
    }

    // Step 2: each distinct value counts once
    seen.iter().sum::<u128>() as i64
}

fn main() {
    let input = input(5);
    println!("{}", problem1(&input));
    println!("{}", problem2(&input));
}

