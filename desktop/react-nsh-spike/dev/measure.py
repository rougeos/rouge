#!/usr/bin/env python3
"""Start-up and memory of the packaged React app against the signals baseline, in the spike's
headless sway session (dev/gui.sh start), the method of desktop/bench (branch spike/kit-nsh):

- first frame: sway's IPC "window new" event for the launched process (the toplevel maps on its
  first buffer commit), measured from just before exec;
- memory: Rss and Pss from /proc/<pid>/smaps_rollup, 3 s after the first frame (idle on the first
  tab), then again 2 s after switching to the 1,000-row tab through AT-SPI.

    measure.py OUT.jsonl [RUNS]
"""
import json, os, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
APPS = {
    "react": os.path.join(ROOT, "pkg/react/react-nsh/reactnsh"),
    "signals": os.path.join(ROOT, "pkg/signals/signals-baseline/signalsbaseline"),
}
A11Y = os.path.join(ROOT, "kit/desktop/kit-spike-nsh/tools/a11y.py")


def mem(pid):
    out = {}
    with open(f"/proc/{pid}/smaps_rollup") as f:
        for line in f:
            k, _, v = line.partition(":")
            if k in ("Rss", "Pss", "Private_Dirty", "Anonymous"):
                out[k.lower() + "_mb"] = round(int(v.split()[0]) / 1024, 1)
    with open(f"/proc/{pid}/status") as f:
        out["threads"] = next(int(l.split()[1]) for l in f if l.startswith("Threads:"))
    return out


def run(app, exe):
    sub = subprocess.Popen(["swaymsg", "-t", "subscribe", "-m", '["window"]'], stdout=subprocess.PIPE, text=True)
    time.sleep(0.2)
    env = dict(os.environ, GSK_RENDERER="cairo")
    t0 = time.monotonic()
    p = subprocess.Popen([exe], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    first = None
    deadline = t0 + 20
    while time.monotonic() < deadline:
        line = sub.stdout.readline()
        if not line:
            break
        ev = json.loads(line)
        if ev.get("change") == "new" and ev.get("container", {}).get("pid") == p.pid:
            first = (time.monotonic() - t0) * 1000
            break
    sub.kill()
    rec = {"app": app, "first_frame_ms": round(first, 1) if first else None}
    time.sleep(3)
    rec["idle"] = mem(p.pid)
    name = "reactnsh" if app == "react" else "signalsbaseline"
    r = subprocess.run(["python3", "-W", "ignore", A11Y, "act", name, "Tab Big"], capture_output=True, text=True)
    rec["tab_big"] = r.stdout.strip()
    time.sleep(2)
    rec["big"] = mem(p.pid)
    p.terminate()
    p.wait(5)
    return rec


if __name__ == "__main__":
    out = sys.argv[1]
    runs = int(sys.argv[2]) if len(sys.argv) > 2 else 5
    with open(out, "a") as f:
        for i in range(runs):
            for app, exe in APPS.items():
                rec = dict(run(app, exe), run=i, warmup=i == 0, loadavg=os.getloadavg()[0])
                print(json.dumps(rec), flush=True)
                f.write(json.dumps(rec) + "\n")
                time.sleep(1)
