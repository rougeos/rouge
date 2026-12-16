#!/usr/bin/env python3
"""Side-by-side table of interleaved dev/bench.py runs (results/il/{rune,own}-rN.json).
    dev/summarize.py DIR"""
import glob, json, os, sys

d = sys.argv[1]


def g(r, path):
    for k in path.split("."):
        if not isinstance(r, dict) or k not in r:
            return None
        r = r[k]
    return r


ROWS = [
    ("startup.cpu_ms.min", "CPU to React's first frame, min (ms)"),
    ("startup.cpu_ms.median", "CPU to React's first frame, median (ms)"),
    ("startup.wall_ms.min", "Wall to React's first frame, min (ms)"),
    ("startup.wall_ms.median", "Wall to React's first frame, median (ms)"),
    ("memory.800x600.pss_kb_1", "Memory, one app 800x600 (PSS kB)"),
    ("memory.800x600.marginal_kb_2", "Second app 800x600 (kB)"),
    ("memory.1920x1080.pss_kb_1", "Memory, one app 1920x1080 (PSS kB)"),
    ("memory.1920x1080.marginal_kb_2", "Second app 1920x1080 (kB)"),
    ("one_row_change_1000.write_to_frame_ms.median", "One-row change in 1,000: write to frame, median (ms)"),
    ("one_row_change_1000.process_cpu_ms.median", "  process CPU, median (ms)"),
    ("one_row_change_1000.commit_phase_ms.median", "  React commit (ms)"),
    ("one_row_change_1000.rune_apply_us.median", "  host: apply ops (us)"),
    ("one_row_change_1000.rune_view_us.median", "  host: style + layout (Rune: view) (us)"),
    ("one_row_change_1000.thread_cpu_ms_median.rune-main", "  host thread CPU (ms)"),
    ("toggle_task.write_to_frame_ms.median", "Task toggle: write to frame, median (ms)"),
    ("toggle_task.process_cpu_ms.median", "  process CPU, median (ms)"),
    ("click_roundtrip_ms.median", "Click to new pixels, median (ms)"),
    ("click_roundtrip_ms.max", "Click to new pixels, worst of 30 (ms)"),
    ("click_roundtrip_ms.count_after", "  counter after 30 clicks"),
    ("typing_200.lost", "200 characters typed: lost"),
    ("typing_200.react_state_matches", "  React state matches"),
    ("idle.cpu_percent", "Idle CPU (%)"),
    ("idle.wakeups_per_s", "Idle wake-ups per second"),
]

runs = {}
for f in sorted(glob.glob(os.path.join(d, "*-r*.json"))):
    name = os.path.basename(f)[:-5]
    runs[name] = json.load(open(f))
cols = sorted(runs, key=lambda n: (n.split("-r")[1], n))
print("| | " + " | ".join(cols) + " |")
print("| --- |" + " --- |" * len(cols))
for path, label in ROWS:
    vals = []
    for c in cols:
        v = g(runs[c], path)
        if path.endswith("_kb_1") or "marginal" in path:
            v = None if v is None else f"{v / 1024:.0f} MB"
        vals.append("" if v is None else str(v))
    print(f"| {label} | " + " | ".join(vals) + " |")
for c in cols:
    errs = {k: v[:160] for k, v in runs[c].items() if k.endswith("_error")}
    if errs:
        print(f"\n{c} errors: {errs}")
