import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

import AOC_Helpers as utils
import re
import itertools
import collections
import math


COLORS = "roygbv"


def problem1(input: str) -> int | str:
    output = 0
    program = utils.read_lines(input)[0]

    # Step 1: the waypoints repeat every 6, so a move is the gap to the next
    # matching color, and landing on the same color again is a full 6
    pos = 0
    for color in program:
        target = COLORS.index(color)
        output += (target - pos) % 6 or 6
        pos = target

    return output


def problem2(input: str) -> int | str:
    output = 0
    program = utils.read_lines(input)[0]

    # Step 1: only the counts matter, the order gets rearranged anyway
    left = collections.Counter(COLORS.index(color) for color in program)

    # Step 2: always take the color that moves the robot furthest. Every color
    # gives a different distance so there are never ties
    pos = 0
    while left:
        dist, target = max(((t - pos) % 6 or 6, t) for t in left)
        output += dist
        pos = target
        left[target] -= 1
        if not left[target]:
            del left[target]

    return output


if __name__ == "__main__":
    input_path = utils.get_input_file(Path(__file__).resolve().parent / "data", 2)
    print(problem1(input_path))
    print(problem2(input_path))
