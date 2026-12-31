#!/usr/bin/env python3
"""Measures a random sample of the browser's compile steps, for the estimate of
a whole build on a small machine. Three stages, inside `box`:

    sample.py pick TARGET N      writes out/TARGET/sample.txt, and counts the graph
    (ninja builds sample.txt with -j equal to the processors)
    sample.py report TARGET      times from .ninja_log, and how many objects
                                 read each header that stage 7 changes
"""
import json
import os
import random
import re
import statistics
import subprocess
import sys

NINJA = "third_party/ninja/ninja"
GOALS = ["chrome", "chrome_sandbox", "chrome_crashpad_handler"]
HEADERS = ["content/public/browser/web_contents.h", "ui/aura/window.h", "base/functional/callback.h"]
INCLUDE = re.compile(rb'^[ \t]*#[ \t]*include[ \t]+"([^"\n]+)"', re.M)


def commands(out):
    """{object file: source} of every compile step of the whole graph."""
    text = subprocess.run([NINJA, "-C", out, "-t", "compdb"], check=True, capture_output=True, text=True).stdout
    return {e["output"]: os.path.normpath(os.path.join(e["directory"], e["file"]))
            for e in json.loads(text) if e["output"].endswith(".o")}


def goal_objects(out):
    text = subprocess.run([NINJA, "-C", out, "-t", "inputs", *GOALS], check=True,
                          capture_output=True, text=True).stdout
    return sorted({line for line in text.splitlines() if line.endswith(".o")})


def steps(out):
    text = subprocess.run([NINJA, "-C", out, "-t", "commands", *GOALS], check=True,
                          capture_output=True, text=True).stdout
    return len(text.splitlines())


def pick(target, count):
    out = f"out/{target}"
    objects = goal_objects(out)
    chosen = random.Random(2736).sample(objects, int(count))
    with open(f"{out}/sample.txt", "w") as f:
        f.writelines(name + "\n" for name in chosen)
    total = steps(out)
    print(f"{target}: {total} steps, of which {len(objects)} objects; {len(chosen)} picked")


def durations(log):
    """{output: seconds}; a later line of the log wins. Outputs of one step
    share their times, so a step is counted once, by (start, end, hash)."""
    seen, found = set(), {}
    with open(log) as f:
        for line in f:
            parts = line.rstrip("\n").split("\t")
            if len(parts) != 5:
                continue
            start, end, _, output, digest = parts
            if (start, end, digest) not in seen:
                seen.add((start, end, digest))
                found[output] = (int(end) - int(start)) / 1000
    return found


def stats(name, values):
    if len(values) < 2:
        return f"{name}: {len(values)} steps"
    mean = statistics.fmean(values)
    error = 2 * statistics.stdev(values) / len(values) ** 0.5
    return (f"{name}: {len(values)} steps, mean {mean:.2f} s (+-{error:.2f}), "
            f"median {statistics.median(values):.2f} s, longest {max(values):.0f} s, sum {sum(values):.0f} s")


def readers(sources, roots):
    """{header: how many of `sources` include it, directly or not}. Quoted
    includes only, every branch of every #if, so it can count slightly high;
    generated headers that were not built are not followed."""
    includes = {}

    def of(path):
        if path not in includes:
            try:
                with open(path, "rb") as f:
                    text = f.read()
            except OSError:
                text = b""
            found = []
            for name in INCLUDE.findall(text):
                name = name.decode(errors="replace")
                for root in (os.path.dirname(path), *roots):
                    full = os.path.normpath(os.path.join(root, name))
                    if os.path.isfile(full):
                        found.append(full)
                        break
            includes[path] = found
        return includes[path]

    stack = list(sources)
    while stack:
        for child in of(stack.pop()):
            if child not in includes:
                stack.append(child)
    by = {}
    for parent, children in includes.items():
        for child in children:
            by.setdefault(child, []).append(parent)
    counts = {}
    for header in HEADERS:
        reached, todo = set(), [os.path.abspath(header)]
        while todo:
            for parent in by.get(todo.pop(), ()):
                if parent not in reached:
                    reached.add(parent)
                    todo.append(parent)
        counts[header] = sum(1 for s in sources if s in reached)
    return counts


def report(target):
    out = f"out/{target}"
    with open(f"{out}/sample.txt") as f:
        chosen = f.read().split()
    times = durations(f"{out}/.ninja_log")
    done = [times[n] for n in chosen if n in times]
    print(f"{target}: {len(done)} of {len(chosen)} sampled objects were built")
    print(stats("sampled objects", done))
    groups = {}
    for name, seconds in times.items():
        kind = "objects" if name.endswith(".o") else "links" if name.startswith("./") else "other"
        groups.setdefault(kind, []).append(seconds)
    for kind, values in sorted(groups.items()):
        print(stats(f"all built, {kind}", values))
    sources = commands(out)
    objects = [os.path.abspath(sources[n]) for n in goal_objects(out) if n in sources]
    for header, count in readers(objects, [os.getcwd(), os.path.abspath(f"{out}/gen")]).items():
        print(f"{header}: read by {count} of {len(objects)} objects")


if __name__ == "__main__":
    {"pick": pick, "report": report}[sys.argv[1]](*sys.argv[2:])
