# Trial only (T1482): the "R" lines of a run as a table: median [lowest-highest] of each figure.
import json, sys
from collections import defaultdict

rows = defaultdict(lambda: defaultdict(list))
for line in open(sys.argv[1], errors="replace"):
    at = line.find("R {")
    if at < 0:
        continue
    r = json.loads(line[at + 2 :])
    if r["case"] == "loop":
        print(r["mode"], "DIO, LOG-SEC:", r["dio_logsec"]) if r["rep"] == 0 else None
        continue
    for k, v in r.items():
        if k not in ("mode", "rep", "case", "size"):
            if k.startswith(("on_disk", "peak", "image")) or k in ("holes", "pending", "allocated"):
                v /= 1 << 20
            rows[(r["case"], k)][r["mode"]].append(v)
    if "size" in r:
        rows[(r["case"], "size_mib")][r["mode"]].append(r["size"] / (1 << 20))


def cell(v):
    if not v:
        return "-"
    s = sorted(v)
    f = lambda x: f"{x:.0f}" if abs(x) >= 100 else f"{x:.2f}"
    return f"{f(s[len(s) // 2])} [{f(s[0])}..{f(s[-1])}] n={len(s)}"


for (case, k), m in rows.items():
    print(f"{case:14} {k:18} as-is {cell(m['off']):36} direct {cell(m['on'])}")
