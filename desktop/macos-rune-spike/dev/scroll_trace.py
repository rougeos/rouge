#!/usr/bin/env python3
"""Feeds a synthetic trackpad gesture trace to the demo's Scroll tab through Rune's own inspect
socket (its `input` method calls the runtime's wheel handler directly; nothing goes through the
system), steps Rune's virtual clock at 120 Hz, and records the list's scroll offset per frame.

The trace mimics what AppKit sends for a flick toward the top while the list is at its top:
a finger phase (began, moved..., ended) and, within 50 ms, a momentum phase (began, moved...
with decaying deltas, ended), the way winit forwards both as ordinary phases.

    dev/scroll_trace.py MODE(rune|bounce) OUT.json
"""
import json, os, subprocess, sys, time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from rune_inspect import call  # noqa: E402

mode, out = sys.argv[1], sys.argv[2]
build = os.environ["SPIKE_BUILD"]
binp = os.path.join(os.environ["CARGO_TARGET_DIR"], "release", "rune-demo")
run = os.path.join(build, "run")
sock = os.path.join(run, f"trace-{mode}.sock")
db = os.path.join(run, f"trace-{mode}.db")
for p in (sock, db, db + "-wal", db + "-shm"):
    if os.path.exists(p):
        os.remove(p)
env = dict(os.environ, RUNE_OPEN_INACTIVE="1", DEMO_DB=db, DEMO_TAB="scroll", DEMO_NATIVE="0")
if mode == "bounce":
    env["DEMO_BOUNCE"] = "1"
p = subprocess.Popen([binp, "--inspect-socket", sock], env=env, cwd=run, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
res = {"mode": mode, "frames": [], "notes": []}
DT = 1 / 120


def rpc(m, params=None, timeout=10):
    r, _ = call(sock, m, params or {}, timeout=timeout)
    if "error" in r:
        res["notes"].append({m: r["error"]})
    return r.get("result")


def node(key):
    r = rpc("find", {"key": key})
    return r


TOP = [78.0]


def offset():
    """The list's scroll offset (negative = pulled past the top), from the rows' positions:
    row i sits at top + i*28 - offset."""
    t = rpc("tree", {}) or {}
    root = t.get("tree", {}).get("accessibility", {})
    vals = []
    def walk(n):
        k = n.get("key", "")
        if k.startswith("srow-") and "bounds" in n:
            vals.append(int(k[5:]) * 28.0 - (n["bounds"][1] - TOP[0]))
            return
        for c in n.get("children", []):
            walk(c)
    walk(root)
    return round(min(vals), 2) if vals else None


try:
    end = time.monotonic() + 20
    while not os.path.exists(sock) and time.monotonic() < end:
        time.sleep(0.05)
    time.sleep(1.0)
    found = node("scroll-main")
    res["scroll_main"] = found
    b = (found or {}).get("match", {}).get("rect")
    if b:
        TOP[0] = b[1]
    x, y = (b[0] + b[2] / 2, b[1] + 60) if b else (300, 300)
    rpc("clock", {"mode": "virtual"})
    origin = offset()
    res["origin_offset"] = origin
    vt = 0.0

    def frame(ev=None):
        global vt
        if ev is not None:
            e = dict(ev, type="wheel", x=x, y=y, time=round(vt, 4))
            rpc("input", {"events": [e], "awaitFrame": False})
        rpc("clock", {"advance": DT})
        vt += DT
        res["frames"].append({"t": round(vt, 4), "ev": ev.get("phase") if ev else None,
                              "dy": ev.get("dy") if ev else None, "offset": offset()})

    for _ in range(3):
        frame()
    # Finger: 10 frames of 12 pt toward the top (positive dy scrolls content down = toward the top).
    frame({"phase": "began", "dy": 0.0})
    for _ in range(10):
        frame({"phase": "moved", "dy": 12.0})
    frame({"phase": "ended", "dy": 0.0})
    # AppKit's momentum phase 16 ms later: deltas decaying like AppKit's (about 0.95 per frame at 120 Hz).
    frame()
    frame({"phase": "began", "dy": 11.0})
    d = 11.0
    while d > 0.3:
        d *= 0.95
        frame({"phase": "moved", "dy": round(d, 2)})
    frame({"phase": "ended", "dy": 0.0})
    for _ in range(90):
        frame()
finally:
    try:
        rpc("quit", {"confirm": True}, timeout=3)
    except Exception:
        pass
    try:
        p.wait(timeout=5)
    except Exception:
        p.kill()
    json.dump(res, open(out, "w"), indent=1)
    offs = [f["offset"] for f in res["frames"]]
    print(mode, "frames", len(offs), "min offset", min([o for o in offs if o is not None], default=None),
          "final", offs[-1] if offs else None, "notes", res["notes"][:3])
