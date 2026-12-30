"""The window of a task's preview shows each page that the task names (T1616). The owner, on a preview
with six pages: the last ones were outside the window, in a row that could not be scrolled.

The focused canvas, as the preview script starts it, at that script's size:

- with six pages: a tab for each, inside the window, the first shown; a press on the fifth shows it,
  and the arrow key then goes to the sixth;
- started again with the same pages: the sixth is still there;
- started again with others, the sixth among them: the first of the new ones;
- with one page: no tabs;
- asked for the smallest window there is: every tab is inside it and none lies over the light and dark
  switch, also with the longest title chosen.

What is shown is read from the inspect tree. Run inside a headless session (tests/lib/session.sh), from
kit/:

    python3 apps/canvas/test/focus.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, sys, tempfile, time

import pan
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "tests", "lib"))
from driving import key
from pan import Canvas, check, failures, walk

SIX = ["Foundations/Color/Colors", "Foundations/Focus/Focus ring", "Foundations/Icons/Icon twins", "Foundations/Color/Text colors",
       "Code examples/Select", "Components/Progress bar/Progress bar"]
NAMES = [e.rsplit("/", 1)[1] for e in SIX]


def start(entries, work=None):
    c = Canvas(work, KIT_CANVAS_MODE="focus", KIT_CANVAS_FOCUS=json.dumps({"tid": "T0", "folder": tempfile.mkdtemp(), "entries": entries}))
    until(lambda: c.node("canvas-title") and c.node("canvas-frame"), 90, c)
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


def tabs(c):
    return [n for n in walk([c.node("focus-entries") or {}]) if n.get("role") == "tab"]


def shown(c):
    return [c.node("canvas-title")["label"]]


def chosen(c):
    return [n["label"] for n in tabs(c) if "selected" in (n.get("states") or [])]


def press(c, name):
    c.call("act", id=next(n["id"] for n in tabs(c) if n["label"] == name), action="press")


def all_inside(c, width):
    return [n["label"] for n in tabs(c)], all(is_inside(n, width) for n in tabs(c))


def is_saved(c, name):
    """The canvas writes what was chosen a moment after."""
    with open(os.path.join(c.work, "state.json")) as f:
        d = json.load(f)
    return d.get("selectedAmong") is not None and d.get("selected") == next(n["id"] for n in tabs(c) if n["label"] == name).removeprefix("focus-entries-")


def comes(c, name):
    """What is shown once it is this page, or after a while."""
    try:
        until(lambda: shown(c) == [name], 5, c)
    except RuntimeError:
        pass
    return shown(c)


c = start(SIX)
seen = all_inside(c, pan.WINDOW[0])
check("focus.six-are-tabs", seen == (NAMES, True) and shown(c) == ["Colors"] and chosen(c) == ["Colors"], [seen, shown(c), chosen(c)])
press(c, "Select")
until(lambda: shown(c) == ["Select"], 10, c)
check("focus.a-press-shows-the-page", c.node("example-select") is not None and chosen(c) == ["Select"], [shown(c), chosen(c)])
c.call("act", id=next(n["id"] for n in tabs(c) if n["label"] == "Select"), action="focus")
time.sleep(0.25)
key("Right")
seen = comes(c, "Progress bar")
check("focus.an-arrow-goes-to-the-next", seen == ["Progress bar"] and chosen(c) == ["Progress bar"], [seen, chosen(c)])
until(lambda: is_saved(c, "Progress bar"), 10, c)
c.stop()

c = start(SIX, c.work)
seen = comes(c, "Progress bar")
check("focus.a-new-start-keeps-it", seen == ["Progress bar"], seen)
c.stop()

c = start([SIX[4], SIX[5], *SIX[:3]], c.work)
seen = comes(c, "Select")
check("focus.other-pages-open-on-their-first", seen == ["Select"], seen)
c.stop()

c = start(SIX[:1])
check("focus.one-page-has-no-tabs", c.node("focus-entries") is None and shown(c) == ["Colors"], shown(c))
c.stop()

pan.WINDOW = (420, 400)  # kit's own smallest, under which no window of the canvas could go
c = start(SIX)


def is_clear():
    light = c.node("appearance")["bounds"]
    boxes = [n["bounds"] for n in tabs(c)]
    clear = all(y >= light[1] + light[3] or x + w <= light[0] for x, y, w, _ in boxes)
    return len(boxes) == len(SIX) and clear and all_inside(c, 720)[1], [light, boxes]


check("focus.narrow-tabs-are-clear", *is_clear())
press(c, "Progress bar")
until(lambda: shown(c) == ["Progress bar"], 10, c)
check("focus.narrow-tabs-are-clear-with-the-longest", *is_clear())
c.stop()
sys.exit(len(failures))
