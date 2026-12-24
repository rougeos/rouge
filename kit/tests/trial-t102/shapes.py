#!/usr/bin/env python3
"""A trial that never lands: Quick Look's steps between pictures of several shapes, frame by frame
(the boxes of every drawn frame) and in pictures.   shapes.py BUNDLE LOOK OUT PICTURES"""
import os, subprocess, sys, time
KIT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import App, find
bundle, look, out, shots = sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4])
os.makedirs(out, exist_ok=True)
P = "ql-panel"
a = App(bundle=bundle, cwd=os.path.join(KIT, "packages", "components", "test", "app"), size="980x560",
        env={"QL_LOOK": look, "KIT_WATCH_DRAWN": f"{P},{P}-picture,{P}-name,{P}-size,{P}-loading,{P}-failure,{P}-detail"})
key = lambda k: subprocess.run([os.path.join(KIT, "tests", "lib", "input.sh"), "key", k], check=True, timeout=10)
r = lambda n: "-" if n is None else "x".join(f"{v:.0f}" for v in n["rect"][2:]) + "@" + ",".join(f"{v:.0f}" for v in n["rect"][:2]) + f" o{n['opacity']:.2f}"
def frames(name, act, settle):
    a.inspect.idle(5); time.sleep(0.2)
    a.inspect.call("lists", record=True); time.sleep(0.05)
    t = time.time(); act()
    if shots:
        end = 0.6 + settle
        i = 0
        while time.time() - t < end:
            a.inspect.snapshot(os.path.join(out, f"{look}-{name}-{(time.time() - t) * 1000:05.0f}.png")); i += 1
            time.sleep(end / shots)
    else:
        time.sleep(0.6 + settle)
    run = a.inspect.call("lists", record=False)
    print(f"## {look} {name}")
    last, first = None, None
    for f in run.get("drawn") or []:
        n = f["nodes"]; first = first or f["at"]
        c = n.get(P); d = n.get(P + "-detail")
        mid = f" center {c['rect'][0] + c['rect'][2] / 2:.1f},{c['rect'][1] + c['rect'][3] / 2:.1f}" + (f" label's end {c['rect'][0] + c['rect'][2] - d['rect'][0] - d['rect'][2]:.1f} from the edge" if d else "") if c else ""
        line = f"panel {r(n.get(P))} | picture {r(n.get(P + '-picture'))}" + (" | loading" if P + "-loading" in n else "") + (" | failure" if P + "-failure" in n else "") + mid
        if line != last: print(f"{f['at'] - first:7.0f} ms {line}")
        last = line
try:
    a.wait_first_frame(); a.wait_sockets(); time.sleep(2)
    print([n for n in ("ql-list", P, P + "-picture") if find(a.tree(), n)])
    settle = 4 if shots else 0.8
    frames("1-wide-to-tall", lambda: key("Down"), settle)
    if shots:
        frames("2-tall-to-square", lambda: key("Down"), settle)
    if not shots:
        frames("2-to-square", lambda: key("Down"), settle)
        frames("3-to-very-tall", lambda: key("Down"), settle)
        frames("4-to-very-wide", lambda: key("Down"), settle)
        frames("5-to-small", lambda: key("Down"), settle)
        frames("6-back-two-quickly", lambda: (key("Up"), key("Up")), settle)
        frames("7-to-damaged", lambda: [key("Down") for _ in range(3)], settle)
        a.action("ql-delay-0", "press"); time.sleep(0.5)
        frames("7b-taken-over", lambda: (key("Up"), key("Up"), time.sleep(0.1), key("Up")), settle)
        frames("8-close", lambda: key("space"), settle)
        frames("9-open", lambda: key("space"), settle)
finally:
    a.stop()
