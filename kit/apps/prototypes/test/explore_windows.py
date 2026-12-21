#!/usr/bin/env python3
# Temporary (T304): what the prototypes' own windows show at several sizes. Removed before landing.
import json, os, subprocess, sys, time
HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import App, window_rect  # noqa: E402

def sway(*a):
    return subprocess.run(["swaymsg", *a], capture_output=True, text=True, timeout=5).stdout

def flat(n, depth=0, out=None):
    out = [] if out is None else out
    out.append((depth, n.get("id"), n.get("role"), n.get("label"), n.get("bounds")))
    for c in n.get("children", []):
        flat(c, depth + 1, out)
    return out

for name, size, mn in (("files", "980x600", "720x420"), ("messages", "980x640", "640x420")):
    d = os.path.join(KIT, "apps", "prototypes", name)
    a = App(bundle=os.path.join(d, "dist", "app.mjs"), size=size, cwd=d, n=0, args=("--min-size", mn, "--title-bar", "hidden"))
    try:
        a.wait_first_frame(); a.wait_sockets(); a.inspect.idle(5); time.sleep(0.5)
        crit = f"[pid={a.p.pid}]"
        print("SWAY", name, json.dumps([(n.get("app_id"), n.get("name")) for n in [json.loads(sway("-t", "get_tree"))]][:1])[:200])
        for label, cmd in (("start", None), ("below-min", ("resize", "set", "width", "300", "px", "height", "200", "px")),
                           ("min", ("resize", "set", "width", mn.split("x")[0], "px", "height", mn.split("x")[1], "px")),
                           ("mid", ("resize", "set", "width", "1280", "px", "height", "800", "px")),
                           ("full", ("fullscreen", "enable"))):
            if cmd:
                sway(crit, *cmd); time.sleep(0.6); a.inspect.idle(5); time.sleep(0.3)
            print("=====", name, label, "rect", window_rect(a.p.pid))
            for row in flat(a.tree()):
                if row[0] <= 9:
                    print("  " * row[0], row[1:], )
            lay = a.inspect.call("layout")
            W, H = lay["window"]
            over = [e for e in lay["elements"] if e["rect"][0] < -0.5 or e["rect"][1] < -0.5 or e["rect"][0] + e["rect"][2] > W + 0.5 or e["rect"][1] + e["rect"][3] > H + 0.5]
            print("LAYOUT window", lay["window"], "elements", len(lay["elements"]), "outside", len(over))
            for e in over[:60]:
                print("   OUT", e["id"], e["rect"], "clips" if e.get("clips") else "")
            a.inspect.call("snapshot", path=os.path.join(KIT, "tests", "results", f"pw-{name}-{label}.png"))
        sway(crit, "fullscreen", "disable")
    finally:
        a.stop()
        print(open(a.err_path).read()[-3000:])
