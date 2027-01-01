#!/usr/bin/env python3
"""Stage 5, inside `box`: copies what the browser needs to run (GN's own list,
runtime_deps) into /work/result/TARGET, with a list of hashes.

    tools/chromium/box WORK python3 -I /scripts/package.py x64|arm64 [--check]

`--check` copies nothing: before a build, it looks that each file of the list is
one some step of the build writes (run by configure.sh).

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


def declared(out):
    """Every output that the ninja files declare."""
    found = set()
    for folder, _, names in os.walk(out):
        for name in (n for n in names if n.endswith(".ninja")):
            with open(os.path.join(folder, name), errors="replace") as f:
                for line in f:
                    if line.startswith("build "):
                        outputs = line[6:].partition(": ")[0].split()
                        found.update(os.path.normpath(o) for o in outputs if o != "|")
    return found


def unwritten(out, deps, outputs):
    """The entries under `out` that no step writes."""
    folders = {o[:i] for o in outputs for i, c in enumerate(o) if c == "/"}
    for line in deps:
        path = os.path.normpath(os.path.join(out, line.strip()))
        if line.strip() and path.startswith(out + os.sep) and not path.endswith(SKIP):
            name = os.path.relpath(path, out)
            if name not in outputs and name not in folders and not os.path.exists(path):
                yield name


def main(target, *flags, work="/work"):
    out = os.path.join(work, "src", "out", target)
    deps = subprocess.run([os.path.join(work, "src/buildtools/linux64/gn"), "desc", out,
                           os.environ.get("GN_LABEL") or "//chrome:chrome", "runtime_deps"],
                          cwd=os.path.join(work, "src"), check=True, capture_output=True, text=True).stdout
    if "--check" in flags:
        entries = deps.splitlines()
        bad = sorted(unwritten(out, entries, declared(out)))
        if not entries or bad:
            sys.exit(f"the package would lack: {' '.join(bad[:20]) or 'everything, the list is empty'}")
        print(f"{target}: the package's list holds, {len(entries)} entries")
        return
    copy(out, files_of(out, deps.splitlines()), os.path.join(work, "result", target))


if __name__ == "__main__":
    main(*sys.argv[1:])
