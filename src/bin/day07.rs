use std::collections::HashMap;

use aoc26::*;

fn problem1(input: &str) -> String {
    // Step 1: keep sweeping the instructions, filling in any location whose
    // dependencies are already known, until a full sweep adds nothing. Halves can
    // land on .5 so coordinates are floats, they stay exact at this size
    let lines: Vec<Vec<&str>> = input.lines().map(|l| l.split_whitespace().collect()).collect();
    let mut at: HashMap<&str, (f64, f64)> = HashMap::new();
    loop {
        let before = at.len();
        for w in &lines {
            let name = w[0];
            if at.contains_key(name) {
                continue;
            }
            let found = match w[2] {
                // X is at 123,456
                "at" => {
                    let n = ints(w[3]);
                    Some((n[0] as f64, n[1] as f64))
                }
                // Z is between X and Y
                "between" => match (at.get(w[3]), at.get(w[5])) {
                    (Some(a), Some(b)) => Some(((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0)),
                    _ => None,
                },
                // Y is -2,+8 from X
                _ => at.get(w[4]).map(|a| {
                    let n = ints(w[2]);
                    (a.0 + n[0] as f64, a.1 + n[1] as f64)
                }),
            };
            if let Some(p) = found {
                at.insert(name, p);
            }
        }
        if at.len() == before {
            break;
        }
    }

    // Step 2: the shovel
    let (x, y) = at["SHOVEL"];
    format!("{x},{y}")
}

/// column number for a name, handing out new ones in order of first appearance
fn id<'a>(index: &mut HashMap<&'a str, usize>, name: &'a str) -> usize {
    let next = index.len();
    *index.entry(name).or_insert(next)
}

fn problem2(input: &str) -> String {
    // Step 1: a name can show up on several lines, so each line is really an
    // equation about its names rather than a definition. Every kind is a sum of
    // names that equals something:
    //   X is at a,b          ->   X                = (a, b)
    //   Y is +a,+b from X    ->   Y - X            = (a, b)
    //   Z is between X and Y ->   2Z - X - Y       = (0, 0)
    // Columns are one per name, then two for the x and y right hand sides
    let mut index: HashMap<&str, usize> = HashMap::new();
    let mut eqs: Vec<Vec<(usize, f64)>> = Vec::new();
    let mut rhs: Vec<[f64; 2]> = Vec::new();
    for line in input.lines() {
        let w: Vec<&str> = line.split_whitespace().collect();
        let (terms, r) = match w[2] {
            "at" => {
                let n = ints(w[3]);
                (vec![(id(&mut index, w[0]), 1.0)], [n[0] as f64, n[1] as f64])
            }
            "between" => (vec![(id(&mut index, w[0]), 2.0), (id(&mut index, w[3]), -1.0), (id(&mut index, w[5]), -1.0)], [0.0, 0.0]),
            _ => {
                let n = ints(w[2]);
                (vec![(id(&mut index, w[0]), 1.0), (id(&mut index, w[4]), -1.0)], [n[0] as f64, n[1] as f64])
            }
        };
        eqs.push(terms);
        rhs.push(r);
    }

    // Step 2: build the matrix. An equation can name the same location twice,
    // so coefficients add up rather than overwrite
    let (rows, cols) = (eqs.len(), index.len());
    let mut m = vec![vec![0.0f64; cols + 2]; rows];
    for (i, terms) in eqs.iter().enumerate() {
        for &(c, k) in terms {
            m[i][c] += k;
        }
        m[i][cols] = rhs[i][0];
        m[i][cols + 1] = rhs[i][1];
    }

    // Step 3: gauss-jordan. For each column pick the row with the biggest entry as
    // the pivot, scale it to 1 and wipe that column from every other row. Columns
    // with nothing left to pivot on are free: the lines don't pin those locations
    let mut pivot_of_col = vec![None; cols];
    let mut r = 0;
    for c in 0..cols {
        let Some(best) = (r..rows).max_by(|&a, &b| m[a][c].abs().total_cmp(&m[b][c].abs())) else { break };
        if m[best][c].abs() < 1e-9 {
            continue;
        }
        m.swap(r, best);
        let k = m[r][c];
        for v in m[r].iter_mut() {
            *v /= k;
        }
        for i in 0..rows {
            if i != r && m[i][c].abs() > 1e-12 {
                let f = m[i][c];
                for j in 0..cols + 2 {
                    m[i][j] -= f * m[r][j];
                }
            }
        }
        pivot_of_col[c] = Some(r);
        r += 1;
    }

    // Step 4: X is known for certain only if its row has no free columns left in
    // it, meaning every other location in that row was already pinned down
    let x = index["X"];
    let row = pivot_of_col[x].expect("X has no equation at all");
    for c in 0..cols {
        if c != x && m[row][c].abs() > 1e-9 {
            panic!("X still depends on a location the lines never pin down");
        }
    }
    let (px, py) = (m[row][cols], m[row][cols + 1]);

    // Step 5: the answer should be whole numbers, so a stray fraction means the
    // elimination went wrong
    assert!((px - px.round()).abs() < 1e-6 && (py - py.round()).abs() < 1e-6, "not whole: {px},{py}");
    format!("{},{}", px.round(), py.round())
}

fn main() {
    let input = input(7);
    println!("{}", problem1(&input));
    println!("{}", problem2(&input));
}
