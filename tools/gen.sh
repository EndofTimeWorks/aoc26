#!/bin/bash
# tools/gen.sh <day> [day ...]
# makes src/bin/dayNN.rs + data/input_NN.txt. AOC_SESSION (or fish's) is used to download the input
YEAR=2026
cd "$(dirname "$0")/.." || exit 1
[ $# -gt 0 ] || { echo "usage: tools/gen.sh <day> [day ...]"; exit 1; }
session=${AOC_SESSION:-$(fish -c 'echo $AOC_SESSION' 2>/dev/null)}
mkdir -p data
for day in "$@"; do
  nn=$(printf '%02d' "$day")
  sol="src/bin/day$nn.rs"
  if [ -e "$sol" ]; then
    echo "day$nn.rs already exists, skipping"
  else
    cat > "$sol" <<RS
use aoc26::*;

fn problem1(input: &str) -> i64 {
    let output = 0;
    for _line in input.lines() {}

    output
}

fn problem2(input: &str) -> i64 {
    let output = 0;
    for _line in input.lines() {}

    output
}

fn main() {
    let input = input($day);
    println!("{}", problem1(&input));
    println!("{}", problem2(&input));
}

RS
    echo "wrote day$nn.rs"
  fi
  inp="data/input_$nn.txt"
  [ -s "$inp" ] && continue
  if [ -n "$session" ]; then
    curl -sf "https://adventofcode.com/$YEAR/day/$day/input" -H "Cookie: session=$session" \
      -H 'User-Agent: aoc26 input fetcher' -o "$inp" && echo "downloaded input_$nn.txt" \
      || { : > "$inp"; echo "day $day: input download failed"; }
  else
    : > "$inp"; echo "created empty input_$nn.txt"
  fi
done
