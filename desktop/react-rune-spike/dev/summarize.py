#!/usr/bin/env python3
"""Prints the measurement table from results/bench-*.json as Markdown.   dev/summarize.py [GLOB-SUFFIX]"""
import glob, json, os, sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
suffix = sys.argv[1] if len(sys.argv) > 1 else ""
runs = []
for rt in ("node", "bun"):
    for p in ("cpu", "shipped"):
        f = os.path.join(ROOT, "results", f"bench-{rt}-{p}{suffix}.json")
        if os.path.exists(f):
            runs.append((f"{rt}, {'CPU painter' if p == 'cpu' else 'as shipped'}", json.load(open(f))))


def g(r, *path, fmt="{}"):
    for k in path:
        if not isinstance(r, dict) or k not in r:
            return "–"
        r = r[k]
    return fmt.format(r) if not isinstance(r, float) else fmt.format(round(r, 1))


mb = lambda kb: f"{kb / 1024:.0f}"  # noqa: E731
rows = [
    ("PSS one app, 800x600 (MB)", lambda r: mb(r["memory"]["800x600"]["pss_kb_1"]) if "memory" in r else "–"),
    ("PSS one app, 1920x1080 (MB)", lambda r: mb(r["memory"]["1920x1080"]["pss_kb_1"]) if "memory" in r else "–"),
    ("2nd / 3rd app, 800x600 (MB)", lambda r: f'{mb(r["memory"]["800x600"]["marginal_kb_2"])} / {mb(r["memory"]["800x600"]["marginal_kb_3"])}' if "memory" in r else "–"),
    ("2nd / 3rd app, 1920x1080 (MB)", lambda r: f'{mb(r["memory"]["1920x1080"]["marginal_kb_2"])} / {mb(r["memory"]["1920x1080"]["marginal_kb_3"])}' if "memory" in r else "–"),
    ("JS heap in use (MB)", lambda r: f'{r["memory"]["800x600"]["js_heap_bytes"] / 1048576:.1f}' if "memory" in r else "–"),
    ("Launch to React's first frame, wall (min / median ms)", lambda r: f'{g(r, "startup", "wall_ms", "min")} / {g(r, "startup", "wall_ms", "median")}'),
    ("Launch to first frame, process CPU (min / median ms)", lambda r: f'{g(r, "startup", "cpu_ms", "min")} / {g(r, "startup", "cpu_ms", "median")}'),
    ("One-row change, 1,000 rows: process CPU (median, max ms)", lambda r: f'{g(r, "one_row_change_1000", "process_cpu_ms", "median")}, {g(r, "one_row_change_1000", "process_cpu_ms", "max")}'),
    ("  of which Rune's main thread (median ms)", lambda r: g(r, "one_row_change_1000", "thread_cpu_ms_median", "rune-main")),
    ("  of which the JS worker thread (median ms)", lambda r: g(r, "one_row_change_1000", "thread_cpu_ms_median", "WorkerThread") if "WorkerThread" in r.get("one_row_change_1000", {}).get("thread_cpu_ms_median", {}) else "see JSON"),
    ("  React commit / bridge / Rune view (median ms)", lambda r: f'{g(r, "one_row_change_1000", "commit_phase_ms", "median", fmt="{:.2f}")} / {g(r, "one_row_change_1000", "bridge_ms", "median", fmt="{:.2f}")} / {r["one_row_change_1000"]["rune_view_us"]["median"] / 1000:.1f}' if "one_row_change_1000" in r else "–"),
    ("  write to frame (median ms)", lambda r: g(r, "one_row_change_1000", "write_to_frame_ms", "median")),
    ("  ops, bytes, row renders", lambda r: f'{g(r, "one_row_change_1000", "ops", "median")}, {g(r, "one_row_change_1000", "bytes", "median")}, {g(r, "one_row_change_1000", "row_renders", "median")}'),
    ("Toggle one task: process CPU (median, max ms)", lambda r: f'{g(r, "toggle_task", "process_cpu_ms", "median")}, {g(r, "toggle_task", "process_cpu_ms", "max")}'),
    ("  ops, bytes, row renders", lambda r: f'{g(r, "toggle_task", "ops", "median")}, {g(r, "toggle_task", "bytes", "median")}, {g(r, "toggle_task", "row_renders", "median")}'),
    ("Click to presented frame (median / worst of 30, ms)", lambda r: f'{g(r, "click_roundtrip_ms", "median")} / {g(r, "click_roundtrip_ms", "max")}'),
    ("Frames per second before / during a 2 s JS block", lambda r: f'{g(r, "js_block", "frames_per_s_before")} / {g(r, "js_block", "frames_per_s_during_block")}'),
    ("200 characters typed fast: lost, React state right", lambda r: f'{g(r, "typing_200", "lost")}, {g(r, "typing_200", "react_state_matches")}'),
    ("Idle CPU % / wake-ups per second / threads", lambda r: f'{g(r, "idle", "cpu_percent")} / {g(r, "idle", "wakeups_per_s")} / {g(r, "idle", "threads")}'),
    ("Load average before / after", lambda r: f'{r["load_before"][0]} / {r["load_after"][0]}'),
]
print("| | " + " | ".join(n for n, _ in runs) + " |")
print("| --- |" + " --- |" * len(runs))
for name, f in rows:
    cells = []
    for _, r in runs:
        try:
            cells.append(str(f(r)))
        except Exception:
            cells.append("–")
    print(f"| {name} | " + " | ".join(cells) + " |")
for n, r in runs:
    errs = {k: v for k, v in r.items() if k.endswith("_error")}
    if errs:
        print(f"\n{n} errors: {errs}")
s = runs[0][1].get("sizes", {}) if runs else {}
print(f"\nsizes: {s}")
