"""Writes a minimal UE 4.26 pak (version 11, unencrypted, uncompressed, unsigned) holding only our own text file.

Used to check whether the game mounts an unsigned pak beside its signed pakchunk0 (#636). Nothing from the game goes in.
usage: python make_test_pak.py <out.pak>
"""
import hashlib
import struct
import sys

MOUNT = "../../../"
FILES = {"RaidGame/Content/PvETest/pvetest.txt": b"Marauders PvE unsigned pak test (#636). If you can read this through the game, it mounted.\n"}


def fstr(s):
    b = s.encode("ascii") + b"\0"
    return struct.pack("<i", len(b)) + b


def fnv64(s, seed):
    h = 0xcbf29ce484222325 + seed & 0xFFFFFFFFFFFFFFFF
    for c in s.lower().encode("utf-16-le"):
        h = ((h ^ c) * 0x00000100000001b3) & 0xFFFFFFFFFFFFFFFF
    return h


def entry_header(size, sha):  # FPakEntry as written before each file's data (offset 0)
    return struct.pack("<qqqI", 0, size, size, 0) + sha + struct.pack("<BI", 0, 0)


def main(out):
    data, encoded, dirs, hashes = b"", b"", {}, {}
    seed = 0
    for path, body in FILES.items():
        offset = len(data)
        data += entry_header(len(body), hashlib.sha1(body).digest()) + body
        # encoded entry: offset, uncompressed size, size all 32-bit; no compression, not encrypted
        at = len(encoded)
        encoded += struct.pack("<III", (1 << 31) | (1 << 30) | (1 << 29), offset, len(body))
        d, name = path.rsplit("/", 1)
        dirs.setdefault(d + "/", {})[name] = at
        hashes[fnv64(path, seed)] = at
    # the directory index needs every parent directory listed
    for d in list(dirs):
        parts = d.strip("/").split("/")
        for i in range(len(parts)):
            dirs.setdefault("/".join(parts[:i]) + "/" if i else "/", {})

    def dir_index():
        b = struct.pack("<i", len(dirs))
        for d, files in dirs.items():
            b += fstr(d) + struct.pack("<i", len(files))
            for n, at in files.items():
                b += fstr(n) + struct.pack("<i", at)
        return b

    path_hash = struct.pack("<i", len(hashes)) + b"".join(struct.pack("<Qi", h, a) for h, a in hashes.items()) + dir_index()
    full_dir = dir_index()

    index_offset = len(data)
    head = fstr(MOUNT) + struct.pack("<iQ", len(FILES), seed)
    # the two secondary indexes go after the primary index; their offsets are absolute
    def primary(ph_off, fd_off):
        return (head + struct.pack("<I", 1) + struct.pack("<qq", ph_off, len(path_hash)) + hashlib.sha1(path_hash).digest()
                + struct.pack("<I", 1) + struct.pack("<qq", fd_off, len(full_dir)) + hashlib.sha1(full_dir).digest()
                + struct.pack("<i", len(encoded)) + encoded + struct.pack("<i", 0))
    size = len(primary(0, 0))
    ph_off = index_offset + size
    fd_off = ph_off + len(path_hash)
    index = primary(ph_off, fd_off)
    footer = (b"\0" * 16 + b"\0" + struct.pack("<Iiqq", 0x5A6F12E1, 11, index_offset, len(index))
              + hashlib.sha1(index).digest() + b"\0" * (32 * 5))
    with open(out, "wb") as f:
        f.write(data + index + path_hash + full_dir + footer)
    print(f"wrote {out}: {len(FILES)} file, {index_offset + len(index) + len(path_hash) + len(full_dir) + len(footer)} bytes")


if __name__ == "__main__":
    main(sys.argv[1])
