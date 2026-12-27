"""Does the launcher's update button work for players? The release step that catches "UP TO DATE" and "CAN'T CHECK"
(docs/RELEASING.md). Runs the update.py that shipped, not the one in this checkout. Only reads from GitHub.

    python tools/release/check_updater.py --local     before publishing: the build in release/MaraudersOffline/
    python tools/release/check_updater.py             after publishing: the newest release, and the one before it

Each updater is asked twice: as this PC is, and as a PC whose Windows has none of the root certificates GitHub needs
(build 69 failed there: GitHub changed certificate authority the day after it came out). That second case is Windows
only. Needs the GitHub CLI (gh) after publishing. Exits 1 when anything fails.
"""
import json
import os
import re
import subprocess
import sys
import tempfile
import zipfile

REPO = "HaywireHayley/Marauders-PvE"
SRC = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
WANTED = ("launcher/update.py", "version.txt", "deps.json")
# argv: the build's launcher folder, "bare" or "normal". Prints {latest, installed, behind, error}.
PROBE = """
import json, ssl, sys
sys.path.insert(0, sys.argv[1])
if sys.argv[2] == "bare":
    ssl.enum_certificates = lambda store: []
import update
rel = update.latest(timeout=20)
print(json.dumps({"latest": rel and rel["tag"], "installed": update.installed(),
                  "behind": bool(update.newer(rel, update.installed())), "error": getattr(update, "last_error", None)}))
"""
failed = []


def report(ok, text):
    print(("ok    " if ok else "FAIL  ") + text)
    if not ok:
        failed.append(text)


def probe(folder, mode):
    r = subprocess.run([sys.executable, "-I", "-c", PROBE, os.path.join(folder, "launcher"), mode],
                       capture_output=True, text=True, timeout=90)
    return json.loads(r.stdout) if r.returncode == 0 else {"latest": None, "error": r.stderr.strip()[-300:]}


def modes():
    return ("normal", "bare") if sys.platform == "win32" else ("normal",)


def check_asks(folder, name, latest, behind=None):
    """This build's updater reaches GitHub and sees `latest`; behind: whether it must offer it."""
    for mode in modes():
        got = probe(folder, mode)
        where = "on a PC without GitHub's root certificates" if mode == "bare" else "on this PC"
        report(got["latest"] == latest, f"{name} sees {latest} {where}"
               + ("" if got["latest"] == latest else f" (got {got['latest']}: {got.get('error') or 'no reason given'})"))
        if behind is not None and got["latest"]:
            report(got["behind"] == behind, f"{name} {'offers the update' if behind else 'says UP TO DATE'} {where}")


def gh(*args):
    return subprocess.run(["gh", *args], check=True, capture_output=True, text=True, encoding="utf-8").stdout


def unpack(tag, tmp):
    """The files of a published build that the updater uses, in a folder of its own."""
    name = f"MaraudersOffline-{tag.replace('public-test-', '')}.zip"
    folder = os.path.join(tmp, tag)
    os.makedirs(folder)
    gh("release", "download", tag, "-R", REPO, "-p", name, "-D", folder)
    with zipfile.ZipFile(os.path.join(folder, name)) as z:
        for rel in WANTED:
            path = os.path.join(folder, *rel.split("/"))
            os.makedirs(os.path.dirname(path), exist_ok=True)
            with open(path, "wb") as f:
                f.write(z.read("MaraudersOffline/" + rel))
    return folder


def check_name(folder, tag):
    with open(os.path.join(folder, "version.txt"), encoding="utf-8") as f:
        version = f.read().strip()
    dated = re.fullmatch(r"public-test-\d{8}\.\d+", version)
    report(bool(dated) and version == tag, f"version.txt is {version}" + ("" if version == tag else f", the tag is {tag}"))


def local():
    folder = os.path.join(SRC, "release", "MaraudersOffline")
    with open(os.path.join(folder, "version.txt"), encoding="utf-8") as f:
        version = f.read().strip()
    check_name(folder, version)
    latest = gh("api", f"repos/{REPO}/releases/latest", "--jq", ".tag_name").strip()
    check_asks(folder, "this build", latest)


def published():
    tags = [r["tagName"] for r in json.loads(gh("release", "list", "-R", REPO, "-L", "5", "--exclude-drafts", "--exclude-pre-releases",
                                                "--json", "tagName"))]
    latest = gh("api", f"repos/{REPO}/releases/latest", "--jq", ".tag_name").strip()
    report(latest == tags[0], f"GitHub's Latest is the newest release, {tags[0]}")
    previous = tags[tags.index(latest) + 1]
    assets = {a["name"] for a in json.loads(gh("release", "view", latest, "-R", REPO, "--json", "assets"))["assets"]}
    base = "MaraudersOffline-" + latest.replace("public-test-", "")
    with tempfile.TemporaryDirectory(prefix="pve-check-") as tmp:
        new = unpack(latest, tmp)
        check_name(new, latest)
        with open(os.path.join(new, "deps.json"), encoding="utf-8") as f:
            want = {f"{base}-deps-{part}.zip" for part in json.load(f)["parts"]} | {f"{base}-installer.zip"}
        report(want <= assets, "every -deps- zip and the installer are uploaded"
               + ("" if want <= assets else ": missing " + ", ".join(sorted(want - assets))))
        check_asks(new, latest, latest, behind=False)
        check_asks(unpack(previous, tmp), previous, latest, behind=True)


if __name__ == "__main__":
    local() if sys.argv[1:] == ["--local"] else published()
    if failed:
        sys.exit(f"\n{len(failed)} failed. Players on those builds need the steps by hand in the release notes "
                 "(docs/RELEASING.md, When the update button fails).")
