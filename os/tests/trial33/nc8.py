#!/usr/bin/env python3
"""Trial only (not for landing): what takes the time in NC8's first row."""
import importlib.machinery
import importlib.util
import subprocess
import sys
import threading
import time

sys.path.insert(0, "/run")
loader = importlib.machinery.SourceFileLoader("g", "/run/network-cable-guest.py")
g = importlib.util.module_from_spec(importlib.util.spec_from_loader("g", loader))
loader.exec_module(g)
now = time.monotonic


def probe(t0, host, out):
    s = now() - t0
    r = subprocess.run(["curl", "-s", "-4", "--max-time", "5", "-o", "/dev/null", "-w",
                        "code=%{http_code} dns=%{time_namelookup} connect=%{time_connect} total=%{time_total} from=%{local_ip}", f"http://{host}/"],
                       stdout=subprocess.PIPE, text=True)
    out.append((s, host, r.returncode, r.stdout))


def once(i, host_first):
    g.begin()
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
    out, threads = [], []
    while now() - t < 12:
        for host in ("page.example", g.nets.FAR4):
            th = threading.Thread(target=probe, args=(t, host, out))
            th.start()
            threads.append(th)
        if len(threads) == 2 or len(threads) == 8:
            print(f"at {now() - t:.2f}: " + " | ".join(subprocess.run(["resolvectl", "dns", "cable1"], stdout=subprocess.PIPE, text=True).stdout.split("\n")))
        time.sleep(0.25)
    for th in threads:
        th.join()
    print(f"== trial {i}: each a fresh curl; started at, what it asked, exit, figures")
    for s, host, rc, said in sorted(out)[:40]:
        print(f"  {s:5.2f} {host:13} exit={rc} {said}")
    for host in ("page.example", g.nets.FAR4):
        ok = [s for s, h, rc, _ in out if h == host and rc == 0]
        bad = [s for s, h, rc, _ in out if h == host and rc != 0]
        print(f"  trial {i} {host}: first good one started at {min(ok):.2f} s, last bad one at {max(bad) if bad else None}")
    print(subprocess.run(["journalctl", "--since", f"@{int(wall)}", "--no-pager", "-o", "short-unix", "-u", "systemd-networkd", "-u", "systemd-resolved"],
                         stdout=subprocess.PIPE, text=True).stdout[-3000:], flush=True)


for i in range(int(sys.argv[1])):
    once(i + 1, None)
