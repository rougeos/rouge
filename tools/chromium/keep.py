#!/usr/bin/env python3
"""A finished build kept, and taken up by a later job (T3001).

ninja decides what to compile by the files' times. The sources come out of the
pinned archive with the same times in every job, and `pack` keeps the build
folder's to the nanosecond. What a job changes itself (the branch's patches,
change.py) gets the time it had in the kept build if its bytes are the same
(nothing is compiled again), and the time of now if they are not, also when a
change was taken away.

    python3 -I keep.py apply WORK [CHANGE]        patches/*.patch, then change.py
    python3 -I keep.py restore WORK TARGET SHA256 WORK/kept-TARGET.tar.zst
    python3 -I keep.py configured WORK TARGET     after configure.sh on a restored build
    python3 -I keep.py pack WORK TARGET           writes WORK/kept-TARGET.tar.zst

A release is never built from what is kept.
"""
import difflib
import glob
import hashlib
import itertools
import json
import os
import re
import shutil
import subprocess
import sys
import time

HERE = os.path.dirname(os.path.realpath(__file__))
sys.path.insert(0, HERE)

import change  # noqa: E402
from fetch import digest  # noqa: E402

RECORD = "kept.json"  # In the build folder.
TOUCHED = "touched.json"  # In WORK: what this job changed in the sources.
GN = "gn-times.json"  # In WORK: gn's files as the kept build had them.
# `gn gen` writes these anew in every job, and steps of the browser read
# build.ninja (about_credits.html and all that is made from it).
GN_FILES = ("build.ninja", "toolchain.ninja")


def inputs(target):
    """The digest of what a kept build may not differ in: the pins (version,
    compilers, build machine) and the settings."""
    sha = hashlib.sha256()
    for name in ("pins.toml", f"args/{target}.gn"):
        with open(os.path.join(HERE, name), "rb") as f:
            sha.update(f.read())
    return sha.hexdigest()


def named(patch):
    """The files a unified diff writes or removes."""
    found = set()
    with open(patch, errors="replace") as f:
        for line in f:
            match = re.match(r"(?:---|\+\+\+) [ab]/([^\t\n]+)", line)
            if match:
                found.add(match[1])
    return found


def apply(work, kind="none", patches=os.path.join(HERE, "patches")):
    src, touched = os.path.join(work, "src"), set()
    for patch in sorted(glob.glob(os.path.join(patches, "*.patch"))):
        # Not `git apply`: inside a checkout it skips paths without a word.
        subprocess.run(["patch", "-p1", "-F0", "--no-backup-if-mismatch", "-d", src, "-i", patch], check=True)
        touched |= named(patch)
    if kind != "none":
        change.main(work, kind)
        touched.add(change.CHANGES[kind][0])
    with open(os.path.join(work, TOUCHED), "w") as f:
        json.dump(sorted(touched), f)
    print(f"{len(touched)} source files changed by this job")


def now_of(path):
    return digest(path) if os.path.isfile(path) else None


def touched_of(work):
    with open(os.path.join(work, TOUCHED)) as f:
        return json.load(f)


def settle(src, old, touched):
    """Sets the times of the files that this job or the kept build changed.
    `old` is the kept record, {name: [sha256, mtime_ns]}."""
    again = []
    for name in sorted(set(old) | set(touched)):
        path = os.path.join(src, name)
        sha = now_of(path)
        if sha is None:
            continue
        if name in old and old[name][0] == sha:
            os.utime(path, ns=(old[name][1], old[name][1]))
        else:
            os.utime(path, ns=(time.time_ns(), time.time_ns()))
            again.append(name)
    return again


def rules(path):
    """A digest of a file of gn's without the sizes of its pools: gn takes those
    from the machine it runs on (64 links at once on the paid runner, 4 on a
    free one), and they change nothing that is made."""
    if not os.path.isfile(path):
        return None
    with open(path, "rb") as f:
        return hashlib.sha256(re.sub(rb"(?m)^  depth = \d+$", b"", f.read())).hexdigest()


def gn_times(folder):
    """{name: [digest of its rules, mtime_ns]} of gn's files that are there."""
    found = {}
    for name in GN_FILES:
        path = os.path.join(folder, name)
        if os.path.isfile(path):
            found[name] = [rules(path), os.stat(path).st_mtime_ns]
    return found


def configured(work, target):
    """After `gn gen` on a kept build: a file it wrote with the same bytes gets
    its old time back, so that nothing is made again for it."""
    folder = os.path.join(work, "src", "out", target)
    with open(os.path.join(work, GN)) as f:
        old = json.load(f)
    for name, (sha, mtime) in old.items():
        path = os.path.join(folder, name)
        if rules(path) == sha:
            os.utime(path, ns=(mtime, mtime))
        else:
            print(f"gn wrote a different {name}")
            with open(os.path.join(work, "kept-" + name)) as a, open(path) as b:
                lines = difflib.unified_diff(a.read().splitlines(), b.read().splitlines(), "kept", "now", n=0, lineterm="")
                for line in itertools.islice(lines, 40):
                    print(line[:300])


def restore(work, target, sha, archive):
    found = digest(archive)
    if found != sha:
        sys.exit(f"REFUSED: the kept build's sha256 is {found}, the branch says {sha}")
    out = os.path.join(work, "src", "out")
    if os.path.exists(os.path.join(out, target)):
        sys.exit("a build folder is there already")
    os.makedirs(out, exist_ok=True)
    subprocess.run(["tar", "-I", "zstd -T0", "-xf", archive, "-C", out, "--no-same-owner"], check=True)
    os.remove(archive)
    with open(os.path.join(out, target, RECORD)) as f:
        record = json.load(f)
    if record["inputs"] != inputs(target):
        sys.exit("REFUSED: pins.toml or the settings changed since this build was kept: build from nothing")
    with open(os.path.join(work, GN), "w") as f:
        json.dump(gn_times(os.path.join(out, target)), f)
    for name in GN_FILES:
        if os.path.isfile(os.path.join(out, target, name)):
            shutil.copyfile(os.path.join(out, target, name), os.path.join(work, "kept-" + name))
    again = settle(os.path.join(work, "src"), record["changed"], touched_of(work))
    print(f"restored; changed since the kept build: {len(again)} files {' '.join(again[:20])}")


def pack(work, target):
    src = os.path.join(work, "src")
    changed = {}
    for name in touched_of(work):
        path = os.path.join(src, name)
        if os.path.isfile(path):
            changed[name] = [digest(path), os.stat(path).st_mtime_ns]
    out = os.path.join(src, "out")
    with open(os.path.join(out, target, RECORD), "w") as f:
        json.dump({"inputs": inputs(target), "changed": changed}, f)
    archive = os.path.join(work, f"kept-{target}.tar.zst")
    # posix (pax) keeps nanoseconds; GNU's own format cuts them off.
    subprocess.run(["tar", "--format=posix", "--pax-option=delete=atime,delete=ctime", "--owner=0", "--group=0",
                    "--numeric-owner", "-I", "zstd -T0 -3", "-cf", archive, "-C", out, target], check=True)
    print(f"kept: {os.path.getsize(archive)} bytes, sha256 {digest(archive)}")


if __name__ == "__main__":
    {"apply": apply, "restore": restore, "configured": configured, "pack": pack}[sys.argv[1]](*sys.argv[2:])
