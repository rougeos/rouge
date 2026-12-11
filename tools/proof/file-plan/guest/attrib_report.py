#!/usr/bin/env python3
"""Score fanwatch.py output against the writers' own cgroup ids (07-attrib.sh).
  attrib_report.py ATTRIB_DIR FAN_TSV"""
import collections, sys

W, tsv = sys.argv[1], sys.argv[2]
lines = open(tsv).read().splitlines()
print("\n".join(l for l in lines if l.startswith("#")))
rows = [l.split("\t") for l in lines if not l.startswith("#")]
cgid = {}
for w in ("host", "app", "ctr", "ctrauto"):
    try:
        cgid[w] = open(f"{W}/{w}/.cgid").read().strip()
    except OSError:
        cgid[w] = None
print("writer cgroup ids:", cgid)
owner = {v: k for k, v in cgid.items() if v}
print("overflow events:", sum(1 for r in rows if r[0] == "OVERFLOW"))
stats = collections.defaultdict(collections.Counter)
for r in rows:
    if r[0] == "OVERFLOW" or len(r) < 6:
        continue
    mask, pid, cg, proc_cg, dpath, name = r
    if "/attrib/" not in dpath:
        continue
    w = dpath.split("/attrib/")[1].split("/")[0]
    if w not in cgid:
        continue
    c = stats[w]
    c["events"] += 1
    if cg.isdigit():
        if cg == cgid[w]:
            c["pidfd cgroup: right"] += 1
        elif cg in owner:
            c["pidfd cgroup: WRONG writer"] += 1
        else:
            c["pidfd cgroup: other " + cg] += 1
    else:
        c["pidfd cgroup: none (" + cg + ")"] += 1
    c["/proc at read: " + ("gone" if proc_cg == "gone" else "present")] += 1
for w, c in stats.items():
    print(w, dict(c))
