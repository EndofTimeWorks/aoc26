use std::collections::HashMap;

use aoc26::*;

type Wires = HashMap<i64, Vec<i64>>;

fn wires(input: &str) -> Wires {
    // Step 1: read the wires both ways round, since 1-2 means 2-1 too
    let mut adj: Wires = HashMap::new();
    for line in input.lines() {
        let (id, rest) = line.split_once('-').unwrap();
        let id: i64 = id.parse().unwrap();
        for to in ints(rest) {
            adj.entry(id).or_default().push(to);
            adj.entry(to).or_default().push(id);
        }
    }
    adj
}

/// distance from each of three corners: the first, and the two next to it
fn corner_distances(adj: &Wires) -> (u64, [HashMap<i64, u64>; 3]) {
    // Only the four corners touch just two wires. Distance along the wires from
    // a corner is row + col, and the two corners next to it are a grid width
    // minus one away
    let corners: Vec<i64> = adj.iter().filter(|(_, v)| v.len() == 2).map(|(&k, _)| k).collect();
    let steps = |from: i64| bfs(from, |n| adj[&n].clone());
    let a = steps(corners[0]);
    let width = corners.iter().map(|c| a[c]).filter(|&d| d > 0).min().unwrap();
    let near: Vec<i64> = corners.iter().copied().filter(|c| a[c] == width).collect();
    (width, [a, steps(near[0]), steps(near[1])])
}

fn problem1(input: &str) -> i64 {
    // Step 2: the middle sits the same distance from every corner, as far from each
    // as the grid is wide minus one. Row and col both need to be half way, and
    // being that far from three corners pins it to one light
    let adj = wires(input);
    let (width, [a, b, c]) = corner_distances(&adj);
    adj.keys().copied().find(|k| a[k] == width && b[k] == width && c[k] == width).unwrap()
}

fn problem2(input: &str) -> String {
    // Step 1: give every light a row and col. Distance from corner a is row + col
    // and from the next corner b is row + (width - col), so subtract to get col
    let adj = wires(input);
    let (width, [a, b, _]) = corner_distances(&adj);
    let grid_pos = |id: i64| {
        let col = (a[&id] as i64 - b[&id] as i64 + width as i64) / 2;
        Pos(a[&id] as i64 - col, col)
    };

    // Step 2: lights 1, 2 and 3 are where the manual says, which fixes the flip,
    // rotation and spacing. Writing each gap between them in grid steps as D and
    // on the screen as P, the grid-to-screen map is P * D^-1. Done with the
    // adjugate and a divide at the end so it stays in whole numbers
    let (g1, g2, g3) = (grid_pos(1), grid_pos(2), grid_pos(3));
    let (p1, p2, p3) = (Pos(47, 30), Pos(29, 59), Pos(56, 35));
    let (d2, d3) = (g2 - g1, g3 - g1);
    let (q2, q3) = (p2 - p1, p3 - p1);
    let det = d2.0 * d3.1 - d3.0 * d2.1;

    // Step 3: push light 2026 through the map
    let d = grid_pos(2026) - g1;
    // coefficients of d in terms of the two gaps
    let (s, t) = (d.0 * d3.1 - d3.0 * d.1, d2.0 * d.1 - d.0 * d2.1);
    let x = p1.0 * det + q2.0 * s + q3.0 * t;
    let y = p1.1 * det + q2.1 * s + q3.1 * t;
    assert!(x % det == 0 && y % det == 0, "not a whole number");
    format!("{},{}", x / det, y / det)
}

fn main() {
    let input = input(6);
    println!("{}", problem1(&input));
    println!("{}", problem2(&input));
}
