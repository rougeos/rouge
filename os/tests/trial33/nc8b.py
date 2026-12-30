#!/usr/bin/env python3
"""Trial only (not for landing): NC8's first row as the test makes it, each attempt written down."""
import importlib.machinery
import importlib.util
import subprocess
import sys
import time

sys.path.insert(0, "/run")
loader = importlib.machinery.SourceFileLoader("g", "/run/network-cable-guest.py")
g = importlib.util.module_from_spec(importlib.util.spec_from_loader("g", loader))
loader.exec_module(g)
now = time.monotonic


def once(i, seconds):
    g.begin()
    subprocess.run(["resolvectl", "log-level", "debug"])
    t = now()
    g.nets.plug(1, 1)
    g.joined(1, 15, t)
    g.PROGRAM.gives(1, "cable1")
    g.PROGRAM.reads()
    g.joined(1, 15)
    g.nets.renumber(1)
    wall = time.time()
    t = now()
    g.PROGRAM.reads()
    tries = []
    while now() - t < 16:
        s = now() - t
        r = subprocess.run(["curl", "-s", "-4", "--max-time", str(seconds), "-o", "/dev/null", "-w",
                            "dns=%{time_namelookup} connect=%{time_connect} total=%{time_total}", "http://page.example/"],
                           stdout=subprocess.PIPE, text=True)
        tries.append(f"at {s:.2f} exit={r.returncode} {r.stdout}")
        if r.returncode == 0:
            break
        time.sleep(0.1)
    took = now() - t
    print(f"iter {i} max-time {seconds}: after {took:.2f} s; " + " || ".join(tries), flush=True)
    if took > (6 if seconds == 5 else 3):
        log = subprocess.run(["journalctl", "--since", f"@{wall}", "--no-pager", "-o", "short-unix", "-u", "systemd-networkd", "-u", "systemd-resolved"],
                             stdout=subprocess.PIPE, text=True).stdout
        keep = [l[:260] for l in log.splitlines() if any(w in l for w in ("Transaction", "DNS server", "Switching", "lush", "cable1", "page.example", "scope"))]
        print(f"  t0 is {wall:.3f}\n  " + "\n  ".join(keep[:120]), flush=True)


for seconds, n in ((5, int(sys.argv[1])), (1, int(sys.argv[2]))):
    for i in range(n):
        once(i + 1, seconds)
