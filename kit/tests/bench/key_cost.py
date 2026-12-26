#!/usr/bin/env python3
"""What a key costs with what the window holds (T297): the frame work of one key typed in a field,
beside nothing, beside 400 rows, 1,600 rows, and 400 rows in ten boxes. A key changes the field alone
(packages/components/test/app/keyCost.tsx), so what grows from case to case is the walk over what did
not change: the renderer's commit goes through every reused node.

Run by hand at each port of the renderer (kit/patches/rune/README.md, "The steps"), on the present pin
and on the new one, on one machine: the figures are compared with each other, never with another
machine's. Not a check: it judges nothing. Linux:

    tests/bench/key_cost.sh [--keys 40] [--turns 2] [--out FILE]

A line a case: the median and the 95th percentile of each phase in milliseconds, and the renderer's
nodes in the window. The keys are 80 ms apart; the renderer reports about three of four."""
import argparse, json, os, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from key_phases import SEND_EVERY_KEY, Collector, phases  # noqa: E402
from kitapp import App, centre, find, pointer  # noqa: E402

BUNDLE = os.path.join(KIT, "packages", "components", "test", "app", "dist", "keyCost.mjs")
CASES = {"none": "nothing", "r400": "400 rows", "r1600": "1,600 rows", "groups": "400 rows in ten boxes"}
SHOWN = ("work", "view_ms", "commit_ms", "layout_ms", "text_ms", "paint_ms", "apply_ms")
GAP_S = 0.08
TEXT = "the quick brown fox jumps over the lazy dog "


def case(a, coll, name, keys):
    a.inspect.act(f"do-{name}")
    a.inspect.idle(10)
    time.sleep(1.0)
    x, y = centre(a, "field")
    pointer("move", int(x), int(y))
    pointer("click")
    time.sleep(0.4)
    since, held = time.time() * 1000, len(find(a.tree(), "field").get("value") or "")
    for i in range(keys):
        t = time.time()
        subprocess.run(["wtype", TEXT[i % len(TEXT)]], check=True, timeout=10)
        time.sleep(max(0.0, GAP_S - (time.time() - t)))
    time.sleep(1.5)
    typed = len(find(a.tree(), "field").get("value") or "") - held
    return {"typed": typed, **phases(coll.take(since))}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--keys", type=int, default=40)
    ap.add_argument("--turns", type=int, default=2)
    ap.add_argument("--out")
    args = ap.parse_args()
    out, coll = [], Collector()
    a = App(bundle=BUNDLE, size="700x600", n=0, painter="cpu", cwd=KIT, env=SEND_EVERY_KEY)
    try:
        a.wait_first_frame(30)
        a.wait_sockets()
        for turn in range(1, args.turns + 1):
            for name, words in CASES.items():
                r = case(a, coll, name, args.keys)
                out.append({"turn": turn, "beside": words, **r})
                if not r["n"] or r["typed"] != args.keys:
                    print(f"{words}: {r['typed']} of {args.keys} keys typed, {r['n']} reported: no figure", flush=True)
                    continue
                spreads = "  ".join(f"{k.removesuffix('_ms')} {r[k]['median']}/{r[k]['p95']}" for k in SHOWN if r[k])
                print(f"{turn} beside {words}: {spreads}  nodes {int(r['nodes']['median'])}, reused {int(r['reused']['median'])}, keys {r['n']}", flush=True)
    finally:
        a.stop()
        coll.close()
    if args.out:
        with open(args.out, "w") as f:
            json.dump(out, f, indent=1)
    return 0 if all(r["n"] and r["typed"] == args.keys for r in out) else 1


if __name__ == "__main__":
    sys.exit(main())
