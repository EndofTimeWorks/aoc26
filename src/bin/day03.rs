use std::collections::HashSet;

use aoc26::*;

fn problem1(input: &str) -> i64 {
    let mut output = 0;
    let size = input.lines().count() as i64;
    let trees: HashSet<Pos> = grid(input).into_iter().filter(|&(_, ch)| ch == '#').map(|(p, _)| p).collect();

    // Step 1: take every tree as the top left corner and try each side length.
    // Squares are axis aligned, tilted ones don't match the examples
    for &Pos(r, c) in &trees {
        for s in 1..size - r.max(c) {
            if trees.contains(&Pos(r, c + s)) && trees.contains(&Pos(r + s, c)) && trees.contains(&Pos(r + s, c + s)) {
                output += 1;
            }
        }
    }

    output
}

fn problem2(input: &str) -> i64 {
    let mut output = 0;
    let trees: HashSet<Pos> = grid(input).into_iter().filter(|&(_, ch)| ch == '#').map(|(p, _)| p).collect();

    // Step 1: treat every ordered pair of trees as one edge and turn it a quarter
    // to find the other two corners. A square has four edges that point the same
    // way round, so each one gets counted four times
    for &a in &trees {
        for &b in &trees {
            if a == b {
                continue;
            }
            let d = b - a;
            let side = Pos(-d.1, d.0);
            if trees.contains(&(a + side)) && trees.contains(&(b + side)) {
                output += 1;
            }
        }
    }

    output / 4
}

fn main() {
    let input = input(3);
    println!("{}", problem1(&input));
    println!("{}", problem2(&input));
}
