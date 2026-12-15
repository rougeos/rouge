#!/usr/bin/env python3
"""Turn results/bench/*.jsonl into Markdown tables in the shape of desktop/bench/README.md
(results/bench/summary.md)."""
import glob, json, os, statistics as st

HERE = os.path.dirname(os.path.abspath(__file__))
RES = os.path.join(HERE, "..", "results", "bench")
APPS = [("exact-min", "Exact minimal, CPU painter"), ("exact-min-gpu", "Exact minimal, Vello (lavapipe)"),
        ("exact-tasks", "Exact task list, CPU painter"), ("exact-tasks-gpu", "Exact task list, Vello (lavapipe)"),
        ("exact-anim", "Exact demo Visual tab, CPU painter"), ("exact-anim-gpu", "Exact demo Visual tab, Vello (lavapipe)")]
COLS = [(s, c) for s in ("800x600", "1920x1080") for c in ("default", "single")]


def load(kind):
    out = []
    for f in sorted(glob.glob(os.path.join(RES, "*.jsonl"))):
        for line in open(f):
            r = json.loads(line)
            if r.get("kind") == kind and "error" not in r:
                out.append(r)
    return out


def table(title, kind, cell, pick=lambda r: True):
    rows = load(kind)
    lines = [f"#### {title}", "", "| app | " + " | ".join(f"{s} {c}" for s, c in COLS) + " |", "|---" * (len(COLS) + 1) + "|"]
    for app, name in APPS:
        cells = []
        for s, c in COLS:
            rs = [r for r in rows if r["app"] == app and r["size"] == s and r["config"] == c and pick(r)]
            cells.append(cell(rs) if rs else "–")
        if any(x != "–" for x in cells):
            lines.append(f"| {name} | " + " | ".join(cells) + " |")
    return "\n".join(lines) + "\n"


mb = lambda k: lambda rs: f"{rs[0][k] / 1024:.1f}"
first = lambda r: r.get("instance") == 1
out = [
    table("PSS, one instance, 3 s after first frame (MB)", "memory", mb("pss_kb"), first),
    table("RSS, one instance (MB)", "memory", mb("rss_kb"), first),
    table("USS (private memory), one instance (MB)", "memory", mb("uss_kb"), first),
    table("Threads, one instance", "memory", lambda rs: str(rs[0]["threads"]), first),
    table("Marginal PSS of the 2nd / 3rd instance (MB)", "memory",
          lambda rs: " / ".join(f"{r['marginal_pss_kb'] / 1024:.1f}" for r in sorted(rs, key=lambda r: r["instance"]) if r["instance"] > 1)),
    table("CPU to first frame, first instance of the memory run (ms, sum of thread run time)", "memory",
          lambda rs: f"{rs[0]['cpu_ff_ms_sched']:.0f}", first),
    table("Idle over 10 s: CPU % of one core / context switches per second", "memory",
          lambda rs: f"{rs[0]['idle_cpu_pct_sched']:.2f} / {rs[0]['idle_ctx_switches_per_s']:.0f}", first),
    table("One-row change in a 1,000-row task list: CPU ms per change (100 changes, 10 per second)", "rows",
          lambda rs: f"{rs[0]['cpu_ms_per_update']:.1f}"),
    table("Continuous animation: CPU ms per frame (frames/s, CPU % of one core), 8 s", "anim",
          lambda rs: f"{rs[0]['cpu_ms_per_frame']} ({rs[0]['fps']} fps, {rs[0]['cpu_pct']} %)" if rs[0]["frames"] else f"0 frames ({rs[0]['cpu_pct']} %)"),
]
# Start-up, 15 warm runs: median and minimum of wall time and CPU to first frame.
rows = load("startup")
lines = ["#### Start-up to first frame (warm, 15 runs, 800x600): wall ms median / min; CPU ms median / min", "",
         "| app | config | runs | wall median | wall min | CPU median | CPU min |", "|---|---|---|---|---|---|---|"]
for app, name in APPS:
    for c in ("default", "single"):
        rs = [r for r in rows if r["app"] == app and r["config"] == c and not r.get("warmup")]
        if not rs:
            continue
        w = [r.get("first_frame_ms") for r in rs if r.get("first_frame_ms") is not None]
        cpu = [r.get("cpu_ff_ms_sched") for r in rs if r.get("cpu_ff_ms_sched") is not None]
        lines.append(f"| {name} | {c} | {len(rs)} | {st.median(w):.0f} | {min(w):.0f} | {st.median(cpu):.0f} | {min(cpu):.0f} |")
out.append("\n".join(lines) + "\n")
libs = sorted({l for r in load("memory") for l in r.get("libs", [])})
out.append("#### Shared libraries mapped (any app, first instance)\n\n" + "\n".join(f"- `{l}`" for l in libs) + "\n")
open(os.path.join(RES, "summary.md"), "w").write("\n".join(out))
print("\n".join(out))
