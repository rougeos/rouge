#!/usr/bin/env python3
"""macOS port of the Linux proof's probe: run the TypeScript prototype (ts/app.ts, unchanged)
under Node or Bun, driving app/tshost, and check it works. Run through dev/ts-run.sh.

    ts_probe.py node|bun OUT.json

Records the wall time until the script's tree is in the window (seen over Rune's inspect socket),
a click on "+" by key over the socket and the round trip until "Count: 1" shows, footprint of both
processes, and the window's frame counter while the script blocks its event loop (BUSY=1, 3-5 s).
The window opens inactive (RUNE_OPEN_INACTIVE=1) and is closed at the end.
"""
import json, os, shutil, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from rune_inspect import call  # noqa: E402

runtime, out = sys.argv[1], sys.argv[2]
host = os.path.join(os.environ["CARGO_TARGET_DIR"], "release", "rune-tshost")
work = os.path.join(os.environ["SPIKE_BUILD"], "run", "ts")
os.makedirs(work, exist_ok=True)
sock = os.path.join(work, f"{runtime}.sock")
if os.path.exists(sock):
    os.remove(sock)
exe = shutil.which(runtime)
env = dict(os.environ, RUNE_TSHOST=host, BUSY="1", RUNE_OPEN_INACTIVE="1")
err = open(os.path.join(work, f"{runtime}.err"), "w")
t0 = time.monotonic()
p = subprocess.Popen([exe, os.path.join(HERE, "..", "ts", "app.ts"), "--inspect-socket", sock], env=env, stderr=err)


def footprint_mb(pid):
    o = subprocess.run(["footprint", "-p", str(pid)], capture_output=True, text=True, timeout=60).stdout
    for line in o.splitlines():
        if "phys_footprint:" in line:
            v = line.split("phys_footprint:")[1].split()
            return float(v[0]) / (1024 if v[1].upper().startswith("KB") else 1)
    return None


def host_pid():
    o = subprocess.run(["pgrep", "-P", str(p.pid)], capture_output=True, text=True).stdout.split()
    return int(o[0]) if o else None


def tree_text(timeout=5):
    r, _ = call(sock, "tree", {}, timeout=timeout)
    return json.dumps(r, ensure_ascii=False), r


res = {"runtime": runtime, "version": subprocess.run([exe, "--version"], capture_output=True, text=True).stdout.strip(),
       "load": [round(x, 2) for x in os.getloadavg()]}
try:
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
    hp = host_pid()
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
    res["count_1_seen"] = "Count: 1" in tree_text()[0]
    samples = []
    while time.monotonic() - t0 < 6.5:
        try:
            h, _ = call(sock, "hello", timeout=2)
            samples.append((round(time.monotonic() - t0, 2), h["result"].get("frame")))
        except Exception as e:  # noqa: BLE001
            samples.append((round(time.monotonic() - t0, 2), str(e)))
        if abs(time.monotonic() - t0 - 2.5) < 0.06 and "footprint_mb" not in res:
            res["footprint_mb"] = {"script": footprint_mb(p.pid), "host": footprint_mb(hp) if hp else None}
        time.sleep(0.1)
    busy = [f for t, f in samples if 3.2 <= t <= 4.8 and isinstance(f, int)]
    res["frames_during_busy"] = busy[-1] - busy[0] if len(busy) > 1 else None
    res["busy_window_s"] = 1.6
finally:
    p.terminate()
    try:
        p.wait(5)
    except subprocess.TimeoutExpired:
        p.kill()
    subprocess.run(["pkill", "-f", host], capture_output=True)
json.dump(res, open(out, "w"), indent=1)
print(json.dumps(res, indent=1))
