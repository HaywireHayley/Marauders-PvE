"""Download the intro's photo textures: CC0 sets from ambientCG (https://ambientcg.com), kept out of the repository.

python fetch_textures.py [DIR]    (default: E:/devtools/intro-textures; build.py --photos DIR uses another folder)
"""
import io
import os
import sys
import urllib.request
import zipfile

SETS = ("Metal022", "MetalPlates013", "Rock030")
DIR = r"E:\devtools\intro-textures"


def main():
    out = sys.argv[1] if len(sys.argv) > 1 else DIR
    for name in SETS:
        folder = os.path.join(out, name)
        if os.path.isdir(folder) and os.listdir(folder):
            continue
        req = urllib.request.Request(f"https://ambientcg.com/get?file={name}_2K-JPG.zip", headers={"User-Agent": "Mozilla/5.0"})
        z = zipfile.ZipFile(io.BytesIO(urllib.request.urlopen(req, timeout=300).read()))
        os.makedirs(folder, exist_ok=True)
        for n in z.namelist():
            if "/" not in n and ".." not in n and n.lower().endswith((".jpg", ".png")):
                z.extract(n, folder)
        print("fetched", name)


if __name__ == "__main__":
    main()
