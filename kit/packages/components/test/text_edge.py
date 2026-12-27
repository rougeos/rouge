#!/usr/bin/env python3
"""Where one line of text stands (T1363), read from pictures of test/app/textEdge.tsx: with nothing
around it that reads right to left, a name in Hebrew or Arabic begins at the left.

- `text-edge.<name>`, `....table.<name>`, `....list.<name>`: a Hebrew name, an Arabic one and one
  with numbers and Latin letters begin where the Latin name beside them does.
- `....end`, `....center`: text set to the end stands at the right, centered text in the middle.
- `....wrap`, `....lines`, `....field`: wrapped text, two lines and a field stand at the right, as
  they did.
- `....cut.<kind>`: a name cut with an ellipsis or a fade still loses its end: it is the same
  picture as one with another end, and not the same as one with another start. Cut with an ellipsis
  (at the end or in the middle) it begins at the left.
- `....press`: a selectable name is selected where it is drawn: dragged over, copied and pasted,
  it is the whole of its own characters.
Linux, in the headless session (tests/lib/session.sh), at the session's scale.
Pictures: tests/results/text-edge/.
  python3 text_edge.py"""
import json, os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App, find, pointer, window_rect  # noqa: E402
from checks import check, failures  # noqa: E402
from driving import click, key  # noqa: E402
from truncate_middle import differing  # noqa: E402
import caret as C  # noqa: E402

SHOTS = os.path.join(KIT, "tests", "results", "text-edge")
NAMES = ("hebrew", "arabic", "mixed")
MIXED = "דוח 2026 (ב).pdf"
# A field's own border and ground, left out of what is read from its picture, in points.
FIELD_EDGE = 12


def picture(a, id):
    p = os.path.join(SHOTS, f"{id}.png")
    a.inspect.call("snapshot", path=p, id=id)
    return C.read_png(p)


def ink(pic, edge=0):
    """(room left of the ink, room right of it) in pixels, `edge` left out at each side; None for a
    picture with no ink."""
    w, h, rows = pic
    inside = range(edge, w - edge)
    ys = range(edge // 2, h - edge // 2)
    # The box's own ground: its corner, or a field's inside its border, left of any text.
    ground = rows[h // 2][edge] if edge else rows[0][0]
    xs = [x for x in inside if any(max(abs(rows[y][x][i] - ground[i]) for i in range(3)) > 60 for y in ys)]
    return (xs[0] - edge, w - edge - 1 - xs[-1]) if xs else None


def pasted(a):
    lines = [line for line in open(a.err_path) if "te-into: " in line]
    return json.loads(lines[-1].split("te-into: ", 1)[1]) if lines else None


def press(a, scale):
    """Drags over where the selectable name is drawn, from its ink's one end to its other."""
    box = find(a.tree(), "te-read")["bounds"]
    room = ink(picture(a, "te-read"))
    o = window_rect(a.p.pid)
    y = int(o["y"] + box[1] + box[3] / 2)
    from_x, to_x = o["x"] + box[0] + room[0] / scale - 2, o["x"] + box[0] + box[2] - room[1] / scale + 2
    pointer("move", int(from_x), y)
    pointer("down")
    for i in range(1, 9):
        pointer("move", int(from_x + (to_x - from_x) * i / 8), y)
    pointer("up")
    key("ctrl+c")
    click(a, "te-into")
    key("ctrl+v")
    end = time.time() + 5
    while pasted(a) is None and time.time() < end:
        time.sleep(0.05)
    check("text-edge.press", pasted(a) == MIXED, {"pasted": ascii(pasted(a)), "ink's room": room})


def main():
    os.makedirs(SHOTS, exist_ok=True)
    a = App(bundle=os.path.join(HERE, "app", "dist", "textEdge.mjs"), size="1000x760")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.3)
        scale = picture(a, "te-latin")[0] / 300
        near = 3 * scale
        for what, id in (("", "te-{}"), ("table.", "te-table-{}-name"), ("list.", "te-list-{}")):
            latin = ink(picture(a, id.format("latin")))
            for name in NAMES:
                got = ink(picture(a, id.format(name)))
                check(f"text-edge.{what}{name}", latin and got and abs(got[0] - latin[0]) <= near and got[1] > 50 * scale,
                      {"left, right": got, "latin's": latin})
        end = ink(picture(a, "te-end"))
        check("text-edge.end", end and end[1] <= near and end[0] > 150 * scale, end)
        center = ink(picture(a, "te-center"))
        check("text-edge.center", center and abs(center[0] - center[1]) <= near, center)
        for id in ("wrap", "lines", "field"):
            got = ink(picture(a, f"te-{id}"), int(FIELD_EDGE * scale) if id == "field" else 0)
            check(f"text-edge.{id}", got and got[0] > 150 * scale and got[1] <= near + (8 * scale if id == "field" else 0), got)
        for kind in ("end", "fade"):
            one, other_end, other_start = (picture(a, f"te-cut-{kind}-{x}") for x in ("one", "end", "start"))
            seen = {"other end": differing(one, other_end), "other start": differing(one, other_start)}
            # A cut line stands by its width, which the other end changes by a fraction of a pixel:
            # a few pixels of its edges' smoothing, against hundreds for another start.
            check(f"text-edge.cut.{kind}", seen["other end"] * 10 < seen["other start"], seen)
        for id in ("te-cut-end-one", "te-cut-middle"):
            got = ink(picture(a, id))
            check(f"text-edge.cut.begins.{id}", got and got[0] <= near, got)
        press(a, scale)
        a.inspect.snapshot(os.path.join(SHOTS, "window.png"))
    finally:
        a.stop()
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
