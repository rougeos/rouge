#!/usr/bin/env python3
"""The cost of the pieces under the app, without Rune's window: CPU and wall time of short
programs that exit at once, and PSS of the same programs kept alive for 2 s. Splits start-up and
memory into runtime boot, loading the addon, a worker (second isolate) and evaluating the bundle.

    opt/dev/floor.py [--config default|single] [--repeat 9] --out FILE
"""
import argparse, json, os, resource, statistics, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from variants import PATHS, CONFIGS, ROOT  # noqa: E402

ADDON = os.path.join(ROOT, "rune_react_host.node")
STAY = "setTimeout(() => {}, 2500);"
# Each program: (description, runtime, argv after the runtime). "{STAY}" keeps it alive for the PSS reading.
LOAD = f"import {{ createRequire }} from 'node:module'; createRequire(import.meta.url)('{ADDON}');"


def programs(stay):
    s = STAY if stay else ""
    body = "require('node:worker_threads').parentPort; " + ("setTimeout(() => {}, 2500);" if stay else "")
    worker = "import { Worker } from 'node:worker_threads'; new Worker(" + json.dumps(body) + ", { eval: true });"
    out = {}
    for rt in ("node", "bun"):
        exe = PATHS[rt.upper()]
        ev = [exe, "--input-type=module", "-e"] if rt == "node" else [exe, "-e"]
        out[f"{rt}: empty program"] = ev + [s or "0"]
        out[f"{rt}: load the addon"] = ev + [LOAD + s]
        out[f"{rt}: one worker"] = ev + [worker]
        out[f"{rt}: load the addon + one worker"] = ev + [LOAD + worker]
    return out


def run(cmd, env, prefix):
    t0 = time.perf_counter()
    p = subprocess.Popen(prefix + cmd, env=env, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
    _, status, ru = os.wait4(p.pid, 0)
    wall = (time.perf_counter() - t0) * 1000
    return wall, (ru.ru_utime + ru.ru_stime) * 1000, ru.ru_maxrss / 1024


def pss(cmd, env, prefix):
    p = subprocess.Popen(prefix + cmd, env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    time.sleep(2.0)
    try:
        v = next(int(l.split()[1]) for l in open(f"/proc/{p.pid}/smaps_rollup") if l.startswith("Pss:"))
        th = len(os.listdir(f"/proc/{p.pid}/task"))
    except Exception:
        v, th = -1, -1
    p.kill()
    p.wait()
    return round(v / 1024, 1), th


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("--config", default="default")
    ap.add_argument("--repeat", type=int, default=9)
    ap.add_argument("--out")
    ap.add_argument("--extra", default="", help="JSON object of more programs {name: argv}")
    a = ap.parse_args()
    c = CONFIGS[a.config]
    env = dict(os.environ, DO_NOT_TRACK="1", **c.get("env", {}))
    prefix = c.get("prefix", [])
    res = {"config": a.config, "load_before": open("/proc/loadavg").read().split()[:3], "programs": {}}
    exit_progs = programs(False)
    stay_progs = programs(True)
    if a.extra:
        extra = json.loads(a.extra)
        exit_progs.update(extra.get("exit", {}))
        stay_progs.update(extra.get("stay", {}))
    for name, cmd in exit_progs.items():
        runs = [run(cmd, env, prefix) for _ in range(a.repeat + 1)][1:]
        cpu = sorted(r[1] for r in runs)
        wall = sorted(r[0] for r in runs)
        mem, th = pss(stay_progs[name], env, prefix) if name in stay_progs else (None, None)
        res["programs"][name] = {"cpu_ms_min": round(cpu[0], 1), "cpu_ms_median": round(statistics.median(cpu), 1),
                                 "wall_ms_min": round(wall[0], 1), "wall_ms_median": round(statistics.median(wall), 1),
                                 "pss_mb_alive": mem, "threads_alive": th}
        print(name, res["programs"][name], file=sys.stderr)
    res["load_after"] = open("/proc/loadavg").read().split()[:3]
    if a.out:
        json.dump(res, open(a.out, "w"), indent=1)
