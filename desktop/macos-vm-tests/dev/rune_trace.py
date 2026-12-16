#!/usr/bin/env python3
"""Rune's scroll offset sampled from inside the app while real scroll events go through the system.

The outside accessibility tree of Rune updates row frames only every 0.25 to 1.25 s while a list
scrolls, so it cannot give a curve. This samples Rune's own tree through its inspect socket
("tree", as the spike's dev/scroll_trace.py does) as fast as it answers, while `vmt scroll`
posts the gesture as real CGEvents. Offset: row i sits at top + i*28 - offset.

    rune_trace.py MODE GESTURE RUN     MODE: rune-scroll | rune-bounce
    -> ~/rouge-test/results/scroll-rune/<MODE>-<GESTURE>-<RUN>.json  (same shape as vmt scrolltrace)
"""
import json, os, socket, subprocess, sys, threading, time

T = os.path.expanduser("~/rouge-test")
VMT = os.path.join(T, "bin", "vmt")
APP = os.path.join(T, "dev", "vm-app.sh")
SOCK = os.path.join(T, "tmp", "trace.sock")
OUT = os.path.join(T, "results", "scroll-rune")
os.makedirs(OUT, exist_ok=True)
mode, gesture, run = sys.argv[1], sys.argv[2], sys.argv[3]
DUR = {"drag-top": 2.5, "flick-top": 3.5, "flick-mid": 3.5, "wheel-down": 1.2, "key-pagedown": 1.2}[gesture]


def rpc(method, params=None):
    s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    s.settimeout(3)
    s.connect(SOCK)
    s.sendall((json.dumps({"jsonrpc": "2.0", "id": 1, "method": method, "params": params or {}}) + "\n").encode())
    buf = b""
    while b"\n" not in buf:
        c = s.recv(1 << 20)
        if not c:
            break
        buf += c
    s.close()
    return json.loads(buf.split(b"\n")[0]).get("result")


TOP = [0.0]


def raw_offset():
    t = rpc("tree") or {}
    vals = []

    def walk(n):
        k = n.get("key", "")
        if k.startswith("srow-") and "bounds" in n:
            vals.append(int(k[5:]) * 28.0 - (n["bounds"][1] - TOP[0]))
            return
        for c in n.get("children", []):
            walk(c)
    walk(t.get("tree", {}).get("accessibility", {}))
    return min(vals) if vals else None


if os.path.exists(SOCK):
    os.remove(SOCK)
r = subprocess.run([APP, "start", *(["rune", "scroll"] if mode == "rune-scroll" else [mode, "scroll"])], env=dict(os.environ, INSPECT=SOCK), capture_output=True, text=True).stdout.split()
pid, wid, wx, wy, ww, wh = (int(v) for v in r[:6])
time.sleep(1.5)
f = (rpc("find", {"key": "scroll-main"}) or {}).get("match", {}).get("rect")
if f:
    TOP[0] = f[1]
x, y = (int(wx + f[0] + f[2] / 2), int(wy + f[1] + 120)) if f else (wx + ww // 3, wy + wh // 2)
base = raw_offset()  # at rest at the top: offset 0
pre = []
if gesture in ("flick-top", "flick-mid"):
    subprocess.run([VMT, "scroll", "to-2000", str(x), str(y)])
    time.sleep(1.2)
samples, stop = [], [False]


def sampler():
    while not stop[0]:
        o = raw_offset()
        if o is not None:
            samples.append({"t": time.time(), "offset": round(o - base, 2)})


th = threading.Thread(target=sampler)
th.start()
time.sleep(0.2)
t_ev = time.time()
cmd = [VMT, "scroll", gesture, str(x), str(y)]
if gesture == "key-pagedown":
    subprocess.run([VMT, "click", str(x), str(y)])
subprocess.run(cmd)
t_end = time.time()
time.sleep(max(0.0, DUR - (time.time() - t_ev)))
stop[0] = True
th.join()
subprocess.run([APP, "stop"], capture_output=True)
# events: the gesture's start and the finger's lift (the flicks lift after ~0.05 s, the drag after 1.32 s)
lift = {"drag-top": 1.32, "flick-top": 0.048, "flick-mid": 0.04}.get(gesture, 0.0)
json.dump({"app": mode, "gesture": gesture, "source": "Rune inspect socket tree, real CGEvents",
           "point": [x, y], "events": [{"t": t_ev, "phase": 1}, {"t": t_ev + lift, "phase": 4}],
           "samples": samples}, open(os.path.join(OUT, f"{mode}-{gesture}-{run}.json"), "w"))
dts = [b["t"] - a["t"] for a, b in zip(samples, samples[1:])]
print(mode, gesture, run, "samples", len(samples), "median dt ms", round(1000 * sorted(dts)[len(dts) // 2], 1) if dts else None,
      "first", samples[0]["offset"] if samples else None, "last", samples[-1]["offset"] if samples else None)
