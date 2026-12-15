#!/usr/bin/env python3
"""PSS of an idle runtime that only starts one worker thread (the launcher's shape without Rune
and without the app), to split the app's memory into runtime and the rest.
    dev/mem_baseline.py"""
import json, os, subprocess, time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CODE = "import { Worker } from 'node:worker_threads'; new Worker('setInterval(() => {}, 1 << 30)', { eval: true }); setInterval(() => {}, 1 << 30);"
res = {}
for name, cmd in {"node": ["/opt/node-v26.15.0/bin/node", "--input-type=module", "-e", CODE],
                  "bun": ["/opt/bun-v1.4.5/bun", "-e", CODE]}.items():
    for arena in ("default", "1"):
        env = dict(os.environ, DO_NOT_TRACK="1")
        if arena == "1":
            env["MALLOC_ARENA_MAX"] = "1"
        p = subprocess.Popen(cmd, env=env)
        time.sleep(2.0)
        pss = next(int(l.split()[1]) for l in open(f"/proc/{p.pid}/smaps_rollup") if l.startswith("Pss:"))
        res[f"{name}, arenas {arena}"] = round(pss / 1024, 1)
        p.kill(); p.wait()
print(json.dumps(res))
json.dump(res, open(os.path.join(ROOT, "results", "mem-baseline.json"), "w"), indent=1)
