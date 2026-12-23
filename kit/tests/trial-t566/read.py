#!/usr/bin/env python3
"""Reads count.py's figures into tables.   read.py OUT.json"""
import collections, json, sys
D = json.load(open(sys.argv[1]))
KB = lambda b: f"{b / 1024:.0f}"


def joined(cs):
    j = {"nodes": 0, "tw_parts": 0, "style_parts": 0, "distinct_tw": 0, "distinct_parts": 0, "sets": collections.Counter()}
    for k in ("kinds", "props", "tw", "style", "bytes", "children"):
        j[k] = collections.Counter()
    for c in cs:
        for k in ("nodes", "tw_parts", "style_parts", "distinct_tw", "distinct_parts"):
            j[k] += c[k]
        for k in ("kinds", "props", "tw", "style", "bytes", "children"):
            j[k].update(c[k])
        j["sets"].update({s: n for s, n in c["sets"]})
    return j


def tell(title, c, size):
    n = c["nodes"]
    if not n:
        return
    print(f"\n## {title}: {n} nodes; kinds {dict(c['kinds'])}")
    b = c["bytes"]
    print(f"KB: nodes inline {KB(n * size['node'])}; props copied {KB(b['props'])} (inline {KB(n * size['props'])}), tw {KB(b['tw'])}, style {KB(b['style'])}, "
          f"raw {KB(b['raw'])} (tw {KB(b['raw_tw'])}, style {KB(b['raw_style'])}); the distinct tw {KB(b['distinct_tw'])}")
    print(f"tw on {c['props'].get('tw', 0)}, distinct {c['distinct_tw']}, conditional parts {c['tw_parts']} (distinct {c['distinct_parts']}); style on {c['props'].get('style', 0)}, parts {c['style_parts']}")
    share = lambda m: ", ".join(f"{k} {100 * v / n:.1f}" for k, v in sorted(m.items(), key=lambda x: -x[1]))
    print("props, % of nodes:", share(c["props"]))
    print("tw, % of nodes:", share(c["tw"]))
    print("style, % of nodes:", share(c["style"]))


first = next(iter(next(iter(D.values())).values()))["tree"]["size"]
print("sizes:", {k: v for k, v in first.items() if not k.startswith("of_")})
for of in ("of_props", "of_style"):
    print(of, " ".join(f"{k}:{v}" for k, v in sorted(first[of], key=lambda x: -x[1])))
for name, whens in D.items():
    if name == "canvas":
        continue
    for when, r in whens.items():
        print(f"\n# {name}, {when}: private {r['private_kb'] / 1024:.1f} MB, in use by the C library {r['in_use'] / 1e6:.1f} MB")
        tell(f"{name} {when} tree", r["tree"], first)
        tell(f"{name} {when} rows", joined(r["rows"]), first)
if D.get("canvas"):
    print("\nnodes an entry:", sorted(r["tree"]["nodes"] for r in D["canvas"].values()))
    tell(f"canvas, {len(D['canvas'])} entries added up", joined([r["tree"] for r in D["canvas"].values()]), first)
    tell("canvas rows", joined([x for r in D["canvas"].values() for x in r["rows"]]), first)
