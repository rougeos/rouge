#!/usr/bin/env python3
"""Summarise dev/cost.sh output (desktop/bench records): CPU to the first frame (schedstat,
median and minimum of the warm runs), wall time to the first frame (median), and memory 3 s
after the first frame (PSS and its anonymous part; median over repeated memory runs).

  dev/cost-summary.py DIR
"""
import glob
import json
import os
import statistics as st
import sys

d = sys.argv[1]
print("| Stylesheet | Config | CPU to first frame, median (ms) | CPU, min (ms) | Wall to first frame, median (ms) | CPU at 3 s, median (ms) | min (ms) | n | PSS (MB) | PSS anon (MB) | Load avg during runs |")
print("|---|---|---|---|---|---|---|---|---|---|---|")
for style in ["none", "used", "full", "full-palette"]:
    for cfg in ["default", "single"]:
        cpu, wall, pss, anon, loads, cpu3 = [], [], [], [], [], []
        files = glob.glob(os.path.join(d, f"*-{style}.jsonl")) +glob.glob(os.path.join(d, f"*-{style}-rep*.jsonl"))
        for p in files:
            for line in open(p):
                r = json.loads(line)
                if r.get("config") != cfg or "error" in r:
                    continue
                if "load" in r:
                    loads.append(float(r["load"][0]))
                if r.get("kind") == "startup" and not r.get("warmup"):
                    cpu.append(r["cpu_ff_ms_sched"])
                    wall.append(r["first_frame_ms"])
                if r.get("kind") == "memory" and r.get("instance") == 1:
                    cpu3.append(r["cpu_3s_ms_sched"])
                    pss.append(r["pss_kb"] / 1024)
                    anon.append(r["pss_anon_kb"] / 1024)
        med = lambda xs: f"{st.median(xs):.0f}" if xs else "-"
        mn = lambda xs: f"{min(xs):.0f}" if xs else "-"
        mb = lambda xs: f"{st.median(xs):.1f}" if xs else "-"
        ld = f"{min(loads):.1f} to {max(loads):.1f}" if loads else "-"
        print(f"| {style} | {cfg} | {med(cpu)} | {mn(cpu)} | {med(wall)} | {med(cpu3)} | {mn(cpu3)} | {len(cpu3)} | {mb(pss)} | {mb(anon)} | {ld} |")
