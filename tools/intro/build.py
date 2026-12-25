"""Build the fan intro end to end: Sculta models -> paint (wear.py) -> Sculta shots -> LoopCraft score -> MP4.

python tools/intro/build.py [--preview] [--no-paint] [--photos DIR] [--work DIR] [--mux-only] [--vo DIR | --voice NAME]
Output: assets/intro/LoadingScreen.mp4 (1280x720, 30 fps, H.264 + AAC, 21 s), which mode.ps1 / pvemode.py copy over
the game's startup video in offline mode. Everything in it is made here: no game files are read.
--preview renders four stills to <work>/frames instead of the full video.
"""
import json
import os
import shutil
import subprocess
import sys
import tempfile

import fetch_textures

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
# Needs a Sculta from 2026-12-25 or later: photo textures (materials.NAME.tiles) and lamp shadows.
SCULTA = r"E:\devtools\targets\sculta-photoreal\release\sculta.exe"
LOGO = os.path.join(ROOT, "assets", "menu", "logo.png")
OUT = os.path.join(ROOT, "assets", "intro", "LoadingScreen.mp4")
SECS = 21
END = SECS * 30
SLAM = 16.0  # the doors slam at frame 480, seen wide
LOGO_AT = 17.5  # 1.5 s of hum on the shut doors first, then the logo
CARD_AT = 19.0  # the fan disclaimer, on black, last: 2 s, long enough to read
# Motion blur: these frames render again with a long shutter (the rest keep shots.json's 0.35).
BLUR = {"shutter": 1.0, "frames": ["205..220", "450..486"]}  # the near miss; the slam
COLD = 90
IGNITE_MS = 1670  # the cold open is silent; the music hits on the engine ignition (frame 50)
# alkakrab - Indie Game Trailer Music Pack, "Hybrid 3" (credited in CREDITS.md); --music FILE overrides it.
MUSIC = r"D:\GodotLibrary\Audio\Music\Indie Game Trailer Music Pack\Indie Game Trailer Music Pack\ogg\Hybrid 3 (Full).ogg"
MUSIC_START = "12"
LIB = r"D:\GodotLibrary\Audio\SFX"
# Sound effects at times in seconds (credited in CREDITS.md): radio as the scan finds the ship and clears it, the slam.
SFX = [(r"free_radio_sounds_audio\static-burst-short.wav", 10.8, 0.8), (r"free_radio_sounds_audio\squelch-open.wav", 12.9, 0.8),
       (r"400 Sounds Pack\Machines\industrial_door_close.ogg", 15.3, 1.0), (r"400 Sounds Pack\Materials\metal_clang.ogg", SLAM, 0.9),
       (r"Echoes - Audio Super Kit v2.1\Audio\# Bonus Content\Pure Horror\One-shots\drone_ph_1.ogg", SLAM + 0.1, 0.35)]  # the hum
MUSIC_OUT = SLAM  # the music is gone by the slam
# The pirate broadcast (voice.json): a cut-down "For 70 years" speech over the shots, "We are Marauders" on the logo.
# Lines come from voice.py (Kokoro, in its own venv; voice.ps1's Windows voice without it) unless --vo DIR holds
# recorded <id>.wav files. Synthetic either way: record real takes before a release that features the broadcast.
VOICE = json.load(open(os.path.join(HERE, "voice.json")))["voice"]
SFX += [(r"free_radio_sounds_audio\static-burst-short.wav", t, v) for t, v in json.load(open(os.path.join(HERE, "voice.json")))["static"]]
KOKORO = r"E:\devtools\kokoro\venv\Scripts\python.exe"
VO_PITCH = 0.92  # a touch deeper and rougher
# Trim the takes' silence, drop the pitch, then a ship-radio band, some grit and a short hull echo.
VO_FX = ("silenceremove=start_periods=1:start_threshold=-45dB,areverse,silenceremove=start_periods=1:start_threshold=-45dB,"
         "areverse,aresample=48000,asetrate=48000*{p},aresample=48000,atempo={t},highpass=f=280,lowpass=f=3600,"
         "acompressor=threshold=0.1:ratio=6:attack=5:release=80:makeup=3,volume=2,asoftclip=type=tanh,"
         "aecho=0.8:0.6:35|70:0.22|0.12,volume={v}")


def run(*cmd, timeout=None):
    print(">", " ".join(os.path.basename(c) if i == 0 else c for i, c in enumerate(cmd)), flush=True)
    subprocess.run(cmd, check=True, timeout=timeout)


def make_rocks(work):
    """One centred model per tumbling asteroid (rocks.json), so each can spin in its own shot group."""
    out = os.path.join(work, "rocks")
    os.makedirs(out, exist_ok=True)
    proto = open(os.path.join(HERE, "rock_proto.sculta")).read()
    for r in json.load(open(os.path.join(HERE, "rocks.json")))["rocks"]:
        src = os.path.join(out, r["name"] + ".sculta")
        with open(src, "w") as f:
            f.write(proto + "%s = _rock%d | scale(%s, %s, %s)\n" % (r["name"], r["proto"], *r["scale"]))
        subprocess.run([SCULTA, "eval", "--strict", "--scene", "--out", src[:-7] + ".glb", src], check=True,
                       stdout=subprocess.DEVNULL)


def render(path, out, first, last, step=30):
    """Frames first..last in short batches: one long run can end with "memory allocation failed". Each batch gets a second try."""
    for a in range(first, last + 1, step):
        cmd = (SCULTA, "shot", path, "-o", out, "--frames", f"{a}..{min(a + step - 1, last)}")
        try:
            run(*cmd)
        except subprocess.CalledProcessError:
            run(*cmd)


def main():
    preview = "--preview" in sys.argv
    work = sys.argv[sys.argv.index("--work") + 1] if "--work" in sys.argv else os.path.join(tempfile.gettempdir(), "mpve_intro")
    os.makedirs(work, exist_ok=True)
    frames = os.path.join(work, "frames")
    if "--mux-only" not in sys.argv:  # --mux-only: reuse the rendered frames, redo music and encode
        for name in ("ship", "station", "extras", "plumes", "dust"):
            run(SCULTA, "eval", "--strict", "--scene", "--out", os.path.join(work, f"{name}.glb"), os.path.join(HERE, f"{name}.sculta"))
        for f in sorted(os.listdir(os.path.join(HERE, "fx"))):  # turrets, searchlight, bay strips, flash, blink
            os.makedirs(os.path.join(work, "fx"), exist_ok=True)
            run(SCULTA, "eval", "--strict", "--scene", "--out", os.path.join(work, "fx", f[:-7] + ".glb"), os.path.join(HERE, "fx", f))
        make_rocks(work)
        if "--no-paint" not in sys.argv:  # --no-paint: keep the painted maps already in the work folder (the slow step)
            shutil.rmtree(os.path.join(work, "tex"), ignore_errors=True)
            run(sys.executable, os.path.join(HERE, "wear.py"), os.path.join(work, "tex"),
                *[os.path.join(work, g) for g in ("ship.glb", "station.glb", "fx/door_l.glb", "fx/door_r.glb")])
        photos = sys.argv[sys.argv.index("--photos") + 1] if "--photos" in sys.argv else fetch_textures.DIR
        shutil.copytree(photos, os.path.join(work, "photos"), dirs_exist_ok=True)  # fetch_textures.py downloads them
        frames = os.path.join(work, "frames")
        shutil.rmtree(frames, ignore_errors=True)
        os.makedirs(frames)
        shot = json.load(open(os.path.join(HERE, "shots.json")))
        shot["root"] = work
        shot_path = os.path.join(work, "shots.json")
        json.dump(shot, open(shot_path, "w"))
        # The cold open (frames 1-COLD) is a dark pass: no sun or fill, so only the engine and its ignition light it.
        cold = dict(shot, lights=[L for L in shot["lights"] if L.get("type") == "point"],
                    world=dict(shot["world"], ambient=[0.0006, 0.0008, 0.0012]))
        cold_path = os.path.join(work, "shots_cold.json")
        json.dump(cold, open(cold_path, "w"))
        out = os.path.join(frames, "f_%04d.png")
        if preview:
            run(SCULTA, "shot", cold_path, "-o", out, "--frames", "30,58,80")
            run(SCULTA, "shot", shot_path, "-o", out, "--frames", "120,175,215,300,365,435,500")
            return
        render(cold_path, out, 1, COLD)
        render(shot_path, out, COLD + 1, END)
        blur_path = os.path.join(work, "shots_blur.json")
        json.dump(dict(shot, shutter=BLUR["shutter"]), open(blur_path, "w"))
        for fr in BLUR["frames"]:  # overwrite those frames with the blurred render
            run(SCULTA, "shot", blur_path, "-o", out, "--frames", fr)
    # --music FILE [--music-start S] uses a licensed track (credited in CREDITS.md) instead of the LoopCraft score.
    music = sys.argv[sys.argv.index("--music") + 1] if "--music" in sys.argv else MUSIC
    if "--score" in sys.argv:  # the old LoopCraft score instead
        music = None
    start = sys.argv[sys.argv.index("--music-start") + 1] if "--music-start" in sys.argv else MUSIC_START
    if music:
        os.makedirs(os.path.join(work, "music"), exist_ok=True)
        run("ffmpeg", "-v", "error", "-y", "-ss", start, "-i", music, "-t", str(SECS + 1), "-ar", "48000", "-ac", "2",
            os.path.join(work, "music", "intro_music.wav"))
    else:
        run(sys.executable, os.path.join(HERE, "score.py"), os.path.join(work, "music"))
    vo_dir = sys.argv[sys.argv.index("--vo") + 1] if "--vo" in sys.argv else os.path.join(work, "vo")
    if "--vo" not in sys.argv and os.path.exists(KOKORO):  # Kokoro neural TTS; --voice NAME auditions another voice
        voice = ["--voice", sys.argv[sys.argv.index("--voice") + 1]] if "--voice" in sys.argv else []
        run(KOKORO, os.path.join(HERE, "voice.py"), vo_dir, os.path.join(HERE, "voice.json"), *voice)
    elif "--vo" not in sys.argv:  # no Kokoro here: the Windows voice
        run("powershell", "-NoProfile", "-ExecutionPolicy", "Bypass", "-File", os.path.join(HERE, "voice.ps1"),
            "-Out", vo_dir, "-CueSheet", os.path.join(HERE, "voice.json"))
    # Titles: the mod's logo over the shut doors after the hum, then the fan-made card on black.
    font = "C\\:/Windows/Fonts/segoeui.ttf"
    card = (f"drawtext=fontfile='{font}':text='A fan-made intro for Marauders Offline':fontcolor=white@0.85:fontsize=30:"
            f"x=(w-tw)/2:y=h*0.45:enable='gte(t,{CARD_AT})':alpha='min(1,(t-{CARD_AT})/0.3)',"
            f"drawtext=fontfile='{font}':text='Not affiliated with Small Impact Games or Team17':fontcolor=white@0.6:"
            f"fontsize=20:x=(w-tw)/2:y=h*0.45+42:enable='gte(t,{CARD_AT})':alpha='min(1,(t-{CARD_AT})/0.3)'")
    # The render has its own grain and vignette (shots_base.json, post). After the slam the frame sinks toward black under the logo.
    # The wide slam holds undimmed through the hum; the frame sinks under the logo, then goes black for the card.
    vf = (f"[0:v]fade=t=in:st=0:d=1.2[raw];"
          f"color=black:s=1280x720:r=30:d={SECS},format=rgba,colorchannelmixer=aa=0.7,fade=t=in:st={LOGO_AT}:d=0.6:alpha=1[dim];"
          f"[raw][dim]overlay=shortest=1[bg];"
          f"[1:v]scale=480:-1,format=rgba,fade=t=in:st={LOGO_AT}:d=0.5:alpha=1[logo];"
          f"[bg][logo]overlay=(W-w)/2:H*0.12:enable='gte(t,{LOGO_AT})',fade=t=out:st={CARD_AT - 0.4}:d=0.4,{card}[v];"
          f"[2:a]atrim=0:{SECS},adelay={IGNITE_MS}:all=1,afade=t=in:st={IGNITE_MS / 1000}:d=0.15,afade=t=out:st={MUSIC_OUT - 1.4}:d=1.4,apad[mus];"
          + "".join(f"[{3 + i}:a]aresample=48000,aformat=channel_layouts=stereo,volume={v},adelay={int(t * 1000)}:all=1,apad[s{i}];"
                    for i, (_, t, v) in enumerate(SFX))
          + "".join(f"[{3 + len(SFX) + i}:a]" + VO_FX.format(p=VO_PITCH, t=round(L.get("tempo", 1) / VO_PITCH, 4), v=1.0)
                    + f",aformat=channel_layouts=stereo,adelay={int(L['t'] * 1000)}:all=1,apad[v{i}];" for i, L in enumerate(VOICE))
          + "".join(f"[v{i}]" for i in range(len(VOICE))) + f"amix=inputs={len(VOICE)}:normalize=0:duration=longest,asplit[vo][vokey];"
          # The music ducks under the broadcast.
          + "[mus][vokey]sidechaincompress=threshold=0.02:ratio=8:attack=15:release=350[musd];"
          + "[musd]" + "".join(f"[s{i}]" for i in range(len(SFX))) + f"[vo]amix=inputs={len(SFX) + 2}:normalize=0:duration=first,"
          f"alimiter=limit=0.95,atrim=0:{SECS}[a]")
    os.makedirs(os.path.dirname(OUT), exist_ok=True)
    run("ffmpeg", "-v", "error", "-y", "-framerate", "30", "-i", os.path.join(frames, "f_%04d.png"),
        "-loop", "1", "-framerate", "30", "-i", LOGO, "-i", os.path.join(work, "music", "intro_music.wav"),
        *[x for f, _, _ in SFX for x in ("-i", os.path.join(LIB, f))],
        *[x for L in VOICE for x in ("-i", os.path.join(vo_dir, L["id"] + ".wav"))],
        "-filter_complex", vf, "-map", "[v]", "-map", "[a]", "-t", str(SECS),
        "-c:v", "libx264", "-pix_fmt", "yuv420p", "-crf", "20", "-maxrate", "2200k", "-bufsize", "4400k", "-preset", "slow", "-profile:v", "high",  # maxrate: under 9 MB, one release piece
        "-c:a", "aac", "-b:a", "192k", "-ar", "48000", "-movflags", "+faststart", OUT)
    print("wrote", OUT)


if __name__ == "__main__":
    main()
