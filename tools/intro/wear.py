"""Paint for the intro's ironwork: bare steel, lapped plates, rivets, rust runs, soot and battle damage.

python wear.py <out dir> <glb> [<glb> ...] [--draft]
Paints by where each texel sits on the model (not by its place in the UV map), so a scratch or the soot runs on across
plates and seams. Every material called <kind>_<part>, with a kind listed in KINDS, gets its own maps.
"""
import json
import os
import struct
import sys
from concurrent.futures import ThreadPoolExecutor

import numpy as np
from PIL import Image
from scipy import ndimage

SIZE = 2048
POOL = ThreadPoolExecutor(os.cpu_count())
TYPES = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4}
DTYPES = {5121: np.uint8, 5123: np.uint16, 5125: np.uint32, 5126: np.float32}


def triangles(glb, material):
    """(positions, uvs), each (n, 3, k), of every triangle with that material, in the model's own Z-up metres."""
    data = open(glb, "rb").read()
    n = struct.unpack_from("<I", data, 12)[0]
    doc, blob = json.loads(data[20:20 + n]), data[20 + n + 8:]

    def read(i):
        a = doc["accessors"][i]
        v = doc["bufferViews"][a["bufferView"]]
        k, dt = TYPES[a["type"]], np.dtype(DTYPES[a["componentType"]])
        off, step = v.get("byteOffset", 0) + a.get("byteOffset", 0), v.get("byteStride") or k * dt.itemsize
        return np.ndarray((a["count"], k), dt, blob, off, (step, dt.itemsize)).copy()
    pos, uv = [], []
    for mesh in doc["meshes"]:
        for p in mesh["primitives"]:
            if "material" not in p or doc["materials"][p["material"]]["name"] != material:
                continue
            idx = read(p["indices"]).ravel().reshape(-1, 3)
            q = read(p["attributes"]["POSITION"])
            pos.append(np.stack([q[:, 0], -q[:, 2], q[:, 1]], 1)[idx])  # glTF is Y up
            uv.append(read(p["attributes"]["TEXCOORD_0"])[idx])
    return np.concatenate(pos), np.concatenate(uv)


def rasterise(pos, uv):
    """Position of every texel and the triangle it belongs to (-1 outside the charts). Rows run top down."""
    where, tri = np.zeros((SIZE, SIZE, 3), np.float32), np.full((SIZE, SIZE), -1, np.int32)
    px = uv * SIZE
    for i, (p, t) in enumerate(zip(pos, px)):
        (x0, y0), (x1, y1) = np.floor(t.min(0)).astype(int), np.ceil(t.max(0)).astype(int)
        x0, y0, x1, y1 = max(x0, 0), max(y0, 0), min(x1, SIZE - 1), min(y1, SIZE - 1)
        area = (t[1, 0] - t[0, 0]) * (t[2, 1] - t[0, 1]) - (t[1, 1] - t[0, 1]) * (t[2, 0] - t[0, 0])
        if abs(area) < 1e-9 or x1 < x0 or y1 < y0:
            continue
        xs, ys = np.meshgrid(np.arange(x0, x1 + 1) + 0.5, np.arange(y0, y1 + 1) + 0.5)
        b1 = ((xs - t[0, 0]) * (t[2, 1] - t[0, 1]) - (ys - t[0, 1]) * (t[2, 0] - t[0, 0])) / area
        b2 = ((t[1, 0] - t[0, 0]) * (ys - t[0, 1]) - (t[1, 1] - t[0, 1]) * (xs - t[0, 0])) / area
        ok = (b1 >= 0) & (b2 >= 0) & (b1 + b2 <= 1)
        yy, xx = np.nonzero(ok)
        b = np.stack([1 - b1[ok] - b2[ok], b1[ok], b2[ok]], 1)
        where[yy + y0, xx + x0], tri[yy + y0, xx + x0] = b @ p, i
    return where, tri


def hashed(c, seed):
    h = (c[..., 0] * 374761393 + c[..., 1] * 668265263 + c[..., 2] * 2147483647 + seed * 1274126177) & 0xFFFFFFFF
    h = ((h ^ (h >> 13)) * 1274126177) & 0xFFFFFFFF
    return ((h ^ (h >> 16)) & 0xFFFFFF) / float(0x1000000)


def noise(p, seed):
    c = np.floor(p).astype(np.int64)
    x, y, z = np.moveaxis(p - c, -1, 0)
    x, y, z = (t * t * (3 - 2 * t) for t in (x, y, z))
    h = [hashed(c + [k & 1, k >> 1 & 1, k >> 2], seed) for k in range(8)]
    a, b, c, d = (h[k] + (h[k + 1] - h[k]) * x for k in (0, 2, 4, 6))
    a, c = a + (b - a) * y, c + (d - c) * y
    return a + (c - a) * z


def threaded(f):
    """Runs f(points, ...) in slices on every core (numpy lets go of the interpreter lock)."""
    def g(p, *a):
        return np.concatenate(list(POOL.map(lambda q: f(q, *a), np.array_split(p, 48))))
    return g


@threaded
def fbm(p, octaves, seed):
    total = sum(0.5 ** i * noise(p * 2.0 ** i + 17.3 * i, seed + i) for i in range(octaves))
    return total / sum(0.5 ** i for i in range(octaves))


@threaded
def cracks(p, seed):
    """Distance to the nearest cell border of a jittered 3D grid: near 0 along a crack."""
    c = np.floor(p).astype(np.int64)
    d1, d2 = np.full(len(p), 9.0), np.full(len(p), 9.0)
    for k in range(27):
        q = c + np.array([k % 3 - 1, k // 3 % 3 - 1, k // 9 - 1])
        d = np.linalg.norm(q + np.stack([hashed(q, seed + j) for j in range(3)], -1) - p, axis=-1)
        d2 = np.where(d < d1, d1, np.minimum(d2, d))
        d1 = np.minimum(d1, d)
    return d2 - d1


def step(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def mix(a, b, t):
    return a + (np.asarray(b) - a) * (t[..., None] if np.ndim(a) > 1 else t)


class Maps:
    """The texels of one material: p (positions), and colour (0-1 sRGB), rough, metal, height to paint on."""
    def __init__(self, out, name, glbs):
        parts = []
        for g in glbs:
            try:
                parts.append(triangles(g, name))
            except ValueError:  # none in this model
                pass
        self.out, self.name = out, name
        self.pos, self.uv = (np.concatenate([q[k] for q in parts]) for k in (0, 1))
        self.where, self.tri = rasterise(self.pos, self.uv)
        self.mask = self.tri >= 0
        self.p = self.where[self.mask].astype(np.float64)
        e, f = self.pos[:, 1] - self.pos[:, 0], self.uv[:, 1] - self.uv[:, 0]
        self.texel = float(np.median(np.linalg.norm(e, axis=1) / np.maximum(np.linalg.norm(f, axis=1), 1e-9))) / SIZE  # metres
        self.height = np.zeros(len(self.p))

    def load(self, channel):
        a = np.asarray(Image.open(os.path.join(self.out, f"mesh_{self.name}_{channel}.png")).convert("RGB").resize((SIZE, SIZE)))
        return a[self.mask] / 255.0

    def save(self, channel, v):
        full = np.zeros((SIZE, SIZE) + v.shape[1:], np.float32)
        full[self.mask] = v
        # spread the charts outwards, so mip levels never pull in the background
        idx = ndimage.distance_transform_edt(~self.mask, return_distances=False, return_indices=True)
        full = full[tuple(idx)]
        Image.fromarray((np.clip(full, 0, 1) * 255 + 0.5).astype(np.uint8)).save(os.path.join(self.out, f"mesh_{self.name}_{channel}.png"))

    def save_normal(self, strength=1.0):
        h = np.zeros((SIZE, SIZE))
        h[self.mask] = self.height
        idx = ndimage.distance_transform_edt(~self.mask, return_distances=False, return_indices=True)
        dy, dx = np.gradient(ndimage.gaussian_filter(h[tuple(idx)], 0.7), self.texel)
        n = np.stack([-dx * strength, dy * strength, np.ones_like(dx)], -1)  # rows run down, +Y is up
        self.save("normal", (n / np.linalg.norm(n, axis=-1, keepdims=True) * 0.5 + 0.5)[self.mask])


def scratches(m, rnd, count, length, width):
    """0-1 gouge depth: straight, tapering, mostly along the hull (X)."""
    out = np.zeros(len(m.p))
    for i in rnd.integers(0, len(m.p), count):
        a, d = m.p[i], np.array([1.0, rnd.normal(0, 0.25), rnd.normal(0, 0.3)])
        d, L, w = d / np.linalg.norm(d), rnd.uniform(*length), rnd.uniform(*width)
        near = np.nonzero(np.abs(m.p - a).max(1) < L)[0]
        q = m.p[near] - a
        t = q @ d
        off = q - t[:, None] * d
        off[:, 1] *= 0.4  # the hull curves away from a straight line
        taper = np.clip(1 - np.abs(t) / (L / 2), 0, 1)
        out[near] = np.maximum(out[near], step(1.0, 0.3, np.linalg.norm(off, axis=1) / (w * np.sqrt(taper) + 1e-6)) * (taper > 0))
    return out


def stencil(m, col, text, x, z, height, tone):
    """Worn stencil paint on both flanks, `height` metres tall, centred on (x, z)."""
    from PIL import ImageDraw, ImageFont
    im = Image.new("L", (1024, 512))
    font = ImageFont.truetype("impact.ttf", 420)
    ImageDraw.Draw(im).text((512, 256), text, 255, font, anchor="mm")
    a = np.asarray(im) / 255.0
    s = 300 / height  # the digits are about 300 px tall
    side = np.where(m.p[:, 1] < 0, 1, -1)  # reads the right way round from either side
    u, v = (512 + (m.p[:, 0] - x) * s * side).astype(int), (256 - (m.p[:, 2] - z) * s).astype(int)
    ok = (u >= 0) & (u < 1024) & (v >= 0) & (v < 512)
    k = np.zeros(len(m.p))
    k[ok] = a[v[ok], u[ok]]
    k *= step(0.72, 0.56, fbm(m.p * 5, 5, 300)) * 0.85
    return mix(col, tone, k)


def skull(m, col, y, z, size):
    """A crude hand-painted skull and crossbones on the bay doors, centred on (y, z) and seen from -X."""
    from PIL import ImageDraw, ImageFilter
    im = Image.new("L", (1000, 1000))
    d = ImageDraw.Draw(im)
    for a, b in (((130, 610), (870, 930)), ((870, 610), (130, 930))):
        d.line([a, b], 255, 62)
        for x, w in (a, b):
            d.ellipse([x - 52, w - 58, x + 34, w + 28], fill=255), d.ellipse([x - 30, w - 24, x + 56, w + 62], fill=255)
    d.polygon([(210, 330), (240, 190), (340, 95), (500, 62), (660, 95), (760, 190), (790, 330), (770, 470), (700, 560), (672, 700), (328, 700), (300, 560), (230, 470)], fill=255)
    d.polygon([(292, 360), (350, 320), (450, 352), (456, 440), (400, 492), (312, 470)], fill=0)
    d.polygon([(708, 360), (650, 320), (550, 352), (544, 440), (600, 492), (688, 470)], fill=0)
    d.polygon([(500, 470), (462, 566), (492, 556), (508, 556), (538, 566)], fill=0)
    for x in range(366, 660, 54):
        d.line([(x, 612), (x + 4, 700)], 0, 13)
    d.line([(330, 622), (670, 622)], 0, 10)
    a = np.asarray(im.filter(ImageFilter.GaussianBlur(3))) / 255.0
    s = 1000 / size
    u, v = (500 - (m.p[:, 1] - y) * s).astype(int), (450 - (m.p[:, 2] - z) * s).astype(int)
    ok = (u >= 0) & (u < 1000) & (v >= 0) & (v < 1000)
    k = np.zeros(len(m.p))
    k[ok] = a[v[ok], u[ok]]
    drips = step(0.62, 0.70, fbm(m.p * [1, 9, 0.5], 4, 320)) * 0.25
    k = np.clip(k * step(0.66, 0.44, fbm(m.p * 1.6, 6, 310)) + drips * (k > 0), 0, 1) * 0.92
    return mix(col, [0.72, 0.68, 0.59], k)


def steel(m, tone=0.30, rust=0.5, soot=None, plates=None, hits=0, cuts=0, paint=0.0, mark=None, door=None, grid=None, seed=0):
    """Dark worn steel. plates: (metres along X, courses round it) of lapped plating with seams and rivets.
    soot: (x where it starts, x where it is thick). paint: how much of the old red is left."""
    rnd = np.random.default_rng(9 + seed)
    p, s = m.p, seed * 100
    big, fine = fbm(p * 0.8, 5, 1 + s), fbm(p * 7, 5, 5 + s)
    brushed = fbm(p * [2, 16, 16], 4, 10 + s)
    col = np.full((len(p), 3), 1.0) * [tone, tone * 0.99, tone * 0.97] * (0.62 + 0.5 * big + 0.3 * brushed)[:, None]
    rough = 0.34 + 0.34 * big + 0.16 * fine
    metal = np.full(len(p), 0.9)
    h = 0.035 * fbm(p * 0.9, 3, 15 + s) + 0.003 * fine
    if plates:
        lx, n = plates
        a = np.arctan2(p[:, 2], p[:, 1]) / (2 * np.pi) * n
        row = np.floor(p[:, 0] / lx).astype(int)
        a = a + 0.5 * (row % 2)  # brick-laid
        cell = np.stack([row, np.floor(a).astype(int) % n, np.zeros(len(p), int)], 1)
        shade = hashed(cell, 40 + s)
        col = col * (0.72 + 0.56 * shade)[:, None]  # every plate came from somewhere else
        rough = np.clip(rough + 0.22 * (hashed(cell, 41 + s) - 0.5), 0.2, 0.95)
        r = np.hypot(p[:, 1], p[:, 2])
        dx = np.abs((p[:, 0] / lx + 0.5) % 1 - 0.5) * lx
        da = np.abs((a + 0.5) % 1 - 0.5) * 2 * np.pi * r / n
        seam = np.maximum(step(0.028, 0.006, dx), step(0.028, 0.006, da))
        h = h - 0.014 * seam + 0.012 * (shade - 0.5)
        col = mix(col, [0.03, 0.026, 0.024], 0.85 * seam)
        rough = mix(rough, 0.95, seam)
        # rivets along the lengthwise seams (the ring frames carry real ones), and a dirty halo round each
        t = np.abs((p[:, 0] / 0.17 + 0.5) % 1 - 0.5) * 0.17
        dr = np.hypot(t, da - 0.075)
        riv = step(0.026, 0.014, dr)
        h = h + 0.012 * riv
        col = mix(mix(col, [0.05, 0.04, 0.035], 0.5 * step(0.06, 0.028, dr)), [0.42, 0.41, 0.40], 0.55 * riv)
    if grid:  # flat plating on walls and boxes: `grid` metres a plate, with a seam and a row of rivets
        q = p / [grid, grid, grid * 0.8] + 0.37
        shade = hashed(np.floor(q).astype(np.int64), 45 + s)
        d = np.abs((q + 0.5) % 1 - 0.5) * [grid, grid, grid * 0.8]
        near = np.sort(d, 1)
        seam = step(0.05, 0.012, near[:, 0])
        riv = step(0.05, 0.03, np.hypot(near[:, 0] - 0.13, np.abs((near[:, 1] / 0.3 + 0.5) % 1 - 0.5) * 0.3))
        col = col * (0.6 + 0.7 * shade)[:, None]
        h = h - 0.03 * seam + 0.025 * riv
        col, rough = mix(col, [0.02, 0.018, 0.016], 0.85 * seam), mix(rough, 0.95, seam)
        col = mix(col, [0.35, 0.34, 0.33], 0.4 * riv)
    if paint:
        left = step(0.55, 0.60, fbm(p * 0.7, 6, 60 + s) + 0.10 * (fine - 0.5)) * paint
        col = mix(col, np.array([0.27, 0.055, 0.045]) * (0.6 + 0.7 * fine)[:, None], left)
        metal, rough = mix(metal, 0.15, left), mix(rough, 0.72, left)
        h = h + 0.002 * left
    if mark:
        col = stencil(m, col, *mark, [0.62, 0.60, 0.55])
    if door:
        col = skull(m, col, *door)
    # rust blooms at random and bleeds straight down in runs
    runs = step(0.50, 0.74, fbm(p * [6, 6, 0.55], 5, 70 + s)) * step(0.35, 0.65, fbm(p * 0.9, 3, 75 + s))
    bloom = step(0.60, 0.74, fbm(p * 2.1, 6, 80 + s))
    rusty = np.array([0.30, 0.115, 0.04]) * (0.45 + 0.9 * fine)[:, None]
    k = np.clip(rust * (0.65 * runs + 1.0 * bloom), 0, 1)
    col, metal, rough = mix(col, rusty, k), mix(metal, 0.15, k), mix(rough, 0.92, k)
    h = h - 0.004 * k * fine
    grime = step(0.42, 0.75, fbm(p * [2.5, 2.5, 0.8], 5, 90 + s))
    col, rough = mix(col, [0.035, 0.03, 0.027], 0.6 * grime), mix(rough, 0.85, 0.6 * grime)
    # rubbed bright along the edges of every part
    edge = ndimage.distance_transform_edt(m.mask)[m.mask] * m.texel
    rub = step(0.03, 0.0, edge) * step(0.45, 0.65, fbm(p * 3, 4, 95 + s))
    col, rough = mix(col, [0.45, 0.44, 0.43], 0.6 * rub), mix(rough, 0.35, 0.6 * rub)
    if cuts:
        cut = np.maximum(scratches(m, rnd, cuts, (0.5, 3.0), (0.010, 0.03)), 0.8 * scratches(m, rnd, 4 * cuts, (0.15, 0.9), (0.005, 0.012)))
        col, metal, rough = mix(col, [0.50, 0.49, 0.47], 0.8 * cut), mix(metal, 0.95, cut), mix(rough, 0.3, cut)
        h = h - 0.010 * cut
    if hits:  # a dark crater with a bright torn lip and a scorched halo
        ragged = 1 + 0.9 * (fbm(p * 8, 3, 110 + s) - 0.5)
        for i in rnd.integers(0, len(p), hits):
            r = rnd.uniform(0.04, 0.15)
            d = np.linalg.norm(p - p[i], axis=1) / r * ragged
            halo, lip, hole = step(5.0, 0.8, d), step(1.45, 1.1, d), step(1.0, 0.8, d)
            col = mix(mix(mix(col, [0.02, 0.018, 0.016], 0.8 * halo), [0.5, 0.48, 0.46], lip), [0.008, 0.008, 0.008], hole)
            metal, rough = mix(metal, 0.9, lip * (1 - hole)), mix(mix(rough, 0.95, halo), 0.4, lip * (1 - hole))
            h = h + r * (0.12 * lip - 0.5 * hole)
    if soot:
        k = step(soot[0], soot[1], p[:, 0] + 1.8 * (fbm(p * [0.5, 1.6, 1.6], 4, 120 + s) - 0.5))
        col, rough = mix(col, [0.018, 0.016, 0.015], 0.85 * k), mix(rough, 0.95, 0.8 * k)
    m.height = h
    m.save("baseColor", col)
    m.save("roughness", rough)
    m.save("metallic", metal)
    m.save_normal()


# kind (the part of a material's name before the first _) -> how it is painted; "station" glbs use the second table
KINDS = {
    "hull": dict(tone=0.36, rust=0.32, soot=(-2.0, -5.0), plates=(1.3, 14), hits=16, cuts=60, paint=0.30, seed=1),
    "plate": dict(tone=0.27, rust=0.8, soot=(-2.0, -5.0), cuts=25, seed=2),
    "iron": dict(tone=0.20, rust=0.6, cuts=10, seed=3),
    "gun": dict(tone=0.16, rust=0.25, cuts=20, seed=4),
    "engine": dict(tone=0.24, rust=0.7, soot=(-4.6, -7.4), cuts=12, seed=5),
    "dock": dict(tone=0.20, rust=0.75, grid=2.2, cuts=30, hits=10, seed=6),
}
OWN = {"hull_sail": dict(plates=None, hits=5, mark=("70", 3.65, 3.42, 1.05), paint=0.4), "hull_planes": dict(plates=None, hits=4), "hull_tanks": dict(plates=(1.3, 5), paint=0.7),
       "dock_doorl": dict(door=(10, 6.4, 9.6)), "dock_doorr": dict(door=(10, 6.4, 9.6)), "dock_hulka": dict(seed=7, rust=1.0), "dock_hulkb": dict(seed=8), "dock_hulkc": dict(seed=9)}


def materials(glb):
    data = open(glb, "rb").read()
    return {x["name"] for x in json.loads(data[20:20 + struct.unpack_from("<I", data, 12)[0]]).get("materials", [])}


def main():
    global SIZE
    out, glbs = sys.argv[1], [a for a in sys.argv[2:] if a.endswith(".glb")]
    os.makedirs(out, exist_ok=True)
    only = sys.argv[sys.argv.index("--only") + 1] if "--only" in sys.argv else ""
    for name in sorted({n for g in glbs for n in materials(g) if n.startswith(only)}):
        kind = name.split("_")[0]
        if kind not in KINDS or "_" not in name:
            continue
        SIZE = 2048 if name in ("hull_hull", "dock_frame") else 1024
        if "--draft" in sys.argv:
            SIZE //= 2
        steel(Maps(out, name, glbs), **{**KINDS[kind], **OWN.get(name, {})})
        print("painted", name, SIZE, flush=True)


if __name__ == "__main__":
    main()
