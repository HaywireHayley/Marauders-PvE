# Kismet bytecode of a cooked .uasset/.uexp pair read from a file (UE 4.26), no game needed: uadis.py <path without extension> [function]
# Objects are package indices, properties are field paths, names are (index, number): the on disk forms of what kdis.py reads from memory.
import struct, sys

class Asset:
    def __init__(s, base):
        s.h = open(base + '.uasset', 'rb').read(); s.x = open(base + '.uexp', 'rb').read()
        h = s.h; p = [0]
        def i32(): v = struct.unpack_from('<i', h, p[0])[0]; p[0] += 4; return v
        def u32(): v = struct.unpack_from('<I', h, p[0])[0]; p[0] += 4; return v
        def i64(): v = struct.unpack_from('<q', h, p[0])[0]; p[0] += 8; return v
        def fstr():
            n = i32()
            if n == 0: return ''
            if n < 0: v = h[p[0]:p[0] - 2 * n - 2].decode('utf-16-le'); p[0] += -2 * n; return v
            v = h[p[0]:p[0] + n - 1].decode('latin-1'); p[0] += n; return v
        assert u32() == 0x9E2A83C1
        legacy = i32(); assert legacy <= -7
        if legacy != -4: i32()
        ue4 = i32(); lic = i32()
        for _ in range(i32()): p[0] += 20
        s.total = i32(); fstr(); u32()
        s.nc, s.no = i32(), i32()
        if ue4 >= 516: fstr()
        i32(); i32()
        s.ec, s.eo = i32(), i32(); s.ic, s.io = i32(), i32()
        s.names = []
        p[0] = s.no
        for _ in range(s.nc):
            s.names.append(fstr()); p[0] += 4
        s.imports = []
        p[0] = s.io
        for _ in range(s.ic):
            cpi, cpn, cni, cnn, outer, oni, onn = struct.unpack_from('<iiiiiii', h, p[0]); p[0] += 28
            s.imports.append((s.nm(cni, cnn), outer, s.nm(oni, onn)))
        s.exports = []
        p[0] = s.eo
        for _ in range(s.ec):
            cls, sup, tmpl, outer, ni, nn, flags = struct.unpack_from('<iiiiiiI', h, p[0])
            size, off = struct.unpack_from('<qq', h, p[0] + 28)
            p[0] += 104
            s.exports.append(dict(cls=cls, sup=sup, outer=outer, name=s.nm(ni, nn), size=size, off=off - s.total))
    def nm(s, i, n=0):
        v = s.names[i] if 0 <= i < len(s.names) else '?%d' % i
        return v if n == 0 else '%s_%d' % (v, n - 1)
    def pkg(s, i):
        if i == 0: return 'null'
        if i > 0: return s.exports[i - 1]['name']
        k = -i - 1
        return s.imports[k][2] if k < len(s.imports) else '?imp%d' % i
    def cls_of(s, e): return s.pkg(e['cls'])

class P:
    def __init__(s, A, c, i=0): s.A, s.c, s.i, s.extra = A, c, i, 0   # extra: bytes the in memory form is longer by (jump targets are in memory offsets)
    def b(s): v = s.c[s.i]; s.i += 1; return v
    def u16(s): v = struct.unpack_from('<H', s.c, s.i)[0]; s.i += 2; return v
    def u32(s): v = struct.unpack_from('<I', s.c, s.i)[0]; s.i += 4; return v
    def i32(s): v = struct.unpack_from('<i', s.c, s.i)[0]; s.i += 4; return v
    def f32(s): v = struct.unpack_from('<f', s.c, s.i)[0]; s.i += 4; return v
    def q(s): v = struct.unpack_from('<Q', s.c, s.i)[0]; s.i += 8; return v
    def name(s): a = s.i32(); n = s.i32(); s.extra += 4; return s.A.nm(a, n)
    def obj(s): s.extra += 4; return s.A.pkg(s.i32())
    def fld(s):
        n = s.i32()
        if not 0 <= n < 8: raise ValueError('field path %d' % n)
        parts = [s.name() for _ in range(n)]
        s.i32(); s.extra -= 8 * n
        return '.'.join(parts) if parts else 'null'
    def args(s):
        out = []
        while s.c[s.i] != 0x16: out.append(s.e())
        s.i += 1
        return out
    def e(s):
        t = s.b()
        if t in (0x00, 0x01, 0x02, 0x48, 0x6C): return s.fld()
        if t == 0x04: return 'return ' + s.e()
        if t == 0x06: return 'jump %d' % s.u32()
        if t == 0x07: tgt = s.u32(); return 'if not %s jump %d' % (s.e(), tgt)
        if t == 0x09: s.u16(); s.b(); return 'assert ' + s.e()
        if t == 0x0B: return 'nothing'
        if t == 0x0F: s.fld(); a = s.e(); return '%s = %s' % (a, s.e())
        if t in (0x12, 0x19, 0x1A):
            o = s.e(); s.u32(); s.fld(); return '%s.%s' % (o, s.e())
        if t == 0x13: s.obj(); return 'metacast(%s)' % s.e()
        if t == 0x14: a = s.e(); return '%s = %s' % (a, s.e())
        if t in (0x15, 0x16): return '<end>'
        if t == 0x17: return 'self'
        if t == 0x18: s.u32(); return s.e()
        if t in (0x1B, 0x45): nm = s.name(); return '%s(%s)' % (nm, ', '.join(s.args()))
        if t in (0x1C, 0x46, 0x68): fn = s.obj(); return '%s(%s)' % (fn, ', '.join(s.args()))
        if t == 0x1D: return str(s.i32())
        if t == 0x1E: return '%g' % s.f32()
        if t == 0x1F:
            j = s.c.index(0, s.i); v = s.c[s.i:j].decode('latin-1'); s.i = j + 1; return repr(v)
        if t == 0x34:
            j = s.i
            while s.c[j] or s.c[j + 1]: j += 2
            v = s.c[s.i:j].decode('utf-16-le'); s.i = j + 2; return repr(v)
        if t == 0x20: return s.obj()
        if t == 0x21: return 'N"%s"' % s.name()
        if t in (0x22, 0x23): v = struct.unpack_from('<fff', s.c, s.i); s.i += 12; return str(v)
        if t == 0x24: return 'byte %d' % s.b()
        if t == 0x25: return '0'
        if t == 0x26: return '1'
        if t == 0x27: return 'true'
        if t == 0x28: return 'false'
        if t == 0x29:
            k = s.b()
            if k == 0: return 'text""'
            if k == 1: a = s.e(); s.e(); s.e(); return 'text(%s)' % a
            if k in (2, 3): return 'text(%s)' % s.e()
            if k == 4: s.obj(); s.e(); return 'text(%s)' % s.e()
            return 'text?'
        if t in (0x2A, 0x2D): return 'none'
        if t == 0x2B: s.i += 40; return 'transform'
        if t == 0x2C: return str(s.b())
        if t == 0x2E: cl = s.obj(); return 'cast<%s>(%s)' % (cl, s.e())
        if t == 0x2F:
            st = s.obj(); s.u32(); out = []
            while s.c[s.i] != 0x30: out.append(s.e())
            s.i += 1; return '%s{%s}' % (st, ', '.join(out))
        if t == 0x31:
            a = s.e(); out = []
            while s.c[s.i] != 0x32: out.append(s.e())
            s.i += 1; return '%s = [%s]' % (a, ', '.join(out))
        if t in (0x39, 0x3B):
            a = s.e(); s.u32(); out = []
            while s.c[s.i] not in (0x3A, 0x3C): out.append(s.e())
            s.i += 1; return '%s = {%s}' % (a, ', '.join(out))
        if t in (0x3D, 0x3F, 0x65):
            s.fld()
            if t == 0x3F: s.fld()
            s.u32(); out = []; end = {0x3D: 0x3E, 0x3F: 0x40, 0x65: 0x66}[t]
            while s.c[s.i] != end: out.append(s.e())
            s.i += 1; return '{%s}' % ', '.join(out)
        if t == 0x33: return s.fld()
        if t in (0x35, 0x36): return str(s.q())
        if t == 0x38: s.b(); return s.e()
        if t == 0x42: fl = s.fld(); return '%s.%s' % (s.e(), fl)
        if t in (0x43, 0x44, 0x5F, 0x60): a = s.e(); return '%s = %s' % (a, s.e())
        if t == 0x4B: return 'delegate %s' % s.name()
        if t == 0x4C: return 'push %d' % s.u32()
        if t == 0x4D: return 'pop'
        if t == 0x4E: return 'computedjump ' + s.e()
        if t == 0x4F: return 'pop if not ' + s.e()
        if t == 0x51: return s.e()
        if t == 0x52: s.obj(); return s.e()
        if t == 0x53: return 'end'
        if t in (0x5A, 0x5E, 0x50): return 'trace'
        if t == 0x5B: return 'skip %d' % s.u32()
        if t == 0x5C: a = s.e(); return '%s += %s' % (a, s.e())
        if t == 0x5D: return 'clear ' + s.e()
        if t == 0x61: nm = s.name(); d = s.e(); return '%s = bind(%s.%s)' % (d, s.e(), nm)
        if t == 0x62: a = s.e(); return '%s -= %s' % (a, s.e())
        if t == 0x63: fn = s.obj(); return 'broadcast %s(%s)' % (fn, ', '.join(s.args()))
        if t == 0x64: fl = s.fld(); return 'frame.%s = %s' % (fl, s.e())
        if t == 0x69:
            k = s.u16(); s.u32(); idx = s.e(); out = []
            for _ in range(k): v = s.e(); s.u32(); out.append('%s:%s' % (v, s.e()))
            return 'switch(%s){%s; default %s}' % (idx, ', '.join(out), s.e())
        raise ValueError('token %02x at %d' % (t, s.i - 1))

def decode(A, c):
    out, p = [], P(A, c)
    while p.i < len(c):
        at = p.i
        try: txt = p.e()
        except Exception as ex: out.append((at, '!! %s' % ex)); return out, False
        out.append((at, txt))
    return out, True

def script_of(A, e):
    d = A.x[e['off']:e['off'] + e['size']]
    cands = []
    for i in range(0, len(d) - 2):
        p = P(A, d, i); out = []; ok = False
        try:
            while p.i < len(d):
                at = p.i - i + p.extra; t = p.e(); out.append((at, t))
                if t == 'end': ok = True; break
        except Exception: ok = False
        if ok and len(out) >= 2 and (out[-2][1] in ('nothing', 'return nothing') or any(x[1].startswith('return') for x in out)):
            cands.append((i, p.i, out))
    if not cands: return None
    exact = [c for c in cands if c[0] >= 4 and struct.unpack_from('<i', d, c[0] - 4)[0] == c[1] - c[0]]
    pick = max(exact or cands, key=lambda c: c[1] - c[0]) if exact else min(cands, key=lambda c: c[0])
    return pick[0], d[pick[0]:pick[1]], pick[2]

if __name__ == '__main__':
    A = Asset(sys.argv[1]); want = sys.argv[2] if len(sys.argv) > 2 else None
    for e in A.exports:
        if A.cls_of(e) != 'Function': continue
        if want and want not in e['name']: continue
        sc = script_of(A, e)
        print('===== %s (%d bytes of export) =====' % (e['name'], e['size']))
        if not sc: print('  (no script found)'); continue
        for at, txt in sc[2]: print('%6d  %s' % (at, txt if len(txt) <= 240 else txt[:240] + '...'))
