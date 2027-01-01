#!/usr/bin/env python3
"""Stage 1: downloads the inputs of pins.toml into WORK/downloads and checks
each against its size and sha256. A file already there and right is kept.

    python3 -I fetch.py WORK [NAME...]
"""
import hashlib
import os
import sys
import tomllib
import urllib.request

HERE = os.path.dirname(os.path.realpath(__file__))


def digest(path):
    with open(path, "rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def fetch(entry, folder):
    path = os.path.join(folder, entry["name"])
    if os.path.exists(path) and digest(path) == entry["sha256"]:
        print(f"kept {entry['name']}")
        return
    part, sha, size = path + ".part", hashlib.sha256(), 0
    with urllib.request.urlopen(entry["url"], timeout=120) as response, open(part, "wb") as out:
        while block := response.read(1 << 20):
            size += len(block)
            if size > entry["size"]:
                break
            sha.update(block)
            out.write(block)
    if size != entry["size"] or sha.hexdigest() != entry["sha256"]:
        os.remove(part)
        sys.exit(f"REFUSED {entry['name']}: {size} bytes, sha256 {sha.hexdigest()}; "
                 f"pins.toml says {entry['size']} bytes, {entry['sha256']}")
    os.replace(part, path)
    print(f"fetched {entry['name']}: {size} bytes, sha256 right")


def main(work, *names):
    with open(os.path.join(HERE, "pins.toml"), "rb") as f:
        pins = tomllib.load(f)
    folder = os.path.join(work, "downloads")
    os.makedirs(folder, exist_ok=True)
    for entry in pins["download"]:
        if not names or entry["name"] in names:
            fetch(entry, folder)


if __name__ == "__main__":
    main(*sys.argv[1:])
