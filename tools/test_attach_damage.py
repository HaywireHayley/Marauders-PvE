# Dry run of how the mod treats attachments, with engine stubs. Touches no game.
#   1. botdamage.lua: a hit of base damage plus the muzzle's DamageAdjustment still gets the armour handed back, and a hit
#      that matches neither the bare base nor base plus the parts gets nothing.
#   2. ai.lua: a suppressed shot is told by the muzzle's class name, its fire socket (the MAC10 barrel), or the gun's name.
import os
from lupa import LuaRuntime

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')
SCRIPTS = os.path.join(ROOT, 'mods', 'PvEDirector', 'Scripts')

lua = LuaRuntime(unpack_returned_tuples=True)
lua.execute("package.path = ... .. '/?.lua;' .. package.path", SCRIPTS)

lua.execute(r'''
function StaticFindObject() return nil end
function mkname(n) return { ToString = function() return n end } end
function mkattach(cls, adj, sock, addr, snd)
    return { IsValid = function() return true end, DamageAdjustment = adj, FireSocketOverride = sock and mkname(sock) or nil,
        AttachmentFireSound = snd and { IsValid = function() return true end, GetFName = function() return mkname(snd) end } or nil,
        GetAddress = function() return addr end, GetClass = function() return { GetFName = function() return mkname(cls) end } end }
end
function mkgun(cls, muzzle, stock, clip)
    local g = { IsValid = function() return true end, MuzzleSlot = muzzle, StockSlot = stock, CurrentAmmoInClip = clip,
        GetAddress = function() return cls end,
        GetClass = function() return { GetFName = function() return mkname(cls) end } end }
    return g
end
LOGS = {}
valid = function(o) return o ~= nil and type(o) == "table" and (not o.IsValid or o.IsValid()) end
local B = require("botdamage")
B.init({ log = function(m) LOGS[#LOGS + 1] = m end, valid = valid, bots = function() return BOTS end })

-- one frame with a shot (the clip drops) and a bot that took `dmg`
function shoot(gun, body, dmg)
    local bot = { Health = 100 }
    local e = { bot = bot, armour = { head = 0, body = body }, dmgH = 100 }
    BOTS = { e }
    local pawn = { CurrentWeapon = gun }
    local pc = { Pawn = pawn, IsValid = function() return true end }
    gun.CurrentAmmoInClip = 10
    B.frame(pc)          -- (sets last.clip)
    gun.CurrentAmmoInClip = 9
    bot.Health = 100 - dmg
    e.dmgH = 100
    B.frame(pc)
    return bot.Health
end
''')

lua.execute("function GetAddr() end")
shoot = lua.globals().shoot
mk = lua.eval("function(c, m, s) return mkgun(c, m, s, 10) end")
att = lua.eval("function(c, a, sock, ad) return mkattach(c, a, sock, ad) end")

def check(name, got, want):
    ok = abs(got - want) < 1e-6
    print(("ok   " if ok else "FAIL ") + name, got)
    return ok

res = []
# Mac10: base 24. Vest 8, body hit (x1): bare takes 24, health 76, refund 8 -> 84
res.append(check("bare gun, body hit refunds the vest", shoot(mk("Rifle_Mac10_Child_C", None, None), 8, 24), 84))
# a suppressor (+2): the hit is 26; without the fix this matched nothing and the vest gave nothing back
res.append(check("suppressor +2, body hit still refunds", shoot(mk("Rifle_Mac10_Child_C", att("Attach_MAC10_Supressor01_C", 2.0, None, 1), None), 8, 26), 82))
# suppressor and wooden stock (+2 and +0): head hit x3.5 on 24+2=26 -> 91 damage; helmet 0, so nothing to hand back
res.append(check("no armour, nothing to hand back", shoot(mk("Rifle_Mac10_Child_C", att("Attach_MAC10_Supressor01_C", 2.0, None, 2), None), 0, 26), 74))
# a hit that is neither 24 nor 26 (a far shot with falloff) gets nothing
res.append(check("odd hit gets nothing", shoot(mk("Rifle_Mac10_Child_C", att("Attach_MAC10_Supressor01_C", 2.0, None, 3), None), 8, 25), 75))
# a variant already logged with its part: Sterling Suppressed base 23, a +1 part would make 24, the bare 23 still matches
res.append(check("variant's own base still matches", shoot(mk("Rifle_SterlingMk4_Suppressed_Child_C", att("Attach_Sterling_X_C", 1.0, None, 4), None), 8, 23), 77 + 8))

# suppression: radius of a shot at base 1000, strength 0 (calibre ignored), suppressed multiplier 0.1
lua.execute(r"""
local AI = require("ai")
AI.init({ valid = valid, log = function() end })
function radius(gun) return AI.gunshotRadius(gun, 1000, 0, 0.1) end
""")
radius = lua.globals().radius
def gun(cls, muzzle=None):
    return lua.eval("function(c, m) return mkgun(c, m, nil, 10) end")(cls, muzzle)
def a(cls, sock=None, addr=1, snd=None):
    return lua.eval("function(c, s, ad, sn) return mkattach(c, 0, s, ad, sn) end")(cls, sock, addr, snd)
res.append(check("plain muzzle is loud", radius(gun("Rifle_Mac10_Child_C", a("Attach_Krasa_Compensator_C", "Soc_Comp", 11))), 1000))
res.append(check("suppressor by class name", radius(gun("Rifle_Uzi_Child_C", a("Attach_Uzi_Supressor01_C", None, 12))), 100))
res.append(check("MAC10 barrel by fire socket", radius(gun("Rifle_Mac10_Child_C", a("Attach_MAC10_Barrel_C", "Soc_Muzzle_Suppressor", 13))), 100))
# the parts that sit on the suppressor socket but play a normal shot sound (read from the game 2026-12-11)
res.append(check("MAC10 barrel plays a normal shot: loud", radius(gun("Rifle_Mac10_Child_C", a("Attach_MAC10_Barrel_C", "Soc_Muzzle_Suppressor", 21, "SMG_Single_Shot_Random_Cue"))), 1000))
res.append(check("BAR compensator plays a normal shot: loud", radius(gun("Rifle_BAR_Child_C", a("Attach_BAR_Compensator_C", "Soc_Muzzle_Suppressor", 22, "SMG_Single_Shot_Random_Cue"))), 1000))
res.append(check("suppressor socket with a suppressed sound", radius(gun("Rifle_Mac10_Child_C", a("Attach_Weird_C", "Soc_Muzzle_Suppressor", 23, "SMG_Single_Shot_Supressor_Random_Cue"))), 100))
res.append(check("suppressor socket, sound unreadable, stays quiet", radius(gun("Rifle_Mac10_Child_C", a("Attach_Weird_C", "Soc_Muzzle_Suppressor", 24))), 100))
res.append(check("built suppressed gun, no muzzle", radius(gun("Rifle_SterlingMk4_Suppressed_Child_C")), 100))
res.append(check("bare gun is loud", radius(gun("Rifle_Sten_Child_C")), 1000))
all_ok = all(res)
print("all passed" if all_ok else "SOME FAILED")
raise SystemExit(0 if all_ok else 1)
