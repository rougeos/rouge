#!/usr/bin/env python3
"""An element brought into view, and the focus given to the first thing in one (T779):
`native.reveal`, `native.focusFirst`, and `native.show` at the two ends of an area that scrolls
sideways. The app (app/scrollIntoView.tsx) is a strip 400 points wide of columns 150 wide.

Judged on the drawn frames' own places (the frame recorder), not on the state after them:

- `scroll-into-view.added`: a column added by the update that asks for it is wholly in view in the
  first frame that draws it, and in every one after.
- `.end`, `.start`: the strip's last and first column at its edge, from the first frame that moves.
- `.smallest-move`: a column cut off at the right ends at the right edge, one cut off at the left
  starts at the left edge, and one in full view moves nothing.
- `.both-axes`: a cell of a strip far down an area that scrolls up and down is wholly in view of
  both, and back again.
- `.focus-new`, `.focus-new-first`: `focusFirst` in the handler that adds the column, after the
  change of state and before it: the column's box has the focus, the column is in view in the first
  frame that draws it, and the call says true.
- `.focus-nothing`: a column with nothing to focus: the call says false, the focus stays where it
  was and nothing scrolls.
- `.ring`: the box focused so is drawn as the keyboard's focus after a key, and not after a click.
  Linux only: it needs real input.

The rest goes through the inspect interface, so the workflow's macOS job runs it too (with
KIT_ADDON). Exit status: the number of failures."""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.append(os.path.join(KIT, "tests", "conformance"))
from verdicts import check, failures  # noqa: E402
from kitapp import App, centre, find, pointer  # noqa: E402

# Half a point: a place in view is compared with an edge the display's pixels may round.
NEAR = 0.6


def main():
    # On macOS the renderer chooses what draws, as in the other checks there: forced onto the
    # software painter, the hosted runner's window reported no first frame (run 51341314209).
    a = App(bundle=os.path.join(HERE, "app", "dist", "scrollIntoView.mjs"), size="640x560",
            painter="shipped" if sys.platform == "darwin" else "cpu",
            env={"KIT_WATCH_DRAWN": "strip,tall,inner,pane-*,cell-*,stop-*"})
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        run(a)
    finally:
        a.stop()
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    return len(failures)


def recorded(a, act):
    """The frames drawn from `act` until the app is at rest, and one more, so that there is one."""
    a.inspect.call("lists", record=True)
    act()
    a.inspect.idle(5)
    a.inspect.present()
    return [f["nodes"] for f in a.inspect.call("lists", record=False)["drawn"]]


def press(a, id):
    return recorded(a, lambda: a.action(id))


def text(a, id):
    n = find(a.tree(), id)
    return n.get("label") or n.get("text") or n.get("value")


def wait_text(a, id, want):
    end = time.time() + 5
    while text(a, id) != want and time.time() < end:
        time.sleep(0.02)
    return text(a, id)


def inside(frame, id, *areas):
    x, y, w, h = frame[id]["rect"]
    for area in areas:
        ax, ay, aw, ah = frame[area]["rect"]
        if x < ax - NEAR or y < ay - NEAR or x + w > ax + aw + NEAR or y + h > ay + ah + NEAR:
            return False
    return True


def left(frame, id, area="strip"):
    """How far the element's left edge is from the area's, and its right edge from the area's."""
    x, _, w, _ = frame[id]["rect"]
    ax, _, aw, _ = frame[area]["rect"]
    return round(x - ax, 2), round(ax + aw - x - w, 2)


def near(a, b=0.0):
    return abs(a - b) <= NEAR


def run(a):
    frames = press(a, "end")
    moved = [f for f in frames if not near(left(f, "pane-0")[0])]
    check("scroll-into-view.end", bool(moved) and all(near(left(f, "pane-6")[1]) for f in moved),
          {"frames": len(frames), "last_column": [left(f, "pane-6") for f in frames[-3:]]})
    # Judged only from the end: a strip that never left its start would pass for one brought there.
    was_at_end = near(left(frames[-1], "pane-6")[1])
    frames = press(a, "start")
    moved = [f for f in frames if not near(left(f, "pane-6")[1])]
    check("scroll-into-view.start", was_at_end and bool(moved) and all(near(left(f, "pane-0")[0]) for f in moved),
          {"frames": len(frames), "was_at_end": was_at_end, "first_column": [left(f, "pane-0") for f in frames[-3:]]})

    # From the start: 0 and 1 in full view, 2 cut off at the right (300 to 450 of 400).
    press(a, "start")
    still = press(a, "reveal-1")[-1]
    right = press(a, "reveal-2")[-1]
    again = press(a, "reveal-1")[-1]
    back = press(a, "reveal-0")[-1]
    check("scroll-into-view.smallest-move",
          near(left(still, "pane-0")[0]) and near(left(right, "pane-2")[1]) and near(left(again, "pane-2")[1]) and near(left(back, "pane-0")[0]),
          {"in_view": left(still, "pane-0"), "from_right": left(right, "pane-2"), "in_view_again": left(again, "pane-2"), "from_left": left(back, "pane-0")})

    far = press(a, "cell-reveal-5")[-1]
    near_one = press(a, "cell-reveal-0")[-1]
    check("scroll-into-view.both-axes", inside(far, "cell-5", "inner", "tall") and inside(near_one, "cell-0", "inner", "tall"),
          {"cell-5": far["cell-5"]["rect"], "cell-0": near_one["cell-0"]["rect"], "inner": far["inner"]["rect"], "tall": far["tall"]["rect"]})

    # A column added by the same update, from the strip's start.
    frames = press(a, "add")
    drawn = [f for f in frames if "pane-7" in f]
    check("scroll-into-view.added", bool(drawn) and all(inside(f, "pane-7", "strip") for f in drawn),
          {"frames": len(frames), "with_it": len(drawn), "edges": [left(f, "pane-7") for f in drawn[:3]]})

    # The first thing in a column takes the focus. Columns 8 and 9 are added, each with a box.
    for name, button, n in (("focus-new", "add-focus", 8), ("focus-new-first", "focus-add", 9)):
        press(a, "start")
        frames = press(a, button)
        drawn = [f for f in frames if f"pane-{n}" in f]
        focused, answer = wait_text(a, "focused", f"stop-{n}"), wait_text(a, "answer", "new:true")
        check(f"scroll-into-view.{name}", focused == f"stop-{n}" and answer == "new:true" and bool(drawn) and all(inside(f, f"pane-{n}", "strip") for f in drawn),
              {"focused": focused, "answer": answer, "with_it": len(drawn), "edges": [left(f, f"pane-{n}") for f in drawn[:3]]})

    before = text(a, "focused")
    place = press(a, "end")[-1]
    frames = press(a, "focus-3")
    answer = wait_text(a, "answer", "3:false")
    check("scroll-into-view.focus-nothing",
          answer == "3:false" and text(a, "focused") == before and all(left(f, "pane-9") == left(place, "pane-9") for f in frames),
          {"answer": answer, "focused": text(a, "focused"), "was": before, "edges": [left(f, "pane-9") for f in frames[-3:]]})

    if sys.platform != "darwin":
        ring(a)


def ring(a):
    import rings

    def shown(frames):
        return [e["id"] for e in (frames[-1].get("focusVisible") or [])] if frames else None

    x, y = centre(a, "focus-4")

    def click():
        pointer("move", int(x), int(y))
        pointer("click")
    clicked, _ = rings.recorded(a, click)
    by_click = wait_text(a, "focused", "stop-4")
    # A key is the last input, then the same call, for another column.
    rings.key("Tab")
    pressed, _ = rings.recorded(a, lambda: a.action("focus-0"))
    by_key = wait_text(a, "focused", "stop-0")
    check("scroll-into-view.ring", by_click == "stop-4" and shown(clicked) == [] and by_key == "stop-0" and shown(pressed) == ["stop-0"],
          {"after_a_click": [by_click, shown(clicked)], "after_a_key": [by_key, shown(pressed)]})


if __name__ == "__main__":
    sys.exit(main())
