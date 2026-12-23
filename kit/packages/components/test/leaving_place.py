#!/usr/bin/env python3
"""Where an element that leaves is drawn while it fades (T338), read from drawn frames of
test/app/leavingPlace.tsx: it stays where it was on screen, also when the box it is in changes size
as it leaves, and is centered again somewhere else.

The renderer draws a leaving element inside its box, out of the layout. A box as wide as its content
and centered shrinks when it loses a child, and its start moves; what leaves was then drawn at once
half its own width to the side ("Signed in" under the lock screen's field, T310).

Every frame the window draws records each element's box and whether it is leaving (the backend's
frame recorder, KIT_WATCH_DRAWN, read through the inspect request `lists`). The checks, one a case of
the page:

- `leaving-place.row`, `.only`, `.nested`, `.tall`, `.box`, `.line`: in every frame it is drawn in,
  the leaving element is within a quarter of a point of where it stood before, across and down. The
  check also asks that the box did move, by 5 points or more, or it would pass with nothing to see.
- `leaving-place.again`: the same when its box moves a second time, during the fade.
- `leaving-place.card`: a card of a fixed size is moved whole by a line above it that gets taller,
  as its badge leaves: the badge goes with its card (within a quarter of a point of its place in it,
  in every frame), rather than stay behind on what is there now.
- `leaving-place.pushed`: the same for a box that takes a new size too, and is only pushed: a line
  above it gets taller, it is not centered again.
- `leaving-place.ride`: the same for a row in a place that is on a spring, when something else on
  the page changes while the row is on its way: that change moves neither. The check asks that the
  row was seen on its way after the change.

Printed and not judged: `.spring`, a box that is on a spring of its own carries what leaves it with
it, as it moves (as the text of a CrossFade in a row that follows it, T532).

    python3 leaving_place.py   # in the headless session (tests/lib/session.sh). Linux only."""
import json, os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import App  # noqa: E402

# How far a leaving element may be drawn from its place, and how far its box must have moved.
NEAR_PT = 0.25
MOVED_PT = 5
failures = []


def check(name, ok, seen):
    print(("PASS " if ok else "FAIL ") + name + ("" if ok else f": {json.dumps(seen)[:1500]}"), flush=True)
    if not ok:
        failures.append(name)


def record(a, act, settle):
    """The frames drawn while `act` runs and the motion settles: a list of {id: node}."""
    a.inspect.idle(5)
    time.sleep(0.1)
    a.inspect.call("lists", record=True)
    act()
    time.sleep(settle)
    a.inspect.idle(5)
    # One more frame, drawn even with nothing changed: the last frame is the settled one.
    a.inspect.present()
    run = a.inspect.call("lists", record=False)
    return [f["nodes"] for f in run.get("drawn") or []]


def leave(a, name, gone, box):
    """One case played: where `gone` stood, the frames it leaves in as [across, down, opacity] from
    there, and how far `box` was from its own place at the most, across and down."""
    before = record(a, lambda: None, 0.05)[-1]
    frames = record(a, lambda: a.action(f"lp-{name}-go", "press"), 0.6)
    stood = before[gone]["rect"]
    way = [[round(f[gone]["rect"][k] - stood[k], 2) for k in (0, 1)] + [round(f[gone]["opacity"], 2)]
           for f in frames if gone in f and f[gone]["exiting"]]
    was = before[box]["rect"]
    moved = [max((round(f[box]["rect"][k] - was[k], 2) for f in frames), key=abs, default=0) for k in (0, 1)]
    places = [w for n, w in enumerate(way) if n == 0 or w[:2] != way[n - 1][:2]]
    print(f"MEASURE leaving-place.{name}: its box moved {moved}; it leaves in {len(way)} frames, a new place in {len(places)} of them, as [across, down, opacity]: {json.dumps(places[:10])}", flush=True)
    return before, frames, way, moved


def carried(a, name, axis):
    """One case where what leaves goes with its box: judged on its place in the box."""
    gone, box = f"lp-{name}-gone", f"lp-{name}"
    before, frames, way, moved = leave(a, name, gone, box)
    place = lambda f: [f[gone]["rect"][k] - f[box]["rect"][k] for k in (0, 1)]
    stood = place(before)
    off = [[round(p - s, 2) for p, s in zip(place(f), stood)] for f in frames if gone in f
           and max(abs(p - s) for p, s in zip(place(f), stood)) > NEAR_PT]
    return frames, {w[2] for w in way}, abs(moved[axis]) >= MOVED_PT and not off, {
        "frames": len(way), "box moved": moved, "off its place in it": off[:8]}


def main():
    bundle = os.path.join(HERE, "app", "dist", "leavingPlace.mjs")
    a = App(bundle=bundle, size="900x860", env={"KIT_WATCH_DRAWN": "lp-*"})
    try:
        a.wait_first_frame()
        a.wait_sockets()
        time.sleep(0.3)
        for name, gone, box in (("row", "lp-row-gone", "lp-row-stays"), ("only", "lp-only-gone", "lp-only"),
                                ("nested", "lp-nested-gone", "lp-nested-stays"), ("tall", "lp-tall-gone", "lp-tall-stays"),
                                ("again", "lp-again-gone", "lp-again-stays"), ("box", "lp-box-0", "lp-box"),
                                ("line", "lp-line-0", "lp-line-stays")):
            _, _, way, moved = leave(a, name, gone, box)
            off = [w for w in way if max(abs(w[0]), abs(w[1])) > NEAR_PT]
            # Three frames of a 300 ms fade: a check that saw only its first frame would pass a
            # fault that comes later (the box moving again).
            fades = len({w[2] for w in way}) >= 3
            check(f"leaving-place.{name}", fades and max(map(abs, moved)) >= MOVED_PT and not off,
                  {"frames": len(way), "box moved": moved, "off its place": len(off), "[across, down, opacity]": off[:8]})
        leave(a, "spring", "lp-spring-gone", "lp-spring-stays")
        for name in ("card", "pushed"):
            _, fades, ok, seen = carried(a, name, 1)
            check(f"leaving-place.{name}", len(fades) >= 3 and ok, seen)
        # The change comes 100 ms into the row's spring: its place in the frame of the change and
        # its place at rest tell whether it was still on its way.
        frames, fades, ok, seen = carried(a, "ride", 0)
        words = [(f["lp-ridden"]["rect"][2], f["lp-ride"]["rect"][0]) for f in frames if "lp-ridden" in f and "lp-ride" in f]
        after = [x for w, x in words if w != words[0][0]]
        seen["left to go at the change"] = left = round(abs(after[-1] - after[0]), 2) if after else None
        check("leaving-place.ride", len(fades) >= 3 and ok and left is not None and left >= 1, seen)
    finally:
        a.stop()
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
