#!/usr/bin/env python3
"""Start-up breakdown of a results file: for the run with the median CPU to first frame, the
app's marks (wall time since spawn, the JavaScript thread's CPU, the process's CPU), Rune's own
launch marks (wall time since spawn) and CPU by thread at the first frame.
    opt/dev/breakdown.py RESULTS.json [...]"""
import json, os, sys

PHASES = [("worker-start", "runtime boot, addon load, Rune start, JS thread boot, bundle parse"),
          ("bundle-evaluated", "bundle evaluation (React, reconciler, app modules)"),
          ("db-ready", "SQLite open, migrate, live-query setup"),
          ("connected", "connect to the host"),
          ("render-called", "render() call (root created)"),
          ("commit-start", "React's first render phase"),
          ("commit-end", "React's first commit and the bridge (ops to Rust)")]
RUNE = ["loop.built", "loop.resumed", "text.begin", "text.fonts", "window.create", "window.native", "window.created",
        "frame.first.build", "frame.first.layout", "frame.first.painted", "frame.first.cpu", "frame.first.presented", "frame.first.on_display"]


def show(path):
    r = json.load(open(path))
    runs = sorted(r["startup"]["runs"], key=lambda x: x["process_cpu_ms"])
    run = runs[len(runs) // 2]
    print(f"\n## {os.path.basename(path)}  (median run: first frame at {run['wall_ms']} ms wall, {run['process_cpu_ms']} ms CPU; load {run['load']})")
    print("| step reached | wall ms since spawn | JS thread CPU ms | process CPU ms | what happened since the previous step |")
    print("| --- | --- | --- | --- | --- |")
    marks = {m["name"]: m for m in run["marks"]}
    for name, what in PHASES:
        m = marks.get(name)
        if m:
            print(f"| {name} | {m['t']} | {m['thr']} | {m['proc']} | {what} |")
    print(f"| first frame presented | {run['wall_ms']} | – | {run['process_cpu_ms']} | Rune's first view, layout, paint and present of React's tree |")
    rm = run.get("rune_marks", {})
    if rm and "error" not in rm:
        print("\nRune's launch marks (ms since spawn): " + ", ".join(f"{k} {rm[k]}" for k in RUNE if k in rm))
    print("\nCPU by thread at the first frame (ms): " + ", ".join(f"{k} {v}" for k, v in sorted(run["by_thread"].items(), key=lambda kv: -kv[1]) if v >= 0.5))


if __name__ == "__main__":
    for p in sys.argv[1:]:
        show(p)
