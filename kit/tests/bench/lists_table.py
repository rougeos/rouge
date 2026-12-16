#!/usr/bin/env python3
"""Turns the JSON files of tests/bench/lists.sh into one Markdown table per configuration.
    tests/bench/lists_table.py tests/results/lists/*.json"""
import json, os, sys


def fmt(s):
    return "-" if not s else f"{s['median']:.0f} / {s['p95']:.0f} / {s['max']:.0f}"


for path in sys.argv[1:]:
    rows = json.load(open(path))
    print(f"\n### {os.path.basename(path)[:-5]}\n")
    print("| script | load (1 min) | frames | frames with empty rows | most empty rows | empty for (ms) | frame ms median / p95 / worst | frames over 25 ms | waits ms median / p95 / worst | CPU ms/s (top threads) | PSS MB |")
    print("| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |")
    for r in rows:
        cpu = ", ".join(f"{k} {v:.0f}" for k, v in list(r["cpu_ms_per_s"].items())[:3])
        print(f"| {r['script']} | {r['load'][0]} | {r['frames']} | {r['blank_frames']} | {r['most_empty_rows']} | {r['blank_ms']:.0f} | {fmt(r['frame_ms'])} | {r['over_budget']} | {fmt(r['waits'])} | {cpu} | {r['pss_kb'] / 1024:.0f} |")
