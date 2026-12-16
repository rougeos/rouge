"""Summarise the wide conformance run (every class Tailwind lists, through both resolvers) into a
small file: counts by category, every mismatch where the TypeScript side produces a non-empty
style, and a sample of the classes TypeScript accepts as no-ops but Rust rejects.

    python3 -I dev/conformance_wide_summary.py ALL_CMP.json OUT.json
"""
import json, sys
from collections import Counter

d = json.load(open(sys.argv[1]))
cats, nonempty, ts_noop = Counter(), [], []
for m in d["mismatches"]:
    if m["ts_rejected"] and not m["rust_rejected"]:
        cats["accepted by Rust only"] += 1
        nonempty.append(m)
    elif m["rust_rejected"] and not m["ts_rejected"]:
        if m["ts"]:
            cats["accepted by TypeScript only, non-empty style"] += 1
            nonempty.append(m)
        else:
            cats["accepted by TypeScript as a no-op (empty style), rejected by Rust"] += 1
            ts_noop.append(m["classes"])
    else:
        cats["both accept, styles differ"] += 1
        nonempty.append(m)
out = {"summary": d["summary"], "mismatch_categories": dict(cats),
       "mismatches_with_effect": [{k: m[k] for k in ("classes", "ts", "rust", "ts_rejected", "rust_rejected")} for m in nonempty],
       "typescript_noops_rejected_by_rust_sample": ts_noop[:200]}
json.dump(out, open(sys.argv[2], "w"), indent=1)
print(json.dumps({"summary": out["summary"], "categories": out["mismatch_categories"]}, indent=1))
