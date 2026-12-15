#!/usr/bin/env python3
"""Functional check of a step-3 bundle (React, React + compiler, Preact, Solid): the behaviours the
benchmark relies on, read back from Rune's accessibility tree. Run inside a session
(opt/dev/with-session.sh), in the machine copy.

    opt/renderers/check.py --variant node --bundle dist-opt/preact.mjs [--out FILE]
"""
import argparse, json, os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(os.path.dirname(HERE), "dev"))
import bench_opt as BO  # noqa: E402
from bench import find, acc  # noqa: E402
from variants import VARIANTS, CONFIGS  # noqa: E402

ap = argparse.ArgumentParser()
ap.add_argument("--variant", default="node")
ap.add_argument("--bundle", required=True)
ap.add_argument("--out")
args = ap.parse_args()
args.v, args.c, args.painter = VARIANTS[args.variant], CONFIGS["default"], "cpu"

res = {"bundle": args.bundle, "checks": {}}
ok = res["checks"]


def name(a, key):
    n = find(acc(a.tree()), key)
    return n and (n.get("name") or n.get("value") or n.get("label"))


def node(a, key):
    return find(acc(a.tree()), key)


a = BO.App(args, tab="basics")
try:
    a.wait_first_frame()
    a.wait_sockets()
    time.sleep(1.0)
    c0 = name(a, "count")
    a.action("inc"); time.sleep(0.2); a.action("inc"); time.sleep(0.3)
    ok["counter"] = {"before": c0, "after": name(a, "count"), "pass": c0 == "Count: 0" and name(a, "count") == "Count: 2"}
    ok["greeting"] = {"text": name(a, "greeting"), "pass": name(a, "greeting") == "Type a name"}
    a.action("tab-bench"); time.sleep(0.8)
    st = a.probe({"op": "stats"})
    r = a.probe({"op": "bench-bump", "id": 5})
    time.sleep(0.2)
    b5 = node(a, "bench-5")
    ok["bench_bump"] = {"ops": r["delta"]["js"]["ops"], "renders": r["delta"].get("renders", 0) + sum(r["delta"]["rowRenders"].values()),
                        "row": json.dumps(b5)[:300] if b5 else None, "pass": r["delta"]["js"]["ops"] >= 1 and b5 is not None}
    a.action("tab-tasks"); time.sleep(0.8)
    before = (node(a, "check-3") or {}).get("states")
    r = a.probe({"op": "toggle", "id": 3})
    time.sleep(0.3)
    after = (node(a, "check-3") or {}).get("states")
    ok["toggle"] = {"before": before, "after": after, "ops": r["delta"]["js"]["ops"], "open": name(a, "open-count"), "pass": before != after}
    a.probe({"op": "toggle", "id": 3})
    a.probe({"op": "mode", "mode": "filter"}); time.sleep(0.5)
    n0 = name(a, "filter-count")
    a.probe({"op": "filter", "q": "7"}); time.sleep(0.3)
    n1 = name(a, "filter-count")
    has_f7, has_f8 = node(a, "f-7") is not None, node(a, "f-8") is not None
    a.probe({"op": "filter", "q": ""}); time.sleep(0.3)
    ok["filter"] = {"all": n0, "narrow": n1, "widen": name(a, "filter-count"), "f7_shown": has_f7, "f8_hidden": not has_f8,
                    "pass": n1 == "271 of 1000 rows" and has_f7 and not has_f8 and name(a, "filter-count") == "1000 of 1000 rows"}
    r = a.probe({"op": "mode", "mode": "s300"}); time.sleep(0.3)
    ok["s300"] = {"tile_99": node(a, "tile-99") is not None, "renders": r["delta"].get("renders"), "pass": node(a, "tile-99") is not None}
    ok["stats"] = a.probe({"op": "stats"})["js"]
    res["stderr_tail"] = open(a.err_path).read()[-1200:]
finally:
    a.stop()
res["all_pass"] = all(v.get("pass") for k, v in ok.items() if isinstance(v, dict) and "pass" in v)
text = json.dumps(res, indent=1, ensure_ascii=False)
if args.out:
    open(args.out, "w").write(text)
print(text)
