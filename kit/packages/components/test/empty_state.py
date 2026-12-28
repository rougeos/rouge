#!/usr/bin/env python3
"""The library's empty state (emptyState.tsx, T951), in app/emptyState.tsx. Linux, in the headless
session.

- `empty.layout`: the icon, the title, the sentence and the button stand in the middle of the pane,
  12, 6 and 20 pt apart.
- `empty.ink`: in light and in dark the title and the sentence are drawn at 75 % and the icon at
  65 %, and a button's label inside keeps its own.
- `empty.narrow`: in a narrow pane with long words nothing passes its sides, and two buttons stay
  side by side.
- `empty.smallest`: with the longest texts (pseudo-long), in a table as high as Files' smallest
  window leaves it, both buttons are in view; Tab goes from the first to the second.
- `empty.low`: in a pane lower than its content the icon is not cut off at the top, and Tab brings
  each button into view.
- `empty.read`: assistive technology reads a status named by the title and described by the
  sentence, and both buttons by name.
- `empty.loading`: while the answer is not known there is no title, the spinner draws nothing for
  its first 300 ms, and the answer takes its place.

    python3 empty_state.py

Exit status: the number of failures."""
import os, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from description import linux_reader, until  # noqa: E402
from driving import key  # noqa: E402
from reading import focused, node  # noqa: E402
from kitapp import App, find, run_folder  # noqa: E402
import png  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "emptyState.mjs")
PARTS = ["es-icon", "es-title", "es-description", "es-actions"]


def settle(a):
    a.inspect.idle(5)
    time.sleep(0.3)


def started(pane, **env):
    a = App(bundle=BUNDLE, size="640x480", cwd=KIT, env={"PANE": pane, **env})
    a.wait_first_frame(30)
    a.wait_sockets()
    settle(a)
    return a


def box(a, id):
    """As drawn: a view with no role of its own is not in the tree."""
    return (a.inspect.drawn(id) or {}).get("bounds")


def inside(part, pane):
    x, y, w, h = part
    px, py, pw, ph = pane
    return x >= px - 0.5 and y >= py - 0.5 and x + w <= px + pw + 0.5 and y + h <= py + ph + 0.5


def strength(a, id, is_dark):
    """How strong the strongest pixel of `id` is against its background, as a share of the way to
    black, or to white in dark."""
    path = os.path.join(run_folder(), "empty-state.png")
    a.inspect.call("snapshot", path=path)
    width, _, rows = png.read(path)
    scale = width / a.tree()["bounds"][2]
    x, y, w, h = (round(v * scale) for v in box(a, id))
    ground = rows[y][x]
    end = 255 if is_dark else 0
    greens = [rows[j][i][1] for j in range(y, y + h) for i in range(x, x + w)]
    far = max(greens) if is_dark else min(greens)
    return round((far - ground[1]) / (end - ground[1]), 2)


def reading(is_on):
    """Whether apps started from now on keep a tree for assistive technology."""
    subprocess.run([os.path.join(KIT, "tests", "lib", "session.sh"), "assistive", "on" if is_on else "off"], check=is_on, capture_output=True, timeout=10)


def wide():
    a = started("wide")
    try:
        pane, boxes = box(a, "pane"), {p: box(a, p) for p in PARTS}
        middle = pane[0] + pane[2] / 2
        off = {p: round(b[0] + b[2] / 2 - middle, 2) for p, b in boxes.items()}
        gaps = [round(boxes[u][1] - boxes[t][1] - boxes[t][3], 2) for t, u in zip(PARTS, PARTS[1:])]
        above = boxes["es-icon"][1] - pane[1]
        below = pane[1] + pane[3] - boxes["es-actions"][1] - boxes["es-actions"][3]
        check("empty.layout", all(abs(v) <= 1 for v in off.values()) and gaps == [12, 6, 20] and abs(above - below) <= 1,
              {"off the middle": off, "gaps": gaps, "above": above, "below": below})

        seen = {}
        for is_dark in (False, True):
            a.inspect.call("appearance", dark=is_dark)
            settle(a)
            seen["dark" if is_dark else "light"] = {id: strength(a, id, is_dark) for id in ("es-title", "es-description", "es-icon", "start")}
        # A thin line and small letters reach their color in a few pixels, so each may fall short.
        check("empty.ink", all(0.70 <= s["es-title"] <= 0.78 and 0.68 <= s["es-description"] <= 0.78 and 0.57 <= s["es-icon"] <= 0.68
                               and s["start"] >= 0.82 for s in seen.values()), seen)

        a.inspect.call("appearance", dark=False)
        read = until(linux_reader(a.p.pid), lambda s: any(e.name == "No Conversation Selected" for e in s))
        said = [(e.role, e.description) for e in read if e.name == "No Conversation Selected"]
        check("empty.read", bool(said) and said[0][1] == "Choose a conversation from the list, or start a new one."
              and any(e.name == "New Conversation" for e in read), {"title": said, "names": sorted({e.name for e in read})[:12]})
    finally:
        a.stop()


def narrow():
    a = started("narrow")
    try:
        pane = box(a, "pane")
        boxes = {p: box(a, p) for p in PARTS + ["up", "retry"]}
        check("empty.narrow", all(inside(b, pane) for b in boxes.values()) and boxes["es-title"][3] > 20
              and abs(boxes["up"][1] - boxes["retry"][1]) < 0.5 and boxes["up"][0] + boxes["up"][2] <= boxes["retry"][0],
              {"pane": pane, **boxes})
    finally:
        a.stop()


def tabbed(a):
    """From the table, Tab twice: what has the focus after each, and whether it is in view."""
    a.inspect.act("table", "focus")
    settle(a)
    out = []
    for id in ("up", "retry"):
        key("Tab")
        settle(a)
        out.append((id in focused(a), inside(box(a, id), box(a, "pane"))))
    return out


def smallest():
    a = started("smallest", KIT_LANG="pseudo-long")
    try:
        pane = box(a, "pane")
        boxes = {p: box(a, p) for p in PARTS + ["up", "retry"]}
        title = node(a, "es-title").get("label")
        at_rest = all(inside(b, pane) for b in boxes.values())
        steps = tabbed(a)
        check("empty.smallest", at_rest and title != "Can’t Open This Folder" and steps == [(True, True), (True, True)],
              {"title": title, "tab": steps, "pane": pane, **boxes})
    finally:
        a.stop()


def low():
    a = started("low")
    try:
        pane, icon = box(a, "pane"), box(a, "es-icon")
        below = not inside(box(a, "retry"), pane)
        steps = tabbed(a)
        check("empty.low", icon[1] >= pane[1] and below and steps == [(True, True), (True, True)],
              {"pane": pane, "icon": icon, "retry below at rest": below, "tab": steps, "focused": focused(a), "retry": box(a, "retry")})
    finally:
        a.stop()


def loading():
    # The frames record only the nodes named.
    a = started("loading", KIT_WATCH_DRAWN="mark,es-loading,es-title")
    try:
        a.inspect.call("lists", record=True)
        time.sleep(0.05)
        a.action("load")
        time.sleep(1.5)
        frames = a.inspect.call("lists", record=False).get("drawn") or []
        ink = lambda f: (f["nodes"].get("es-loading") or {}).get("opacity", 0)
        mounted = next((f["at"] for f in frames if "mark" in f["nodes"]), None)
        shown = next((f["at"] for f in frames if ink(f) > 0.02), None)
        waited = None if mounted is None or shown is None else round(shown - mounted)
        titled = [f["at"] for f in frames if "es-title" in f["nodes"]]
        read = until(linux_reader(a.p.pid), lambda s: any(e.name == "Loading" for e in s))
        names = sorted({e.name for e in read})
        a.action("answer")
        settle(a)
        after = {id: bool(find(a.tree(), id)) for id in ("es-title", "es-loading")}
        check("empty.loading", waited is not None and waited >= 250 and not titled and "Loading" in names
              and "No Notes Yet" not in names and after == {"es-title": True, "es-loading": False},
              {"waited ms": waited, "frames with a title": len(titled), "names": names[:12], "after": after})
    finally:
        a.stop()


def main():
    if not os.path.exists(BUNDLE):
        check("empty.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (its part builds it)")
        return len(failures)
    reading(True)
    try:
        for part in (wide, narrow, smallest, low, loading):
            try:
                part()
            except Exception as e:
                check(f"empty.{part.__name__}.broken", False, repr(e))
    finally:
        reading(False)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
