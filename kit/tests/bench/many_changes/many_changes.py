#!/usr/bin/env python3
"""What a frame costs in which a table's rows all change at once (T2394), for native modules taken in turns
on one machine: many_changes/main.tsx is the app. Runs inside a headless session (tests/lib/session.sh).

    many_changes.py ROUNDS LABEL=MODULE:BUNDLE ...

For each change, in ms: `apply`, the batch put into the tree; `view`, the elements built from it; both as the
module times them. `commit`: the renderer's whole update of that frame on the processor, view, layout and
text in it, from its own log (a module built with the feature `frame-profile`)."""
import json, os, statistics, subprocess, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "..", "lib"))
from kitapp import App  # noqa: E402

rounds, builds = int(sys.argv[1]), [a.split("=", 1) for a in sys.argv[2:]]
STEPS = ("apply", "view", "commit")
found, shape = {}, {}


def run(label, module, bundle):
    log = f"/tmp/many-{label}.frames"
    if os.path.exists(log):
        os.remove(log)
    a = App(bundle=bundle, size="1200x800", painter="gpu", env={"KIT_ADDON": module, "RUNE_FRAME_LOG": log})
    try:
        a.p.wait(180)
    finally:
        a.stop()
    text = open(a.err_path, errors="replace").read()
    scenes = [json.loads(l[5:]) for l in text.splitlines() if l.startswith("MANY ")]
    if len(scenes) != 3:
        raise RuntimeError(f"{label}: {len(scenes)} scenes: {text[-1500:]}")
    frames = []
    for line in open(log):
        try:
            frames.append(json.loads(line))
        except ValueError:
            pass
    for s in scenes:
        ticks = s["ticks"][10:]
        inside = [f["commit"] / 1e6 for f in frames if s["from"] <= f["t"] <= s["to"] and f.get("commit")]
        of = {"apply": [t["applyUs"] / 1e3 for t in ticks], "view": [t["viewUs"] / 1e3 for t in ticks], "commit": inside[10:]}
        for step in STEPS:
            if of[step]:
                found.setdefault((s["scene"], step, label), []).append(statistics.median(of[step]))
        shape[(s["scene"], label)] = {k: statistics.median(t[k] for t in ticks) for k in ("batches", "ops", "views", "built")} | {"frames": len(inside)}


for r in range(rounds):
    for label, where in (builds if r % 2 == 0 else builds[::-1]):
        run(label, *where.split(":"))
for (scene, label), of in sorted(shape.items()):
    print(f"SHAPE {scene} {label}: {json.dumps(of)}")
for scene in ("ordinary", "one-lands", "all-land"):
    for step in STEPS:
        for label, _ in builds:
            v = found.get((scene, step, label))
            if v:
                print(f"COST {os.environ.get('ROWS', '300')} rows, {scene}, {step}, {label}: {statistics.median(v):.3f} ms (rounds {min(v):.3f} to {max(v):.3f}, {len(v)})")
