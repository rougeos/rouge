#!/usr/bin/env python3
"""A dialog in a window too low for it (T860; design/components.md, section 13), in
test/app/dialogHeight.tsx, a window of 680 by 360: the title and the buttons stay in view, and what is
between them scrolls.

- `.fits.*`: a dialog with room has the design's gaps to the point (20 above the title, 10 to the
  description, 12 to the body, 20 to the buttons and below them), is centred, and scrolls nothing.
- `.NAME.in-window`: with six choices, nine, and nine in long German words, the panel keeps 16 points
  above and below, and the title and both buttons keep their places in it. Judged only where the
  content is taller than its room, or it would prove nothing.
- `.NAME.keys`: real keys. Down through every choice, Tab over the checkbox and both buttons and
  round to the choices again, Shift+Tab all the way back, then Up through every choice: each has the
  focus in its turn and is wholly in view. Which choice Tab enters at is not judged here.
- `.behind`: Page Down with the focus on a dialog's button never moves the list behind the dialog,
  whether the dialog scrolls, fits, or is a title alone.
- `.text.keys`: a dialog that is only a long text, the focus on Cancel: Down goes a line, Page Down a
  page, End to the end, and Up, Page Up and Home back; Space presses the button.
- `.opens-on.field`: a field that asks for the focus, below a long description, is in view as the
  dialog opens.
- `.opens-on.first-line`: with a checkbox there and nothing that asks, the dialog opens at its first line
  and the scrolling part has the focus: Space scrolls, Tab brings the checkbox into view with the
  focus, unchecked still, and Return presses the default button.
- `.opens-on.own-text`: the same where the long text is the app's own, among the dialog's children.
- `.opens-on.choice`: with the last of nine choices chosen, out of view, the dialog opens at its first
  line in the same way, and Tab brings that choice into view with the focus, still the one chosen
  (T915). With the third chosen, which is in view, the focus is on it from the opening.
- `.fade.*`: a red block that does not fit fades at the end where there is more, and not at the end
  it rests at; one that fits is red to both its edges.
- `.bar`: the scroll bar shows at the panel's edge once the wheel has moved the content.

Linux, in the headless session: python3 dialog_height.py. Exit status: the number of failures."""
import os, sys, time

from PIL import Image, ImageChops

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App, RUN, centre, find, pointer, window_rect  # noqa: E402
from checks import check, failures  # noqa: E402
from driving import key, wait_for  # noqa: E402
from reading import focused  # noqa: E402

EDGE = 1  # the panel's hairline edge: a pixel, which in this session is a point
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
    """The bounds of the dialog's parts, as they are now: the window's by "window", and those of the
    texts that have no id by "title" and "description" (the first in the middle, when it has one)."""
    tree = a.tree()
    drawn = a.inspect.call("drawn", ids=["dialog", "dialog-middle", "dialog-cancel", "dialog-confirm", "first", "last"])
    out = {id: d["bounds"] for id, d in drawn.items() if d}
    out["window"] = tree["bounds"]
    panel = find(tree, "dialog")
    out["title"] = next(c["bounds"] for c in panel["children"] if c.get("label") == panel["label"])
    texts = [c for c in (find(tree, "dialog-middle") or {}).get("children", []) if c.get("role") == "text"]
    if texts:
        out["description"] = texts[0]["bounds"]
    return out


def in_view(a, id):
    """Whether the element is wholly in view: in the middle's box if it is in the middle, else in
    the panel's; and in the window."""
    tree = a.tree()
    area = "dialog-middle" if find(find(tree, "dialog-middle"), id) else "dialog"
    b, room, window = find(tree, id)["bounds"], find(tree, area)["bounds"], tree["bounds"]
    top, bottom = max(room[1], window[1]), min(end(room), end(window))
    return b[1] >= top - NEAR and end(b) <= bottom + NEAR, [round(b[1] - top, 1), round(bottom - end(b), 1)]


def framed(p):
    """The title and the buttons at their places in a panel that is inside the window."""
    panel = p["dialog"]
    gaps = {"above": panel[1] - p["window"][1], "below": end(p["window"]) - end(panel), "title": p["title"][1] - panel[1],
            "cancel": end(panel) - end(p["dialog-cancel"]), "confirm": end(panel) - end(p["dialog-confirm"])}
    ok = (gaps["above"] >= ROOM - NEAR and gaps["below"] >= ROOM - NEAR and near(gaps["above"], gaps["below"])
          and near(gaps["title"], EDGE + 20) and near(gaps["cancel"], 20 + EDGE) and near(gaps["confirm"], 20 + EDGE)
          and near(p["dialog-cancel"][3], 28) and near(p["dialog-confirm"][3], 28))
    return ok, {k: round(v, 2) for k, v in gaps.items()}


def fits(a):
    p = opened(a, "bare")
    ok, seen = framed(p)
    gap = p["dialog-cancel"][1] - end(p["title"])
    check("dialog-height.fits.bare", ok and near(gap, 20) and "dialog-middle" not in p, {**seen, "title_to_buttons": gap})
    p = opened(a, "short")
    ok, seen = framed(p)
    gaps = [p["description"][1] - end(p["title"]), p["first"][1] - end(p["description"]), p["dialog-cancel"][1] - end(p["last"])]
    check("dialog-height.fits.short", ok and all(near(g, want) for g, want in zip(gaps, (10, 12, 20))), {**seen, "title_description_body_buttons": gaps})
    x, y = centre(a, "last")
    pointer("move", int(x), int(y))
    pointer("scroll", 120)
    time.sleep(0.4)
    check("dialog-height.fits.still", near(places(a)["first"][1], p["first"][1]), [p["first"][1], places(a)["first"][1]])


def low(a, kind):
    p = opened(a, kind)
    ok, seen = framed(p)
    hidden = end(p["last"]) - end(p.get("dialog-middle", p["window"]))
    check(f"dialog-height.{kind}.in-window", ok and hidden > 10, {**seen, "below_the_fold": round(hidden, 1)})

    choices = [f"app-{i}" for i in range(CHOICES[kind])]
    wrong = []

    def press(name, wants):
        """Presses the key; the one element that has the focus after it, which is one of `wants`."""
        key(name)
        got = focused(a)
        seen, room = in_view(a, got[0]) if len(got) == 1 else (False, None)
        if not seen or got[0] not in wants:
            wrong.append([name, wants if len(wants) < 3 else "a choice", got, room])
        return got[0] if got else ""

    if focused(a) != ["app-0"] or not in_view(a, "app-0")[0]:
        wrong.append(["at opening", focused(a)])
    for id in choices[1:]:
        press("Down", [id])
    for name, order in (("Tab", ("last", "dialog-cancel", "dialog-confirm")), ("shift+Tab", ("dialog-confirm", "dialog-cancel", "last"))):
        for id in order:
            press(name, [id])
        entered = press(name, choices)
    at = choices.index(entered) if entered in choices else 0
    for i in range(1, len(choices) + 1):
        press("Up", [choices[(at - i) % len(choices)]])
    check(f"dialog-height.{kind}.keys", not wrong, {"wrong": wrong})


def cancel_focused(a, kind):
    """The dialog opened, with the focus on Cancel: where it is at opening, or by Tab."""
    opened(a, kind)
    for _ in range(4):
        if focused(a) == ["dialog-cancel"]:
            break
        key("Tab")
    return focused(a) == ["dialog-cancel"]


def scrolled(a):
    """How far the middle's content is above the middle's top."""
    n = find(a.tree(), "dialog-middle")
    return n["bounds"][1] - n["children"][0]["bounds"][1]


def scrolled_behind(a):
    """The same of the list behind the dialog, as drawn: while a dialog is open the tree leaves out
    what is behind it."""
    d = a.inspect.call("drawn", ids=["behind", "behind-content"])
    return d["behind"]["bounds"][1] - d["behind-content"]["bounds"][1]


def behind(a):
    o = window_rect(a.p.pid)
    pointer("move", int(o["x"] + o["width"] - 5), int(o["y"] + 5))
    # With no dialog the key moves it, or the rest would prove nothing.
    key("Page_Down")
    time.sleep(0.2)
    alone = scrolled_behind(a)
    key("Home")
    time.sleep(0.2)
    seen = {}
    for kind in ("text", "short", "bare"):
        on_cancel, was = cancel_focused(a, kind), scrolled_behind(a)
        key("Page_Down")
        time.sleep(0.2)
        seen[kind] = [on_cancel, round(scrolled_behind(a) - was, 1)]
    check("dialog-height.behind", alone > 50 and all(on and near(moved, 0) for on, moved in seen.values()), {"with_no_dialog": round(alone, 1), "on_cancel_and_moved": seen})


def text_keys(a):
    p = opened(a, "text")
    page, start = p["dialog-middle"][3] * 0.9, scrolled(a)
    most = p["description"][3] + 10 + 20 - p["dialog-middle"][3]
    at_open, wrong, want = focused(a), [], 0
    for name, by in (("Down", 40), ("Page_Down", page), ("Up", -40), ("Page_Up", -page), ("End", most), ("Page_Down", page), ("Home", -most), ("Up", -40)):
        want = min(max(want + by, 0), most)
        key(name)
        now = scrolled(a) - start
        if abs(now - want) > 1:
            wrong.append([name, round(want, 1), round(now, 1)])
    key("space")
    wait_for(lambda: not find(a.tree(), "dialog"))
    closed = not find(a.tree(), "dialog")
    check("dialog-height.text.keys", at_open == ["dialog-cancel"] and most > 60 and not wrong and closed,
          {"focus_at_opening": at_open, "room": round(most, 1), "wrong": wrong, "space_closed_it": closed})


def at_open(a):
    opened(a, "field")
    wait_for(lambda: focused(a) == ["first"])
    seen, room = in_view(a, "first")
    check("dialog-height.opens-on.field", focused(a) == ["first"] and seen, {"focused": focused(a), "room": room})

    p = opened(a, "agree")
    wait_for(lambda: focused(a) == ["dialog-middle"])
    at, first_line = focused(a), p["description"][1] - end(p["title"])
    key("space")
    time.sleep(0.2)
    paged = p["description"][1] - places(a)["description"][1]
    key("Tab")
    then, (seen, room) = focused(a), in_view(a, "first")
    unchecked = "checked" not in (find(a.tree(), "first").get("states") or [])
    key("Return")
    wait_for(lambda: not find(a.tree(), "dialog"))
    closed = not find(a.tree(), "dialog")
    check("dialog-height.opens-on.first-line", at == ["dialog-middle"] and near(first_line, 10) and paged > 20 and then == ["first"] and seen and unchecked and closed,
          {"focused": at, "title_to_text": round(first_line, 1), "space_scrolled": round(paged, 1), "after_tab": then, "room": room, "unchecked": unchecked, "return_closed_it": closed})


def at_open_on_choice(a):
    opened(a, "ownText")
    wait_for(lambda: focused(a) == ["dialog-middle"])
    at = focused(a)
    key("Tab")
    then, (seen, room) = focused(a), in_view(a, "first")
    check("dialog-height.opens-on.own-text", at == ["dialog-middle"] and then == ["first"] and seen, {"focused": at, "after_tab": then, "room": room})

    chosen = lambda: [f"app-{i}" for i in range(9) if "checked" in (find(a.tree(), f"app-{i}").get("states") or [])]
    p = opened(a, "chosen")
    wait_for(lambda: focused(a) == ["dialog-middle"])
    at, first_line = focused(a), p["description"][1] - end(p["title"])
    key("Tab")
    then, (seen, room), still = focused(a), in_view(a, "app-8"), chosen()
    opened(a, "chosenNear")
    wait_for(lambda: focused(a) == ["app-2"])
    near_at, (near_seen, _) = focused(a), in_view(a, "app-2")
    check("dialog-height.opens-on.choice", at == ["dialog-middle"] and near(first_line, 10) and then == still == ["app-8"] and seen
          and near_at == chosen() == ["app-2"] and near_seen,
          {"focused": at, "title_to_text": round(first_line, 1), "after_tab": then, "room": room, "chosen": still, "with_the_third_chosen": near_at})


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
    changed = sum(ImageChops.difference(before, after).convert("L").histogram()[20:])
    moved = p["first"][1] - places(a)["first"][1]
    check("dialog-height.bar", moved > 20 and changed > 100 * scale, {"moved": round(moved, 1), "changed_pixels": changed})

    for _ in range(12):
        pointer("scroll", 120)
    time.sleep(0.6)
    at, *_ = drawn(a)
    check("dialog-height.fade.at-the-end", redness(at(1.5)) < 60 and is_red(at(h / 2)) and is_red(at(h - 21)),
          {"first": at(1.5), "middle": at(h / 2), "last": at(h - 21)})


def main():
    a = App(bundle=os.path.join(HERE, "app", "dist", "dialogHeight.mjs"), size="680x360")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        a.inspect.call("appearance", dark=False)
        behind(a)
        fits(a)
        for kind in CHOICES:
            low(a, kind)
        at_open(a)
        at_open_on_choice(a)
        text_keys(a)
        pictures(a)
    finally:
        a.stop()
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
