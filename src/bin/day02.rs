use std::collections::BTreeMap;

use aoc26::*;

const COLORS: &str = "roygbv";

fn index(c: char) -> i64 {
    COLORS.find(c).unwrap() as i64
}

fn problem1(input: &str) -> i64 {
    // Step 1: the waypoints repeat every 6, so a move is the gap to the next
    // matching color, and landing on the same color again is a full 6
    let mut pos = 0;
    let mut output = 0;
    for c in input.trim().chars() {
        let target = index(c);
        let d = (target - pos).rem_euclid(6);
        output += if d == 0 { 6 } else { d };
        pos = target;
    }
    output
}

fn problem2(input: &str) -> i64 {
    // Step 1: only the counts matter, the order gets rearranged anyway
    let mut left: BTreeMap<i64, u32> = BTreeMap::new();
    for c in input.trim().chars() {
        *left.entry(index(c)).or_default() += 1;
    }

    // Step 2: always take the color that moves the robot furthest. Every color
    // gives a different distance so there are never ties
    let mut pos = 0;
    let mut output = 0;
    while !left.is_empty() {
        let (dist, target) = left
            .keys()
            .map(|&t| (match (t - pos).rem_euclid(6) { 0 => 6, d => d }, t))
            .max()
            .unwrap();
        output += dist;
        pos = target;
        let n = left.get_mut(&target).unwrap();
        *n -= 1;
        if *n == 0 {
            left.remove(&target);
        }
    }
    output
}

fn main() {
    let input = input(2);
    println!("{}", problem1(&input));
    println!("{}", problem2(&input));
}
