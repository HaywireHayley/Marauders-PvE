"""Write the fan intro's score as a LoopCraft script and bounce it: dreamy, classical, no drums.

python score.py <out dir>   ->  <out dir>/score.jsonl, intro_music.wav (48 kHz, 16-bit), intro.loopproj
60 bpm in 4/4, one chord a bar, six bars = 24 s to match the shots (A rocks, B fly-past, C chase, D station).
Strings hold the chords, a harp arpeggiates them, a celesta sings a slow line over the top.
"""
import json
import os
import subprocess
import sys

LC = r"E:\devtools\loopcraft\loopcraft-cli.exe"
BAR, Q = 384, 96  # 96 PPQ

# D major, dreamy: Dmaj7  Bm9  Gmaj7  Asus4->A  Gmaj7/B  Dadd9 (held).
CHORDS = [
    (38, [50, 54, 57, 61]),
    (35, [50, 54, 57, 61, 64]),
    (31, [47, 50, 54, 57]),
    (33, [50, 52, 57, 62]),
    (35, [50, 54, 55, 59]),
    (26, [50, 54, 57, 64, 66]),
]
# Celesta line: (bar, beat, key, beats).
MELODY = [(1, 0, 73, 2), (1, 2, 76, 2), (2, 0, 78, 3), (2, 3, 76, 1), (3, 0, 74, 4),
          (4, 0, 76, 2), (4, 2, 74, 1), (4, 3, 73, 1), (5, 0, 71, 4), (6, 0, 78, 2), (6, 2, 81, 6)]


def cmd(i, **p):
    return json.dumps({"id": i, "params": p})


def main():
    out = os.path.abspath(sys.argv[1])
    os.makedirs(out, exist_ok=True)
    L = [cmd("file.newFromTemplate", template="empty"), cmd("transport.tempo", bpm=60),
         cmd("channel.add", kind="strings", name="Strings"), cmd("channel.add", kind="pluck", name="Harp"),
         cmd("channel.add", kind="fm", name="Celesta"), cmd("channel.add", kind="strings", name="Basses"),
         cmd("channel.set", channel=0, volume=0.55), cmd("channel.set", channel=1, volume=0.5, pan=-0.2),
         cmd("channel.set", channel=2, volume=0.38, pan=0.2), cmd("channel.set", channel=3, volume=0.5),
         cmd("pattern.set", pattern=0, name="score")]

    def note(ch, start, key, length, vel):
        L.append(cmd("note.add", channel=ch, pattern=0, start=start, key=key, len=length, vel=vel))

    for b, (bass, chord) in enumerate(CHORDS):
        t0 = b * BAR
        last = b == len(CHORDS) - 1
        hold = BAR * 2 if last else BAR
        for k in chord:
            note(0, t0, k, hold, 0.45 + 0.05 * (b in (2, 5)))
        note(3, t0, bass, hold, 0.55)
        # Harp: up and back over two octaves in eighths, the last bar a single rolled chord.
        arp = [chord[0], chord[1], chord[2], chord[-1], chord[0] + 12, chord[-1], chord[2], chord[1]]
        if last:
            for j, k in enumerate(sorted(chord + [k + 12 for k in chord[:3]])):
                note(1, t0 + j * 12, k, BAR * 2 - j * 12, 0.5)
        else:
            for j, k in enumerate(arp):
                note(1, t0 + j * (Q // 2), k, Q, 0.42 + 0.08 * (j == 0))
    for bar, beat, key, beats in MELODY:
        note(2, (bar - 1) * BAR + beat * Q, key, beats * Q, 0.5)

    L.append(cmd("playlist.addClip", track=0, start=0, pattern=0, len=BAR * 7))
    for name, bar in [("rocks", 1), ("flypast", 2.25), ("chase", 4), ("station", 5.5)]:
        L.append(cmd("marker.add", tick=int((bar - 1) * BAR), name=name))
    script = os.path.join(out, "score.jsonl")
    with open(script, "w") as f:
        f.write("\n".join(L) + "\n")
    subprocess.run([LC, "script", script, "--bounce", os.path.join(out, "intro_music.wav"), "--bits", "16",
                    "--normalize", "-3", "--tail", "2", "--save", os.path.join(out, "intro.loopproj")], check=True)


if __name__ == "__main__":
    main()
