"""Paint the Sculta ship in TextureCraft (smart materials over baked mesh maps) and export PBR maps.

python texture.py <ship.glb> <out dir> [--size 2048]
Writes <out dir>/<texture set>_<channel>.png for each material named in SMART; render_shots.py reads them.
"""
import json
import os
import subprocess
import sys

TC = r"E:\devtools\texturecraft\texturecraft-cli.exe"
# Sculta material name -> TextureCraft smart (or plain) material.
# Base-colour multipliers applied after export, to pull a smart material toward the look we want.
TINT = {"hull_rust": (0.62, 0.36, 0.30)}
SMART = {
    "hull_rust": "iron_rusted",
    "hull_plate": "steel_painted_worn",
    "engine": "iron_rusted",
    "hazard": "paint_sun_faded",
    "gunmetal": "steel_dark",
}


def tc(*args):
    r = subprocess.run([TC, "--gpu-raytracing", "false", *args], capture_output=True, text=True)
    if r.returncode:
        sys.exit(f"texturecraft {args[0]} failed: {r.stderr or r.stdout}")
    return r.stdout


def main():
    glb, out = os.path.abspath(sys.argv[1]), os.path.abspath(sys.argv[2])
    size = sys.argv[sys.argv.index("--size") + 1] if "--size" in sys.argv else "2048"
    os.makedirs(out, exist_ok=True)
    proj = os.path.join(out, os.path.splitext(os.path.basename(glb))[0] + ".tcraft")
    tc("new", glb, proj, "--resolution", size)
    sets = json.loads(tc("run", proj, "textureSet.list"))
    sets = sets.get("textureSets", sets) if isinstance(sets, dict) else sets
    # A video this size never shows the difference, and the CPU bake took over 5 minutes at the defaults.
    steps = [{"id": "bake.run", "params": {"ts": "all", "cpu": True, "resolution": 1024, "antialiasing": 1, "rays": 24}}]
    for i, ts in enumerate(sets):
        name = ts["name"] if isinstance(ts, dict) else ts
        if name in SMART:
            steps += [{"id": "textureSet.select", "params": {"ts": i}},
                      {"id": "material.apply", "params": {"material": SMART[name], "top": True}}]
    script = os.path.join(out, "paint.json")
    with open(script, "w") as f:
        json.dump({"open": proj, "steps": steps, "save": proj}, f)
    tc("batch", "--in-place", script)
    tc("export", proj, out, "--format", "png")
    from PIL import Image, ImageChops
    for name, (r, g, b) in TINT.items():
        p = os.path.join(out, f"mesh_{name}_baseColor.png")
        if os.path.exists(p):
            im = Image.open(p).convert("RGB")
            ImageChops.multiply(im, Image.new("RGB", im.size, (int(r * 255), int(g * 255), int(b * 255)))).save(p)
    print("\n".join(sorted(os.listdir(out))))


if __name__ == "__main__":
    main()
