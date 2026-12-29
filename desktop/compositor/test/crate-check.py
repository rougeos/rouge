#!/usr/bin/env python3
"""crates/wayland-backend is the release that its NOTICE names with the patch beside it, and nothing else (T109).

    python3 -I test/crate-check.py [--release FILE]

The release is fetched from crates.io, or taken from FILE; either way it has the sum in the NOTICE. Exits 0
when all is so; prints PASS or FAIL lines as it goes."""
import argparse
import hashlib
import io
import os
import re
import subprocess
import sys
import tarfile
import tempfile
import time
import tomllib
import urllib.request

HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CRATE, OURS = os.path.join(HERE, "crates", "wayland-backend"), {"NOTICE", "turns.patch"}
LEFT_OUT = re.compile(r"src/(sys|test)/|tests/|(Cargo\.lock|Cargo\.toml\.orig|\.cargo_vcs_info\.json)$")
bad = 0


def check(ok, what):
    global bad
    bad += not ok
    print(("PASS " if ok else "FAIL ") + what)
    return ok


def fetched(address):
    for wait in (2, 10, 0):
        try:
            with urllib.request.urlopen(address, timeout=60) as answer:
                return answer.read()
        except OSError as e:
            print(f"the release could not be fetched: {e}")
            time.sleep(wait)
    return b""


def files_of(folder):
    found = {}
    for at, _, names in os.walk(folder):
        for name in names:
            path = os.path.join(at, name)
            with open(path, "rb") as f:
                found[os.path.relpath(path, folder)] = f.read()
    return found


def main():
    args = argparse.ArgumentParser()
    args.add_argument("--release")
    asked = args.parse_args()
    with open(os.path.join(CRATE, "NOTICE")) as f:
        said = dict(re.findall(r"^  (version|source|sha256): (\S+)$", f.read(), re.M))
    with open(os.path.join(HERE, "Cargo.lock"), "rb") as f:
        lock = tomllib.load(f)
    locked = [(p["version"], p.get("source")) for p in lock["package"] if p["name"] == "wayland-backend"]
    check(locked == [(said["version"], None)] and not lock.get("patch"),
          f"the lock file has this folder's {said['version']} and no other: {locked}, unused {lock.get('patch')}")
    if asked.release:
        with open(asked.release, "rb") as f:
            release = f.read()
    else:
        release = fetched(said["source"])
    if not check(hashlib.sha256(release).hexdigest() == said["sha256"], f"the release has the sum in the NOTICE ({len(release)} bytes)"):
        return
    with tempfile.TemporaryDirectory(dir=os.environ.get("RUNNER_TEMP")) as work:
        top = f"wayland-backend-{said['version']}"
        with tarfile.open(fileobj=io.BytesIO(release), mode="r:gz") as t:
            t.extractall(work, filter="data")
        # (`--fuzz=0`: each line that the patch rests on is there as it says.)
        done = subprocess.run(["patch", "-p1", "--fuzz=0", "--no-backup-if-mismatch", "-i", os.path.join(CRATE, "turns.patch")],
                              cwd=os.path.join(work, top), capture_output=True, text=True)
        check(done.returncode == 0 and "offset" not in done.stdout, f"the patch is this release's: {done.stdout.split()} {done.stderr.strip()}")
        theirs = {name: text for name, text in files_of(os.path.join(work, top)).items() if not LEFT_OUT.match(name)}
    here = {name: text for name, text in files_of(CRATE).items() if name not in OURS}
    differ = sorted(name for name in theirs.keys() | here.keys() if theirs.get(name) != here.get(name))
    check(len(here) > 20 and not differ, f"the folder is the release with the patch, {len(here)} files: {differ or 'none differs'}")


main()
sys.exit(1 if bad else 0)
