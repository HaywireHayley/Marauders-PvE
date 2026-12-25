"""Write shots.json (the intro's timeline) and rocks.json (the tumbling asteroids) from the settings below.

python make_shots.py   -- run after changing the timeline; build.py reads both files.
Timeline (30 fps, END frames): 1-90 cold open (dark pass, ignition at IGNITE), 91-180 asteroid field,
181-360 fly-past, 361-540 chase, 541-END the pirate welcome, docking and the bay doors shutting; warp() then
trims that onto the 20 s cut (WARP), and the outpost stays hidden until the chase (REVEAL).
"""
import json
import math
import os
import random

HERE = os.path.dirname(os.path.abspath(__file__))
IGNITE = 50
SCAN = 440    # the searchlight finds the ship (about 75 m out, in the chase shot)
GREEN = 565
END = 840     # 28 s
SHUT = (708, 738)
DOCKED = 640   # the engine cuts and the ship coasts in
REVEAL = 360  # the outpost (and its lights, doors, turrets) stays out of the scene until the chase
WIDE = 690    # the wide cut for the slam
# Panel 3 trim (about 20 s): the scene is keyed on the old 28 s frames above, then warped onto the cut below.
# Old frame -> new frame: cold open and field 3 s + 2.5 s, fly-past 4 s, chase 3 s, dock 2.5 s, the slam at full speed.
WARP = [(1, 1), (90, 90), (180, 165), (360, 285), (540, 375), (SHUT[0], 450), (SHUT[1], 480), (END, 582)]
CUT_END = 630  # 21 s; the frames after the slam hold the wide shot under the hum, logo and disclaimer  # bay doors slam behind the ship at 24.6 s; then a silent hold, a wide frame and the logo   # scan done: stop lights turn green, turrets stand down
FAR = [0, 0, -5000]  # where hidden things wait: far enough that a point light there adds nothing


def wf(f):
    for (a, x), (b, y) in zip(WARP, WARP[1:]):
        if a <= f <= b:
            return x + (y - x) * (f - a) / (b - a)
    return f - END + WARP[-1][1] if f > END else f


def warp(d):
    """Move every key and cut from the old timeline onto the trimmed one."""
    def wk(v):
        if isinstance(v, list) and v and isinstance(v[0], list) and len(v[0]) == 2 and isinstance(v[0][1], list):
            out, last = {}, None
            for f, x in v:
                n = round(wf(f))
                if last and max(abs(p - q) for p, q in zip(last, x)) > 2000:  # to or from FAR: jump between two frames,
                    out.pop(n, None)  # with the shutter shut, or it smears (and a dropped key made it slide for seconds)
                    out[n - 0.51], out[n - 0.5] = last, x
                out[n], last = x, x
            return [[f, x] for f, x in sorted(out.items())]
        return v
    for grp in d["groups"].values():
        for k in ("loc", "rot"):
            if k in grp:
                grp[k] = wk(grp[k])
    for c in d["cameras"]:
        c["start"] = round(wf(c["start"]))
        for k in ("eye", "target"):
            if k in c:
                c[k] = wk(c[k])


def hide_until(grp, f):
    """Park a group at FAR before frame f, then let it carry on from where it would have been."""
    loc = grp.get("loc", [0, 0, 0])
    here = ship_at(f, {"loc": loc}) if loc and isinstance(loc[0], list) else loc
    later = [k for k in loc if k[0] > f] if loc and isinstance(loc[0], list) else []
    grp["loc"] = [[1, FAR], [f - 1, FAR], [f, list(here)]] + later


def keys(*pairs):
    return [[f, list(v)] for f, v in pairs]


def ship_at(f, ship):
    k = ship["loc"]
    for (f0, a), (f1, b) in zip(k, k[1:]):
        if f0 <= f <= f1:
            t = (f - f0) / (f1 - f0)
            return [a[i] + (b[i] - a[i]) * t for i in range(3)]
    return k[-1][1] if f > k[-1][0] else k[0][1]


def clamp_aim(r):
    """Keep a turret facing out of the rock (-X): yaw within 55 degrees of it, pitch between -8 and 40."""
    yaw = (r[2] + 180) % 360 - 180
    yaw = max(-55, min(55, yaw)) if abs(yaw) < 90 else (max(125, yaw) if yaw > 0 else min(-125, yaw))
    return [0, max(-8, min(40, r[1])), yaw]


def aim(src, dst):
    """Euler rotation (degrees) that points a -X barrel at dst: pitch about Y, then yaw about Z."""
    d = [dst[i] - src[i] for i in range(3)]
    yaw = math.degrees(math.atan2(d[1], d[0])) - 180
    pitch = math.degrees(math.asin(d[2] / math.dist(src, dst)))
    return [0, round(pitch, 2), round(yaw, 2)]


def main():
    d = json.load(open(os.path.join(HERE, "shots_base.json")))
    d["frames"] = [1, END]
    ship = d["groups"]["ship"]
    ship["loc"] = [k for k in ship["loc"] if k[0] < 690] + [[690, [138, 10, 4.4]], [706, [149, 10, 4.1]], [740, [155, 10, 4.1]], [END, [156, 10, 4.1]]]
    # Bank through the fly-past (roll is X), level out for the chase.
    ship["rot"] = [[1, [-6, 0, 0]], [181, [4, 0, 0]], [235, [-26, 0, 0]], [300, [14, 0, 2]], [360, [-8, 0, 0]], [540, [5, 0, 0]], [690, [0, 0, 0]], [END, [0, 0, 0]]]
    g = d["groups"]

    # Cold open: the plumes wait inside the drum, then shoot out; a flash and a hot light swing in at ignition.
    g["plumes"] = {"parent": "ship", "loc": keys((1, [9, 0, 0]), (IGNITE, [9, 0, 0]), (IGNITE + 6, [0, 0, 0]), (DOCKED - 8, [0, 0, 0]), (DOCKED, [4, 0, 0]))}
    g["flash"] = {"parent": "ship", "loc": keys((1, FAR), (IGNITE - 1, FAR), (IGNITE, [-7.2, 0, 0]), (IGNITE + 7, [-7.2, 0, 0]), (IGNITE + 8, FAR))}
    g["flare"] = {"parent": "ship", "loc": keys((1, FAR), (IGNITE - 1, FAR), (IGNITE, [-10, 0, 0]))}
    # Someone aboard: the periscope scans, snaps round to the near-miss rock (frames 244-258), follows it, looks ahead.
    g["periscope"] = {"parent": "ship", "loc": [3.6, -0.25, 4.6],
                      "rot": keys((1, [0, 0, 20]), (90, [0, 0, -20]), (200, [0, 0, -35]), (222, [0, 0, -35]), (236, [0, 0, -125]),
                                  (250, [0, 0, -95]), (262, [0, 0, -60]), (285, [0, 0, -60]), (315, [0, 0, 0]), (END, [0, 0, 0]))}
    blink = []
    for f in range(1, CUT_END + 1, 30):  # 8 frames on, 22 off; laid out on the final (warped) timeline
        blink += [(f, [0, 0, 0]), (f + 7, [0, 0, 0]), (f + 8, FAR), (f + 29, FAR)]
    blink_loc = keys(*blink)

    # Pirate welcome: turrets track the ship, a searchlight sweeps onto it, bay strips light from the mouth inward.
    for name, pos in (("turret_a", [141, 0, 16.6]), ("turret_b", [141, 20, 16.6])):
        rot = [(f, clamp_aim(aim(pos, ship_at(min(f + 8, END), ship)))) for f in range(361, GREEN, 15)]  # lags a little
        rest = [0, 35, rot[-1][1][2] + (25 if name == "turret_a" else -25)]  # stand down: barrels up and aside
        g[name] = {"loc": pos, "rot": keys((1, rot[0][1]), *rot, (GREEN + 20, rest))}
    lamp = [143, 10, 15.2]
    # The lamp sits on the rock's -X face, so every target is out in front of it (x well below 143): across the
    # approach lane one way, back the other, then onto the ship.
    sweep = [(380, [70, 45, 22]), (410, [60, -25, 6]), (SCAN, None)]
    beam_rot, spot = [], []
    for f, tgt in sweep:
        tgt = tgt or [c + o for c, o in zip(ship_at(f, ship), [0, 0, 1])]
        beam_rot.append((f, aim(lamp, tgt)))
        spot.append((f, [lamp[i] + (tgt[i] - lamp[i]) * 0.85 for i in range(3)]))
    for f in range(SCAN + 15, GREEN + 1, 15):
        tgt = [c + o for c, o in zip(ship_at(f, ship), [0, 0, 1])]
        beam_rot.append((f, aim(lamp, tgt)))
        spot.append((f, [lamp[i] + (tgt[i] - lamp[i]) * 0.85 for i in range(3)]))
    beam_rot.sort(key=lambda k: k[0])
    # aim() gives yaw in (-360, 0]: unwrap each key to within 180 degrees of the last, or the interpolation can swing
    # the long way round, through the rock (it did, from -37 to -354). Then check the beam always faces out of it.
    for i, (f, r) in enumerate(beam_rot):
        yaw = (r[2] + 180) % 360 - 180
        if i:
            prev = beam_rot[i - 1][1][2]
            yaw += 360 * round((prev - yaw) / 360)
        beam_rot[i] = (f, [r[0], r[1], round(yaw, 2)])
        assert abs((yaw + 180) % 360 - 180) <= 60, f"searchlight points into the rock at frame {f}: yaw {yaw}"
    spot.sort(key=lambda k: k[0])
    g["beam"] = {"loc": keys((1, FAR), (379, FAR), (380, lamp), (GREEN + 5, lamp), (GREEN + 6, FAR)), "rot": keys((1, beam_rot[0][1]), *beam_rot)}
    g["spot"] = {"loc": keys((1, spot[0][1]), *spot, (GREEN + 5, spot[-1][1]), (GREEN + 6, FAR))}
    g["red"] = {"loc": keys((1, [0, 0, 0]), (GREEN - 1, [0, 0, 0]), (GREEN, FAR))}
    g["green"] = {"loc": keys((1, FAR), (GREEN - 1, FAR), (GREEN, [0, 0, 0]))}
    a, b = SHUT  # ease shut: fast start, slow last half-metre, then a small bounce
    for name, s in (("door_l", -1), ("door_r", 1)):
        g[name] = {"loc": keys((1, [0, 8.6 * s, 0]), (a, [0, 8.6 * s, 0]), (a + 20, [0, 1.2 * s, 0]), (b - 4, [0, 0, 0]),
                               (b - 1, [0, 0.25 * s, 0]), (b, [0, 0, 0]))}
    g["sparks"] = {"loc": keys((1, FAR), (b - 1, FAR), (b, [0, 0, 0]), (b + 9, [-1.6, 0, 0]), (b + 10, FAR))}
    g["cargo"] = {"loc": keys(*[(f, [0, 0.0, (-0.8 if (f // 60) % 2 else 0.6)]) for f in range(1, END + 1, 60)]),
                  "rot": keys(*[(f, [(6 if (f // 75) % 2 else -6), 0, 0]) for f in range(1, END + 1, 75)])}
    # A skiff leaves the station during the chase and the welcome: out of the bay area, off to the upper left.
    g["drone"] = {"loc": keys((1, [150, 40, 22]), (400, [150, 40, 22]), (560, [95, 52, 34]), (700, [40, 70, 48])),
                  "rot": [0, -12, 160]}
    for i, f in enumerate([GREEN + 10, GREEN + 22, GREEN + 34, GREEN + 50], 1):
        g[f"bay{i}"] = {"loc": keys((1, FAR), (f - 1, FAR), (f, [0, 0, 0]))}
    g["bayflood"] = {"loc": keys((1, FAR), (GREEN + 49, FAR), (GREEN + 50, [0, 0, 0]))}

    # Weather: dust drifts toward the camera fast enough for motion blur to streak it.
    g["dust"] = {"loc": keys((1, [60, 10, 0]), (END, [-60, -10, 0]))}

    # Tumbling asteroids: one model and group each, centred, spinning slowly about a random axis.
    rnd = random.Random(7)
    rocks = []
    segs = [s for c in d["cull"] for s in c["segments"]]
    d["cull"] = []  # the renderer culls by a part's own bounds, which are centred here, so cull by position instead

    # Keep the chase calm: clear a wide corridor from the chase camera's path to the station.
    chase = [(ship_at(f, ship), [146, 10, 7]) for f in range(361, 541, 45)]

    segs = segs + [[[68, -30, 19], [150, 10, 9]]] * 1
    wide = ([66, -31, 20], [146, 10, 10])

    def near_sight(p):
        if math.dist(p, wide[0]) < 60:  # nothing hanging in front of the last shot
            return True
        for a, b in chase:
            ab = [b[k] - a[k] for k in range(3)]
            t = max(0, min(1, sum((p[k] - a[k]) * ab[k] for k in range(3)) / sum(x * x for x in ab)))
            if math.dist(p, [a[k] + ab[k] * t for k in range(3)]) < 34:
                return True
        for a, b in segs:
            ab = [b[k] - a[k] for k in range(3)]
            t = max(0, min(1, sum((p[k] - a[k]) * ab[k] for k in range(3)) / sum(x * x for x in ab)))
            if math.dist(p, [a[k] + ab[k] * t for k in range(3)]) < 11:
                return True
        return False
    while len(rocks) < 20:  # panel 3: half the rocks, so the chase frame reads
        i = len(rocks)
        pos = [round(rnd.uniform(-40, 120), 2), round(rnd.uniform(-60, 60), 2), round(rnd.uniform(-25, 25), 2)]
        if near_sight(pos):
            continue
        scl = [round(1.5 + rnd.random() * 5, 2), round(1.2 + rnd.random() * 4, 2), round(1.0 + rnd.random() * 3.5, 2)]
        r0 = [rnd.uniform(0, 360) for _ in range(3)]
        rate = [rnd.uniform(-0.6, 0.6) for _ in range(3)]
        rocks.append({"name": f"rock_{i:02d}", "proto": i % 3 + 1, "scale": scl})
        g[f"rock_{i:02d}"] = {"loc": pos, "rot": keys((1, [round(a, 2) for a in r0]),
                                                      (END, [round(a + r * (END - 1), 2) for a, r in zip(r0, rate)]))}

    # Near miss: one big rock tumbles across the fly-past camera's view, between it and the ship.
    rocks.append({"name": "rock_near", "proto": 2, "scale": [3.2, 2.6, 2.2]})
    g["rock_near"] = {"loc": keys((1, FAR), (243, FAR), (244, [-9, -13, 6]), (258, [7, -8, -7]), (259, FAR)),
                      "rot": keys((244, [10, 30, 0]), (258, [70, 90, 40]))}
    models = [m for m in d["models"] if m["glb"] not in ("field.glb", "plumes.glb")]
    for m in models:
        if m.get("textures"):
            m["textures"] = {"dir": "tex"}
    for m in models:  # the outpost is its own group so it can wait out of sight until the chase reveals it
        if m["glb"] == "station.glb":
            m["group"] = "station"
    g["station"] = {"loc": [0, 0, 0]}
    for name in ("station", "red", "door_l", "door_r", "cargo", "turret_a", "turret_b", "drone"):
        hide_until(g[name], REVEAL)
    models += [{"glb": "plumes.glb", "group": "plumes"}, {"glb": "dust.glb", "group": "dust"}]
    models += [{"glb": f"fx/{n}.glb", "group": n} for n in ("flash", "blink", "beam", "bay1", "bay2", "bay3", "bay4", "red", "green", "sparks", "cargo", "drone", "periscope")]
    models += [{"glb": f"fx/{n}.glb", "group": n, "textures": {"dir": "tex"}} for n in ("door_l", "door_r")]
    models += [{"glb": "fx/turret.glb", "group": "turret_a"}, {"glb": "fx/turret.glb", "group": "turret_b"}]
    models += [{"glb": f"rocks/{r['name']}.glb", "group": r["name"]} for r in rocks]
    d["models"] = models

    d["lights"] += [{"type": "point", "pos": [0, 0, 0], "group": "flare", "color": [1.0, 0.6, 0.3], "energy": 4000},
                    {"type": "point", "pos": [0, 0, 0], "group": "spot", "color": [1.0, 0.95, 0.85], "energy": 30000, "shadow": True}]
    for L in d["lights"]:  # the bay floods only come on with the back wall
        if L.get("type") == "point" and L.get("pos", [0])[0] > 140 and "group" not in L:
            L["group"] = "bayflood"
    d["materials"]["beam"] = {"emissive": [0.42, 0.46, 0.5], "fade": {"axis": "x", "from": [1.0, 0.05], "to": [0.0, 0.0]}}

    c = d["cameras"]
    # Dock: push in during the welcome, hold on the slam, then pull wide so the station's scale lands.
    # Dock: push in through the welcome, then cut wide before the slam so the tug is small against the rock; hold there.
    c[-1]["eye"] = keys((540, [92, -24, 13]), (WIDE, [100, -20, 11]))
    c[-1]["target"] = [146, 10, 7]
    c.append({"start": WIDE, "lens": 34, "eye": keys((WIDE, [68, -30, 19]), (END, [62, -33, 21])),
              "target": keys((WIDE, [150, 10, 9.5]), (END, [151, 10, 10]))})
    chase_cam = next(x for x in c if x.get("parent") == "ship")
    chase_cam["eye"], chase_cam["target"] = [-30, -20, 12], [60, 0, 4]  # higher and wider: plume low, beam high
    c[0]["start"] = 91
    c[0]["eye"] = keys((91, [-10, -55, 10]), (180, [5, -48, 7]))
    c[1]["start"] = 181
    c[1]["eye"] = keys((181, [-14, -15, 4.5]), (232, [6, -30, -3.0]), (360, [18, -30, -1.5]))  # opens on the bow, then the side
    c.insert(0, {"start": 1, "lens": 32, "parent": "ship",
                 "eye": keys((1, [-3, -11, 1.5]), (IGNITE, [-4, -12, 1.5]), (90, [-1, -30, 6])), "target": [-8, 0, 0]})
    # Photo textures (fetch_textures.py) over the painted maps: they multiply the paint, so `tint` puts the light back.
    def photo(name, size, tint, saturation=0.6, bump=1.0):
        return {"from": f"photos/{name}", "size": size, "tint": [tint] * 3, "saturation": saturation, "bump": bump}
    steel = [photo("MetalPlates013", 2.3, 9.0)]
    for n in ("hull_hull", "hull_sail", "hull_tanks", "hull_planes", "plate_deck", "plate_hatches", "plate_bow", "plate_kit",
              "iron_frames", "gun_flak", "engine_engine", "engine_bell", "iron", "steel_bright", "crate"):
        d["materials"].setdefault(n, {})["tiles"] = steel
    for n in ("dock_frame", "dock_floor", "dock_ribs", "dock_cargo", "dock_hulka", "dock_hulkb", "dock_hulkc", "dock_blocks"):
        d["materials"][n] = {"tiles": [photo("Metal022", 4.5, 7.5, 0.7)]}
    for n in ("dock_doorl", "dock_doorr"):
        d["materials"][n] = {"tiles": [photo("MetalPlates013", 5.0, 9.0, 0.4)]}
    d["materials"]["rock"]["tiles"] = [photo("Rock030", 3.0, 9.0, 0.25, 1.4)]
    d["materials"]["station_rock"]["tiles"] = [photo("Rock030", 14.0, 9.0, 0.25, 1.6)]
    warp(d)
    g["blink"] = {"parent": "ship", "loc": blink_loc}
    d["frames"] = [1, CUT_END]
    # Smoke: thin soot off the engine, left hanging behind the ship.
    # Two fires (a white-hot one close in, an orange one that tears off behind), then the smoke.
    off = round(wf(DOCKED))  # the engine cuts before the ship reaches the bay
    def puffs(x, rate, life, speed, spread, radius, size, alpha, color, **kw):
        return dict({"group": "ship", "pos": [x, 0, 0], "frames": [IGNITE, off], "rate": rate, "life": life, "velocity": [speed, 0, 0],
                     "spread": spread, "radius": radius, "drag": 0.8, "turbulence": 0.8, "size": size, "alpha": alpha, "color": color}, **kw)
    d["particles"] = [
        puffs(-7.6, 8, 5, -34, 1.6, 0.45, [0.62, 0.32], [0.30, 0], [[1.9, 1.0, 0.45], [0.9, 0.26, 0.06]]),
        puffs(-8.6, 6, 10, -30, 2.6, 0.5, [0.55, 0.75], [0.20, 0], [[0.75, 0.24, 0.07], [0.12, 0.02, 0.006]], turbulence=2.0),
        puffs(-10, 1.6, 60, -9, 0.9, 0.5, [0.7, 3.2], [0.10, 0], [[0.12, 0.06, 0.035], [0.02, 0.022, 0.026]])]
    for c in d["cameras"]:  # hand-held, as if from another ship's gun camera
        c["shake"] = {"angle": 0.22, "offset": 0.05, "speed": 1.6, "seed": c["start"]}
    d["samples"] = 16  # fidelity: cleaner anti-aliasing and smoother motion blur
    d["shadows"] = {"size": 4096, "distance": 140}
    json.dump(d, open(os.path.join(HERE, "shots.json"), "w"), indent=1)
    json.dump({"rocks": rocks}, open(os.path.join(HERE, "rocks.json"), "w"), indent=1)
    print("shots.json:", len(models), "models,", len(g), "groups")


if __name__ == "__main__":
    main()
