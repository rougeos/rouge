#!/usr/bin/env python3
"""Tables from the raw results: python3 bench/summarize.py RESULTS_DIR > results/summary.md"""
import json, os, statistics, sys
from collections import defaultdict

d = sys.argv[1] if len(sys.argv) > 1 else "results"


def load(name):
    p = os.path.join(d, name)
    if not os.path.exists(p):
        return []
    return [json.loads(l) for l in open(p) if l.strip()]


def mb(kb):
    return f"{kb / 1024:.0f}"


def med(xs):
    xs = [x for x in xs if x is not None]
    return statistics.median(xs) if xs else None


def rng(xs, f="{:.0f}"):
    xs = [x for x in xs if x is not None]
    if not xs:
        return "–"
    lo, hi = min(xs), max(xs)
    return f.format(lo) if f.format(lo) == f.format(hi) else f"{f.format(lo)}–{f.format(hi)}"


def loads(rs):
    ls = [r["load"][0] for r in rs if "load" in r]
    return rng(ls, "{:.1f}")


def memory(name, title):
    rs = [r for r in load(name) if "error" not in r]
    errs = [r for r in load(name) if "error" in r]
    if not rs:
        return
    print(f"### {title}\n")
    print("Total PSS in MB over every process of the engine (or of all Electron apps), 3 s after each app's first frame. Ranges are over rounds.\n")
    by = defaultdict(lambda: defaultdict(list))
    for r in rs:
        by[r["variant"]][r["apps"]].append(r)
    counts = sorted({r["apps"] for r in rs})
    print("| variant | " + " | ".join(f"{k} app{'s' if k != 1 else ''}" for k in counts) + " | each further app (1→2 / 2→5 / 5→10, per app) | processes at max | load |")
    print("|---|" + "---|" * len(counts) + "---|---|---|")
    for v, per in by.items():
        cells = [rng([x["pss_kb"] / 1024 for x in per[k]]) if per.get(k) else "–" for k in counts]
        marg = []
        for a, b in ((1, 2), (2, 5), (5, 10)):
            if per.get(a) and per.get(b):
                pa = med([x["pss_kb"] for x in per[a]])
                pb = med([x["pss_kb"] for x in per[b]])
                marg.append(f"{(pb - pa) / 1024 / (b - a):.0f}")
            else:
                marg.append("–")
        top = max(per)
        procs = med([x["procs"] for x in per[top]])
        print(f"| {v} | " + " | ".join(cells) + f" | {' / '.join(marg)} | {procs:.0f} | {loads([x for k in per for x in per[k]])} |")
    print()
    # breakdown by process type for one app
    print("PSS by process type, one app (MB, first round):\n")
    print("| variant | breakdown |\n|---|---|")
    for v, per in by.items():
        if per.get(1):
            bt = per[1][0]["by_type"]
            print(f"| {v} | " + ", ".join(f"{t} {x['pss'] / 1024:.0f} ({x['n']})" for t, x in sorted(bt.items(), key=lambda t: -t[1]['pss'])) + " |")
    print()
    idle_rows = [r for r in rs if "idle_cpu_pct" in r]
    if idle_rows:
        print("Idle over 10 s, summed over all processes: CPU % of one core / context switches per second.\n")
        print("| variant | apps | CPU % | switches/s |\n|---|---|---|---|")
        g = defaultdict(list)
        for r in idle_rows:
            g[(r["variant"], r["apps"])].append(r)
        for (v, k), xs in g.items():
            print(f"| {v} | {k} | {rng([x['idle_cpu_pct'] for x in xs], '{:.1f}')} | {rng([x['idle_ctx_per_s'] for x in xs])} |")
        print()
    for e in errs:
        print(f"- error in {e['variant']}: {e['error']}")
    print()


def startup():
    rs = load("startup.jsonl")
    if not rs:
        return
    print("### Start-up to first frame\n")
    print("Wall time from launch to the window's map (compositor) and to the page's first contentful paint (the engine's own presentation time), ms: median (min–max). CPU: summed over the engine's processes at that point (own runtime, engine not running) or the engine's added CPU plus the launcher's (engine running).\n")
    print("| variant | mode | temp | n | to map | to first contentful paint | CPU ms | load |\n|---|---|---|---|---|---|---|---|")
    g = defaultdict(list)
    for r in rs:
        g[(r["variant"], r["mode"], r["temp"])].append(r)
    for (v, m, t), xs in g.items():
        # WebKitGTK reports no first-contentful-paint entry; its first frame after React's commit is used
        fcp = [x.get("fcp_ms") if x.get("fcp_ms") is not None else x.get("frame_ms") for x in xs]
        mp = [x.get("map_ms") for x in xs]
        if m == "engine-running":
            cpu = [(x.get("engine_cpu_ms") or 0) + (x.get("launcher_cpu_ms") or 0) for x in xs]
        else:
            cpu = [x.get("cpu_ms_at_report") for x in xs]
        f = lambda xs: f"{med(xs):.0f} ({rng(xs)})" if med(xs) is not None else "–"
        print(f"| {v} | {m} | {t} | {len(xs)} | {f(mp)} | {f(fcp)} | {f(cpu)} | {loads(xs)} |")
    print()


def interact():
    rs = load("interact.jsonl")
    if not rs:
        return
    print("### Interaction\n")
    print("| engine | click to frame, median / max (ms) | CPU per click (ms) | one-row change in 1,000, CPU ms | scroll 10,000 rows: rAF fps, CPU %, CPU ms per frame | load |\n|---|---|---|---|---|---|")
    g = defaultdict(lambda: defaultdict(list))
    for r in rs:
        g[r["engine"]][r["test"]].append(r)
    for e, t in g.items():
        c, rc, s = t.get("click", []), t.get("row-change", []), t.get("scroll", [])
        print(f"| {e} | {rng([x['to_frame_ms_median'] for x in c], '{:.1f}')} / {rng([x['to_frame_ms_max'] for x in c], '{:.1f}')} | "
              f"{rng([x['cpu_ms_per_click'] for x in c], '{:.1f}')} | {rng([x['cpu_ms_per_change'] for x in rc], '{:.1f}')} | "
              f"{rng([x['raf_fps'] for x in s], '{:.0f}')}, {rng([x['cpu_pct'] for x in s])} %, {rng([x['cpu_ms_per_frame'] for x in s], '{:.1f}')} | "
              f"{loads(c + rc + s)} |")
    print()


def motion():
    rs = load("motion.jsonl")
    if not rs:
        return
    print("### Motion screen (continuous loops and backdrop blur)\n")
    print("| engine | CPU % of one core | main-thread frames/s | CPU ms per frame | load |\n|---|---|---|---|---|")
    g = defaultdict(list)
    for r in rs:
        g[r["engine"]].append(r)
    for e, xs in g.items():
        print(f"| {e} | {rng([x['cpu_pct'] for x in xs])} | {rng([x['raf_fps'] for x in xs])} | {rng([x['cpu_ms_per_raf_frame'] for x in xs], '{:.1f}')} | {loads(xs)} |")
    print()


def nodeside():
    rs = load("nodeside.jsonl")
    if not rs:
        return
    print("### Where the non-UI code runs (shared Chromium, lean, different origins)\n")
    print("| variant | apps | total PSS (MB) | of which Node (MB) | Node processes |\n|---|---|---|---|---|")
    for r in rs:
        n = r.get("node")
        print(f"| {r['variant']} | {r['apps']} | {mb(r['pss_kb'])} | {mb(n['pss_kb']) if n else 0} | {n['procs'] if n else 0} |")
    print()


memory("memory.jsonl", "Memory: one runtime per app against one shared engine")
memory("memory-flags.jsonl", "Memory: process-model settings of the shared engine")
memory("memory-basics.jsonl", "Memory with apps on the basics screen (no 1,000-row list)")
startup()
interact()
motion()
nodeside()
