#!/usr/bin/env python3
"""Where a process's memory is: PSS per mapped file (and anonymous/heap), largest first.
    tools/smaps-top.py PID [N]"""
import collections, json, sys

pid, n = sys.argv[1], int(sys.argv[2]) if len(sys.argv) > 2 else 25
pss = collections.Counter()
name = None
for line in open(f"/proc/{pid}/smaps"):
    parts = line.split()
    if not line[0].isupper() or ":" not in parts[0] or "-" in parts[0]:
        # a mapping header: "addr perms offset dev inode [path]"
        name = parts[5] if len(parts) >= 6 else "[anon]"
        if name.startswith("/") and "/home/" in name:
            name = "~/" + name.split("/", 3)[-1]  # keep home paths out of results
        continue
    if parts[0] == "Pss:":
        pss[name] += int(parts[1])
tot = sum(pss.values())
print(json.dumps({"pid_total_pss_mb": round(tot / 1024, 1),
                  "top": [[k, round(v / 1024, 1)] for k, v in pss.most_common(n)]}, indent=1))
