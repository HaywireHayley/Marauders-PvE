# Checks the stand-in's settle_ship on the items a bad extraction really wrote. Touches no save: it uses its own state.
import importlib.util
import sys; import os; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'scripts')); from pvepaths import ROOT  # noqa: E402

spec = importlib.util.spec_from_file_location("standin", os.path.join(ROOT, r'backend/nakama_standin.py'))
s = importlib.util.module_from_spec(spec)
spec.loader.exec_module(s)
s.log = lambda msg: None

BAD = {"collection": "inventory", "key": "95830966",
       "value": '{\r\n\t"value": "95830966-FrigateCapitalShip_Ship-1-Helldiver-0!0!0!0!0",\r\n\t"equip": true\r\n}'}
OWN = '{\r\n\t"value": "47943293-HeavyRaider_Ship-1-Vanquisher-0!0!0!0!0",\r\n\t"equip": true\r\n}'
GUN = {"collection": "inventory", "key": "1", "value": '{"value": "1-Bren-1-1-8-0-0-Stash"}'}

s.state = {"ship_out": {"key": "47943293", "item": OWN}}
assert s.settle_ship(dict(BAD)) == BAD and "ship_out" in s.state, "no gate (quit the raid, then bought a ship): left alone"
print("ship bought after quitting a raid left alone")

s.state = {"ship_out": {"key": "47943293", "item": OWN, "gate": True}}
assert s.settle_ship(GUN) == GUN and "ship_out" in s.state, "a non-ship item must pass through and leave ship_out"
got = s.settle_ship(dict(BAD))
assert got["key"] == "47943293" and got["value"] == OWN and "ship_out" not in s.state, got
print("own ship restored over the made-up item")

s.state = {"ship_out": {"row": "HeavyRaider_Ship", "gate": True}}
got = s.settle_ship(dict(BAD))
assert got["key"] == "95830966" and "95830966-HeavyRaider_Ship-1-Helldiver" in got["value"] and "ship_out" not in s.state, got
print("stolen ship keeps the game's id and name, with its real row")

s.state = {"ship_out": {"row": "GalaxyInterceptor_Ship", "name": "Widow-maker", "gate": True}}
got = s.settle_ship(dict(BAD))
assert got["value"] == '{\r\n\t"value": "95830966-GalaxyInterceptor_Ship-1-Widow maker-0!0!0!0!0",\r\n\t"equip": true\r\n}', got
print("stolen ship saved with the name you flew, not the one the game rolled")

s.state = {}
assert s.settle_ship(dict(BAD)) == BAD, "with nothing remembered (a bought ship) the item must be left alone"
print("bought ship left alone")

# The F9 Extract now button: the game saves no ship item, so keep_ship puts the ship back itself.
s.uuid = __import__("uuid")
s.state = {"user": {"id": "u1"}, "storage": {"inventory": {}}, "ship_out": {"key": "47943293", "item": OWN}}
s.keep_ship()
assert s.state["storage"]["inventory"]["47943293"]["value"] == OWN and "ship_out" not in s.state, s.state
print("F9 extract: own ship put back as it went in")

s.state = {"user": {"id": "u1"}, "storage": {"inventory": {}}, "ship_out": {"row": "GalaxyInterceptor_Ship", "name": "Widow-maker"}}
s.keep_ship()
(key, obj), = s.state["storage"]["inventory"].items()
assert obj["value"] == '{\r\n\t"value": "%s-GalaxyInterceptor_Ship-1-Widow maker-0!0!0!0!0",\r\n\t"equip": true\r\n}' % key, obj
assert len(key) == 8 and "ship_out" not in s.state, key
print("F9 extract: stolen ship saved with its row and name")

# A ship placed in the level (the AI Fast Frigate): the mod registers it like a taken rival, by the ship id's row and the hull's name.
s.state = {"user": {"id": "u1"}, "storage": {"inventory": {}}, "ship_out": {"row": "FrigateFast_Ship", "name": "Light Interceptor"}}
s.keep_ship()
(key, obj), = s.state["storage"]["inventory"].items()
assert obj["value"] == '{\r\n\t"value": "%s-FrigateFast_Ship-1-Light Interceptor-0!0!0!0!0",\r\n\t"equip": true\r\n}' % key, obj
print("F9 extract: a ship from the level saved as the Light Interceptor")

logged = []
s.log = logged.append
s.state = {"user": {"id": "u1"}, "storage": {"inventory": {}}}
s.keep_ship()
assert s.state["storage"]["inventory"] == {}, "no ship in play: nothing is written"
assert logged and "no ship on record" in logged[0], logged
print("F9 extract: nothing to keep, and it says so")
