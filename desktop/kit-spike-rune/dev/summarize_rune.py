#!/usr/bin/env python3
"""Tables in desktop/bench's shape from results/bench-*.jsonl -> results/summary.md."""
import glob, json, os, statistics

HERE = os.path.dirname(os.path.abspath(__file__))
RES = os.path.join(HERE, "..", "results")
recs = []
for f in sorted(glob.glob(os.path.join(RES, "bench-*.jsonl"))):
    recs += [json.loads(l) for l in open(f) if l.strip()]

APPS = ["rune-min-cpu", "rune-tasks-cpu", "rune-min-auto", "rune-tasks-auto", "rune-min-vk", "rune-tasks-vk"]
NAMES = {
    "rune-min-cpu": "Rune minimal, CPU painter only", "rune-tasks-cpu": "Rune task list, CPU painter only",
    "rune-min-auto": "Rune minimal, as shipped (CPU-first)", "rune-tasks-auto": "Rune task list, as shipped (CPU-first)",
    "rune-min-vk": "Rune minimal, GPU path (lavapipe)", "rune-tasks-vk": "Rune task list, GPU path (lavapipe)",
}
COLS = [(s, c) for s in ("800x600", "1920x1080") for c in ("default", "single")]
out = []


def table(title, fn, apps=APPS):
    out.append(f"#### {title}\n")
    out.append("| app | " + " | ".join(f"{s} {c}" for s, c in COLS) + " |")
    out.append("|---|" + "---|" * len(COLS))
    for a in apps:
        out.append(f"| {NAMES[a]} | " + " | ".join(fn(a, s, c) for s, c in COLS) + " |")
    out.append("")


def mem(a, s, c, k):
    return [r for r in recs if r.get("kind") == "memory" and r.get("app") == a and r.get("size") == s and r.get("config") == c and r.get("instance") == k]


def one(a, s, c, field, k=1, scale=1024, fmt="{:.1f}"):
    m = mem(a, s, c, k)
    return fmt.format(m[-1][field] / scale) if m and m[-1].get(field) is not None else "–"


table("PSS, one instance, idle 3 s after first frame (MB)", lambda a, s, c: one(a, s, c, "pss_kb"))
table("USS (private memory), one instance (MB)", lambda a, s, c: one(a, s, c, "uss_kb"))
table("Marginal PSS of the 2nd / 3rd instance (MB)", lambda a, s, c: f"{one(a, s, c, 'marginal_pss_kb', 2)} / {one(a, s, c, 'marginal_pss_kb', 3)}")
table("Threads, one instance", lambda a, s, c: one(a, s, c, "threads", scale=1, fmt="{}"))


def idle(a, s, c):
    m = mem(a, s, c, 1)
    if not m or "idle_cpu_pct_ticks" not in m[-1]:
        return "–"
    return f"{m[-1]['idle_cpu_pct_ticks']:.2f} / {m[-1]['idle_ctx_switches_per_s']:.1f}"


table("Idle over 10 s: CPU % of one core / context switches per second", idle)

out.append("#### Start-up to first frame (warm, 15 runs)\n")
out.append("| app | config | size | runs | CPU ms min | CPU ms median | wall ms min | wall ms median | first buffer | load (1 min) |")
out.append("|---|---|---|---|---|---|---|---|---|---|")
for a in APPS:
    for s in ("800x600", "1920x1080"):
        for c in ("default", "single"):
            rs = [r for r in recs if r.get("kind") == "startup" and r.get("app") == a and r.get("size") == s and r.get("config") == c and not r.get("warmup") and "cpu_ff_ms_sched" in r]
            if not rs:
                continue
            cpu = [r["cpu_ff_ms_sched"] for r in rs]; wall = [r["first_frame_ms"] for r in rs]
            loads = [float(r["load"][0]) for r in rs]
            fb = rs[0]["first_buffer_size"]
            out.append(f"| {NAMES[a]} | {c} | {s} | {len(rs)} | {min(cpu):.0f} | {statistics.median(cpu):.0f} | {min(wall):.0f} | {statistics.median(wall):.0f} | {fb[0]}x{fb[1]} | {min(loads):.1f}–{max(loads):.1f} |")
out.append("")


def rows(a, s, c):
    rs = [r for r in recs if r.get("kind") == "rows" and r.get("app") == a and r.get("size") == s and r.get("config") == c]
    return f"{rs[-1]['cpu_ms_per_update']:.1f}" if rs else "–"


table("One-row change in a 1,000-row task list: CPU ms per change (100 changes, 10 per second)", rows, [a for a in APPS if "tasks" in a])


def anim(a, s, c):
    rs = [r for r in recs if r.get("kind") == "anim" and r.get("app") == a and r.get("size") == s and r.get("config") == c]
    if not rs or not rs[-1].get("frames"):
        return "–"
    r = rs[-1]
    return f"{r['cpu_ms_per_frame']:.1f} ({r['fps']} fps, {r['cpu_pct']} %)"


table("Continuous animation (Visual tab, loops and backdrop blur): CPU ms per frame (frames/s, CPU % of one core), 8 s", anim, [a for a in APPS if "tasks" in a])

loads = [float(r["load"][0]) for r in recs if "load" in r]
if loads:
    out.append(f"Load average (1 min) during the runs: {min(loads):.1f} to {max(loads):.1f} on 9 vCPUs.\n")

libs = {}
for r in recs:
    if r.get("kind") == "memory" and r.get("libs") and r.get("size") == "800x600" and r.get("config") == "default":
        libs[r["app"]] = r["libs"]
with open(os.path.join(RES, "libs.txt"), "w") as f:
    for a, l in libs.items():
        f.write(f"## {a} ({len(l)} shared objects)\n" + "\n".join(l) + "\n\n")
out.append("Shared objects mapped (800x600, default): " + ", ".join(f"{NAMES[a]} {len(l)}" for a, l in libs.items()) + " (list in `results/libs.txt`).\n")
open(os.path.join(RES, "summary.md"), "w").write("\n".join(out))
print("\n".join(out))
