# aoc26

advent of code 2026, rust.

    export AOC_SESSION=<cookie>    # optional, downloads your input
    tools/gen.sh 3                 # src/bin/day03.rs + data/input_03.txt
    cargo run --release --bin day03

`tools/fetch_day.sh` does the same but waits for the unlock and saves the puzzle text too.
`data/` is gitignored, aoc doesn't want inputs published.

helpers are in `src/lib.rs` (std only, ported from the python ones). `python/` is the
2024-style python setup this started as, days 1 and 2 are still in there.
