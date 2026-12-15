#!/usr/bin/env python3
"""Memory of one app by owner (from the smaps breakdown of a results file): private, RSS and PSS
in MB per category. Private memory is what a further app adds; the shared part (RSS minus
private) is file-backed code and data that further apps share.
    opt/dev/memtable.py [--size 800x600] RESULTS.json [...]"""
import argparse, json, os

ap = argparse.ArgumentParser()
ap.add_argument("--size", default="800x600")
ap.add_argument("files", nargs="+")
a = ap.parse_args()
rows, cats = {}, []
for f in a.files:
    m = json.load(open(f))["memory"][a.size]
    s = m["smaps_1"]
    name = os.path.basename(f).removesuffix(".json")
    rows[name] = (s, m)
    for c in s:
        if c not in cats:
            cats.append(c)
cats.sort(key=lambda c: -max(r[0].get(c, {}).get("rss", 0) for r in rows.values()))
mb = lambda kb: f"{kb / 1024:.1f}"
print("| owner | " + " | ".join(rows) + " |")
print("| --- |" + " --- |" * len(rows))
for c in cats:
    cells = []
    for s, _ in rows.values():
        x = s.get(c)
        cells.append(f"{mb(x['private'])} / {mb(x['rss'])}" if x and x["rss"] >= 100 else "–")
    print(f"| {c} | " + " | ".join(cells) + " |")
tot = lambda s, k: sum(v[k] for v in s.values())
print("| **total private / RSS** | " + " | ".join(f"**{mb(tot(s, 'private'))} / {mb(tot(s, 'rss'))}**" for s, _ in rows.values()) + " |")
print("| PSS (one app running) | " + " | ".join(mb(m["pss_kb_1"]) for _, m in rows.values()) + " |")
print("| JS heap used | " + " | ".join(f"{m.get('js_heap_bytes', 0) / 1048576:.1f}" for _, m in rows.values()) + " |")
