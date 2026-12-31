#!/usr/bin/env python3
"""Stage 5, inside `box`: copies what the browser needs to run (GN's own list,
runtime_deps) into /work/result/TARGET, with a list of hashes.

    tools/chromium/box WORK python3 -I /scripts/package.py x64|arm64

GN_LABEL names another GN target than the browser.
"""
import hashlib
import os
import shutil
import subprocess
import sys

SKIP = (".TOC", ".stamp")


def files_of(out, deps):
    """The files under `out` that the list names, folders walked."""
    for line in deps:
        path = os.path.normpath(os.path.join(out, line.strip()))
        if not line.strip() or not path.startswith(out + os.sep):
            continue  # A source file of a test, or an empty line.
        if os.path.isdir(path):
            for folder, _, names in os.walk(path):
                for name in names:
                    yield os.path.relpath(os.path.join(folder, name), out)
        elif not path.endswith(SKIP):
            yield os.path.relpath(path, out)


def copy(out, names, result):
    shutil.rmtree(result, ignore_errors=True)
    os.makedirs(result)
    lines, total = [], 0
    for name in sorted(set(names)):
        to = os.path.join(result, "files", name)
        os.makedirs(os.path.dirname(to), exist_ok=True)
        shutil.copy(os.path.join(out, name), to)
        with open(to, "rb") as f:
            sha = hashlib.file_digest(f, "sha256").hexdigest()
        size = os.path.getsize(to)
        total += size
        lines.append(f"{sha}  {size}  {name}\n")
    with open(os.path.join(result, "manifest.txt"), "w") as f:
        f.writelines(lines)
    print(f"{len(lines)} files, {total / 1e6:.0f} MB")


def main(target, work="/work"):
    out = os.path.join(work, "src", "out", target)
    deps = subprocess.run([os.path.join(work, "src/buildtools/linux64/gn"), "desc", out,
                           os.environ.get("GN_LABEL") or "//chrome:chrome", "runtime_deps"],
                          cwd=os.path.join(work, "src"), check=True, capture_output=True, text=True).stdout
    copy(out, files_of(out, deps.splitlines()), os.path.join(work, "result", target))


if __name__ == "__main__":
    main(*sys.argv[1:])
