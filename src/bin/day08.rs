use aoc26::*;

fn parse(input: &str) -> (Vec<u8>, u64, u64) {
    // the seed, password start and password length out of the three lines
    let mut lines = input.lines();
    let seed = lines.next().unwrap().split_once(": ").unwrap().1.trim().bytes().collect();
    let start = ints(lines.next().unwrap())[0] as u64;
    let len = ints(lines.next().unwrap())[0] as u64;
    (seed, start, len)
}

fn problem1(input: &str) -> String {
    // Step 1: each step only ever adds to the end, so the letters already there
    // never change. Keep going until the string covers the whole password
    let (mut s, start, len) = parse(input);
    let end = (start - 1 + len) as usize;
    let mut n = 1;
    while s.len() < end {
        // the n letters starting at the nth one, added in reverse
        let chunk: Vec<u8> = s[n - 1..n - 1 + n].iter().rev().copied().collect();
        s.extend(chunk);
        n += 1;
    }

    // Step 2: the password, counting letters from 1
    String::from_utf8(s[start as usize - 1..end].to_vec()).unwrap()
}

/// the letter at position p (counting from 1) without building the string
fn letter(seed: &[u8], mut p: u64) -> u8 {
    let base = seed.len() as u64;
    // Step 1: after step n the string is base + 1 + 2 + .. + n long, and step n adds
    // positions base + n(n-1)/2 + 1 up to base + n(n+1)/2. So p lands in the step
    // where that total first reaches p. Walk down one step at a time until p is
    // back inside the seed
    while p > base {
        let mut n = (((2 * (p - base)) as f64).sqrt()) as u64;
        // fix the float guess so n is the first step whose total reaches p
        while base + n * (n + 1) / 2 < p {
            n += 1;
        }
        while n > 1 && base + (n - 1) * n / 2 >= p {
            n -= 1;
        }
        // Step 2: p is the jth letter of what step n added. That chunk was the n letters
        // starting at letter n, reversed, so the jth added letter is letter 2n - j
        let j = p - (base + (n - 1) * n / 2);
        p = 2 * n - j;
    }
    seed[p as usize - 1]
}

fn problem2(input: &str) -> String {
    // Step 3: same password but the start moves out by 100000000000000. Far too far
    // to build, so look each letter up directly. Every jump lands at under twice
    // the step number, so a few jumps get back into the seed
    let (seed, start, len) = parse(input);
    let start = start + 100_000_000_000_000;
    (start..start + len).map(|p| letter(&seed, p) as char).collect()
}

fn main() {
    let input = input(8);
    println!("{}", problem1(&input));
    println!("{}", problem2(&input));
}
