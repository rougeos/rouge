#!/usr/bin/env python3
"""A blurred panel stays blurred inside a group that fades, tilts or stretches (T1123, T182). The GPU
painter draws such a group on its own first, then lays it down, and the panel's blur saw only what
the group itself had drawn: what is behind a window showed through sharp for as long as the window
moved. The software painter still draws it so, so this asks for the GPU one (on Linux here a
software one: lavapipe).

The page (app/blurLayers.tsx) has each case three times over the same stripes: without the group,
with it at rest, and held part way. A group at half opacity is the mean of the first two, by what an
opacity means, at every pixel. A tilted or a stretched one has no such picture beside it: in the
middle of the panel, the stripes must be as faint as they are at rest.

- `blur-layers.painter`: the window is drawn by the GPU painter.
- `blur-layers.rest`: at rest the panel is blurred, without which the others say nothing. On macOS
  the system's Reduce Transparency turns every blur off: the workflow's job turns that off first.
- `blur-layers.fade`: at half opacity, every pixel is halfway between without and at rest.
- `blur-layers.within`: a fading group in a fading group (a quarter in all).
- `blur-layers.over`: a fading panel over another fading panel, which it blurs as it stands.
- `blur-layers.tilt`, `blur-layers.stretch`: the stripes in the middle of the panel.
Each but the first in light (`.light`), once a mark has appeared beside the panels, where only that
part of the window is drawn again (`.marked`), and in dark (`.dark`).

On Linux the pictures are the screen's, in the headless session (tests/lib/session.sh); on macOS,
in the workflow's macOS job, the backend's own. Exit status: the number of failures.
  python3 blur_layers.py"""
import os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import App, screenshot  # noqa: E402
from checks import check, failures  # noqa: E402
import png  # noqa: E402

SHOTS = os.path.join(KIT, "tests", "results", "blur-layers")
SIZE = (640, 700)
# Of 255. Each of the pictures compared is rounded to 8 bits, and the blur's own steps are too.
NEAR = 4


def cells(app, name):
    """The window's picture now, as the page's cells by name, each a list of rows."""
    path = os.path.join(SHOTS, f"{name}.png")
    if sys.platform == "darwin":
        app.inspect.snapshot(path)
    else:
        screenshot(app, path)
    width, _, rows = png.read(path)
    scale = width / SIZE[0]

    def walk(node):
        if (node.get("id") or "").startswith("bl-"):
            yield node["id"][3:], [round(v * scale) for v in node["bounds"]]
        for child in node.get("children") or []:
            yield from walk(child)
    return {id: [row[x:x + w] for row in rows[y:y + h]] for id, (x, y, w, h) in walk(app.inspect.tree())}


def between(without, rest, held, share):
    """How far the worst pixel of `held` is from `share` of `rest` over `without`, and how many are too far."""
    off = [max(abs(h - (a + (b - a) * share)) for a, b, h in zip(*px))
           for lines in zip(without, rest, held) for px in zip(*lines)]
    return {"worst": round(max(off), 1), "pixels off": sum(o > NEAR for o in off), "of": len(off)}


def stripes(cell):
    """How strong the stripes are in the middle of the cell, where the panel is in every case."""
    middle = lambda line, part: line[round(len(line) * (0.5 - part)):round(len(line) * (0.5 + part))]
    rows = [middle(row, 0.1) for row in middle(cell, 0.08)]
    light = [sum(sum(px) for px in row) / (3 * len(row)) for row in rows]
    return round(max(light) - min(light), 1)


def main():
    os.makedirs(SHOTS, exist_ok=True)
    a = App(painter="gpu", n=78, size=f"{SIZE[0]}x{SIZE[1]}", bundle=os.path.join(HERE, "app", "dist", "blurLayers.mjs"))
    pages = {}
    try:
        a.wait_first_frame(60)
        a.wait_sockets()
        a.inspect.call("appearance", dark=False)
        a.inspect.idle(5)
        pages["light"] = cells(a, "light")
        a.inspect.act("bl-mark")
        a.inspect.idle(5)
        pages["marked"] = cells(a, "marked")
        a.inspect.call("appearance", dark=True)
        a.inspect.idle(5)
        pages["dark"] = cells(a, "dark")
        on = (a.inspect.call("window").get("drawnOn") or {}).get("on")
    finally:
        a.stop()
    check("blur-layers.painter", on in ("gpu", "gpu-software"), {"drawn on": on})
    for page, found in pages.items():
        seen = {name: stripes(found[f"{name}-rest"]) for name in ("within", "over", "tilt", "stretch")}
        check(f"blur-layers.rest.{page}", max(seen.values()) <= NEAR, seen)
        for name, share in (("fade", 0.5), ("within", 0.25), ("over", 0.5)):
            seen = between(found[f"{name}-without"], found[f"{name}-rest"], found[f"{name}-held"], share)
            check(f"blur-layers.{name}.{page}", seen["pixels off"] == 0, seen)
        for name in ("tilt", "stretch"):
            seen = {k: stripes(found[f"{name}-{k}"]) for k in ("without", "rest", "held")}
            check(f"blur-layers.{name}.{page}", seen["without"] > 60 and seen["held"] <= seen["rest"] + NEAR, seen)
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
