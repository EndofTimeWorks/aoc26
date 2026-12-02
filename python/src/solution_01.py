import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

import AOC_Helpers as utils
import re
import itertools
import collections
import math


def problem1(input: str) -> int | str:
    output: int = 1
    lines = utils.read_lines(input)

    # Step 1: count how often each ID appears
    counts = collections.Counter(int(line) for line in lines)

    # Step 2: multiply the three most common IDs
    for id, _ in counts.most_common(3):
        output *= id

    return output

def problem2(input: str) -> int | str:
    output: int = 1
    lines = utils.read_lines(input)

    # Step 1: count how often each ID appears
    counts = collections.Counter(int(line) for line in lines)

    # Step 2: multiply the three least common IDs
    for id, _ in counts.most_common()[-3:]:
        output *= id

    return output

if __name__ == "__main__":
    input_path = utils.get_input_file(Path(__file__).resolve().parent / "data", 1)
    print(problem1(input_path))
    print(problem2(input_path))
