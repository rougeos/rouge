#!/usr/bin/env python3
"""Idle wake-ups by thread: starts a variant on the basics tab, waits for it to settle, then counts
each thread's context switches (voluntary + involuntary, from /proc/PID/task/*/status) over a
window. Used to trace Bun's idle wake-ups to the threads that cause them.
    opt/dev/wakeups.py --variant bun [--config default] [--env K=V ...] [--settle 8] [--window 10]"""
import argparse, json, os, subprocess, sys, time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from variants import VARIANTS, CONFIGS, ROOT, expand  # noqa: E402


def switches(pid):
    out = {}
    for t in os.listdir(f"/proc/{pid}/task"):
        try:
            name = open(f"/proc/{pid}/task/{t}/comm").read().strip()
            st = open(f"/proc/{pid}/task/{t}/status").read().split("\n")
        except OSError:
            continue
        n = sum(int(l.split()[1]) for l in st if l.endswith("ctxt_switches") or "ctxt_switches:" in l)
        out[(t, name)] = n
    return out


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("--variant", default="bun")
    ap.add_argument("--config", default="default")
    ap.add_argument("--env", action="append", default=[])
    ap.add_argument("--settle", type=float, default=8)
    ap.add_argument("--window", type=float, default=10)
    ap.add_argument("--label")
    ap.add_argument("--out")
    a = ap.parse_args()
    v, c = expand(VARIANTS[a.variant]), CONFIGS[a.config]
    env = dict(os.environ, DO_NOT_TRACK="1", RUNE_CPU_FIRST="only", DEMO_TAB="basics", **c.get("env", {}), **v.get("env", {}))
    env["DEMO_DB"] = os.path.join(ROOT, "run", "wake.db")
    for kv in a.env:
        k, _, val = kv.partition("=")
        env[k] = val
    bundle = os.path.join(ROOT, v.get("bundle", "dist-opt/app.mjs"))
    cmd = c.get("prefix", []) + v["cmd"] + ["--bundle", bundle, "--size", "800x600"]
    p = subprocess.Popen(cmd, env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, cwd=ROOT)
    try:
        time.sleep(a.settle)
        s0 = switches(p.pid)
        time.sleep(a.window)
        s1 = switches(p.pid)
    finally:
        p.kill(); p.wait()
    by = {}
    for k, n in s1.items():
        d = n - s0.get(k, 0)
        by[k[1]] = by.get(k[1], 0) + d
    total = sum(by.values())
    res = {"variant": a.variant, "config": a.config, "env": a.env, "label": a.label, "load": open("/proc/loadavg").read().split()[:3],
           "wakeups_per_s": round(total / a.window, 1),
           "by_thread_per_s": {k: round(n / a.window, 1) for k, n in sorted(by.items(), key=lambda kv: -kv[1]) if n}}
    print(json.dumps(res))
    if a.out:
        with open(a.out, "a") as f:
            f.write(json.dumps(res) + "\n")
