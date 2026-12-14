#!/usr/bin/env python3
"""Licences of every crate in the demo's build graph (Linux, GTK feature), from cargo metadata.
Writes results/licenses.txt."""
import collections, json, os, subprocess

HERE = os.path.dirname(os.path.abspath(__file__))
meta = json.loads(subprocess.run(
    ["cargo", "+1.100.1", "metadata", "--format-version", "1", "--filter-platform", "aarch64-unknown-linux-gnu"],
    cwd=os.path.join(HERE, "app"), capture_output=True, text=True, check=True).stdout)
resolved = {n["id"] for n in meta["resolve"]["nodes"]}
by_lic = collections.defaultdict(list)
for p in meta["packages"]:
    if p["id"] in resolved:
        by_lic[p.get("license") or "(none)"].append(f"{p['name']} {p['version']}")
with open(os.path.join(HERE, "results", "licenses.txt"), "w") as f:
    f.write(f"{len(resolved)} crates\n\n")
    for lic, names in sorted(by_lic.items(), key=lambda x: -len(x[1])):
        f.write(f"{lic}: {len(names)}\n  " + ", ".join(sorted(names)) + "\n\n")
print(open(os.path.join(HERE, "results", "licenses.txt")).read()[:6000])
