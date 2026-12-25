#!/usr/bin/env python3
"""Compares bridge/attachments.txt (tools/t_attachments.lua, read from the running game) with the values read from the cooked files
(tools/attachments_table.py --json).

usage: python tools/attachments_check.py <install>/bridge/attachments.txt rows.json

Prints: Blueprints the game could not find, values that differ between the game and the files, and the native class defaults that
every blank in the table stands for.
"""
import json
import sys

FIELDS = {"VerticalRecoilAdjustment": 2, "HorizontalRecoilAdjustmentMin": 3, "HorizontalRecoilAdjustmentMax": 4, "DamageAdjustment": 5,
          "MagAmmoAmount": 6}


def num(s):
    try:
        return float(s)
    except ValueError:
        return None


def main():
    txt = [l.rstrip("\r\n").split("\t") for l in open(sys.argv[1])]
    rows = {"%s/%s" % (r["dir"], r["bp"]): r for r in json.load(open(sys.argv[2]))}
    head = txt[0]
    print("native class defaults (what a blank in the table means):")
    for c in txt[1:]:
        if c[0] == "native" and len(c) > 3:
            print("  ", c[1], {head[i]: c[i] for i in range(2, 6) if c[i] != "-"})
    miss, diff, ok = [], [], 0
    for c in txt[1:]:
        if c[0] != "bp":
            continue
        if len(c) < 4:
            miss.append(c[1])
            continue
        r = rows.get(c[1])
        if not r:
            continue
        for k, i in FIELDS.items():
            want = r["props"].get(k)
            got = num(c[i])
            if want is not None and (got is None or abs(got - float(want)) > 1e-3):
                diff.append("%s %s: files %s, game %s" % (c[1], k, want, c[i]))
        ok += 1
    print("\n%d Blueprints compared, %d not found, %d values differ" % (ok, len(miss), len(diff)))
    for m in miss:
        print("  not found:", m)
    for d in diff:
        print("  differs:", d)
    print("\nfitted on the held gun:")
    for c in txt[1:]:
        if c[0] in ("gun", "fitted"):
            print("  ", "  ".join(c[1:]))


main()
