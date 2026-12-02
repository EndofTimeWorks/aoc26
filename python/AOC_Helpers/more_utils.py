import heapq
import itertools
import re
from collections import deque
from math import gcd, lcm

DIRS4 = [(-1, 0), (0, 1), (1, 0), (0, -1)]  # up right down left
DIRS8 = DIRS4 + [(-1, 1), (1, 1), (1, -1), (-1, -1)]
CARET = {"^": (-1, 0), ">": (0, 1), "v": (1, 0), "<": (0, -1)}
HEX_FLAT = {"n": (0, -1), "ne": (1, -1), "se": (1, 0), "s": (0, 1), "sw": (-1, 1), "nw": (-1, 0)}
HEX_POINTY = {"e": (1, 0), "w": (-1, 0), "ne": (1, -1), "nw": (0, -1), "se": (0, 1), "sw": (-1, 1)}


# parsing

def ints(s):
    # "x=-3, y=40" -> [-3, 40]
    return [int(x) for x in re.findall(r"-?\d+", s)]


def read_raw_lines(file_path):
    # read_lines strips spaces off the ends, this doesn't
    with open(file_path) as f:
        return f.read().splitlines()


def read_blocks(file_path):
    # split on blank lines
    with open(file_path) as f:
        return [b.split("\n") for b in f.read().strip("\n").split("\n\n")]


def parse_program(lines):
    # "jnz a -2" -> ("jnz", "a", -2)
    prog = []
    for line in lines:
        w = line.replace(",", " ").split()
        prog.append((w[0], *[int(x) if re.fullmatch(r"-?\d+", x) else x for x in w[1:]]))
    return prog


def grid_dict(lines):
    # {(row, col): char}, so you can g.get(pos) and skip the bounds checks
    return {(r, c): ch for r, line in enumerate(lines) for c, ch in enumerate(line)}


# positions

def manhattan(a, b):
    return abs(a[0] - b[0]) + abs(a[1] - b[1])


def neighbors(pos, dirs=DIRS4):
    # no bounds checking
    for d in dirs:
        yield pos[0] + d[0], pos[1] + d[1]


def in_bounds(pos, height, width):
    return 0 <= pos[0] < height and 0 <= pos[1] < width


def find_all(g, ch):
    # every spot with ch in a grid_dict. find_all(g, "S")[0] for a start
    return [p for p, c in g.items() if c == ch]


def turn_right(d):
    return d[1], -d[0]


def turn_left(d):
    return -d[1], d[0]


def nd_neighbors(pos, diagonals=True):
    # works for 3d / 4d too
    for d in itertools.product((-1, 0, 1), repeat=len(pos)):
        if any(d) and (diagonals or sum(map(abs, d)) == 1):
            yield tuple(a + b for a, b in zip(pos, d))


def hex_dist(a, b):
    # axial coords, works with both HEX dicts
    dq, dr = a[0] - b[0], a[1] - b[1]
    return (abs(dq) + abs(dr) + abs(dq + dr)) // 2


# search

def bfs_dist(start, nbrs):
    # nbrs(node) gives the next nodes. returns {node: steps from start}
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
    # nbrs(node) gives (cost, node) pairs. returns (dist, prev), walk prev back from goal for the path
    dist = {start: 0}
    prev = {}
    pq = [(0, 0, start)]
    tie = 0  # so heapq never has to compare two nodes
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


def toposort(nodes, edges):
    # edges are (a, b) = a before b. edges outside nodes are ignored so you can sort a subset
    nodes = list(nodes)
    keep = set(nodes)
    out_edges = {n: [] for n in nodes}
    indeg = {n: 0 for n in nodes}
    for a, b in edges:
        if a in keep and b in keep:
            out_edges[a].append(b)
            indeg[b] += 1
    q = deque(n for n in nodes if indeg[n] == 0)
    order = []
    while q:
        n = q.popleft()
        order.append(n)
        for m in out_edges[n]:
            indeg[m] -= 1
            if indeg[m] == 0:
                q.append(m)
    if len(order) != len(nodes):
        raise ValueError("cycle in edges")
    return order


# misc

def skip_ahead(step, state, n):
    # step(state) n times, jumping over the cycle once a state repeats. state has to be hashable
    seen = {}
    i = 0
    while i < n:
        if state in seen:
            cycle = i - seen[state]
            for _ in range((n - i) % cycle):
                state = step(state)
            return state
        seen[state] = i
        state = step(state)
        i += 1
    return state


def crt(remainders, moduli):
    # smallest x where x % m == r for every pair, moduli don't have to be coprime
    x, step = 0, 1
    for r, m in zip(remainders, moduli):
        for _ in range(m // gcd(step, m)):
            if x % m == r % m:
                break
            x += step
        else:
            raise ValueError("no solution")
        step = lcm(step, m)
    return x


def windows(seq, n):
    return (seq[i:i + n] for i in range(len(seq) - n + 1))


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

    def union(self, a, b):
        # False if they were already joined
        a, b = self.find(a), self.find(b)
        if a == b:
            return False
        if self.size[a] < self.size[b]:
            a, b = b, a
        self.parent[b] = a
        self.size[a] += self.size[b]
        return True


def merge_ranges(ranges):
    # inclusive (lo, hi) pairs, touching ones get merged too
    out = []
    for lo, hi in sorted(ranges):
        if out and lo <= out[-1][1] + 1:
            out[-1] = (out[-1][0], max(out[-1][1], hi))
        else:
            out.append((lo, hi))
    return out
