#!/usr/bin/env python3
"""A dialog in a window too low for it (T860; design/components.md, section 13), in
test/app/dialogHeight.tsx, a window of 680 by 360: the title and the buttons stay in view, and what is
between them scrolls.

- `.fits.*`: a dialog with room has the design's gaps to the point (14 above the title, 8 to the
  description, 12 to the body, 16 to the buttons and below them), is centred, and scrolls nothing.
- `.NAME.in-window`: with six choices, nine, and nine in long German words, the panel keeps 16 points
  above and below, and the title and both buttons keep their places in it. Judged only where the
  content is taller than its room, or it would prove nothing.
- `.NAME.keys`: real keys. Down through every choice, Tab over the checkbox and both buttons and
  round to the choice again, then Shift+Tab all the way back: each has the focus in its turn and is
  wholly in view.
- `.field-at-open`: a field that asks for the focus, below a long description, is in view.
- `.fade.*`: a red block that does not fit fades at the end where there is more, and not at the end
  it rests at; one that fits is red to both its edges.
- `.bar`: the scroll bar shows at the panel's edge once the wheel has moved the content.

Linux, in the headless session: python3 dialog_height.py. Exit status: the number of failures."""
import os, sys, time

from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App, RUN, centre, find, pointer  # noqa: E402
from behaviour import check, failures, focused, key, wait_for  # noqa: E402

ROOM = 16  # what the panel leaves of the window above and below
NEAR = 0.6  # a place the display's pixels may round
RED = (224, 32, 32)
CHOICES = {"six": 6, "nine": 9, "german": 9}


def near(a, b):
    return abs(a - b) <= NEAR


def end(b):
    return b[1] + b[3]


def opened(a, kind):
    if find(a.tree(), "dialog"):
        a.action("dialog-cancel")
        wait_for(lambda: not find(a.tree(), "dialog"))
    a.action(f"open-{kind}")
    wait_for(lambda: find(a.tree(), "dialog"))
    a.inspect.idle(5)
    return places(a)


def places(a):
    """The bounds of the dialog's parts, as they are now: the window's by "window", the title's and
    the description's (which have no id) by "title" and "description"."""
    tree = a.tree()
    out = {"window": tree["bounds"]}
    for id in ("dialog", "dialog-middle", "dialog-cancel", "dialog-confirm", "first", "last"):
        n = find(tree, id)
        if n:
            out[id] = n["bounds"]
    panel = find(tree, "dialog")
    out["title"] = next(c["bounds"] for c in panel["children"] if c.get("label") == panel["label"])
    texts = [c for c in (find(tree, "dialog-middle") or {}).get("children", []) if c.get("label") and not c.get("id")]
    if texts:
        out["description"] = texts[0]["bounds"]
    return out


def in_view(a, id):
    """Whether the element is wholly in view: in the middle's box if it is in the middle, else in
    the panel's."""
    tree = a.tree()
    area = "dialog-middle" if find(find(tree, "dialog-middle"), id) else "dialog"
    b, room = find(tree, id)["bounds"], find(tree, area)["bounds"]
    return b[1] >= room[1] - NEAR and end(b) <= end(room) + NEAR, [round(b[1] - room[1], 1), round(end(room) - end(b), 1)]


def framed(p):
    """The title and the buttons at their places in a panel that is inside the window."""
    panel = p["dialog"]
    gaps = {"above": panel[1] - p["window"][1], "below": end(p["window"]) - end(panel), "title": p["title"][1] - panel[1],
            "cancel": end(panel) - end(p["dialog-cancel"]), "confirm": end(panel) - end(p["dialog-confirm"])}
    ok = (gaps["above"] >= ROOM - NEAR and gaps["below"] >= ROOM - NEAR and near(gaps["above"], gaps["below"])
          and near(gaps["title"], 14) and near(gaps["cancel"], 16) and near(gaps["confirm"], 16)
          and near(p["dialog-cancel"][3], 28) and near(p["dialog-confirm"][3], 28))
    return ok, {k: round(v, 2) for k, v in gaps.items()}


def fits(a):
    p = opened(a, "bare")
    ok, seen = framed(p)
    gap = p["dialog-cancel"][1] - end(p["title"])
    check("dialog-height.fits.bare", ok and near(gap, 16) and "dialog-middle" not in p, {**seen, "title_to_buttons": gap})
    p = opened(a, "short")
    ok, seen = framed(p)
    gaps = [p["description"][1] - end(p["title"]), p["first"][1] - end(p["description"]), p["dialog-cancel"][1] - end(p["last"])]
    check("dialog-height.fits.short", ok and all(near(g, want) for g, want in zip(gaps, (8, 12, 16))), {**seen, "title_description_body_buttons": gaps})
    x, y = centre(a, "last")
    pointer("move", int(x), int(y))
    pointer("scroll", 120)
    time.sleep(0.4)
    check("dialog-height.fits.still", near(places(a)["first"][1], p["first"][1]), [p["first"][1], places(a)["first"][1]])


def low(a, kind):
    p = opened(a, kind)
    ok, seen = framed(p)
    hidden = end(p["last"]) - end(p["dialog-middle"])
    check(f"dialog-height.{kind}.in-window", ok and hidden > 20, {**seen, "below_the_fold": round(hidden, 1)})

    n = CHOICES[kind]
    choices = [f"app-{i}" for i in range(n)]
    start = focused(a)
    # The keys, and what has the focus after each.
    steps = [("Down", id) for id in choices[1:]]
    steps += [("Tab", id) for id in ("last", "dialog-cancel", "dialog-confirm", choices[-1])]
    steps += [("shift+Tab", id) for id in ("dialog-confirm", "dialog-cancel", "last", choices[-1])]
    steps += [("Up", id) for id in reversed(choices[:-1])]
    wrong = [] if start == ["app-0"] and in_view(a, "app-0")[0] else [["at opening", start]]
    for name, want in steps:
        key(name)
        got = focused(a)
        seen, room = in_view(a, want)
        if got != [want] or not seen:
            wrong.append([name, want, got, room])
    check(f"dialog-height.{kind}.keys", not wrong, {"steps": len(steps), "wrong": wrong})


def field(a):
    opened(a, "field")
    wait_for(lambda: focused(a) == ["first"])
    seen, room = in_view(a, "first")
    check("dialog-height.field-at-open", focused(a) == ["first"] and seen, {"focused": focused(a), "room": room})


def picture(a):
    path = os.path.join(RUN, "dialog-height.png")
    a.inspect.snapshot(path)
    return Image.open(path).convert("RGB")


def drawn(a):
    """The block's column of pixels, by points from the middle's top, and the middle's height; the
    picture; the panel's bounds."""
    p, im = places(a), picture(a)
    scale = im.width / p["window"][2]
    m = p["dialog-middle"]
    x = int((m[0] + m[2] / 2) * scale)
    at = lambda y: im.getpixel((x, int((m[1] + y) * scale)))
    return at, m, im, scale, p


def is_red(c):
    return all(abs(a - b) <= 3 for a, b in zip(c, RED))


def redness(c):
    return c[0] - (c[1] + c[2]) / 2


def pictures(a):
    opened(a, "blockFits")
    at, m, *_ = drawn(a)
    check("dialog-height.fade.none-when-it-fits", is_red(at(12.5)) and is_red(at(51)), [at(12.5), at(51)])

    opened(a, "block")
    at, m, im, scale, p = drawn(a)
    h = m[3]
    check("dialog-height.fade.at-the-start", is_red(at(12.5)) and is_red(at(h / 2)) and redness(at(h - 1.5)) < 60,
          {"first": at(12.5), "middle": at(h / 2), "last": at(h - 1.5)})
    x, y = centre(a, "dialog-middle")
    pointer("move", int(x), int(y))

    # The bar's strip, between the content and the panel's edge, before and after the wheel.
    def strip(im):
        right = (m[0] + m[2]) * scale
        box = [int(v) for v in (right - 12 * scale, m[1] * scale, right - 1 * scale, end(m) * scale)]
        return im.crop(box)
    before = strip(im)
    pointer("scroll", 60)
    time.sleep(0.25)
    after = strip(picture(a))
    changed = sum(1 for u, v in zip(before.getdata(), after.getdata()) if sum(abs(i - j) for i, j in zip(u, v)) > 60)
    moved = p["first"][1] - places(a)["first"][1]
    check("dialog-height.bar", moved > 20 and changed > 100 * scale, {"moved": round(moved, 1), "changed_pixels": changed})

    for _ in range(12):
        pointer("scroll", 120)
    time.sleep(0.6)
    at, *_ = drawn(a)
    check("dialog-height.fade.at-the-end", redness(at(1.5)) < 60 and is_red(at(h / 2)) and is_red(at(h - 17)),
          {"first": at(1.5), "middle": at(h / 2), "last": at(h - 17)})


def main():
    a = App(bundle=os.path.join(HERE, "app", "dist", "dialogHeight.mjs"), size="680x360")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        a.inspect.call("appearance", dark=False)
        fits(a)
        for kind in CHOICES:
            low(a, kind)
        field(a)
        pictures(a)
    finally:
        a.stop()
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
