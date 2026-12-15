#!/usr/bin/env python3
"""PSS of one runtime process holding N app bundles as workers (opt/shared/shared.mjs), for
N = 1..5, against N separate processes of the same harness with one app each: the marginal
memory of a further app's JavaScript side in a shared runtime versus in its own process.
Rune's own per-window cost is not included (see opt/README.md).
    opt/shared/measure.py [--config default|single] --out FILE"""
import argparse, json, os, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(os.path.dirname(HERE), "dev"))
from variants import PATHS, CONFIGS  # noqa: E402


def pss(pid):
    return next(int(l.split()[1]) for l in open(f"/proc/{pid}/smaps_rollup") if l.startswith("Pss:"))


def start(rt, n, env, prefix):
    p = subprocess.Popen(prefix + [PATHS[rt.upper()], os.path.join(HERE, "shared.mjs"), str(n)], env=env,
                         stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
    info = None
    for line in p.stdout:  # the apps' own first-frame lines come first
        if line.startswith('{"apps"'):
            info = json.loads(line)
            break
    time.sleep(3)
    return p, info


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("--config", default="default")
    ap.add_argument("--max", type=int, default=5)
    ap.add_argument("--out")
    a = ap.parse_args()
    c = CONFIGS[a.config]
    env = dict(os.environ, DO_NOT_TRACK="1", **c.get("env", {}))
    prefix = c.get("prefix", [])
    res = {"config": a.config, "load_before": open("/proc/loadavg").read().split()[:3]}
    for rt in ("node", "bun"):
        shared, separate = [], []
        for n in range(1, a.max + 1):
            p, info = start(rt, n, env, prefix)
            shared.append({"apps": n, "pss_kb": pss(p.pid), "threads": len(os.listdir(f"/proc/{p.pid}/task")), "all_committed_ms": info and info["ms"]})
            p.kill(); p.wait()
        procs = []
        for n in range(1, a.max + 1):
            p, _ = start(rt, 1, env, prefix)
            procs.append(p)
            separate.append({"apps": n, "pss_kb": sum(pss(q.pid) for q in procs)})
        for q in procs:
            q.kill(); q.wait()
        res[rt] = {"shared": shared, "separate_processes": separate,
                   "marginal_shared_kb": [shared[i]["pss_kb"] - shared[i - 1]["pss_kb"] for i in range(1, len(shared))],
                   "marginal_separate_kb": [separate[i]["pss_kb"] - separate[i - 1]["pss_kb"] for i in range(1, len(separate))]}
        print(rt, json.dumps({k: res[rt][k] for k in ("marginal_shared_kb", "marginal_separate_kb")}), file=sys.stderr)
    res["load_after"] = open("/proc/loadavg").read().split()[:3]
    if a.out:
        json.dump(res, open(a.out, "w"), indent=1)
