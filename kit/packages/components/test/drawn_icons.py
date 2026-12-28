#!/usr/bin/env python3
"""Icons drawn in colors in the rows of a table and a list and in the tiles of the icon grid (T2386;
src/useDrawnIcons.ts, src/drawnIconPicture.tsx), in test/app/drawnIcons.tsx, at the scales 1, 1.5
and 2 of one display, changed under the app.

Each drawing is held to a picture of the same SVG that the renderer drew by itself, on the same
ground (the app's page `refs`): no corner of a thumbnail, no hairline, its place and its edges.

- `...table`, `...list`: at 16 pt, the ordinary drawing in a row and on a gray selection (without the
  focus, and in a window that is not active), its pale one on the accent, and never one over the other;
- `...grid`: at 48, 64 and 96, in tiles that are not a whole number of points wide (the picture is
  still on whole pixels), and on the shape behind a selected one;
- `...thumbnail`, `...no-other`: a row and a tile with a picture show that, and no drawing beside it; nor
  has a row with a sign one;
- `...held`: each drawing's pixels are held once however many show it, and those of the scale before
  are gone;
- `drawn-icons.refused`: a text larger than any drawing of ours is not drawn.

Linux, in the shard's sway session:

    python3 packages/components/test/drawn_icons.py     # after building test/app/drawnIcons.tsx
"""
import json, math, os, subprocess, sys

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from caret import read_png  # noqa: E402
from checks import check, failures  # noqa: E402
from driving import wait_for  # noqa: E402
from kitapp import App  # noqa: E402
from reading import out  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "drawnIcons.mjs")
SHOTS = os.path.join(KIT, "tests", "results", "drawn-icons")
# Each picture of the controls', and the reference it must look like.
ROWS = {
    "table-rest-drawing": "documents-16-plain", "table-pdf-drawing": "pdf-16-plain", "table-on-drawing-on-accent": "documents-16-accent",
    "table-gray-on-drawing": "documents-16-gray", "table-away-on-drawing": "documents-16-away",
    "list-rest-drawing": "documents-16-plain", "list-pdf-drawing": "pdf-16-plain", "list-on-drawing-on-accent": "documents-16-accent",
    "list-away-on-drawing": "documents-16-away",
}
TILES = {f"grid-{size}-{item}-drawing": f"{icon}-{size}-{ground}" for size in (48, 64, 96)
         for item, icon, ground in (("rest", "documents", "plain"), ("on", "projects", "tile"), ("pdf", "pdf", "plain")) if (size, item) != (64, "pdf")}
# How far below an item's icon its name begins, in points: a selected one's shape covers the end of the
# drawing's shadow there.
NAME_GAP = 6
# What must not be there: a drawing under a thumbnail, one for a sign, a pale one on gray.
ABSENT = ["table-thumb-drawing", "grid-48-thumb-drawing", "grid-96-thumb-drawing", "table-sign-drawing", "list-sign-drawing", "table-gray-on-drawing-on-accent"]
THUMBNAILS = {"table-thumb-picture": 16, "grid-48-thumb-picture": 48, "grid-96-thumb-picture": 96}
# The drawings in view, one for each size and look, and the thumbnail.
HELD = 3 + 3 + 3 + 3 + 1


def swaymsg(*args):
    p = subprocess.run(["swaymsg", *args], capture_output=True, text=True, timeout=5)
    if p.returncode != 0:
        raise RuntimeError(f"swaymsg {' '.join(args)}: {(p.stdout + p.stderr).strip()[:300]}")
    return p.stdout


def boxes(a, ids):
    return {id: d["bounds"] for id, d in a.inspect.call("drawn", ids=list(ids)).items() if d}


class Page:
    """What the window shows, in the display's pixels."""

    def __init__(self, a, name, scale):
        path = os.path.join(SHOTS, f"{scale}-{name}.png")
        a.inspect.call("snapshot", path=path)
        self.rows, self.scale = read_png(path)[2], float(scale)

    def at(self, box):
        """The rows of a box of points, from the pixel nearest to its corner."""
        x, y = (math.floor(v * self.scale + 0.5) for v in box[:2])
        w, h = (round(v * self.scale) for v in box[2:])
        return [row[x:x + w] for row in self.rows[y:y + h]]


def differing(p, q):
    """How many pixels of two pictures differ by more than 6 levels, of how many, and the worst by how much."""
    if [len(p), len(p[0])] != [len(q), len(q[0])]:
        return {"sizes": [[len(p[0]), len(p)], [len(q[0]), len(q)]]}
    each = [max(abs(m - n) for m, n in zip(x, y)) for r, s in zip(p, q) for x, y in zip(r, s)]
    return {"pixels": sum(d > 6 for d in each), "of": len(each), "worst": max(each)}


def alike(d):
    """The same to a level or two of rounding (measured: 1 at the most)."""
    return d.get("worst", 255) <= 6


def show(a, page):
    if out(a, "page") != page:
        a.inspect.act("do-page")
    if not wait_for(lambda: out(a, "page") == page):
        raise RuntimeError(f"the page {page} is not shown")
    a.inspect.idle(5)


def held(a):
    return a.inspect.call("memory")["pixels"]["pictures"]


def judge(a, scale):
    tag = f"drawn-icons.{scale}"
    show(a, "refs")
    names = sorted({*ROWS.values(), *TILES.values()})
    if not wait_for(lambda: len(boxes(a, [f"ref-{n}-picture" for n in names])) == len(names), 40):
        raise RuntimeError(f"the references are not drawn: {boxes(a, [f'ref-{n}-picture' for n in names])}")
    page, places = Page(a, "refs", scale), boxes(a, [f"ref-{n}" for n in names])
    refs = {n: page.at(places[f"ref-{n}"]) for n in names}
    # The comparison tells the drawings apart that must not be mistaken for each other.
    apart = {f"{p}/{q}": differing(refs[p], refs[q]) for p, q in (("documents-16-plain", "documents-16-accent"), ("documents-16-gray", "documents-16-accent"), ("documents-48-plain", "pdf-48-plain"))}
    check(f"{tag}.told-apart", not any(alike(d) for d in apart.values()), apart)

    show(a, "controls")
    wanted = {**ROWS, **TILES}
    wait_for(lambda: len(boxes(a, wanted)) == len(wanted), 40)
    page, at = Page(a, "controls", scale), boxes(a, [*wanted, *ABSENT, *THUMBNAILS])

    def beside(id, name):
        if id not in at:
            return {"drawn": False}
        shown, ref = page.at(at[id]), refs[name]
        if name.endswith("-tile"):
            side, tile = at[id][3], int(name.split("-")[1])
            end = round(((side + tile) / 2 + NAME_GAP) * page.scale)
            shown, ref = shown[:end], ref[:end]
        return differing(shown, ref)

    for kind in ("table", "list", "grid"):
        seen = {id: beside(id, name) for id, name in wanted.items() if id.startswith(kind)}
        check(f"{tag}.{kind}", all(alike(d) for d in seen.values()), {id: d for id, d in seen.items() if not alike(d)} or f"{len(seen)} alike")
    check(f"{tag}.no-other", not [id for id in ABSENT if id in at], [id for id in ABSENT if id in at])
    check(f"{tag}.thumbnail", all(at.get(id, [])[2:] == [side, side] for id, side in THUMBNAILS.items()), {id: at.get(id) for id in THUMBNAILS})

    a.inspect.act("do-collect")
    check(f"{tag}.held", wait_for(lambda: held(a) == HELD, 30), {"held": held(a), "wanted": HELD})


def main():
    os.makedirs(SHOTS, exist_ok=True)
    output = json.loads(swaymsg("-t", "get_outputs", "-r"))[0]
    name, before = output["name"], output["scale"]
    try:
        swaymsg("output", name, "scale", "1")
        a = App(bundle=BUNDLE, size="900x500", painter="cpu", cwd=KIT)
        try:
            a.wait_first_frame(30)
            a.wait_sockets()
            check("drawn-icons.refused", "none of our own drawings" in (out(a, "refused") or ""), out(a, "refused"))
            for scale in ("1", "1.5", "2"):
                swaymsg("output", name, "scale", scale)
                a.inspect.idle(5)
                judge(a, scale)
        finally:
            a.stop()
    finally:
        swaymsg("output", name, "scale", str(before))
    print(f"{len(failures)} failures", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
