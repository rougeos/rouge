#!/usr/bin/env python3
"""The pure-Rust Rune demo (the Rune proof's rune-demo binary, built in the machine), on the
basics tab with the CPU painter at its default window size: PSS of one, two and three
instances and the smaps breakdown of the first, with the same tool as the variants, so its
private and shared memory can be set beside theirs. Inside opt/dev/with-session.sh.
    opt/dev/pure_rune.py --bin PATH [--config default|single] --out FILE"""
import argparse, json, os, subprocess, sys, time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from smaps import breakdown  # noqa: E402
from variants import CONFIGS, ROOT  # noqa: E402


def pss(pid):
    return next(int(l.split()[1]) for l in open(f"/proc/{pid}/smaps_rollup") if l.startswith("Pss:"))


ap = argparse.ArgumentParser()
ap.add_argument("--bin", required=True)
ap.add_argument("--config", default="default")
ap.add_argument("--out")
a = ap.parse_args()
c = CONFIGS[a.config]
os.makedirs(os.path.join(ROOT, "run"), exist_ok=True)
procs, res = [], {"config": a.config, "load_before": open("/proc/loadavg").read().split()[:3], "pss_kb": []}
for i in range(3):
    env = dict(os.environ, RUNE_CPU_FIRST="only", DEMO_TAB="basics", DEMO_DB=os.path.join(ROOT, "run", f"pure-{i}.db"), **c.get("env", {}))
    procs.append(subprocess.Popen(c.get("prefix", []) + [a.bin], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL))
    time.sleep(4)
    res["pss_kb"].append(sum(pss(p.pid) for p in procs))
    if i == 0:
        res["smaps_1"] = breakdown(procs[0].pid)
        res["threads_1"] = len(os.listdir(f"/proc/{procs[0].pid}/task"))
for p in procs:
    p.kill(); p.wait()
res["load_after"] = open("/proc/loadavg").read().split()[:3]
print(json.dumps({k: res[k] for k in ("config", "pss_kb")}))
if a.out:
    json.dump(res, open(a.out, "w"), indent=1)
