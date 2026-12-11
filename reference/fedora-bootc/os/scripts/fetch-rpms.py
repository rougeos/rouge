#!/usr/bin/python3
"""Download the RPMs locked for this machine's architecture and verify them.

Usage: fetch-rpms.py LOCKFILE DESTDIR

Reads rpms.lock.yaml (rpm-lockfile-prototype format), downloads every package
listed for the architecture reported by uname, and checks its size and SHA-256
against the lock. Any mismatch or failed download stops the build. Runs inside
the base image during the build, so it uses only Python's standard library and
PyYAML, which the base image ships.

If RPM_MIRROR is set, it replaces the scheme and host of every locked URL, so
the same lock can be served from our own mirror later.
"""

import hashlib
import os
import platform
import sys
import time
import urllib.parse
import urllib.request

import yaml


def fetch(url, dest, attempts=4):
    for attempt in range(1, attempts + 1):
        try:
            with urllib.request.urlopen(url, timeout=120) as resp, open(dest, "wb") as out:
                while chunk := resp.read(1 << 20):
                    out.write(chunk)
            return
        except Exception as exc:  # network errors, HTTP errors
            if attempt == attempts:
                raise
            print(f"retry {attempt} for {url}: {exc}", file=sys.stderr)
            time.sleep(5 * attempt)


def main():
    lockfile, destdir = sys.argv[1], sys.argv[2]
    arch = platform.machine()
    with open(lockfile) as f:
        lock = yaml.safe_load(f)
    entries = [a for a in lock["arches"] if a["arch"] == arch]
    if len(entries) != 1:
        sys.exit(f"lockfile has no single entry for arch {arch}")
    packages = entries[0]["packages"]
    if entries[0].get("module_metadata"):
        sys.exit("module metadata in the lock is not supported")

    mirror = os.environ.get("RPM_MIRROR")
    os.makedirs(destdir, exist_ok=True)
    for pkg in packages:
        url = pkg["url"]
        if mirror:
            parts = urllib.parse.urlsplit(url)
            url = mirror.rstrip("/") + parts.path
        algo, _, expected = pkg["checksum"].partition(":")
        name = os.path.basename(urllib.parse.urlsplit(url).path)
        dest = os.path.join(destdir, name)
        fetch(url, dest)
        digest = hashlib.new(algo)
        with open(dest, "rb") as f:
            while chunk := f.read(1 << 20):
                digest.update(chunk)
        size = os.path.getsize(dest)
        if digest.hexdigest() != expected or size != pkg["size"]:
            sys.exit(f"checksum or size mismatch for {name}: "
                     f"got {algo}:{digest.hexdigest()} ({size} bytes)")
        print(f"ok {name}")
    print(f"{len(packages)} packages verified for {arch}")


if __name__ == "__main__":
    main()
