#!/usr/bin/env python3
"""Reads bridge/attach_test_sweep.txt and bridge/attach_test_fire.txt (tools/attach_test/attach_test.lua) and checks them.

usage: python summarise.py <sweep file> [<fire file>]

Sweep checks (every build of every gun):
  - one actor per gun (n 1, copies 1)
  - a part built a slot actor (slots column lists the slot) or it says "(none)": a part that built nothing is listed
  - the magazine's MagAmmoAmount against the part's name (printed, to read: the table of docs/internals/ATTACHMENTS.md has the values)
  - the sight's FovModifier next to the gun's AdsFOV
  - suppressor verdict: radius 500 exactly when the muzzle class name says suppressor (or the fire socket does)
Fire checks: the aimed pitch climb of each build against the bare gun, ratio against (V + adj) / V with V = the gun's VerticalRecoilADS.
"""
import re
import sys
from collections import defaultdict


def fields(line):
    parts = [p.strip() for p in line.split("|")]
    out = {}
    for p in parts[3:]:
        m = re.match(r"(\w+) (.*)$", p)
        if m:
            out[m.group(1)] = m.group(2)
    return parts, out


def num(s, d=None):
    try:
        return float(s)
    except (TypeError, ValueError):
        return d


def supp_name(s):
    s = s.lower()
    return "supp" in s or "supr" in s or "silenc" in s


def sweep(path):
    bad = 0
    rows = defaultdict(list)
    for raw in open(path, encoding="utf-8", errors="replace"):
        if not raw.startswith("CELL"):
            continue
        parts, f = fields(raw.rstrip("\n"))
        gun, label = parts[1], parts[2]
        if len(parts) < 5 or "skipped" in raw or "no reading" in raw:
            print(f"SKIP  {gun:18} {label:24} {parts[3] if len(parts) > 3 else ''}")
            bad += 1
            continue
        rows[gun].append((label, f))
    for gun, cells in rows.items():
        print(f"\n== {gun}")
        bare = next((f for l, f in cells if l == "bare"), None)
        for label, f in cells:
            notes = []
            if f.get("n") != "1" or f.get("copies") != "1":
                notes.append(f"ACTORS n {f.get('n')} copies {f.get('copies')}")
            slots = f.get("slots", "")
            if label not in ("bare", "all slots") and slots == "(none)":
                notes.append("PART BUILT NO ACTOR")
            if label == "bare" and slots.startswith("Mag") is False and False:
                pass
            radius = num(f.get("radius"))
            muzzle = re.search(r"Muzzle=(\w+)", slots)
            expect = None
            if muzzle:
                expect = supp_name(muzzle.group(1)) or supp_name(f.get("sock", ""))
            cls_supp = supp_name(f.get("class", ""))
            expect = bool(expect or cls_supp)
            if radius is not None and (radius == 500) != expect:
                notes.append(f"SUPPRESSED VERDICT radius {radius:g} but muzzle says {expect}")
            fov = f.get("fovmod")
            line = (f"{label:24} clip {f.get('clip'):>3} mag {f.get('mag'):>4} adsfov {f.get('adsfov'):>7} fovmod {fov:>5} "
                    f"vadj {f.get('vadj'):>8} dadj {f.get('dadj'):>7} radius {f.get('radius')} {' | '.join(notes)}")
            if notes:
                bad += 1
            print(line)
            if bare and label != "bare":
                a, b = num(f.get("adsfov")), num(bare.get("adsfov"))
                fm = num(fov)
                if a is not None and b is not None and fm not in (None, 0.0) and abs((a - b) - fm) > 0.01:
                    print(f"      note: adsfov changed {a - b:+.2f}, the sight says {fm:+.2f} (the gun may fold it in differently: read)")
    return bad


def fire(path):
    runs = defaultdict(dict)
    vads = {}
    for raw in open(path, encoding="utf-8", errors="replace"):
        if raw.startswith("GUN") and "shots, pitch after" in raw:
            p = [x.strip() for x in raw.split("|")]
            m = re.search(r"settled (-?[\d.]+), vadj (-?[\d.]+), vrec (\S+), vads (\S+)", p[3])
            if m:
                runs[p[1]][p[2]] = (float(m.group(1)), float(m.group(2)), num(m.group(3)), num(m.group(4)))
        elif raw.startswith("GUN"):
            print(raw.strip())
    bad = 0
    for gun, cells in runs.items():
        bare = cells.get("bare")
        print(f"\n== {gun} (aimed, climb in degrees pitch, the view's own sign)")
        for label, (climb, vadj, vrec, vads) in cells.items():
            if not bare or label == "bare":
                print(f"{label:24} climb {climb:8.3f} vadj {vadj:+.3f}")
                continue
            base = vads if vads else vrec
            exp = (base + vadj) / base if base else None
            ratio = climb / bare[0] if bare[0] else None
            ok = ""
            if exp and ratio:
                ok = "ok" if abs(ratio - exp) <= 0.25 * exp else "DIFFERS"
                if ok == "DIFFERS":
                    bad += 1
            print(f"{label:24} climb {climb:8.3f} vadj {vadj:+.3f} ratio {ratio if ratio is None else round(ratio, 2)} expected {exp if exp is None else round(exp, 2)} {ok}")
    return bad


if __name__ == "__main__":
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    bad = sweep(sys.argv[1])
    if len(sys.argv) > 2:
        bad += fire(sys.argv[2])
    print(f"\n{bad} thing(s) to read")
