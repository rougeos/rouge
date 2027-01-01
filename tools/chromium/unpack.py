#!/usr/bin/env python3
"""Stage 2: unpacks the checked downloads into WORK/src, then checks what the
archive brought against pins.toml ([inside]).

    python3 -I unpack.py WORK [--remove-downloads]
"""
import os
import shutil
import subprocess
import sys
import tomllib

sys.path.insert(0, os.path.dirname(os.path.realpath(__file__)))
from fetch import HERE, digest  # noqa: E402


STAMP_TIME = 1_000_000_000


def check(entry, src):
    path = os.path.join(src, entry["file"])
    if not os.path.isfile(path):
        sys.exit(f"MISSING {entry['what']}: {entry['file']}")
    if "sha256" in entry:
        right = digest(path) == entry["sha256"]
    else:
        with open(path, errors="replace") as f:
            right = entry["holds"] in f.read()
    if not right:
        sys.exit(f"NOT THE PINNED ONE: {entry['what']}: {entry['file']}")
    print(f"right: {entry['what']}")


def main(work, *flags):
    with open(os.path.join(HERE, "pins.toml"), "rb") as f:
        pins = tomllib.load(f)
    src = os.path.join(work, "src")
    if os.path.exists(src):
        sys.exit(f"{src} is there already: a build starts from a fresh tree")
    for entry in pins["download"]:
        archive = os.path.join(work, "downloads", entry["name"])
        if not os.path.isfile(archive) or digest(archive) != entry["sha256"]:
            sys.exit(f"not fetched, or changed since: {entry['name']}")
        to = os.path.join(src, entry["unpack_to"])
        os.makedirs(to, exist_ok=True)
        subprocess.run(["tar", "-I", "xz -T0", "-xf", archive, "-C", to, f"--strip-components={entry['strip']}",
                        "--no-same-owner"], check=True)
        if "--remove-downloads" in flags:
            os.remove(archive)
    for entry in pins["inside"]:
        check(entry, src)
    for entry in pins.get("stamp", []):
        with open(os.path.join(src, entry["file"]), "w") as f:
            f.write(entry["text"] + "\n")
        # One fixed time: a time of now would have a kept build compile it all again.
        os.utime(os.path.join(src, entry["file"]), (STAMP_TIME, STAMP_TIME))
        print(f"written: {entry['file']}")
    print(f"free after unpacking: {shutil.disk_usage(work).free / 1e9:.0f} GB")


if __name__ == "__main__":
    main(*sys.argv[1:])
