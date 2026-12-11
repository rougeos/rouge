#!/usr/bin/env python3
"""Turns desktop/bench/results/*.jsonl into the Markdown tables of README.md
(results/summary.md) and the shared-library lists (results/libs.txt)."""
import glob, json, os, statistics as st

HERE = os.path.dirname(os.path.abspath(__file__))
RES = os.path.join(HERE, "results")
APPS = [
    ("gtk-min", "GTK 4 (C, Cairo) minimal: reference"),
    ("calculator", "GNOME Calculator: reference"),
    ("xilem-min", "Xilem minimal"),
    ("xilem-tasks", "Xilem task list"),
    ("gpui-min", "GPUI minimal (lavapipe)"),
    ("gpui-tasks", "GPUI task list (lavapipe)"),
    ("dioxus-min", "Dioxus minimal"),
    ("dioxus-tasks", "Dioxus task list"),
    ("react-node-min", "React on Node minimal"),
    ("react-node-tasks", "React on Node task list"),
    ("react-bun-min", "React on Bun minimal"),
    ("react-bun-tasks", "React on Bun task list"),
    ("react-qjs-min", "React on QuickJS-ng minimal"),
    ("react-qjs-tasks", "React on QuickJS-ng task list"),
]
SIZES = ["800x600", "1920x1080"]
CFGS = ["default", "single"]
COLS = [(s, c) for s in SIZES for c in CFGS]


def load(kind):
    out = []
    for f in sorted(glob.glob(os.path.join(RES, f"{kind}-*.jsonl"))):
        for line in open(f):
            r = json.loads(line)
            if r.get("kind") == kind:
                out.append(r)
    return out


def mb(kb):
    return f"{kb / 1024:.1f}" if kb is not None else "–"


def table(title, head, rows):
    s = [f"### {title}", "", "| " + " | ".join(head) + " |", "|" + "---|" * len(head)]
    s += ["| " + " | ".join(str(x) for x in r) + " |" for r in rows]
    return "\n".join(s) + "\n"


def colhead():
    return [f"{s} {c}" for s, c in COLS]


def main():
    md = []
    mem = load("memory")
    ix = {}
    for r in mem:
        if "error" in r:
            continue
        ix[(r["app"], r["size"], r["config"], r["instance"])] = r
    def cell(app, s, c, k, f):
        r = ix.get((app, s, c, k))
        return f(r) if r else "–"
    for title, f in [
        ("PSS, one instance, idle 3 s after first frame (MB)", lambda r: mb(r["pss_kb"])),
        ("RSS, one instance (MB)", lambda r: mb(r["rss_kb"])),
        ("USS (private memory), one instance (MB)", lambda r: mb(r["uss_kb"])),
        ("Peak RSS (VmHWM), one instance (MB)", lambda r: mb(r["hwm_kb"])),
        ("Threads, one instance", lambda r: r["threads"]),
        ("Window size actually reached (sway container), one instance", lambda r: "x".join(map(str, r["window_rect"]))),
    ]:
        md.append(table(title, ["app"] + colhead(), [[n] + [cell(a, s, c, 1, f) for s, c in COLS] for a, n in APPS]))
    for title, key in [("Marginal PSS of the 2nd / 3rd instance (MB): growth of total PSS", "marginal_pss_kb"),
                       ("USS of the 2nd / 3rd instance (MB)", "uss_kb")]:
        md.append(table(title, ["app"] + colhead(),
                        [[n] + [f"{cell(a, s, c, 2, lambda r: mb(r[key]))} / {cell(a, s, c, 3, lambda r: mb(r[key]))}" for s, c in COLS]
                         for a, n in APPS]))
    md.append(table("Idle over 10 s: CPU % of one core (utime+stime ticks) / context switches per second (n/a: a thread exited during the window)",
                    ["app"] + colhead(),
                    [[n] + [cell(a, s, c, 1, lambda r: f"{r['idle_cpu_pct_ticks']:.2f} / " + (f"{r['idle_ctx_switches_per_s']:.1f}" if r['idle_ctx_switches_per_s'] >= 0 else "n/a")) for s, c in COLS]
                     for a, n in APPS]))
    loads = [float(r["load"][0]) for r in mem]
    if loads:
        md.append(f"Memory phase load average (1 min) ranged {min(loads):.1f} to {max(loads):.1f} on 9 vCPUs.\n")

    # Start-up
    su = [r for r in load("startup") if not r.get("warmup") and "error" not in r]
    rows = []
    for a, n in APPS:
        for c in CFGS:
            rs = [r for r in su if r["app"] == a and r["config"] == c]
            if not rs:
                continue
            w = [r["first_frame_ms"] for r in rs]
            cpu = [r["cpu_ff_ms_sched"] for r in rs]
            own = [r["app_reported_first_paint_ms"] for r in rs if r.get("app_reported_first_paint_ms") is not None]
            ld = [float(r["load"][0]) for r in rs]
            rows.append([n, c, len(rs), f"{min(cpu):.0f}", f"{st.median(cpu):.0f}", f"{min(w):.0f}", f"{st.median(w):.0f}",
                         f"{st.median(own):.0f}" if own else "–", "x".join(map(str, rs[0]["first_buffer_size"])),
                         f"{min(ld):.1f}–{max(ld):.1f}"])
    md.append(table("Start-up to first frame (warm, 15 runs)",
                    ["app", "config", "runs", "CPU ms min", "CPU ms median", "wall ms min", "wall ms median",
                     "app's own first-paint ms (median)", "first buffer size", "load (1 min)"], rows))

    # Rows and animation
    rw = {(r["app"], r["size"], r["config"]): r for r in load("rows") if "error" not in r}
    md.append(table("One-row change in a 1,000-row task list: CPU ms per change (100 changes, 10 per second)",
                    ["app"] + colhead(),
                    [[n] + [f"{rw[(a, s, c)]['cpu_ms_per_update']:.1f}" if (a, s, c) in rw else "–" for s, c in COLS]
                     for a, n in APPS if a.endswith("-tasks")]))
    an = {(r["app"], r["size"], r["config"]): r for r in load("anim") if "error" not in r}
    md.append(table("Continuous animation: CPU ms per frame (frames/s, CPU % of one core), 8 s",
                    ["app"] + colhead(),
                    [[n] + [(lambda r: f"{r['cpu_ms_per_frame']} ({r['fps']} fps, {r['cpu_pct']} %)")(an[(a, s, c)]) if (a, s, c) in an else "–"
                            for s, c in COLS] for a, n in APPS if a in ("xilem-tasks", "gpui-tasks", "dioxus-tasks")]))
    rep = {}
    for f in sorted(glob.glob(os.path.join(RES, "repeat-memory-*.jsonl"))):
        for line in open(f):
            r = json.loads(line)
            if r.get("kind") == "memory" and "error" not in r:
                rep[(r["app"], r["size"], r["config"], r["instance"])] = r
    if rep:
        def pair(a, c, k, key):
            x, y = ix.get((a, "800x600", c, k)), rep.get((a, "800x600", c, k))
            return f"{mb(x[key]) if x else '–'} / {mb(y[key]) if y else '–'}"
        md.append(table("Repeatability at 800x600: first run / repeat run (MB)",
                        ["app", "PSS default", "PSS single", "marginal PSS 2nd, default", "marginal PSS 2nd, single"],
                        [[n, pair(a, "default", 1, "pss_kb"), pair(a, "single", 1, "pss_kb"),
                          pair(a, "default", 2, "marginal_pss_kb"), pair(a, "single", 2, "marginal_pss_kb")] for a, n in APPS]))
        sw = [r.get("swap_kb", 0) for r in rep.values()]
        md.append(f"Swapped-out memory in the repeat run, largest over all samples: {max(sw) / 1024:.1f} MB.\n")
    open(os.path.join(RES, "summary.md"), "w").write("\n".join(md))

    with open(os.path.join(RES, "libs.txt"), "w") as f:
        for a, n in APPS:
            r = ix.get((a, "800x600", "default", 1))
            if r and "libs" in r:
                f.write(f"## {a} ({len(r['libs'])} shared objects)\n")
                f.write("\n".join(r["libs"]) + "\n\n")
    print("\n".join(md))


if __name__ == "__main__":
    main()
