use aoc26::*;

// a shape is the set of directions it connects to: up 1, right 2, down 4, left 8
const UP: u8 = 1;
const RIGHT: u8 = 2;
const DOWN: u8 = 4;
const LEFT: u8 = 8;
/// up, right, down, left: bit, row step, col step. The opposite way is two along
const DIRS: [(u8, i64, i64); 4] = [(UP, -1, 0), (RIGHT, 0, 1), (DOWN, 1, 0), (LEFT, 0, -1)];

/// | - F 7 L J with their print times
const SHAPES: [(char, u8, i64); 6] = [
    ('|', UP | DOWN, 2),
    ('-', LEFT | RIGHT, 3),
    ('F', DOWN | RIGHT, 5),
    ('7', DOWN | LEFT, 7),
    ('L', UP | RIGHT, 11),
    ('J', UP | LEFT, 13),
];

struct Board {
    h: i64,
    w: i64,
    wall: Vec<bool>,
    /// for each direction, which shapes (as bits) connect that way
    has: [u8; 4],
}

impl Board {
    fn at(&self, r: i64, c: i64) -> Option<usize> {
        (r >= 0 && c >= 0 && r < self.h && c < self.w).then(|| (r * self.w + c) as usize)
    }
}

/// every tile starts with the set of shapes it could still be, one bit per shape in
/// SHAPES. A known trace has one, a damaged one has all six, an obstruction has none
fn parse(input: &str) -> (Board, Vec<u8>) {
    let rows: Vec<Vec<char>> = input.lines().map(|l| l.chars().collect()).collect();
    let (h, w) = (rows.len() as i64, rows[0].len() as i64);
    let mut has = [0u8; 4];
    for (k, &(d, _, _)) in DIRS.iter().enumerate() {
        for (i, s) in SHAPES.iter().enumerate() {
            if s.1 & d != 0 {
                has[k] |= 1 << i;
            }
        }
    }
    let mut wall = Vec::new();
    let mut can = Vec::new();
    for ch in rows.iter().flatten() {
        wall.push(*ch == '#');
        can.push(match ch {
            '#' => 0,
            '.' => 0b111111,
            _ => 1 << SHAPES.iter().position(|s| s.0 == *ch).unwrap(),
        });
    }
    (Board { h, w, wall, has }, can)
}

/// drop any shape that can't work, over and over until nothing changes. A
/// connection needs the tile on the other side to be able to connect back. And a
/// direction a shape leaves out is no good if the tile there has to connect to us.
/// false if some tile ran out of shapes
fn propagate(b: &Board, can: &mut [u8]) -> bool {
    loop {
        let mut changed = false;
        for r in 0..b.h {
            for c in 0..b.w {
                let i = (r * b.w + c) as usize;
                if b.wall[i] {
                    continue;
                }
                let old = can[i];
                let mut new = 0;
                for s in 0..6 {
                    if old & (1 << s) == 0 {
                        continue;
                    }
                    let shape = SHAPES[s].1;
                    let ok = DIRS.iter().enumerate().all(|(k, &(d, dr, dc))| {
                        let back = b.has[(k + 2) % 4];
                        match b.at(r + dr, c + dc).filter(|&n| !b.wall[n]) {
                            None => shape & d == 0,
                            Some(n) if shape & d != 0 => can[n] & back != 0,
                            Some(n) => !(can[n] != 0 && can[n] & !back == 0),
                        }
                    });
                    if ok {
                        new |= 1 << s;
                    }
                }
                if new == 0 {
                    return false;
                }
                if new != old {
                    can[i] = new;
                    changed = true;
                }
            }
        }
        if !changed {
            return true;
        }
    }
}

/// total print time of every tile that is down to one shape.
/// Position factor is 1 + row + 1000 * col
fn print_time(b: &Board, can: &[u8]) -> i64 {
    let mut total = 0;
    for r in 0..b.h {
        for c in 0..b.w {
            let m = can[(r * b.w + c) as usize];
            if m.count_ones() == 1 {
                total += SHAPES[m.trailing_zeros() as usize].2 * (1 + r + 1000 * c);
            }
        }
    }
    total
}

fn problem1(input: &str) -> i64 {
    // Step 1: prune until nothing changes, then count what is left
    let (b, mut can) = parse(input);
    propagate(&b, &mut can);
    print_time(&b, &can)
}

/// true if the tiles that are already settled close a loop that leaves other tiles out
fn closes_early(b: &Board, can: &[u8], tiles: usize) -> bool {
    let mut seen = vec![false; can.len()];
    for start in 0..can.len() {
        if seen[start] || can[start].count_ones() != 1 {
            continue;
        }
        // walk along the settled tiles from here. Back at the start means a loop
        let (mut prev, mut cur, mut len) = (start, start, 0);
        loop {
            seen[cur] = true;
            len += 1;
            let shape = SHAPES[can[cur].trailing_zeros() as usize].1;
            // the way on is whichever connection doesn't lead back where we came from
            let next = DIRS
                .iter()
                .filter(|&&(d, _, _)| shape & d != 0)
                .map(|&(_, dr, dc)| b.at(cur as i64 / b.w + dr, cur as i64 % b.w + dc).unwrap())
                .find(|&n| n != prev || cur == start && len == 1);
            let Some(next) = next else { break };
            // starting out, go the first way
            prev = cur;
            cur = next;
            if cur == start {
                if len != tiles {
                    return true;
                }
                break;
            }
            if can[cur].count_ones() != 1 || seen[cur] {
                break;
            }
        }
    }
    false
}

fn search(b: &Board, mut can: Vec<u8>, tiles: usize, found: &mut Vec<Vec<u8>>) {
    if found.len() > 1 || !propagate(b, &mut can) || closes_early(b, &can, tiles) {
        return;
    }
    // pick an undecided tile, fewest options first
    let Some(i) = (0..can.len()).filter(|&i| can[i].count_ones() > 1).min_by_key(|&i| can[i].count_ones()) else {
        found.push(can);
        return;
    };
    for s in 0..6 {
        if can[i] & (1 << s) != 0 {
            let mut next = can.clone();
            next[i] = 1 << s;
            search(b, next, tiles, found);
        }
    }
}

fn problem2(input: &str) -> i64 {
    // Step 1: every tile has to be a trace, all in one loop. Prune as before, then
    // try each shape for a tile that is still undecided, prune again, and back out if
    // a tile runs out of shapes or a loop closes before it has visited every tile
    let (b, can) = parse(input);
    let tiles = b.wall.iter().filter(|&&w| !w).count();
    let mut found = Vec::new();
    search(&b, can, tiles, &mut found);

    // Step 2: there should be exactly one way
    assert_eq!(found.len(), 1, "expected one loop, got {}", found.len());
    print_time(&b, &found[0])
}

fn main() {
    let input = input(9);
    println!("{}", problem1(&input));
    // the search goes deep, so give it room
    let solve = std::thread::Builder::new().stack_size(512 << 20).spawn(move || problem2(&input)).unwrap();
    println!("{}", solve.join().unwrap());
}
