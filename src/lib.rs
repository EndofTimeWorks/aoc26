// helpers for aoc26. std only. ported from the python more_utils where it made sense.
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};
use std::cmp::Reverse;
use std::hash::Hash;
use std::ops::{Add, Mul, Neg, Sub};

/// (row, col). supports + - and * by a number, so pos + dir just works
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub struct Pos(pub i64, pub i64);

impl Add for Pos {
    type Output = Pos;
    fn add(self, o: Pos) -> Pos {
        Pos(self.0 + o.0, self.1 + o.1)
    }
}

impl Sub for Pos {
    type Output = Pos;
    fn sub(self, o: Pos) -> Pos {
        Pos(self.0 - o.0, self.1 - o.1)
    }
}

impl Neg for Pos {
    type Output = Pos;
    fn neg(self) -> Pos {
        Pos(-self.0, -self.1)
    }
}

impl Mul<i64> for Pos {
    type Output = Pos;
    fn mul(self, k: i64) -> Pos {
        Pos(self.0 * k, self.1 * k)
    }
}

/// raw text of data/input_NN.txt, trailing newline kept off
pub fn input(day: u32) -> String {
    let path = format!("{}/data/input_{day:02}.txt", env!("CARGO_MANIFEST_DIR"));
    let s = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    s.trim_end_matches(['\n', '\r']).to_string()
}

/// every integer in a string, negatives included
pub fn ints(s: &str) -> Vec<i64> {
    let b = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        let neg = b[i] == b'-' && i + 1 < b.len() && b[i + 1].is_ascii_digit();
        if b[i].is_ascii_digit() || neg {
            let start = i;
            i += 1;
            while i < b.len() && b[i].is_ascii_digit() {
                i += 1;
            }
            out.push(s[start..i].parse().unwrap());
        } else {
            i += 1;
        }
    }
    out
}

/// blank-line separated blocks
pub fn blocks(s: &str) -> Vec<&str> {
    s.split("\n\n").map(|b| b.trim_matches('\n')).collect()
}

/// grid as a map of (row, col) -> char
pub fn grid(s: &str) -> HashMap<Pos, char> {
    let mut g = HashMap::new();
    for (r, line) in s.lines().enumerate() {
        for (c, ch) in line.chars().enumerate() {
            g.insert(Pos(r as i64, c as i64), ch);
        }
    }
    g
}

pub fn find_all(g: &HashMap<Pos, char>, ch: char) -> Vec<Pos> {
    let mut v: Vec<Pos> = g.iter().filter(|&(_, &c)| c == ch).map(|(&p, _)| p).collect();
    v.sort();
    v
}

pub const CARDINAL: [Pos; 4] = [Pos(-1, 0), Pos(0, 1), Pos(1, 0), Pos(0, -1)]; // up right down left // up right down left
pub const DIAGONAL: [Pos; 8] = [Pos(-1, 0), Pos(-1, 1), Pos(0, 1), Pos(1, 1), Pos(1, 0), Pos(1, -1), Pos(0, -1), Pos(-1, -1)];

pub fn manhattan(a: Pos, b: Pos) -> i64 {
    (a.0 - b.0).abs() + (a.1 - b.1).abs()
}

pub fn neighbors(p: Pos, diag: bool) -> impl Iterator<Item = Pos> {
    let dirs: &'static [Pos] = if diag { &DIAGONAL } else { &CARDINAL };
    dirs.iter().map(move |&d| p + d)
}

pub fn turn_right(d: Pos) -> Pos {
    Pos(d.1, -d.0)
}

pub fn turn_left(d: Pos) -> Pos {
    Pos(-d.1, d.0)
}

/// bfs distance from start to every reachable node. next gives the neighbors
pub fn bfs<N, F, I>(start: N, mut next: F) -> HashMap<N, u64>
where
    N: Copy + Eq + Hash,
    F: FnMut(N) -> I,
    I: IntoIterator<Item = N>,
{
    let mut dist = HashMap::from([(start, 0)]);
    let mut q = VecDeque::from([start]);
    while let Some(n) = q.pop_front() {
        let d = dist[&n];
        for m in next(n) {
            if !dist.contains_key(&m) {
                dist.insert(m, d + 1);
                q.push_back(m);
            }
        }
    }
    dist
}

/// dijkstra from start. next gives (neighbor, cost). returns all shortest distances
pub fn dijkstra<N, F, I>(start: N, mut next: F) -> HashMap<N, u64>
where
    N: Copy + Eq + Hash + Ord,
    F: FnMut(N) -> I,
    I: IntoIterator<Item = (N, u64)>,
{
    let mut dist = HashMap::from([(start, 0)]);
    let mut heap = BinaryHeap::from([Reverse((0, start))]);
    while let Some(Reverse((d, n))) = heap.pop() {
        if d > dist[&n] {
            continue;
        }
        for (m, w) in next(n) {
            let nd = d + w;
            if dist.get(&m).is_none_or(|&old| nd < old) {
                dist.insert(m, nd);
                heap.push(Reverse((nd, m)));
            }
        }
    }
    dist
}

/// kahn's algorithm. edges are (before, after). None if there's a cycle
pub fn toposort<N: Copy + Eq + Hash + Ord>(edges: &[(N, N)]) -> Option<Vec<N>> {
    let mut indeg: HashMap<N, usize> = HashMap::new();
    let mut out: HashMap<N, Vec<N>> = HashMap::new();
    for &(a, b) in edges {
        indeg.entry(a).or_insert(0);
        *indeg.entry(b).or_insert(0) += 1;
        out.entry(a).or_default().push(b);
    }
    let mut ready: Vec<N> = indeg.iter().filter(|&(_, &d)| d == 0).map(|(&n, _)| n).collect();
    ready.sort_by(|a, b| b.cmp(a));
    let mut order = Vec::new();
    while let Some(n) = ready.pop() {
        order.push(n);
        for &m in out.get(&n).into_iter().flatten() {
            let d = indeg.get_mut(&m).unwrap();
            *d -= 1;
            if *d == 0 {
                ready.push(m);
                ready.sort_by(|a, b| b.cmp(a));
            }
        }
    }
    (order.len() == indeg.len()).then_some(order)
}

/// state after `steps` applications of step, detecting the cycle so huge counts are cheap
pub fn skip_ahead<S: Clone + Eq + Hash>(start: S, steps: u64, mut step: impl FnMut(&S) -> S) -> S {
    let mut seen: HashMap<S, u64> = HashMap::new();
    let mut history: Vec<S> = Vec::new();
    let mut s = start;
    for i in 0..steps {
        if let Some(&first) = seen.get(&s) {
            let period = i - first;
            return history[(first + (steps - first) % period) as usize].clone();
        }
        seen.insert(s.clone(), i);
        history.push(s.clone());
        s = step(&s);
    }
    s
}

pub fn gcd(a: u64, b: u64) -> u64 {
    if b == 0 { a } else { gcd(b, a % b) }
}

pub fn lcm(a: u64, b: u64) -> u64 {
    a / gcd(a, b) * b
}

fn ext_gcd(a: i128, b: i128) -> (i128, i128, i128) {
    if b == 0 { (a, 1, 0) } else { let (g, x, y) = ext_gcd(b, a % b); (g, y, x - (a / b) * y) }
}

/// chinese remainder theorem. (remainder, modulus) pairs, moduli don't need to be coprime
pub fn crt(pairs: &[(i64, i64)]) -> Option<(i64, i64)> {
    let (mut r, mut m) = (0i128, 1i128);
    for &(r2, m2) in pairs {
        let (r2, m2) = (r2 as i128, m2 as i128);
        let (g, x, _) = ext_gcd(m, m2);
        if (r2 - r) % g != 0 {
            return None;
        }
        let lcm = m / g * m2;
        r = (r + (r2 - r) / g * x % (m2 / g) * m).rem_euclid(lcm);
        m = lcm;
    }
    Some((r as i64, m as i64))
}

/// merge overlapping or touching inclusive ranges
pub fn merge_ranges(mut v: Vec<(i64, i64)>) -> Vec<(i64, i64)> {
    v.sort();
    let mut out: Vec<(i64, i64)> = Vec::new();
    for (a, b) in v {
        match out.last_mut() {
            Some(last) if a <= last.1 + 1 => last.1 = last.1.max(b),
            _ => out.push((a, b)),
        }
    }
    out
}

pub struct UnionFind {
    parent: Vec<usize>,
    size: Vec<usize>,
}

impl UnionFind {
    pub fn new(n: usize) -> Self {
        Self { parent: (0..n).collect(), size: vec![1; n] }
    }
    pub fn find(&mut self, x: usize) -> usize {
        if self.parent[x] != x {
            let root = self.find(self.parent[x]);
            self.parent[x] = root;
        }
        self.parent[x]
    }
    /// true if they were separate before
    pub fn union(&mut self, a: usize, b: usize) -> bool {
        let (mut a, mut b) = (self.find(a), self.find(b));
        if a == b {
            return false;
        }
        if self.size[a] < self.size[b] {
            std::mem::swap(&mut a, &mut b);
        }
        self.parent[b] = a;
        self.size[a] += self.size[b];
        true
    }
}

pub fn uniq<T: Eq + Hash + Clone>(v: &[T]) -> usize {
    v.iter().collect::<HashSet<_>>().len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ints_negative() {
        assert_eq!(ints("a=-3, b 12x-"), vec![-3, 12]);
    }

    #[test]
    fn crt_basic() {
        assert_eq!(crt(&[(2, 3), (3, 5), (2, 7)]), Some((23, 105)));
        assert_eq!(crt(&[(1, 4), (2, 6)]), None);
    }

    #[test]
    fn ranges() {
        assert_eq!(merge_ranges(vec![(5, 8), (1, 3), (4, 4), (10, 12)]), vec![(1, 8), (10, 12)]);
    }

    #[test]
    fn topo() {
        assert_eq!(toposort(&[(1, 2), (2, 3), (1, 3)]), Some(vec![1, 2, 3]));
        assert_eq!(toposort(&[(1, 2), (2, 1)]), None);
    }

    #[test]
    fn skip() {
        // 0..7 repeating, 10^12 steps
        assert_eq!(skip_ahead(0u64, 1_000_000_000_000, |&x| (x + 1) % 7), 1_000_000_000_000 % 7);
    }

    #[test]
    fn paths() {
        let d = dijkstra(0u32, |n| if n < 3 { vec![(n + 1, 2)] } else { vec![] });
        assert_eq!(d[&3], 6);
        let b = bfs(0u32, |n| if n < 3 { vec![n + 1] } else { vec![] });
        assert_eq!(b[&3], 3);
    }

    #[test]
    fn union_find() {
        let mut u = UnionFind::new(4);
        assert!(u.union(0, 1));
        assert!(!u.union(1, 0));
        assert_eq!(u.find(0), u.find(1));
        assert_ne!(u.find(0), u.find(2));
    }
}
