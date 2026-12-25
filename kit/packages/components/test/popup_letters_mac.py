#!/usr/bin/env python3
"""A trial, not a check (T1529): the letters of one menu row on macOS, drawn in the window, in a
popup, and in a popup without the font smoothing its runtime is given."""
import json, os, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.append(os.path.join(KIT, "tests", "conformance"))
from verdicts import check, failures  # noqa: E402
import overlay_surfaces_mac as mac  # noqa: E402

OUT = os.path.join(KIT, "build", "letters")
COMPARE = (
    f"import {{ readPng }} from {json.dumps(os.path.join(HERE, 'picture.mjs'))};"
    "const cov = (f) => { const p = readPng(f); const l = [];"
    "for (let i = 0; i < p.px.length; i += 4) l.push((p.px[i] + p.px[i + 1] + p.px[i + 2]) / 3);"
    "const g = [...l].sort((a, b) => a - b)[l.length >> 1]; const far = Math.max(...l.map((v) => Math.abs(v - g)));"
    "return { far, c: l.map((v) => Math.abs(v - g) / far) }; };"
    "const [a, b] = process.argv.slice(1).map(cov);"
    "const d = a.c.map((v, i) => Math.abs(v - b.c[i]));"
    "console.log(JSON.stringify({ pixels: [a.c.length, b.c.length], far: [a.far, b.far], most: Math.max(...d),"
    " mean: d.reduce((s, v) => s + v, 0) / d.length, over: d.filter((v) => v > 0.06).length }));")


def shoot(work, pointer, name, path, dark, offsets, fault=None):
    if fault:
        os.environ["KIT_FAULT"] = fault
    a = mac.MacApp(work, pointer, path, name)
    os.environ.pop("KIT_FAULT", None)
    try:
        a.call("appearance", dark=dark)
        a.settle()
        w = mac.frame_of(a)
        ms, f = mac.open_menu(a, w, mac.on_screen(a, w, "edge"))
        if path == "window":
            mac.wait_for(lambda: mac.is_open(a), 3)
            a.settle()
            offsets.update(mac.offsets_of(a, mac.MENU, ("charlie",)))
        menu = mac.menu_rect(a, w)
        time.sleep(0.8)
        # The pointer is on the trigger, away from the row.
        x, y = menu[0] + 8, menu[1] + offsets["charlie"][1] - 10
        out = os.path.join(OUT, f"{name}.png")
        r = subprocess.run(["screencapture", "-x", f"-R{round(x)},{round(y)},80,20", out], capture_output=True, text=True, timeout=60)
        print(f"NOTE letters {name}: menu {menu}, screencapture {r.returncode} {r.stderr[-200:]}", flush=True)
        return out
    finally:
        a.stop()


def main():
    os.makedirs(OUT, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="kit-os-", dir=os.path.join(KIT, "build")) as work:
        pointer = mac.compiled(work, "macpointer", mac.POINTER_SRC)
        for dark in (False, True):
            tag = "dark" if dark else "light"
            offsets = {}
            got = {n: shoot(work, pointer, f"{n}-{tag}", p, dark, offsets, fault)
                   for n, p, fault in (("window", "window", None), ("surface", "surface", None), ("taken", "surface", "smooth"))}
            for name, other in (("window-surface", "surface"), ("window-taken", "taken")):
                r = subprocess.run(["node", "--input-type=module", "-e", COMPARE, got["window"], got[other]], capture_output=True, text=True, timeout=60)
                print(f"MEASURE letters.{tag}.{name}: {r.stdout.strip()} {r.stderr[-300:]}", flush=True)
    check("letters.ran", True, "see the MEASURE lines")
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
