# python src/_gen.py 1 [2 3 ...]
# makes solution_NN.py + data/input_NN.txt. set AOC_SESSION to auto-download the input
import os
import sys
import urllib.request
from pathlib import Path

YEAR = 2026
HERE = Path(__file__).resolve().parent

TEMPLATE = '''import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

import AOC_Helpers as utils
import re
import itertools
import collections
import math


def problem1(input: str) -> int | str:
    output = 0
    lines = utils.read_lines(input)

    return output


def problem2(input: str) -> int | str:
    output = 0
    lines = utils.read_lines(input)

    return output


if __name__ == "__main__":
    input_path = utils.get_input_file(Path(__file__).resolve().parent / "data", {day})
    print(problem1(input_path))
    print(problem2(input_path))
'''


def fetch_input(day):
    session = os.environ.get("AOC_SESSION")
    if not session:
        return None
    req = urllib.request.Request(
        f"https://adventofcode.com/{YEAR}/day/{day}/input",
        headers={"Cookie": f"session={session}", "User-Agent": "aoc26 input fetcher"},
    )
    try:
        with urllib.request.urlopen(req) as r:
            return r.read().decode()
    except Exception as e:
        print(f"day {day}: input download failed ({e})", file=sys.stderr)
        return None


def gen(day):
    (HERE / "data").mkdir(exist_ok=True)
    sol = HERE / f"solution_{day:02d}.py"
    if sol.exists():
        print(f"{sol.name} already exists, skipping")
    else:
        sol.write_text(TEMPLATE.format(day=day))
        print(f"wrote {sol.name}")

    inp = HERE / "data" / f"input_{day:02d}.txt"
    if inp.exists() and inp.stat().st_size > 0:
        return
    text = fetch_input(day)
    inp.write_text(text or "")
    print(f"{'downloaded' if text else 'created empty'} {inp.name}")


if __name__ == "__main__":
    if not sys.argv[1:]:
        sys.exit("usage: python src/_gen.py <day> [day ...]")
    for arg in sys.argv[1:]:
        gen(int(arg))
