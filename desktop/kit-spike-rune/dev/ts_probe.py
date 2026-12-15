#!/usr/bin/env python3
"""Run the TypeScript prototype (ts/app.ts) under Node or Bun inside a sway session and measure it.

    ts_probe.py node|bun OUT.json

Records: wall and CPU time (script + Rune host) until the script's tree is on screen, PSS of
both processes after 3 s, a click on the "+" button by key over the inspect socket and the
round trip until the new count shows, and the window's frame counter sampled every 100 ms while
the script blocks its event loop for 2 s (BUSY=1: from 3 s to 5 s after start).
"""
import json, os, subprocess, sys, time

sys.path.insert(0, os.path.dirname(__file__))
from rune_inspect import call  # noqa: E402

HERE = os.path.dirname(os.path.abspath(__file__))
runtime, out = sys.argv[1], sys.argv[2]
host = os.path.expanduser("~/rune-spike/target/release/rune-tshost")
work = os.path.expanduser("~/rune-spike/run/ts"); os.makedirs(work, exist_ok=True)
sock = os.path.join(work, f"{runtime}.sock")
if os.path.exists(sock):
    os.remove(sock)
exe = {"node": "/opt/node-v26.15.0/bin/node", "bun": "/opt/bun-v1.4.5/bun"}[runtime]
env = dict(os.environ, RUNE_TSHOST=host, BUSY="1")
err = open(os.path.join(work, f"{runtime}.err"), "w")
t0 = time.monotonic()
p = subprocess.Popen([exe, os.path.join(HERE, "..", "ts", "app.ts"), "--inspect-socket", sock], env=env, stderr=err)


def cpu_ms(pid):
    try:
        f = open(f"/proc/{pid}/stat").read().rsplit(")", 1)[1].split()
        return (int(f[11]) + int(f[12])) * 1000 / os.sysconf("SC_CLK_TCK")
    except FileNotFoundError:
        return 0.0


def children(pid):
    try:
        return [int(x) for x in open(f"/proc/{pid}/task/{pid}/children").read().split()]
    except FileNotFoundError:
        return []


def pss_kb(pid):
    for line in open(f"/proc/{pid}/smaps_rollup"):
        if line.startswith("Pss:"):
            return int(line.split()[1])


def tree_text(timeout=5):
    r, _ = call(sock, "tree", {}, timeout=timeout)
    return json.dumps(r, ensure_ascii=False), r


res = {"runtime": runtime, "load": open("/proc/loadavg").read().split()[:3]}
# Wait for the socket, then for the script's tree.
while not os.path.exists(sock) and time.monotonic() - t0 < 20:
    time.sleep(0.005)
while time.monotonic() - t0 < 20:
    try:
        s, _ = tree_text()
        if "driven from TypeScript" in s:
            break
    except Exception:
        pass
    time.sleep(0.005)
res["tree_on_screen_wall_ms"] = round((time.monotonic() - t0) * 1000, 1)
kids = children(p.pid)
hostpid = kids[0] if kids else None
res["tree_on_screen_cpu_ms"] = {"script": cpu_ms(p.pid), "host": cpu_ms(hostpid) if hostpid else None}

# Click "+" by key from outside and time the round trip (host -> script -> new tree -> frame).
s, r = tree_text()
rev = r.get("result", {}).get("revision")
t1 = time.monotonic()
a, _ = call(sock, "action", {"revision": rev, "key": "inc", "action": "click"})
while time.monotonic() - t1 < 5:
    if "Count: 1" in tree_text()[0]:
        break
    time.sleep(0.002)
res["click_roundtrip_ms"] = round((time.monotonic() - t1) * 1000, 1)
res["click_reply"] = a.get("result", a.get("error"))

# Frame counter across the 2 s busy loop (starts 3 s after the script started).
samples = []
while time.monotonic() - t0 < 6.5:
    try:
        h, _ = call(sock, "hello", timeout=2)
        samples.append((round(time.monotonic() - t0, 2), h["result"]["frame"]))
    except Exception as e:
        samples.append((round(time.monotonic() - t0, 2), str(e)))
    if abs(time.monotonic() - t0 - 2.8) < 0.06:
        res["pss_kb"] = {"script": pss_kb(p.pid), "host": pss_kb(hostpid)}
        res["cpu_ms_at_2_8s"] = {"script": cpu_ms(p.pid), "host": cpu_ms(hostpid)}
    time.sleep(0.1)
res["frames"] = samples
busy = [f for t, f in samples if 3.2 <= t <= 4.8 and isinstance(f, int)]
res["frames_during_busy"] = busy[-1] - busy[0] if len(busy) > 1 else None
res["busy_window_s"] = 1.6
subprocess.run(["grim", os.path.join(HERE, "..", "results", f"ts-{runtime}.png")], timeout=10)
p.terminate()
try:
    p.wait(5)
except subprocess.TimeoutExpired:
    p.kill()
json.dump(res, open(out, "w"), indent=1)
open(os.path.join(HERE, "..", "results", "ts-runs.jsonl"), "a").write(json.dumps({k: v for k, v in res.items() if k != "frames"}) + "\n")
print(json.dumps({k: v for k, v in res.items() if k != "frames"}, indent=1))
