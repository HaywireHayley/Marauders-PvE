"""The pirate broadcast lines from Kokoro-82M (Apache-2.0), run locally with kokoro-onnx.

E:/devtools/kokoro/venv/Scripts/python voice.py OUT_DIR voice.json [--voice NAME]  ->  OUT_DIR/<id>.wav (24 kHz mono)
Model files live in E:/devtools/kokoro (kokoro-v1.0.onnx, voices-v1.0.bin). Still synthetic: swap in recorded takes
with build.py --vo DIR before a release that features the broadcast.
"""
import json
import os
import sys

import soundfile as sf
from kokoro_onnx import Kokoro

MODEL = r"E:\devtools\kokoro"


def main():
    out, sheet = sys.argv[1], json.load(open(sys.argv[2]))
    voice = sys.argv[sys.argv.index("--voice") + 1] if "--voice" in sys.argv else sheet.get("tts_voice", "am_fenrir")
    k = Kokoro(os.path.join(MODEL, "kokoro-v1.0.onnx"), os.path.join(MODEL, "voices-v1.0.bin"))
    os.makedirs(out, exist_ok=True)
    for line in sheet["voice"]:
        audio, sr = k.create(line.get("say", line["text"]), voice=voice, speed=line.get("speed", 1.0), lang="en-us")
        sf.write(os.path.join(out, line["id"] + ".wav"), audio, sr)


if __name__ == "__main__":
    main()
