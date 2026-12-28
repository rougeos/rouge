"""The window of a task's preview shows each page that the task names (T1616). The owner, on a preview
with six pages: the last ones were outside the window, in a row that could not be scrolled.

The focused canvas, as the preview script starts it, at that script's size:

- with six pages: a menu, inside the window, that shows the first; the fifth is chosen in it and shown;
- started again with the same pages: the fifth is still there;
- started again with others, the fifth among them: the first of the new ones;
- with three pages: all three side by side, inside the window;
- asked for the smallest window there is: the menu is clear of the light and dark switch beside it,
  also with the longest title chosen.

What is shown is read from the inspect tree. Run inside a headless session (tests/lib/session.sh), from
kit/:

    python3 apps/canvas/test/focus.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, sys, tempfile, time

import pan
from pan import Canvas, check, failures, walk

SIX = ["Foundations/Color/Colors", "Foundations/Focus/Focus ring", "Foundations/Icons/Icon twins", "Foundations/Color/Text colors",
       "Code examples/Select", "Components/Progress bar/Progress bar"]
FIFTH = "Select"


def start(entries, work=None):
    c = Canvas(work, KIT_CANVAS_MODE="focus", KIT_CANVAS_FOCUS=json.dumps({"tid": "T0", "folder": tempfile.mkdtemp(), "entries": entries}))
    until(lambda: c.node("focus-entries") and c.node("canvas-frame"), 90, c)
    return c


def until(is_so, seconds, c):
    end = time.time() + seconds
    while time.time() < end:
        try:
            if seen := is_so():
                return seen
        except (OSError, RuntimeError, ValueError):
            pass  # the window is not there yet
        time.sleep(0.1)
    raise RuntimeError(f"nothing came in {seconds} s (log: {c.log})")


def labels(n, role):
    return [m["label"] for m in walk(n.get("children") or []) if m.get("role") == role and m.get("label")]


def is_inside(n, width=1567):
    x, _, w, _ = n["bounds"]
    return x >= 0 and x + w <= width


def shown(c):
    return labels(c.node("focus-entries"), "text")


def is_saved(c):
    """The canvas writes what was chosen a moment after."""
    with open(os.path.join(c.work, "state.json")) as f:
        return json.load(f).get("selectedAmong") is not None


def comes(c, name):
    """What is shown once it is this page, or after a while."""
    try:
        until(lambda: shown(c) == [name], 5, c)
    except RuntimeError:
        pass
    return shown(c)


c = start(SIX)
menu = c.node("focus-entries")
check("focus.six-are-a-menu", is_inside(menu) and shown(c) == ["Colors"], [menu["bounds"], shown(c)])
c.call("act", id="focus-entries", action="press")
rows = until(lambda: [n for n in walk(c.node("focus-entries-list") or []) if n.get("role") == "option"], 10, c)
check("focus.the-menu-has-each", [n.get("label") for n in rows] == [e.rsplit("/", 1)[1] for e in SIX], [n.get("label") for n in rows])
c.call("act", id=next(n["id"] for n in rows if n.get("label") == FIFTH), action="press")
until(lambda: shown(c) == [FIFTH], 10, c)
check("focus.the-fifth-is-shown", c.node("example-select") is not None, shown(c))
until(lambda: is_saved(c), 10, c)
c.stop()

c = start(SIX, c.work)
seen = comes(c, FIFTH)
check("focus.a-new-start-keeps-it", seen == [FIFTH], seen)
c.stop()

c = start([SIX[5], SIX[4], *SIX[:3]], c.work)
seen = comes(c, "Progress bar")
check("focus.other-pages-open-on-their-first", seen == ["Progress bar"], seen)
c.stop()

c = start(SIX[:3])
tabs = c.node("focus-entries")
check("focus.three-are-side-by-side", is_inside(tabs) and labels(tabs, "radio") == ["Colors", "Focus ring", "Icon twins"], [tabs["bounds"], labels(tabs, "radio")])
c.stop()

pan.WINDOW = (420, 400)  # kit's own smallest, under which no window of the canvas could go
c = start(SIX)


def is_clear():
    menu, light = c.node("focus-entries")["bounds"], c.node("appearance")["bounds"]
    return menu[0] + menu[2] <= light[0], [menu, light]


check("focus.narrow-menu-is-clear", *is_clear())
c.call("act", id="focus-entries", action="press")
rows = until(lambda: [n for n in walk(c.node("focus-entries-list") or []) if n.get("role") == "option"], 10, c)
c.call("act", id=next(n["id"] for n in rows if n.get("label") == "Progress bar"), action="press")
until(lambda: shown(c) == ["Progress bar"], 10, c)
check("focus.narrow-menu-is-clear-with-the-longest", *is_clear())
c.stop()
sys.exit(len(failures))
