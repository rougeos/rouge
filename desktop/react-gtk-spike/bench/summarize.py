#!/usr/bin/env python3
"""Tables in desktop/bench/README.md's shape from results/bench/*.jsonl.
    python3 bench/summarize.py > results/bench/summary.md"""
import glob, json, os, statistics

HERE = os.path.dirname(os.path.abspath(__file__))
RES = os.path.join(HERE, "..", "results", "bench")
NAMES = {
    "gtk-min": "GTK 4 (C, Cairo) minimal: reference, same session",
    "react-gtkx-node-min": "React on GTK 4 (GTKX), Node, minimal",
    "react-gtkx-node-tasks": "React on GTK 4 (GTKX), Node, task list",
    "react-gtkx-node-tasks-plain": "React on GTK 4 (GTKX), Node, task list, all rows in a box",
    "react-gtkx-bun-min": "React on GTK 4 (GTKX), Bun, minimal",
    "react-gtkx-bun-tasks": "React on GTK 4 (GTKX), Bun, task list",
    "react-gtkx-bun-tasks-plain": "React on GTK 4 (GTKX), Bun, task list, all rows in a box",
}
COLS = [("800x600", "default"), ("800x600", "single"), ("1920x1080", "default"), ("1920x1080", "single")]


def load(phase):
    out = []
    for f in sorted(glob.glob(os.path.join(RES, f"{phase}-*.jsonl"))):
        out += [json.loads(l) for l in open(f) if l.strip()]
    return out


def table(title, recs, cell):
    apps = [a for a in NAMES if any(r.get("app") == a for r in recs)]
    print(f"#### {title}\n")
    print("| app | " + " | ".join(f"{s} {c}" for s, c in COLS) + " |")
    print("|---|" + "---|" * len(COLS))
    for a in apps:
        row = []
        for s, c in COLS:
            rs = [r for r in recs if r.get("app") == a and r.get("size") == s and r.get("config") == c]
            row.append(cell(rs) if rs else "–")
        print(f"| {NAMES[a]} | " + " | ".join(row) + " |")
    print()


mem = [r for r in load("memory") if r.get("kind") == "memory" and "error" not in r]
mb = lambda kb: f"{kb / 1024:.1f}"
one = lambda key: (lambda rs: next((mb(r[key]) for r in rs if r["instance"] == 1), "–"))
table("PSS, one instance, idle 3 s after first frame (MB)", mem, one("pss_kb"))
table("RSS, one instance (MB)", mem, one("rss_kb"))
table("USS (private memory), one instance (MB)", mem, one("uss_kb"))
table("PSS anonymous / file-backed, one instance (MB)", mem,
      lambda rs: next((f"{mb(r['pss_anon_kb'])} / {mb(r['pss_file_kb'])}" for r in rs if r["instance"] == 1), "–"))
table("Threads, one instance", mem, lambda rs: next((str(r["threads"]) for r in rs if r["instance"] == 1), "–"))
table("Marginal PSS of the 2nd / 3rd instance (MB): growth of total PSS", mem,
      lambda rs: " / ".join(mb(r["marginal_pss_kb"]) for r in sorted(rs, key=lambda r: r["instance"]) if r["instance"] > 1))
table("USS of the 2nd / 3rd instance (MB)", mem,
      lambda rs: " / ".join(mb(r["uss_kb"]) for r in sorted(rs, key=lambda r: r["instance"]) if r["instance"] > 1))
table("Idle over 10 s: CPU % of one core (utime+stime ticks) / context switches per second (n/a: a thread exited during the window)", mem,
      lambda rs: next((f"{r['idle_cpu_pct_ticks']:.2f} / " + (f"{r['idle_ctx_switches_per_s']:.1f}" if r['idle_ctx_switches_per_s'] >= 0 else "n/a")
                       for r in rs if r["instance"] == 1), "–"))
loads = [float(r["load"][0]) for r in mem]
if loads:
    print(f"Memory phase load average (1 min) ranged {min(loads):.1f} to {max(loads):.1f} on 9 vCPUs.\n")

st = [r for r in load("startup") if r.get("kind") == "startup" and "error" not in r and not r.get("warmup")]
if st:
    print("#### Start-up to first frame (warm, 15 runs)\n")
    print("| app | config | runs | CPU ms min | CPU ms median | wall ms min | wall ms median | app's own first-paint ms (median) | first buffer size | load (1 min) |")
    print("|---|---|---|---|---|---|---|---|---|---|")
    for a in NAMES:
        for c in ("default", "single"):
            rs = [r for r in st if r["app"] == a and r["config"] == c]
            if not rs:
                continue
            cpu = [r["cpu_ff_ms_sched"] for r in rs]
            wall = [r["first_frame_ms"] for r in rs]
            own = [r["app_reported_first_paint_ms"] for r in rs if r.get("app_reported_first_paint_ms") is not None]
            ld = [float(r["load"][0]) for r in rs]
            fb = rs[0]["first_buffer_size"]
            print(f"| {NAMES[a]} | {c} | {len(rs)} | {min(cpu):.0f} | {statistics.median(cpu):.0f} | {min(wall):.0f} | "
                  f"{statistics.median(wall):.0f} | {statistics.median(own):.0f} | {fb[0]}x{fb[1]} | {min(ld):.1f}–{max(ld):.1f} |"
                  if own else
                  f"| {NAMES[a]} | {c} | {len(rs)} | {min(cpu):.0f} | {statistics.median(cpu):.0f} | {min(wall):.0f} | "
                  f"{statistics.median(wall):.0f} | – | {fb[0]}x{fb[1]} | {min(ld):.1f}–{max(ld):.1f} |")
    print()

rows = [r for r in load("rows") if r.get("kind") == "rows" and "error" not in r]
table("One-row change in a 1,000-row task list: CPU ms per change (100 changes, 10 per second)", rows,
      lambda rs: f"{rs[0]['cpu_ms_per_update']:.1f}" + ("" if rs[0].get("ok") else " (incomplete)"))
