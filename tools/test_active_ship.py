# #662: the stand-in's loadout.json carries one active ship, the one set active last. Touches no save: own state and a
# temporary loadout file.
import importlib.util
import json
import os
import sys
import tempfile
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'scripts'))
from pvepaths import ROOT  # noqa: E402

spec = importlib.util.spec_from_file_location("standin", os.path.join(ROOT, 'backend/nakama_standin.py'))
s = importlib.util.module_from_spec(spec)
spec.loader.exec_module(s)
logged = []
s.log = logged.append
s.LOADOUT = os.path.join(tempfile.mkdtemp(), "loadout.json")


def item(value, equip, updated):
    return {"value": json.dumps({"value": value, "equip": equip}, indent="\t"), "create_time": "2026-12-01T00:00:00Z",
            "update_time": updated}


def loadout():
    with open(s.LOADOUT, encoding="utf-8") as f:
        return [o["value"]["value"] for o in json.load(f)]


OLD = "16322674-StrikeFrigate_Ship-1-Vanquisher-0!0!0!0!0"
NEW = "2235496-HeavyCruiser_Ship-1-HMS Phobos-0!0!0!0!0"
GUN = "1-Bren-1-1-0-0-0-Prim"
inv = {"16322674": item(OLD, True, "2026-12-05T10:00:00Z"), "1": item(GUN, True, "2026-12-01T00:00:00Z"),
       "2235496": item(NEW, False, "2026-12-11T08:51:32Z")}
s.write_loadout({"storage": {"inventory": inv}})
assert loadout() == [GUN, OLD], loadout()
print("one ship set active: it's in the loadout")

inv["2235496"] = item(NEW, True, "2026-12-11T08:53:14Z")  # set active, but the old ship's equip false never came
s.write_loadout({"storage": {"inventory": inv}})
assert loadout() == [GUN, NEW], loadout()
assert any("2 ships are set active" in m for m in logged), logged
print("two ships set active: only the newest goes into the raid")

inv["16322674"] = item(OLD, False, "2026-12-11T08:53:14Z")
s.write_loadout({"storage": {"inventory": inv}})
assert loadout() == [GUN, NEW], loadout()
inv["2235496"] = item(NEW, False, "2026-12-11T08:58:25Z")  # the Rustbucket set active: no ship item equipped
s.write_loadout({"storage": {"inventory": inv}})
assert loadout() == [GUN], loadout()
print("Rustbucket set active: no ship in the loadout")
