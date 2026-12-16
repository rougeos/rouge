#!/usr/bin/env python3
"""Compares the two resolvers' outputs (ts.mjs and style-resolve-json) line by line.
A line matches when both reject it, or both accept it with the same style object (numbers within
0.002, colours within one 8-bit step per channel). Prints a summary and every mismatch; writes JSON.

    conformance-compare.py ts.json rust.json out.json
"""
import json, sys

ts, rs = json.load(open(sys.argv[1])), json.load(open(sys.argv[2]))


def near(a, b):
    if isinstance(a, bool) or isinstance(b, bool):
        return a == b
    if isinstance(a, (int, float)) and isinstance(b, (int, float)):
        return abs(a - b) <= 0.002
    if isinstance(a, str) and isinstance(b, str) and a.startswith("#") and b.startswith("#") and len(a) == len(b) == 9:
        return all(abs(int(a[i:i + 2], 16) - int(b[i:i + 2], 16)) <= 1 for i in range(1, 9, 2))
    if isinstance(a, list) and isinstance(b, list):
        return len(a) == len(b) and all(near(x, y) for x, y in zip(a, b))
    if isinstance(a, dict) and isinstance(b, dict):
        return a.keys() == b.keys() and all(near(a[k], b[k]) for k in a)
    return a == b


rows, mism = [], []
for line, t in ts.items():
    r = rs.get(line)
    t_rej, r_rej = bool(t["rejected"]), bool(r and r["rejected"])
    if r is None:
        ok, why = False, "missing on the Rust side"
    elif t_rej or r_rej:
        ok = t_rej and r_rej
        why = None if ok else f"rejected by {'TypeScript' if t_rej else 'Rust'} only: {(t['rejected'] or r['rejected'])}"
    else:
        ok = near(t["style"], r["style"])
        why = None if ok else "different style"
    row = {"classes": line, "match": ok, "ts": t["style"], "rust": r and r["style"], "ts_rejected": t["rejected"],
           "rust_rejected": r and r["rejected"]}
    if why:
        row["why"] = why
        mism.append(row)
    rows.append(row)
accepted = sum(1 for x in rows if not x["ts_rejected"])
summary = {"lines": len(rows), "match": len(rows) - len(mism), "mismatch": len(mism),
           "accepted_by_typescript": accepted, "rejected_by_both": sum(1 for x in rows if x["ts_rejected"] and x["rust_rejected"])}
json.dump({"summary": summary, "mismatches": mism, "rows": rows}, open(sys.argv[3], "w"), indent=1, ensure_ascii=False)
print(json.dumps(summary))
for m in mism:
    print(f"- {m['classes']}: {m['why']}\n    ts:   {json.dumps(m['ts'])}\n    rust: {json.dumps(m['rust'])} {m['rust_rejected'] or ''}")
sys.exit(1 if mism else 0)
