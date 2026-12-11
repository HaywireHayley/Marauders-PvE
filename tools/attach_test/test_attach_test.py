#!/usr/bin/env python3
"""Stub tests for attach_test.lua's pure parts (slots, strings, builds) and the summariser. Needs lupa."""
import os
import subprocess
import sys
import tempfile

import lupa

HERE = os.path.dirname(os.path.abspath(__file__))
lua = lupa.LuaRuntime(unpack_returned_tuples=True)
lua.execute("ATTACH_TEST_NOAUTO = true; PROJECT = '/tmp/'")
api = lua.execute(open(os.path.join(HERE, "attach_test.lua"), encoding="utf-8").read())
fails = 0


def check(name, got, want):
    global fails
    if got != want:
        fails += 1
        print(f"FAIL {name}: got {got!r} want {want!r}")
    else:
        print(f"ok   {name}")


slot = api.slotOf
for row, want in [("SVT4020Mag", 3), ("SVT40Scope", 6), ("BrenSight", 6), ("UziMetalSock", 4), ("APSStock01", 4), ("UziSupressor", 0),
                  ("K1Compensator", 0), ("Mac10HeavyBarrel", 0), ("MosinExtendedBarrel", 0), ("M50Reising_magSmall", 3),
                  ("TestSight", 6), ("TestSpecial", None)]:
    check("slotOf " + row, slot(row), want)

fit = lua.table_from({0: "X", 3: "SVT4020Mag", 6: "SVT40Scope"})
check("attString", api.attString(fit), "X!0!0!SVT4020Mag!0!0!SVT40Scope")
check("itemString bare", api.itemString("123", "SVT40Rifle", 1, "Prim", lua.table()), "123-SVT40Rifle-1-100-0-0-0-Prim")
check("itemString fitted", api.itemString("123", "SVT40Rifle", 5, "Prim", lua.table_from({3: "SVT4020Mag"})),
      "123-SVT40Rifle-5-100-0-0-0-Prim-0!0!0!SVT4020Mag!0!0!0")

parts = api.partsOf("SVT40")
names = sorted(p.row for p in parts.values())
check("SVT40 parts", names, ["SVT4020Mag", "SVT40DefaultMag", "SVT40DrumMag", "SVT40Scope", "SVT40Supressor"])
cells, n = api.cells(lua.table_from(["SVT40Rifle", "SVT40", 0]))
check("SVT40 cells", (len(cells), n), (7, 5))  # bare + 5 parts + all slots
ex, exn = api.cells(lua.table_from(["StonerRifle", "Stoner", 0, lua.table_from(["556ExtendedMag"])]))
check("extra part row builds a cell", [c.label for c in ex.values()], ["bare", "556ExtendedMag"])
sub = api.partsOf("M16")
check("M16 does not take M1Para", all(p.row.startswith("M16") for p in sub.values()), True)
check("Sterling prefix", sorted(p.row for p in api.partsOf("Sterling").values()), ["SterlingDefaultMag", "SterlingRegularMag"])

# the summariser on a hand written file
sw = """RUN | x | 2 builds
CELL | SVT40Rifle | bare | n 1 | copies 1 | class Rifle_SVT40_Child_C | clip 1 | apc 10 | vrec 4 | vads 3 | adsfov 60 | slots Mag=SVT40_Default_Magazine_C | mag 10 | fovmod - | zoommod - | vadj 0.0000 | hmin 0 | hmax 0 | dadj 0 | sock - | radius 1000
CELL | SVT40Rifle | SVT40Supressor | n 2 | copies 2 | class Rifle_SVT40_Child_C | clip 1 | apc 10 | vrec 4 | vads 3 | adsfov 60 | slots Muzzle=Attach_SVT40_Supressor01_C | mag - | fovmod - | zoommod - | vadj -0.5000 | hmin 0 | hmax 0 | dadj 0 | sock - | radius 1000
"""
fi = """RUN | x
GUN | SVT40Rifle | bare | 8 shots, pitch after the last shot settled 10.000, vadj 0.0000, vrec 4, vads 3
GUN | SVT40Rifle | SVT40Supressor | 8 shots, pitch after the last shot settled 8.400, vadj -0.5000, vrec 4, vads 3
"""
with tempfile.TemporaryDirectory() as d:
    a, b = os.path.join(d, "s.txt"), os.path.join(d, "f.txt")
    open(a, "w").write(sw)
    open(b, "w").write(fi)
    out = subprocess.run([sys.executable, os.path.join(HERE, "summarise.py"), a, b], capture_output=True, text=True).stdout
    check("summary flags double actor", "ACTORS n 2 copies 2" in out, True)
    check("summary flags suppressor verdict", "SUPPRESSED VERDICT" in out, True)
    check("summary fire ratio ok", "ratio 0.84 expected 0.83 ok" in out, True)

print(f"{fails} failed")
sys.exit(1 if fails else 0)
