#!/usr/bin/env python3
"""Reads the default property values of every gun attachment Blueprint from the extracted game files (dumps/pak, local only) and
writes the table in docs/internals/ATTACHMENTS.md between its two marker lines.

usage: python tools/attachments_table.py [--dumps dumps/pak] [--json out.json] [--write docs/internals/ATTACHMENTS.md]

The cooked files hold tagged properties, so only values a Blueprint changes from its native parent class are listed. A property
that is absent keeps the parent's default, which the game's own class object holds (tools/t_attachments.lua reads those).
tools/offline-audit/ueprops.py reads the same files but takes each export's size and offset from the wrong header field for these
files (it fails with "out of range"); this one uses SerialSize at +28 and SerialOffset at +36 of each 104 byte export entry.
"""
import argparse
import difflib
import json
import os
import re
import struct
import sys

SKIP = {"Root", "RootComponent", "AttachmentMesh", "PrimaryActorTick", "UberGraphFrame", "NetUpdateFrequency",
        "bReplicateMovement", "ReplicatedMovement"}


def fstr(b, o):
    n = struct.unpack_from('<i', b, o)[0]
    o += 4
    if n == 0:
        return '', o
    if n < 0:
        n = -n
        return b[o:o + 2 * n - 2].decode('utf-16-le'), o + 2 * n
    return b[o:o + n - 1].decode('latin-1'), o + n


def load(path):
    ua = open(path + '.uasset', 'rb').read()
    ux = open(path + '.uexp', 'rb').read()
    o = 4
    legacy = struct.unpack_from('<i', ua, o)[0]
    o += 4
    if legacy != -4:
        o += 4
    o += 8
    n = struct.unpack_from('<i', ua, o)[0]
    o += 4 + n * 20
    total = struct.unpack_from('<i', ua, o)[0]
    o += 4
    _, o = fstr(ua, o)
    o += 4
    ncount, noff = struct.unpack_from('<ii', ua, o)
    o += 8 + 8
    ecount, eoff = struct.unpack_from('<ii', ua, o)
    names, p = [], noff
    for _ in range(ncount):
        s, p = fstr(ua, p)
        p += 4
        names.append(s)
    exports = []
    for i in range(ecount):
        e = eoff + i * 104
        ni, nn = struct.unpack_from('<ii', ua, e + 16)
        size, off = struct.unpack_from('<qq', ua, e + 28)
        exports.append((names[ni], size, off - total))
    return names, ux, exports


def fname(names, b, o):
    i, _n = struct.unpack_from('<ii', b, o)
    return (names[i] if 0 <= i < len(names) else '?%d' % i), o + 8


NATIVE = {'Vector', 'Rotator', 'LinearColor', 'Color', 'Transform', 'Quat', 'Vector2D', 'Guid', 'Box', 'IntPoint'}


def props(names, b, o, end):
    out = []
    while o + 8 <= end:
        name, o = fname(names, b, o)
        if name == 'None':
            break
        typ, o = fname(names, b, o)
        size, idx = struct.unpack_from('<ii', b, o)
        o += 8
        extra = bv = None
        if typ == 'StructProperty':
            extra, o = fname(names, b, o)
            o += 16
        elif typ in ('ByteProperty', 'EnumProperty', 'ArrayProperty'):
            extra, o = fname(names, b, o)
        elif typ == 'BoolProperty':
            bv = b[o]
            o += 1
        has = b[o]
        o += 1
        if has:
            o += 16
        v = b[o:o + size]
        val = None
        if typ == 'FloatProperty':
            val = round(struct.unpack('<f', v)[0], 4)
        elif typ == 'IntProperty':
            val = struct.unpack('<i', v)[0]
        elif typ == 'BoolProperty':
            val = bool(bv)
        elif typ == 'NameProperty':
            val = names[struct.unpack_from('<i', v)[0]]
        elif typ == 'ByteProperty':
            val = v[0] if size == 1 else names[struct.unpack_from('<i', v)[0]]
        elif typ == 'EnumProperty':
            val = names[struct.unpack_from('<i', v)[0]]
        elif typ == 'StructProperty' and extra in NATIVE:
            val = [round(x, 3) for x in struct.unpack('<%df' % (size // 4), v)] if size % 4 == 0 else v.hex()
        elif typ == 'StructProperty':
            val = {a: c for a, c in props(names, b, o, o + size)}
        elif typ in ('ObjectProperty', 'ClassProperty', 'SoftObjectProperty'):
            val = 'object'
        else:
            val = '<%s>' % typ
        out.append((name, val))
        o += size
    return out


def collect(root):
    rows = []
    for d, _, fs in os.walk(root):
        for f in sorted(fs):
            if not f.endswith('.uasset'):
                continue
            base = f[:-7]
            names, ux, exports = load(os.path.join(d, base))
            parent = next((n[len('Default__'):] for n in names if n.startswith('Default__RaidWeaponAttachment')), '?')
            r = {'bp': base, 'dir': os.path.basename(d), 'parent': parent, 'props': {}}
            for nm, size, off in exports:
                if nm == 'Default__' + base + '_C':
                    r['props'] = {n: v for n, v in props(names, ux, off, off + size) if n not in SKIP}
            rows.append(r)
    return sorted(rows, key=lambda r: (r['dir'], r['bp']))


def norm(s):
    s = re.sub(r'[^a-z0-9]', '', s.lower())
    for a, b in (('supressor', 'suppressor'), ('magazine', 'mag'), ('default', 'def'), ('attachment', ''), ('attach', ''),
                 ('blueprint', ''), ('sock', 'stock'), ('compensator', 'comp')):
        s = s.replace(a, b)
    return s


def best_rows(rows, items):
    """Item row for each Blueprint, by name (a guess: the game's own link between the two is in its item data table)."""
    cand = {k: norm(k) for k, v in items.items() if v.get('type') == 15 and not k.startswith('Test')}
    out = {}
    for r in rows:
        n = norm(r['bp'])
        m = difflib.get_close_matches(n, list(cand.values()), n=1, cutoff=0.8)
        out[r['bp']] = next((k for k, v in cand.items() if v == m[0]), '') if m else ''
    return out


def table(rows, items):
    guess = best_rows(rows, items)
    lines = ['| Blueprint | Folder | Slot | Item row (by name) | Vertical recoil | Horizontal min | Horizontal max | Damage adj. | Mag rounds | Other changed values |',
             '| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |']
    for r in rows:
        p = r['props']
        slot = str(p.get('AttachmentSlot', '')).replace('EAttachmentSlot::', '') or r['parent'].replace('RaidWeaponAttachment_', '')
        if slot == 'RaidWeaponAttachment':
            slot = 'class default (the muzzle items)'
        other = []
        for k, v in p.items():
            if k in ('AttachmentSlot', 'VerticalRecoilAdjustment', 'HorizontalRecoilAdjustmentMin', 'HorizontalRecoilAdjustmentMax',
                     'DamageAdjustment', 'MagAmmoAmount', 'ReloadAnim', 'FirstReloadAnim', 'AttachmentFireSound'):
                continue
            other.append('%s %s' % (k, v))
        if 'AttachmentFireSound' in p:
            other.append('own fire sound')
        g = lambda k: p.get(k, '')
        lines.append('| %s | %s | %s | %s | %s | %s | %s | %s | %s | %s |' % (
            r['bp'], r['dir'], slot, guess.get(r['bp'], ''), g('VerticalRecoilAdjustment'), g('HorizontalRecoilAdjustmentMin'),
            g('HorizontalRecoilAdjustmentMax'), g('DamageAdjustment'), g('MagAmmoAmount'), '; '.join(other)))
    return '\n'.join(lines)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--dumps', default='dumps/pak')
    ap.add_argument('--json')
    ap.add_argument('--write')
    ap.add_argument('--list', help='write folder/Blueprint lines for tools/t_attachments.lua')
    a = ap.parse_args()
    rows = collect(os.path.join(a.dumps, 'RaidGame/Content/Blueprints/Attachments'))
    items = json.load(open('assets/saves/items.json'))
    if a.json:
        json.dump(rows, open(a.json, 'w'), indent=1)
    t = table(rows, items)
    if a.list:
        open(a.list, 'w').write(''.join('%s/%s\n' % (r['dir'], r['bp']) for r in rows))
    if a.write:
        s = open(a.write).read()
        i, j = s.index('<!-- table:start -->'), s.index('<!-- table:end -->')
        open(a.write, 'w').write(s[:i] + '<!-- table:start -->\n' + t + '\n' + s[j:])
    else:
        print(t)
    print('%d Blueprints' % len(rows), file=sys.stderr)


if __name__ == '__main__':
    main()
