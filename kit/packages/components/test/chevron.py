"""The sidebar's chevron (src/sidebar.tsx): shown only while the pointer is over its row or while
the row is the keyboard's (the owner, 2026-12-16), toggling without selecting; the icons start
where the section titles do. Read from pictures of the sidebar as drawn (the chevron changes only
its opacity, so the tree alone cannot tell). Used by behaviour.py, in the desktop app."""
import os
import tempfile
import time

from PIL import Image

from kitapp import find, pointer, window_rect
import rings


def _ink(a, sb, target):
    """How many pixels of `target`'s box, in a picture of the sidebar `sb`, differ from the
    colour at the box's corner (the row's own fill): the chevron's ink."""
    s, t = find(a.tree(), sb), find(a.tree(), target)
    if not s or not t:
        return None
    p = os.path.join(tempfile.mkdtemp(), "sb.png")
    a.inspect.call("snapshot", path=p, id=sb)
    im = Image.open(p).convert("RGB")
    k = im.width / s["bounds"][2]
    x0, y0 = (t["bounds"][0] - s["bounds"][0]) * k, (t["bounds"][1] - s["bounds"][1]) * k
    x1, y1 = x0 + t["bounds"][2] * k, y0 + t["bounds"][3] * k
    px = im.load()
    bg = px[int(x0) + 1, int(y0) + 1]
    n = 0
    for y in range(int(y0) + 1, int(y1) - 1):
        for x in range(int(x0) + 1, int(x1) - 1):
            if sum(abs(c - d) for c, d in zip(px[x, y], bg)) > 60:
                n += 1
    return n


def move_to(a, id):
    o = window_rect(a.p.pid)
    t = find(a.tree(), id)
    b = t["bounds"]
    # Over the row's label, away from its buttons.
    pointer("move", int(o["x"] + b[0] + 40), int(o["y"] + b[1] + b[3] / 2))
    time.sleep(0.3)


def away(a):
    o = window_rect(a.p.pid)
    pointer("move", int(o["x"] + o["width"] - 20), int(o["y"] + o["height"] - 20))
    time.sleep(0.3)


def chevron_checks(a, check, out):
    states = lambda id: (find(a.tree(), id) or {}).get("states") or []
    chev = "sb-docs-disclosure"
    label = (find(a.tree(), chev) or {}).get("label")
    check("sidebar.chevron-name", label in ("Expand Documents", "Collapse Documents"), label)
    # Home selected by a click: the keyboard drives nothing, and Documents is not its row.
    move_to(a, "sb-home")
    pointer("click")
    away(a)
    rest = _ink(a, "sb", chev)
    move_to(a, "sb-docs")
    hover = _ink(a, "sb", chev)
    away(a)
    left = _ink(a, "sb", chev)
    check("sidebar.chevron-hidden-at-rest", rest == 0, rest)
    check("sidebar.chevron-shown-on-hover", (hover or 0) > 8, hover)
    check("sidebar.chevron-hidden-after-leave", left == 0, left)
    # The keyboard's row: select Documents with a click, then reach it again by the keys.
    sel = out(a, "sb")
    move_to(a, "sb-docs")
    pointer("click")
    away(a)
    rings.key("Up")
    rings.key("Down")
    time.sleep(0.3)
    focus = _ink(a, "sb", chev)
    check("sidebar.chevron-shown-on-keyboard-row", out(a, "sb") == "docs" and (focus or 0) > 8, [out(a, "sb"), focus])
    # Another row the keyboard is on: the chevron goes.
    rings.key("Up")
    time.sleep(0.3)
    other = _ink(a, "sb", chev)
    check("sidebar.chevron-hidden-off-keyboard-row", out(a, "sb") != "docs" and other == 0, [out(a, "sb"), other])
    # A press on the chevron toggles without selecting.
    before, opened = out(a, "sb"), "expanded" in states("sb-docs")
    move_to(a, "sb-docs")
    c = find(a.tree(), chev)["bounds"]
    o = window_rect(a.p.pid)
    pointer("move", int(o["x"] + c[0] + c[2] / 2), int(o["y"] + c[1] + c[3] / 2))
    pointer("click")
    time.sleep(0.3)
    check("sidebar.chevron-toggles-without-selecting", out(a, "sb") == before and ("expanded" in states("sb-docs")) != opened,
          [before, out(a, "sb"), opened, states("sb-docs")])
    pointer("click")
    time.sleep(0.3)
    away(a)
    # The icons start where the section titles' text does: the title's text is 6 pt inside its
    # element; the row's icon column is 3 pt inside the selection and centres a 16 pt icon in
    # 22 pt, so the icon starts 6 pt in from the row.
    head = next((n for n in rings._walk(find(a.tree(), "sb")) if n.get("role") == "heading" and n.get("label") == "Favorites"), None)
    row = find(a.tree(), "sb-home")
    hx, ix = head and head["bounds"][0] + 6, row and row["bounds"][0] + 6
    check("sidebar.icons-at-titles", head and row and abs(hx - ix) < 0.5, [hx, ix])
    del sel
