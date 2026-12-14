#!/usr/bin/env python3
"""desktop/bench/summarize.py on this spike's results/bench: the same tables, for the GTK apps.
Writes results/bench/summary.md and results/bench/libs.txt."""
import json, os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.dont_write_bytecode = True  # leave desktop/bench untouched
sys.path.insert(0, os.path.join(HERE, "..", "..", "bench"))
import summarize  # noqa: E402

summarize.RES = os.path.join(HERE, "..", "results", "bench")
summarize.APPS = [
    ("gtk-min", "GTK 4 (C, Cairo) minimal: reference, same session"),
    ("gtkrs-min", "GTK 4 from Rust (Relm4) minimal, own theme"),
    ("gtkrs-tasks", "GTK 4 from Rust (Relm4) task list, own theme"),
    ("gtkrs-tasks-vk", "GTK 4 from Rust task list, default renderer (Vulkan on lavapipe)"),
]
summarize.main()
an = {(r["app"], r["size"], r["config"]): r for r in summarize.load("anim") if "error" not in r}
rows = []
for s, c in summarize.COLS:
    r = an.get(("gtkrs-tasks", s, c))
    rows.append(f"{r['cpu_ms_per_frame']:.1f} ({r['fps']} fps, {r['cpu_pct']} %)" if r else "–")
md = summarize.table("Continuous animation, Visuals tab: CPU ms per frame (frames/s, CPU % of one core), 8 s",
                     ["app"] + summarize.colhead(), [["GTK 4 from Rust task list"] + rows])
with open(os.path.join(summarize.RES, "summary.md"), "a") as f:
    f.write("\n" + md)
