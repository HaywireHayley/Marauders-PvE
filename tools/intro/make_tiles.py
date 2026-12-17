"""Write tiles.sculta: the tug's worn ceramic heat tiles, one even grid that follows the hull's facets and the fins.

python make_tiles.py   -- run after changing the hull profile in ship.sculta; build.py reads the result.
Each tile lies on the hull's own surface (PROFILE is ship.sculta's _body) with the same gap all round. Some are
missing, so the battered plating shows through. wear.py paints them.
"""
import math
import os
import random

HERE = os.path.dirname(os.path.abspath(__file__))
PROFILE = [(2.3, -6.3), (2.9, -5.0), (3.1, -2.0), (3.0, 1.5), (2.6, 4.0), (1.8, 5.8)]  # (radius, along), as in ship.sculta
SCALE = (0.8, 1.2, 0.85)
GAP, THICK = 0.07, 0.1
# Columns between the hull's weld seams (x = -3, -0.6 and 1.9), about 0.75 m each.
COLS = [(-3.92, -3.12), (-2.88, -2.15), (-2.15, -1.43), (-1.43, -0.72), (-0.48, 0.28), (0.28, 1.03), (1.03, 1.78),
        (2.02, 2.69), (2.69, 3.36)]
ROWS = [(60, 0.0, 0.5), (60, 0.5, 1.0), (90, 0.0, 0.5), (90, 0.5, 1.0)]  # facet start angle, share of the facet; low to high
MISSING = 0.12


def sub(a, b):
    return [x - y for x, y in zip(a, b)]


def unit(a):
    n = math.sqrt(sum(x * x for x in a))
    return [x / n for x in a], n


def cross(a, b):
    return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]


def surface(x, facet, share, side):
    """A point on the hull at x, `share` across the 30 degree facet starting at `facet`; side -1 is the camera's (-Y)."""
    h = x / SCALE[0]
    for (r0, a), (r1, b) in zip(PROFILE, PROFILE[1:]):
        if a <= h <= b:
            r = r0 + (r1 - r0) * (h - a) / (b - a)
    p = [(r * math.sin(math.radians(t)) * SCALE[1], -r * math.cos(math.radians(t)) * SCALE[2]) for t in (facet, facet + 30)]
    return [x, side * (p[0][0] + (p[1][0] - p[0][0]) * share), p[0][1] + (p[1][1] - p[0][1]) * share]


def euler(e1, e2, n):
    """Degrees for rot(x, y, z) whose axes are e1, e2, n."""
    return [math.degrees(v) for v in (math.atan2(e2[2], n[2]), -math.asin(max(-1, min(1, e1[2]))), math.atan2(e1[1], e1[0]))]


def hull_tiles(rnd):
    out = []
    for side in (-1, 1):
        for c, (x0, x1) in enumerate(COLS):
            for row, (facet, s0, s1) in enumerate(ROWS):
                if row == 0 and c not in (4, 5, 7, 8) or rnd.random() < MISSING:
                    continue
                q = [surface(x, facet, s, side) for x, s in ((x0, s0), (x1, s0), (x1, s1), (x0, s1))]
                mid = [sum(p[k] for p in q) / 4 for k in range(3)]
                e1, length = unit([a + b for a, b in zip(sub(q[1], q[0]), sub(q[2], q[3]))])
                up = [a + b for a, b in zip(sub(q[3], q[0]), sub(q[2], q[1]))]
                n, _ = unit(cross(e1, up))
                if n[1] * side < 0:
                    n = [-v for v in n]
                e2 = cross(n, e1)
                width = min(math.dist(q[0], q[3]), math.dist(q[1], q[2]))
                lift = THICK * 0.3
                loose = rnd.random() < 0.1  # a few have worked loose
                r = euler(e1, e2, n)
                if loose:
                    r, lift = [a + rnd.uniform(-5, 5) for a in r], THICK * 0.6
                out.append((length / 2 - GAP, width - GAP, [m + v * lift for m, v in zip(mid, n)], r))
    return out


def fin_tiles(rnd):
    """Both faces of each fin: 4 by 3, inside a margin of bare plate."""
    out = []
    for s in (1, -1):
        a = math.radians(-38 * s)
        for i in range(4):
            for j in range(3):
                for face in (1, -1):
                    if rnd.random() < MISSING:
                        continue
                    x, y, z = (i - 1.5) * 0.84, face * 0.1, (j - 1) * 0.84
                    p = [x - 3.6, y * math.cos(a) - z * math.sin(a) + 3.9 * s, y * math.sin(a) + z * math.cos(a) - 1.7]
                    out.append((0.77, 0.77, p, [90 - 38 * s, 0, 0]))
    return out


def glacis_tiles(rnd):
    """Two rows of four on the lower half of the sloped bow plate, below the splash board."""
    out, top, low = [], (3.4, 1.852), (5.9, 0.1)  # (x, z) of the plate's ends, from ship.sculta's _bow
    slope = math.degrees(math.atan2(top[1] - low[1], low[0] - top[0]))
    s, c = math.sin(math.radians(slope)), math.cos(math.radians(slope))
    for u in (0.60, 0.845):
        for j in range(4):
            if (u, j) != (0.845, 2) and rnd.random() > 0.05:  # one gone, by the gun
                out.append((0.68, 0.60, [top[0] + (low[0] - top[0]) * u + s * 0.04, (j - 1.5) * 0.67,
                                         top[1] + (low[1] - top[1]) * u + c * 0.04], [0, slope, 0]))
    return out


def main():
    rnd = random.Random(11)
    tiles = hull_tiles(rnd) + fin_tiles(rnd) + glacis_tiles(rnd)
    with open(os.path.join(HERE, "tiles.sculta"), "w", newline="\n") as f:
        f.write("# Written by make_tiles.py: the tug's ceramic heat tiles, in the ship's own space.\n_t = [\n")
        f.write(",\n".join("  box(%.3f, %.3f, %.3f) | rot(%.2f, %.2f, %.2f) | move(%.3f, %.3f, %.3f)" % (a, b, THICK, *r, *p)
                           for a, b, p, r in tiles))
        f.write("]\ntiles = union(_t) | unwrap(angle=50) | mat(\"ceramic\", color=(0.74, 0.70, 0.62), metallic=0.0, roughness=0.45)\n")
    print("tiles.sculta:", len(tiles), "tiles")


if __name__ == "__main__":
    main()
