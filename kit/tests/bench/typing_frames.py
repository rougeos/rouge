#!/usr/bin/env python3
"""Typing, on drawn frames (docs/threads.md, "Where the interface runs ahead of the app"): for
every frame drawn while typing, the field's text as the user's edits left it (what the field
draws) against the app's echo of it as the tree held it for that frame (the inspect request
`lists` with KIT_WATCH_NODES; `edited` in each frame). Plain typing at 80 ms a key, then typing
during a 500 ms press handler. Run inside a tests/lib/session.sh session.

    tests/bench/typing_frames.py
"""
import json, os, subprocess, sys, time
KIT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import App, NODE, RUN, centre, pointer, loadavg  # noqa: E402

bundle = os.path.join(RUN, "threads-typing.mjs")
subprocess.run([NODE, os.path.join(KIT, "packages/react/node/cli.mjs"), "build", "--entry", "tests/bench/threads/main.tsx", "--out", bundle,
                "--css", "tests/bench/threads/app.css"], cwd=KIT, check=True, capture_output=True, timeout=120)


def analyse(rec, initial):
    frames, behind, runs, cur, gaps = 0, 0, [], None, []
    fs = rec["frames"]
    for i, f in enumerate(fs):
        ed = f.get("edited") or {}
        if not ed:
            continue
        field = list(ed.values())[0]["v"]
        w = f.get("watched") or {}
        # No batch applied yet since the recording began: the echo is what it was before.
        echo = next((v[5:] for v in (w.get("echo") or {}).values() if isinstance(v, str) and v.startswith("Echo ")), None) if w else initial
        frames += 1
        if echo != field:
            behind += 1
            if cur is None:
                cur = f["at"]
        elif cur is not None:
            runs.append(f["at"] - cur)
            cur = None
    runs.sort()
    return {"frames": frames, "frames_field_ahead_of_app": behind,
            "ahead_ms": {"n": len(runs), "median": round(runs[len(runs) // 2], 1) if runs else None, "max": round(runs[-1], 1) if runs else None}}


out = {"load": loadavg(), "model": os.environ.get("KIT_THREAD") or "default"}
a = App(bundle=bundle, size="900x500", n=10, env={"KIT_WATCH_NODES": "echo"})
try:
    a.wait_first_frame()
    a.wait_sockets()
    time.sleep(1.0)
    x, y = centre(a, "field")
    pointer("move", int(x), int(y))
    pointer("click")
    time.sleep(0.4)
    for name, before, initial in (("plain", None, ""), ("during-500ms-handler", "slow-500", "the quick brown fox jumps")):
        a.inspect.call("lists", record=True)
        if before:
            # Pressed through the inspect interface, so the field keeps the keyboard focus.
            a.action(before)
            time.sleep(0.02)
            subprocess.run(["wtype", "-d", "60", " busy"], timeout=20)
        else:
            subprocess.run(["wtype", "-d", "80", "the quick brown fox jumps"], timeout=20)
        time.sleep(1.2)
        rec = a.inspect.call("lists", record=False)
        out[name] = analyse(rec, initial)
finally:
    a.stop()
print(json.dumps(out))
