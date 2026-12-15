#!/usr/bin/env python3
"""Step 3 table: one column per renderer from opt/results/s3-<name>[-rN].json and
s3-size-<name>.json. With several runs of a name, a cell shows each run's value, "a ; b".

    opt/renderers/summarize.py [names...]   -> Markdown on stdout
"""
import glob, json, os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
RES = os.path.join(os.path.dirname(HERE), "results")
NAMES = sys.argv[1:] or ["react", "react-rc", "react-nomemo", "react-rc-nomemo", "preact", "solid"]


def runs(name):
    fs = glob.glob(os.path.join(RES, f"s3-{name}.json")) + sorted(glob.glob(os.path.join(RES, f"s3-{name}-r[0-9].json")))
    return [json.load(open(f)) for f in fs]


def get(d, path):
    for k in path.split("."):
        if not isinstance(d, dict) or k not in d:
            return None
        d = d[k]
    return d


def fmt(v, nd=1):
    if v is None:
        return "–"
    if isinstance(v, float):
        return f"{v:.{nd}f}".rstrip("0").rstrip(".") if nd else f"{v:.0f}"
    return str(v)


ROWS = [
    ("Bundle (KiB)", lambda r, s: s and s["bundleBytes"] / 1024, 0, True),
    ("Renderer share (KiB)", lambda r, s: s and s["rendererBytes"] / 1024, 0, True),
    ("JS heap after GC (MB)", lambda r, s: (get(r, "memory.800x600.js_heap_bytes") or 0) / 1e6, 2, False),
    ("PSS, one app (MB)", lambda r, s: (get(r, "memory.800x600.pss_kb_1") or 0) / 1024, 1, False),
    ("PSS, each further app (MB)", lambda r, s: ((get(r, "memory.800x600.marginal_kb_2") or 0) + (get(r, "memory.800x600.marginal_kb_3") or 0)) / 2048, 1, False),
    ("CPU to first frame, min (ms)", lambda r, s: get(r, "startup.cpu_ms.min"), 0, False),
    ("CPU to first frame, median (ms)", lambda r, s: get(r, "startup.cpu_ms.median"), 0, False),
    ("Wall to first frame, median (ms)", lambda r, s: get(r, "startup.wall_ms.median"), 0, False),
    ("One-row change in 1,000: CPU, all threads (ms)", lambda r, s: get(r, "one_row_change_1000.all_threads_cpu_ms.median"), 1, False),
    ("  JS thread CPU (ms)", lambda r, s: get(r, "one_row_change_1000.thread_cpu_ms_median.WorkerThread"), 1, False),
    ("  component executions", lambda r, s: get(r, "one_row_change_1000.component_renders.median"), 0, False),
    ("  ops / bytes", lambda r, s: f'{fmt(get(r, "one_row_change_1000.ops.median"), 0)} / {fmt(get(r, "one_row_change_1000.bytes.median"), 0)}', 0, False),
    ("Task toggle: CPU (ms)", lambda r, s: get(r, "toggle_task.all_threads_cpu_ms.median"), 1, False),
    ("  component executions", lambda r, s: get(r, "toggle_task.component_renders.median"), 0, False),
    ("  ops / bytes", lambda r, s: f'{fmt(get(r, "toggle_task.ops.median"), 0)} / {fmt(get(r, "toggle_task.bytes.median"), 0)}', 0, False),
    ("Filter 1,000 -> 271: CPU (ms)", lambda r, s: get(r, "filter_1000.narrow.all_threads_cpu_ms.median"), 1, False),
    ("  JS thread CPU (ms)", lambda r, s: get(r, "filter_1000.narrow.thread_cpu_ms_median.WorkerThread"), 1, False),
    ("  component executions, ops", lambda r, s: f'{fmt(get(r, "filter_1000.narrow.component_renders.median"), 0)}, {fmt(get(r, "filter_1000.narrow.ops.median"), 0)}', 0, False),
    ("Filter 271 -> 1,000: CPU (ms)", lambda r, s: get(r, "filter_1000.widen.all_threads_cpu_ms.median"), 1, False),
    ("  JS thread CPU (ms)", lambda r, s: get(r, "filter_1000.widen.thread_cpu_ms_median.WorkerThread"), 1, False),
    ("  component executions, ops", lambda r, s: f'{fmt(get(r, "filter_1000.widen.component_renders.median"), 0)}, {fmt(get(r, "filter_1000.widen.ops.median"), 0)}', 0, False),
    ("300-component mount: CPU (ms)", lambda r, s: get(r, "screen_300.mount.all_threads_cpu_ms.median"), 1, False),
    ("  JS thread CPU (ms)", lambda r, s: get(r, "screen_300.mount.thread_cpu_ms_median.WorkerThread"), 1, False),
    ("  component executions, ops", lambda r, s: f'{fmt(get(r, "screen_300.mount.component_renders.median"), 0)}, {fmt(get(r, "screen_300.mount.ops.median"), 0)}', 0, False),
    ("Idle wake-ups per s", lambda r, s: get(r, "idle.wakeups_per_s"), 1, False),
    ("Idle CPU (%)", lambda r, s: get(r, "idle.cpu_percent"), 2, False),
]

cols = {n: (runs(n), (json.load(open(p)) if os.path.exists(p := os.path.join(RES, f"s3-size-{n}.json")) else None)) for n in NAMES}
print("| | " + " | ".join(NAMES) + " |")
print("|---" * (len(NAMES) + 1) + "|")
for label, f, nd, once in ROWS:
    cells = []
    for n in NAMES:
        rs, s = cols[n]
        vals = [f(None, s)] if once else [f(r, s) for r in rs]
        cells.append(" ; ".join(v if isinstance(v, str) else fmt(v, nd) for v in vals) or "–")
    print(f"| {label} | " + " | ".join(cells) + " |")
loads = {n: [r.get("load_before", ["?"])[0] for r in cols[n][0]] for n in NAMES}
print("\nLoad average (1 min) before each run: " + "; ".join(f"{n} {', '.join(v)}" for n, v in loads.items()))
