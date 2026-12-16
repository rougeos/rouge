#!/usr/bin/env python3
"""Summarise Rune's vendored patch files (vendor/*.patch in a Rune checkout): changed lines per
patch and per source area, so the patches can be read as a map of what a toolkit has to fix.
    dev/patch_map.py RUNE_CHECKOUT"""
import collections, glob, os, re, sys

root = sys.argv[1]
for p in sorted(glob.glob(os.path.join(root, "vendor", "*.patch"))):
    files, add, rem = collections.Counter(), 0, 0
    cur = None
    for line in open(p, errors="replace"):
        m = re.match(r"^diff \S+ a/(\S+)", line)
        if m:
            cur = "/".join(m.group(1).split("/")[:4])
            continue
        if line.startswith("+") and not line.startswith("+++"):
            add += 1
            files[cur] += 1
        elif line.startswith("-") and not line.startswith("---"):
            rem += 1
            files[cur] += 1
    print(f"{os.path.basename(p):34} +{add} -{rem}")
    if add + rem > 300:
        for f, n in files.most_common(12):
            print(f"    {n:6}  {f}")
