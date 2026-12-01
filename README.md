# aoc26

Advent of Code 2026 solutions (Python 3.10+).

## Workflow

```
export AOC_SESSION=<session cookie from adventofcode.com>   # optional
python src/_gen.py 1            # scaffold day 1 (several days: _gen.py 1 2 3)
python src/solution_01.py       # run it
```

- `_gen.py` writes `src/solution_NN.py` from a template and creates
  `src/data/input_NN.txt`. If `AOC_SESSION` is set it downloads your input,
  otherwise the file is empty and you paste into it. Existing solutions are
  never overwritten. A day's input is only re-fetched if the file is empty.
- Each solution has `problem1(path)` and `problem2(path)`. They take the
  input *file path*, not the contents. The `__main__` block passes it in and
  prints both answers.
- The template does `sys.path.insert(...)` so `import AOC_Helpers as utils`
  works when you run a solution directly from anywhere.
- `src/data/` is gitignored on purpose (AoC asks people not to publish inputs).
- `src/cheatsheet.md` is a Python-for-AoC reference carried over from 2024.

## Layout

```
AOC_Helpers/   helper library (everything is re-exported by __init__.py)
src/           solutions, _gen.py, cheatsheet.md
src/data/      puzzle inputs (gitignored)
```

## AOC_Helpers

`import AOC_Helpers as utils` gives you all of it flat (`utils.ints`, `utils.bfs_dist`, ...).

### more_utils.py (new for 2026)

| name | what it does |
|---|---|
| `ints(s)` | all integers in a string, negatives included. `ints("x=-3, y=40")` -> `[-3, 40]`. Replaces most hand-written parsing |
| `read_raw_lines(path)` | lines with nothing stripped. Use this when leading/trailing spaces matter (`read_lines` strips them) |
| `read_blocks(path)` | splits input on blank lines into a list of line-lists |
| `grid_dict(lines)` | `{(row, col): char}`. Use `g.get(pos)` instead of bounds checks |
| `DIRS4`, `DIRS8` | direction offsets `(drow, dcol)`: up, right, down, left (+ diagonals) |
| `neighbors(pos, dirs=DIRS4)` | yields adjacent positions. Does no bounds checking, so pair it with `grid_dict.get` |
| `padd`, `manhattan` | add two positions, manhattan distance |
| `bfs_dist(start, nbrs)` | dict of shortest step counts from `start`. `nbrs(node)` returns neighbouring nodes. Works on grids, graphs, or state spaces, you supply the neighbour function |
| `dijkstra(start, nbrs, goal=None)` | `nbrs(node)` returns `(cost, node)` pairs. Returns `(dist, prev)`; stops early at `goal`. Walk `prev` back from the goal for the path |
| `UnionFind` | `find(x)`, `union(a, b)` (returns False if already joined), `size[root]`. Nodes are added on first use |
| `merge_ranges(ranges)` | merges overlapping or touching inclusive `(lo, hi)` ranges |
| `gcd`, `lcm` | re-exported from `math` |

Typical grid pattern:

```python
g = utils.grid_dict(utils.read_raw_lines(input))
start = next(p for p, c in g.items() if c == "S")
dist = utils.bfs_dist(start, lambda p: [q for q in utils.neighbors(p) if g.get(q, "#") != "#"])
```

### Older modules (from 2024, unchanged)

- `utils.py`: `read_lines` (stripped), `read_file`, `read_numbers`, `read_grid`,
  `parse_lines/numbers/grid` (same, from a string), `remove_all`, `replace_all_in2d`,
  `is_prime`, `factors`, `hamming_distance`, `string_permutations`, `shoelace_area`.
- `matrix_utils.py`: `get_neighbors(x, y, grid)` (4-dir, in-bounds only),
  `get_neighbors_with_wrap_around`, `print_grid`, rotations/`transpose`/flips,
  `count_in_2d_matrix`, `count_in_list`, `flood_fill`.
- `graph_utils.py`: `build_graph`, `bfs`, `dijkstra` (grid or edge-list version).
- `tuple_utils.py`: `tuple_add/sub/mul/div` for 2-tuples.
- `file_utils.py`: `get_input_file(data_dir, day)`, `list_from_file`.

### Known problems in the older modules

Left as-is on purpose; prefer the `more_utils` versions.

- `read_lines` / `read_grid` strip whitespace, which corrupts space-significant input.
- `bfs` uses `list.pop(0)` (O(n) per pop). Use `bfs_dist`.
- `dijkstra` always goes from the top-left to the bottom-right of a grid, and the
  edge-list version assumes the first edge's start and last edge's end. Use the generic one.
- `check_neighbors` (used by `flood_fill`) tests whether `"*"` is among neighbour
  *coordinates*, which is never true, so `flood_fill` doesn't work properly.
- `remove_duplicates_across_keys` is specific to one 2023 puzzle (sand bricks).
- Files use CRLF line endings.
