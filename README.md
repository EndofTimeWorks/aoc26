# aoc26

advent of code 2026, python.

    export AOC_SESSION=<cookie>    # optional, downloads your input
    python src/_gen.py 1           # src/solution_01.py + src/data/input_01.txt
    python src/solution_01.py

`tools/fetch_day.sh` does the same but waits for the unlock and saves the puzzle text too.
`src/data/` is gitignored, aoc doesn't want inputs published.

new helpers are in `AOC_Helpers/more_utils.py`, comments in there. the rest of `AOC_Helpers` is
from 2024 and some of it is bad: `read_lines`/`read_grid` strip whitespace, `bfs` is slow,
`dijkstra` only goes corner to corner, `flood_fill` is broken.
