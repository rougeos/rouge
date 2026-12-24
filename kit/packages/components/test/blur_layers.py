#!/usr/bin/env python3
"""A blurred panel stays blurred inside a group that fades, tilts or stretches (T1123, T182). The GPU
painter draws such a group on its own first, then lays it down, and the panel's blur saw only what
the group itself had drawn: what is behind the window showed through sharp, for as long as the
window moved. The software painter still draws it so, so this asks for the GPU one (a software one
here: lavapipe).

The page (test/app/blurLayers.tsx) has each case three times over the same stripes: without the
group, with it at rest, and held part way. A group at half opacity is the mean of the first two, by
what an opacity means, at every pixel. A tilted or a stretched one has no such picture beside it: in
the middle of the panel, the stripes must be as faint as they are at rest.

- `blur-layers.painter`: the window is drawn by the GPU painter.
- `blur-layers.fade`: at half opacity, every pixel is halfway between without and at rest.
- `blur-layers.within`: a fading group in a fading group (a quarter in all).
- `blur-layers.over`: a fading panel over another fading panel, which it blurs as it stands.
- `blur-layers.tilt`, `blur-layers.stretch`: the stripes in the middle of the panel.
Each but the first in light and in dark (`.light`, `.dark`).
Linux, in the headless session (tests/lib/session.sh).
  python3 blur_layers.py"""
import os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import App, screenshot  # noqa: E402
from checks import check, failures  # noqa: E402

SHOTS = os.path.join(KIT, "tests", "results", "blur-layers")
# Of 255. Each of the pictures compared is rounded to 8 bits, and the blur's own steps are too.
NEAR = 4


def cells(app, image):
    """The page's cells by name, each cut out of the picture of the window."""
    def walk(node):
        if (node.get("id") or "").startswith("bl-"):
            yield node["id"][3:], node["bounds"]
        for child in node.get("children", []):
            yield from walk(child)
    out = {}
    for name, bounds in walk(app.inspect.call("tree")):
        x, y, w, h = (round(v) for v in bounds)
        out[name] = image.crop((x, y, x + w, y + h))
    return out


def between(without, rest, held, share):
    """How far the worst pixel of `held` is from `share` of `rest` over `without`, and how many are too far."""
    off = [max(abs(h - (a + (b - a) * share)) for a, b, h in zip(*px))
           for px in zip(without.getdata(), rest.getdata(), held.getdata())]
    return {"worst": round(max(off), 1), "pixels off": sum(o > NEAR for o in off), "of": len(off)}


def stripes(cell):
    """How strong the stripes are in the middle of the cell, where the panel is in every case."""
    w, h = cell.size
    grey = cell.convert("L").crop((w // 2 - 20, h // 2 - 10, w // 2 + 20, h // 2 + 10))
    rows = [sum(grey.crop((0, y, grey.width, y + 1)).getdata()) / grey.width for y in range(grey.height)]
    return round(max(rows) - min(rows), 1)


def main():
    from PIL import Image
    os.makedirs(SHOTS, exist_ok=True)
    a = App(painter="gpu", n=78, size="640x680", bundle=os.path.join(HERE, "app", "dist", "blurLayers.mjs"))
    try:
        a.wait_first_frame(60)
        a.wait_sockets()
        looks = {}
        for look in ("light", "dark"):
            a.inspect.call("appearance", dark=look == "dark")
            a.inspect.idle(5)
            picture = os.path.join(SHOTS, f"{look}.png")
            screenshot(a, picture)
            looks[look] = cells(a, Image.open(picture).convert("RGB"))
        on = (a.inspect.call("window").get("drawnOn") or {}).get("on")
    finally:
        a.stop()
    check("blur-layers.painter", on in ("gpu", "gpu-software"), {"drawn on": on})
    for look, found in looks.items():
        for name, share in (("fade", 0.5), ("within", 0.25), ("over", 0.5)):
            seen = between(found[f"{name}-without"], found[f"{name}-rest"], found[f"{name}-held"], share)
            check(f"blur-layers.{name}.{look}", seen["pixels off"] == 0, seen)
        for name in ("tilt", "stretch"):
            seen = {k: stripes(found[f"{name}-{k}"]) for k in ("without", "rest", "held")}
            check(f"blur-layers.{name}.{look}", seen["without"] > 60 and seen["held"] <= seen["rest"] + NEAR, seen)
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
