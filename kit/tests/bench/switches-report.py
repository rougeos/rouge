"""What the canvas's switch recorder wrote (apps/canvas/src/recorder.ts): the slowest switches with
their longest stage, the median per entry opened, the gaps (a switch presented more than 100 ms
after its press), and the hot updates.

    python3 tests/bench/switches-report.py build/kit-mac/switches.jsonl [--top 20]

The rotated file (`.1`) is read too, when there is one."""
import json, os, statistics, sys

args = sys.argv[1:]
top = 20
if "--top" in args:
    i = args.index("--top")
    top = int(args[i + 1])
    del args[i:i + 2]
if len(args) != 1:
    sys.exit(__doc__)
path = args[0]
GAP_MS = 100

lines = []
for p in (path + ".1", path):
    if os.path.exists(p):
        with open(p) as f:
            for l in f:
                try:
                    lines.append(json.loads(l))
                except ValueError:
                    pass
switches = [x for x in lines if x.get("kind") == "switch"]
hots = [x for x in lines if x.get("kind") == "hot"]
if not lines:
    sys.exit(f"nothing recorded in {path}")

short = lambda e: (e or "-").split("/")[-1]
print(f"{len(switches)} switches, {len(hots)} hot updates, {switches[0]['time'] if switches else '-'} to {switches[-1]['time'] if switches else '-'}")
if switches:
    v = [s["presentedMs"] for s in switches]
    gaps = [s for s in switches if s["presentedMs"] > GAP_MS]
    print(f"press to presented: median {statistics.median(v):.1f} ms, max {max(v):.1f} ms; gaps (over {GAP_MS} ms): {len(gaps)}")
    by = {}
    for s in gaps:
        by[s["longest"]] = by.get(s["longest"], 0) + 1
    if by:
        print("  longest stage of the gaps: " + ", ".join(f"{k} {n}" for k, n in sorted(by.items(), key=lambda kv: -kv[1])))
    print(f"\nslowest {min(top, len(switches))}:")
    print(f"  {'time':24} {'opened':40} {'ms':>7}  longest   handler render commit encode apply renderer   bytes")
    for s in sorted(switches, key=lambda s: -s["presentedMs"])[:top]:
        print(f"  {s['time'][:23]:24} {short(s['to'])[:40]:40} {s['presentedMs']:7.1f}  {s['longest']:9} "
              f"{s['handlerMs']:7.1f} {s['renderMs']:6.1f} {s['commitMs']:6.1f} {s['encodeMs']:6.1f} {s['applyMs']:5.1f} {s['rendererMs']:8.1f} {s['bytes']:7}")
    per = {}
    for s in switches:
        per.setdefault(s["to"], []).append(s["presentedMs"])
    print("\nmedian per entry opened (slowest first):")
    for e, xs in sorted(per.items(), key=lambda kv: -statistics.median(kv[1])):
        print(f"  {short(e)[:48]:48} {statistics.median(xs):7.1f} ms  ({len(xs)})")
if hots:
    timed = [h for h in hots if h.get("saveToFrameMs") is not None]
    print(f"\nhot updates: {len(hots)} ({len(hots) - len(timed)} changed nothing on screen)")
    for h in sorted(timed, key=lambda h: -h["saveToFrameMs"])[:top]:
        print(f"  {h['time'][:23]:24} {h['saveToFrameMs']:6} ms  {', '.join(h['files'])[:80]}")
