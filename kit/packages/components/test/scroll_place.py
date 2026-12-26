#!/usr/bin/env python3
"""Scroll views that open where the person left them (T549), in test/app/scrollPlace.tsx: one that
scrolls down, a strip that scrolls sideways with one that scrolls down inside it, and one that
scrolls both ways. The app keeps what `onScroll` tells and gives it back as `initialScroll`.

- `scroll-place.window.*`: a window opens with all four at the places an earlier run saved;
  `native.scroll` answers them, and nothing else was told to the app, which would save it.
- `.move`: `native.show` with a number goes along the way each area scrolls, with `{ x, y }` both.
- `.back`: the page built again shows all four where they were left in the first frame that draws
  it, and in every one after (the frame recorder), and tells the app no other place.
- `.a-number.keeps-the-other-way`: a number on the area that scrolls both ways moves it down only.
- `.inner.leaves-the-strip`: `{ x, y }` given to the area inside the strip does not move the strip.
- `.shorter`: a place past the end of content that got shorter is its end, from the first frame.

All through the inspect interface: no real input. Exit status: the number of failures.

    python3 packages/components/test/scroll_place.py
"""
import json, os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.append(os.path.join(KIT, "tests", "conformance"))
from verdicts import check, failures  # noqa: E402
from kitapp import App, find  # noqa: E402

AREAS = ("down", "strip", "inner", "both")
SAVED = {"down": (0, 300), "strip": (225, 0), "inner": (0, 120), "both": (140, 260)}
MOVED = {"down": (0, 410), "strip": (260, 0), "inner": (0, 90), "both": (60, 90)}
NEAR = 0.6  # half a point: an edge the display's pixels may round


def out(a, name):
    label = (find(a.tree(), f"out-{name}") or {}).get("label") or ""
    return label[len(f"out-{name}="):]


def offsets(rect):
    """How far each area's content is from its start, from where both are (`rect` of an id, None
    for one that is not there: its area then has no place)."""
    got = {}
    for name in AREAS:
        area, content = rect(name), rect(f"{name}-content")
        got[name] = (round(area[0] - content[0], 1), round(area[1] - content[1], 1)) if area and content else None
    return got


def at_rest(a):
    a.inspect.idle(5)
    time.sleep(0.2)
    tree = a.tree()
    return offsets(lambda id: (find(tree, id) or {}).get("bounds"))


def same(got, want):
    return all(got[n] and abs(got[n][i] - want[n][i]) <= NEAR for n in AREAS for i in (0, 1))


def press(a, id):
    a.action(id)
    return at_rest(a)


def leave_and_come_back(a):
    """The page taken away, then built again: the places in each frame drawn with it."""
    a.action("leave")
    until = time.time() + 5
    while not find(a.tree(), "away") and time.time() < until:
        time.sleep(0.05)
    a.inspect.call("lists", record=True)
    a.action("back")
    a.inspect.idle(5)
    time.sleep(0.4)
    frames = [f["nodes"] for f in a.inspect.call("lists", record=False)["drawn"]]
    return [offsets(lambda id: f[id]["rect"]) for f in frames if all(n in f and f"{n}-content" in f for n in AREAS)]


def told_only(a, want):
    """Whether every place told to the app since its page was built is the one it was given."""
    said = [t for t in out(a, "told").split() if t != "none"]
    return all(t == f"{n}:{want[n][0]},{want[n][1]}" for t in said for n in [t.split(":")[0]]), said


def start(n, places):
    a = App(bundle=os.path.join(HERE, "app", "dist", "scrollPlace.mjs"), size="640x700", n=n,
            painter="shipped" if sys.platform == "darwin" else "cpu",
            env={"KIT_WATCH_DRAWN": ",".join(f"{x},{x}-content" for x in AREAS), "START_PLACES": json.dumps(places)})
    a.wait_first_frame(30)
    a.wait_sockets()
    return a


def run(a):
    got = at_rest(a)
    check("scroll-place.window.opens-at-its-places", same(got, SAVED), got)
    ok, said = told_only(a, SAVED)
    check("scroll-place.window.tells-no-other-place", ok, said)
    a.action("ask")
    a.inspect.idle(5)
    time.sleep(0.3)
    want = " ".join(f"{n}:{x},{y}" for n, (x, y) in SAVED.items())
    check("scroll-place.window.asked-by-code", out(a, "asked") == want, out(a, "asked"))

    got = press(a, "move")
    check("scroll-place.move", same(got, MOVED), got)

    frames = leave_and_come_back(a)
    check("scroll-place.back.first-frame", bool(frames) and all(same(f, MOVED) for f in frames), {"frames": len(frames), "first": frames[:1], "last": frames[-1:]})
    ok, said = told_only(a, MOVED)
    check("scroll-place.back.tells-no-other-place", ok, said)

    got = press(a, "both-down")
    check("scroll-place.a-number.keeps-the-other-way", same(got, {**MOVED, "both": (60, 200)}), got["both"])
    got = press(a, "inner-back")
    check("scroll-place.inner.leaves-the-strip", same(got, {**MOVED, "both": (60, 200), "inner": (0, 40)}), {n: got[n] for n in ("strip", "inner")})

    # 400 points of content in 160: 240 is the furthest.
    got = press(a, "shorten")
    want = {**MOVED, "down": (0, 240), "both": (60, 200), "inner": (0, 40)}
    check("scroll-place.shorter.shows-its-end", same(got, want), got["down"])


def main():
    a = start(0, {n: {"x": x, "y": y} for n, (x, y) in SAVED.items()})
    try:
        run(a)
    finally:
        a.stop()
    # A place saved when the content was longer than it is now.
    a = start(1, {"down": {"x": 0, "y": 99999}, "both": {"x": 99999, "y": 50}})
    try:
        got = at_rest(a)
        check("scroll-place.window.a-place-past-the-end", got["down"] == (0, 1040) and got["both"] == (620, 50) and got["strip"] == (0, 0), got)
        frames = leave_and_come_back(a)
        check("scroll-place.back.a-place-past-the-end", bool(frames) and all(f["down"] == (0, 1040) and f["both"] == (620, 50) for f in frames), frames[:1])
    finally:
        a.stop()
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
