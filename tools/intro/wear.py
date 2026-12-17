"""Wear for the tug: worn ceramic on the tiles, and battle damage on the red plating.

python wear.py <tex dir> <glb> [<glb> ...]
Paints by where each texel sits on the ship (not by its place in the UV map), so a scratch or the soot runs on across
plates and seams. `ceramic` is made here from nothing; `hull_rust` goes over what texture.py exported.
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


def ceramic(m):
    rnd = np.random.default_rng(5)
    p, n_tri = m.p, len(m.pos)
    # which tile each texel is on: triangles that share corners
    key = np.unique(np.round(m.pos.reshape(-1, 3), 3), axis=0, return_inverse=True)[1].reshape(n_tri, 3)
    from scipy.sparse import coo_matrix
    from scipy.sparse.csgraph import connected_components
    nv = key.max() + 1
    g = coo_matrix((np.ones(2 * n_tri), (np.r_[key[:, 0], key[:, 1]], np.r_[key[:, 1], key[:, 2]])), (nv, nv))
    count, label = connected_components(g, directed=False)
    tile = label[key[:, 0]][m.tri[m.mask]]
    tone, burnt, broken = rnd.normal(0, 0.05, count)[tile], (rnd.random(count) < 0.14)[tile], (rnd.random(count) < 0.45)[tile]
    edge = ndimage.distance_transform_edt(m.mask)[m.mask] * m.texel  # metres to the tile's edge

    col = mix(np.full((len(p), 3), 1.0) * [0.80, 0.765, 0.69], [0.66, 0.60, 0.50], fbm(p * 1.3, 4, 1))  # uneven, yellowed glaze
    col = col * (1 + tone)[:, None]
    grime = step(0.42, 0.72, fbm(p * [1.2, 4.5, 4.5], 5, 20))  # smears trail aft along the hull
    col = mix(col, [0.30, 0.25, 0.20], 0.55 * grime)
    col = mix(col, [0.27, 0.22, 0.18], 0.75 * step(0.10, 0.0, edge + 0.07 * (fbm(p * 9, 3, 30) - 0.5)))  # dirt in the joints
    rust = step(0.60, 0.72, fbm(p * [5, 5, 0.9], 4, 40)) * step(0.35, 0.0, edge)  # runs down from the plate behind
    col = mix(col, [0.43, 0.19, 0.08], 0.6 * rust)
    scorch = np.clip(burnt * step(0.2, 0.6, fbm(p * 2.2, 4, 50)) + step(-2.6, -5.2, p[:, 0] + 1.2 * (fbm(p * 1.5, 4, 55) - 0.5)), 0, 1)
    col = mix(col, [0.085, 0.075, 0.07], 0.8 * scorch)
    rough = 0.42 + 0.3 * grime + 0.3 * scorch + 0.08 * fbm(p * 14, 3, 60)
    # crazing over everything, deep cracks in the broken ones
    fine, deep = step(0.035, 0.0, cracks(p * 7, 70)), broken * step(0.035, 0.008, cracks(p * 1.9 + 0.1 * fbm(p * 6, 3, 75)[:, None], 80))
    col = mix(col, [0.22, 0.18, 0.15], 0.3 * fine)
    col = mix(col, [0.05, 0.045, 0.04], 0.95 * deep)
    # chips: along the edges and corners, and a few pits; the dark porous core shows
    chip = step(0.0, 0.012, 0.085 * step(0.5, 0.72, fbm(p * 4.5, 4, 90)) + 0.02 * broken - edge)
    chip = np.maximum(chip, step(0.735, 0.75, fbm(p * 5.5, 4, 95)))
    col = mix(col, np.array([0.17, 0.15, 0.135]) * (0.6 + 0.8 * fbm(p * 22, 3, 99))[:, None], chip)
    rough = mix(rough, 0.95, chip)
    m.height = -0.018 * chip - 0.012 * deep - 0.002 * fine + 0.002 * fbm(p * 6, 3, 100)
    m.save("baseColor", col)
    m.save("roughness", rough)
    m.save("metallic", np.zeros(len(p)))
    m.save_normal()


def hull(m):
    rnd = np.random.default_rng(9)
    p = m.p
    col, rough, metal = m.load("baseColor"), m.load("roughness")[:, 0], m.load("metallic")[:, 0]
    paint = mix(np.full((len(p), 3), 1.0) * [0.47, 0.155, 0.105], [0.36, 0.17, 0.13], step(0.35, 0.65, fbm(p * 0.9, 4, 1)))  # sun-faded red
    col = mix(col, paint, np.full(len(p), 0.7))
    col = mix(col, [0.20, 0.10, 0.07], 0.55 * step(0.45, 0.75, fbm(p * [4.5, 4.5, 0.7], 5, 10)))  # grime runs
    # paint gone in patches: rust at the rim, bare steel inside
    bare = fbm(p * 1.7, 6, 20) + 0.10 * (fbm(p * 11, 3, 25) - 0.5)
    rust, steel = step(0.535, 0.565, bare), step(0.585, 0.605, bare)
    rusty = mix(np.full((len(p), 3), 1.0) * [0.40, 0.17, 0.06], [0.19, 0.08, 0.04], fbm(p * 9, 4, 30))
    steely = np.array([0.40, 0.385, 0.37]) * (0.55 + 0.7 * fbm(p * [3, 14, 14], 4, 40))[:, None]
    col = mix(mix(col, rusty, rust), steely, steel)
    metal, rough = mix(mix(metal * 0.3, 0.1, rust), 0.85, steel), mix(mix(0.6 + 0.2 * rough, 0.92, rust), 0.5, steel)
    h = -0.006 * rust - 0.004 * steel + 0.02 * fbm(p * 1.1, 3, 50)  # and the plating is dented
    # gouges from scraping past things
    cut = np.maximum(scratches(m, rnd, 60, (0.4, 2.4), (0.012, 0.035)), 0.8 * scratches(m, rnd, 220, (0.15, 0.8), (0.006, 0.014)))
    col, metal, rough = mix(col, [0.52, 0.50, 0.47], 0.85 * cut), mix(metal, 0.9, cut), mix(rough, 0.38, cut)
    h = h - 0.012 * cut
    # hits: a dark crater with a bright torn lip and a scorched halo
    ragged = 1 + 0.9 * (fbm(p * 8, 3, 60) - 0.5)
    for i in rnd.integers(0, len(p), 34):
        r = rnd.uniform(0.05, 0.17)
        d = np.linalg.norm(p - p[i], axis=1) / r * ragged
        halo, lip, hole = step(4.0, 0.8, d), step(1.45, 1.1, d), step(1.0, 0.8, d)
        col = mix(mix(mix(col, [0.05, 0.04, 0.035], 0.75 * halo), [0.5, 0.47, 0.44], lip), [0.02, 0.018, 0.016], hole)
        metal, rough = mix(metal, 0.8, lip * (1 - hole)), mix(mix(rough, 0.95, halo), 0.45, lip * (1 - hole))
        h = h + r * (0.12 * lip - 0.5 * hole)
    soot = step(-2.8, -5.4, p[:, 0] + 1.6 * (fbm(p * 1.3, 4, 70) - 0.5))  # towards the engine
    col, rough = mix(col, [0.045, 0.04, 0.038], 0.8 * soot), mix(rough, 0.95, soot)
    m.height = h
    m.save("baseColor", col)
    m.save("roughness", rough)
    m.save("metallic", metal)
    m.save_normal()


def main():
    global SIZE
    out, glbs = sys.argv[1], [a for a in sys.argv[2:] if a.endswith(".glb")]
    if "--draft" in sys.argv:  # a quarter of the texels, for checking the look
        SIZE = 1024
    ceramic(Maps(out, "ceramic", glbs))
    hull(Maps(out, "hull_rust", glbs))
    print("wear: ceramic, hull_rust")


if __name__ == "__main__":
    main()
