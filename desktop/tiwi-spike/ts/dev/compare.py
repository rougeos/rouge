#!/usr/bin/env python3
"""Inline classes against styled components: the same bundle (dist/app-styled.mjs) launched with
RR_STYLED=0 (app/src/Basics.tsx, Tasks.tsx) and RR_STYLED=1 (app/src/styled/*), the same
screens visited, a screenshot and Rune's element tree taken of each, then compared pixel by
pixel and node by node. Run inside a dev/session.sh session.

    dev/compare.py [node|bun] [OUT.json]
"""
import json, os, subprocess, sys, time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from bench import App, ROOT  # noqa: E402
from PIL import Image, ImageChops  # noqa: E402

rt = sys.argv[1] if len(sys.argv) > 1 else "node"
out = sys.argv[2] if len(sys.argv) > 2 else os.path.join(ROOT, "results", f"compare-{rt}.json")
RES = os.path.join(ROOT, "results")


class A:
    runtime = rt
    bundle = "dist/app-styled.mjs"
    painter = "cpu"


def rect(a):
    tree = json.loads(subprocess.run(["swaymsg", "-t", "get_tree", "-r"], capture_output=True, text=True, timeout=5).stdout)
    stack = [tree]
    while stack:
        n = stack.pop()
        if n.get("pid") == a.p.pid:
            r = n["rect"]
            return f"{r['x']},{r['y']} {r['width']}x{r['height']}"
        stack += n.get("nodes", []) + n.get("floating_nodes", [])


DROP = {"id", "revision", "frame", "generation", "t", "anim_t"}


def strip(node):
    """Rune's element tree without run-specific fields (ids, revisions)."""
    if isinstance(node, dict):
        return {k: strip(v) for k, v in node.items() if k not in DROP}
    if isinstance(node, list):
        return [strip(v) for v in node]
    return node


STEPS = [
    ("basics", []),
    ("basics-count", [("click", "inc"), ("click", "inc"), ("click", "inc")]),
    ("tasks", []),
    ("tasks-selected", [("click", "task-2")]),
    ("tasks-done", [("click", "check-3")]),
    ("tasks-dark", [("dark", "")]),
    ("basics-dark", [("click", "tab-basics")]),
]


def run(styled):
    db = os.path.join(ROOT, "run", f"compare-{styled}.db")
    for f in (db, db + "-wal", db + "-shm"):
        if os.path.exists(f):
            os.remove(f)
    a = App(A(), tab="basics", size="1100x760", n=10 + styled, env={"RR_STYLED": str(styled), "DEMO_DB": db})
    a.wait_first_frame()
    a.wait_sockets()
    time.sleep(1.5)
    shots = {}
    for name, acts in STEPS:
        if name.startswith("tasks") and not acts:
            a.action("tab-tasks")
            time.sleep(1.2)
        for kind, key, *arg in acts:
            if kind == "click":
                a.action(key)
            elif kind == "dark":
                a.probe({"op": "appearance", "dark": True})
            elif kind == "type":
                a.action(key, "focus")
                subprocess.run(["wtype", arg[0]], timeout=10)
            time.sleep(1.0)
        time.sleep(0.8)
        png = os.path.join(RES, f"compare-{name}-{'styled' if styled else 'inline'}.png")
        subprocess.run(["grim", "-g", rect(a), png], timeout=10)
        shots[name] = {"png": png, "tree": strip(a.tree()["tree"])}
    a.stop()
    return shots


inline = run(0)
styled = run(1)
res = {"runtime": rt, "load": open("/proc/loadavg").read().split()[:3], "screens": {}}
for name, _ in STEPS:
    i, s = Image.open(inline[name]["png"]).convert("RGB"), Image.open(styled[name]["png"]).convert("RGB")
    same_size = i.size == s.size
    diff = ImageChops.difference(i, s) if same_size else None
    bbox = diff.getbbox() if diff else None
    px = sum(1 for p in diff.getdata() if p != (0, 0, 0)) if diff else None
    if bbox:
        diff.point(lambda v: 255 if v else 0).save(os.path.join(RES, f"compare-{name}-diff.png"))
    ti, ts = inline[name]["tree"], styled[name]["tree"]
    res["screens"][name] = {"size": i.size, "same_size": same_size, "pixels_different": px, "diff_bbox": bbox,
                            "trees_equal": ti == ts}
    if ti != ts:
        json.dump({"inline": ti, "styled": ts}, open(os.path.join(RES, f"compare-{name}-trees.json"), "w"), indent=1)
json.dump(res, open(out, "w"), indent=1)
print(json.dumps(res, indent=1))
