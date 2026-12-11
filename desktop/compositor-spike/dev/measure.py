#!/usr/bin/env python3
"""Sample processes from /proc over an interval.

measure.py SECONDS PID[:LABEL]...  -> one JSON line per process:
cpu_pct (of one core), wakeups_per_s (context switches of all threads,
voluntary + involuntary, a proxy for wake-ups), threads, rss_kb, pss_kb.
"""
import json, os, sys, time

HZ = os.sysconf("SC_CLK_TCK")

def cpu_ticks(pid):
    with open(f"/proc/{pid}/stat") as f:
        parts = f.read().rsplit(")", 1)[1].split()
    return int(parts[11]) + int(parts[12])  # utime + stime (fields 14, 15)

def ctxsw(pid):
    total = 0
    for tid in os.listdir(f"/proc/{pid}/task"):
        try:
            with open(f"/proc/{pid}/task/{tid}/status") as f:
                for line in f:
                    if line.startswith(("voluntary_ctxt_switches", "nonvoluntary_ctxt_switches")):
                        total += int(line.split()[1])
        except FileNotFoundError:
            pass
    return total

def mem(pid):
    out = {}
    with open(f"/proc/{pid}/status") as f:
        for line in f:
            if line.startswith(("VmRSS", "Threads")):
                k, v = line.split(":", 1)
                out[k] = int(v.split()[0])
    try:
        with open(f"/proc/{pid}/smaps_rollup") as f:
            for line in f:
                if line.startswith("Pss:"):
                    out["Pss"] = int(line.split()[1])
    except OSError:
        pass
    return out

secs = float(sys.argv[1])
targets = [a.split(":", 1) if ":" in a else (a, a) for a in sys.argv[2:]]
start = {pid: (cpu_ticks(pid), ctxsw(pid)) for pid, _ in targets}
t0 = time.monotonic()
time.sleep(secs)
dt = time.monotonic() - t0
for pid, label in targets:
    c1, s1 = cpu_ticks(pid), ctxsw(pid)
    c0, s0 = start[pid]
    m = mem(pid)
    print(json.dumps({
        "label": label, "pid": int(pid),
        "cpu_pct": round(100.0 * (c1 - c0) / HZ / dt, 2),
        "wakeups_per_s": round((s1 - s0) / dt, 1),
        "threads": m.get("Threads"), "rss_kb": m.get("VmRSS"), "pss_kb": m.get("Pss"),
    }))
