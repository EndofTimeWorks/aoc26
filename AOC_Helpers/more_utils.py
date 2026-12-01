# Additions for 2026. The older modules are kept as-is; see README for known problems in them.

import heapq
import re
from collections import deque
from math import gcd, lcm  # re-exported for convenience  # noqa: F401

DIRS4 = [(-1, 0), (0, 1), (1, 0), (0, -1)]  # up, right, down, left
DIRS8 = DIRS4 + [(-1, 1), (1, 1), (1, -1), (-1, -1)]


# Parsing

def ints(s: str) -> list[int]:
    """Every integer in a string, negatives included: 'x=-3, y=40' -> [-3, 40]"""
    return [int(x) for x in re.findall(r"-?\d+", s)]


def read_raw_lines(file_path) -> list[str]:
    """Lines with only the newline removed (read_lines strips leading/trailing spaces)."""
    with open(file_path) as f:
        return f.read().splitlines()


def read_blocks(file_path) -> list[list[str]]:
    """Split input on blank lines into lists of lines."""
    with open(file_path) as f:
        return [b.split("\n") for b in f.read().strip("\n").split("\n\n")]


def grid_dict(lines: list[str]) -> dict[tuple[int, int], str]:
    """{(row, col): char}. Lets you use .get() instead of bounds checks."""
    return {(r, c): ch for r, line in enumerate(lines) for c, ch in enumerate(line)}


# Positions

def padd(a, b):
    return a[0] + b[0], a[1] + b[1]


def manhattan(a, b) -> int:
    return abs(a[0] - b[0]) + abs(a[1] - b[1])


def neighbors(pos, dirs=DIRS4):
    for d in dirs:
        yield pos[0] + d[0], pos[1] + d[1]


# Search (neighbour functions instead of baked-in grids)

def bfs_dist(start, nbrs) -> dict:
    """Distance from start to everything reachable. nbrs(node) -> iterable of nodes."""
    dist = {start: 0}
    q = deque([start])
    while q:
        n = q.popleft()
        for m in nbrs(n):
            if m not in dist:
                dist[m] = dist[n] + 1
                q.append(m)
    return dist


def dijkstra(start, nbrs, goal=None):
    """nbrs(node) -> iterable of (cost, node). Returns (dist dict, prev dict).
    Stops early once goal is popped, if given. Walk prev back from goal for the path."""
    dist = {start: 0}
    prev = {}
    pq = [(0, 0, start)]
    tie = 0  # keeps heapq from comparing nodes that can't be ordered
    while pq:
        d, _, n = heapq.heappop(pq)
        if d > dist.get(n, float("inf")):
            continue
        if n == goal:
            break
        for cost, m in nbrs(n):
            nd = d + cost
            if nd < dist.get(m, float("inf")):
                dist[m] = nd
                prev[m] = n
                tie += 1
                heapq.heappush(pq, (nd, tie, m))
    return dist, prev


# Misc

class UnionFind:
    def __init__(self):
        self.parent = {}
        self.size = {}

    def find(self, x):
        if x not in self.parent:
            self.parent[x] = x
            self.size[x] = 1
        while self.parent[x] != x:
            self.parent[x] = self.parent[self.parent[x]]
            x = self.parent[x]
        return x

    def union(self, a, b) -> bool:
        a, b = self.find(a), self.find(b)
        if a == b:
            return False
        if self.size[a] < self.size[b]:
            a, b = b, a
        self.parent[b] = a
        self.size[a] += self.size[b]
        return True


def merge_ranges(ranges):
    """Merge overlapping/touching inclusive (lo, hi) ranges."""
    out = []
    for lo, hi in sorted(ranges):
        if out and lo <= out[-1][1] + 1:
            out[-1] = (out[-1][0], max(out[-1][1], hi))
        else:
            out.append((lo, hi))
    return out
