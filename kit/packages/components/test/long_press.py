#!/usr/bin/env python3
"""A press held still (T872; `onLongPress`): on a part of a template list's row and on an element
outside a list, with a real pointer. The app (app/longPress.tsx) writes down every call.

- `long-press.short`: held 150 ms: `onPress` alone, once, on release.
- `.held`: `onLongPress` once, half a second after the press with the pointer still down, and
  nothing on release.
- `.scrolled`: the list scrolls under the held pointer: neither, however long it stays down.
- `.left`: the pointer leaves the cell for its neighbor: neither, of either cell.
- `.moved-inside`: a move of 12 pt inside the cell ends the hold; the release is a press.
- `.press-only`: a cell with no `onLongPress` held as long: its press on release.
- `.held-only`: a cell with only `onLongPress`: called when held, nothing for a short press.
- `.panel`: an element outside a list opens a modal panel under the held pointer. The release neither
  presses the button there nor closes the panel.

Linux, in the shard's session (it needs a real pointer). Exit status: the number of failures."""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.append(os.path.join(KIT, "tests", "conformance"))
from verdicts import check, failures  # noqa: E402
from kitapp import App, centre, find, pointer  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "longPress.mjs")
# The time to hold, and how early or late the call may be told here: the clock is this script's,
# which reads the readout every few milliseconds, on a runner that may be slow.
HOLD_S, EARLY_S, LATE_S = 0.5, 0.05, 1.5


def main():
    if not os.path.exists(BUNDLE):
        check("long-press.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (its part builds it)")
        return len(failures)
    a = App(bundle=BUNDLE, size="400x480", painter="cpu")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        run(a)
    finally:
        pointer("up")
        a.stop()
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    return len(failures)


def calls(a):
    label = find(a.tree(), "calls")["label"].split("=", 1)[1]
    return label.split(",") if label else []


def wait_calls(a, count, timeout):
    """The calls once there are `count` of them, or at the timeout."""
    end = time.time() + timeout
    while True:
        got = calls(a)
        if len(got) >= count or time.time() > end:
            return got
        time.sleep(0.01)


def begin(a, id):
    """An empty readout, the list at its start, and the pointer at rest over the element."""
    a.action("clear")
    end = time.time() + 5
    while (calls(a) or find(a.tree(), "panel")) and time.time() < end:
        time.sleep(0.02)
    a.inspect.idle(5)
    x, y = centre(a, id)
    pointer("move", int(x), int(y))
    a.inspect.idle(5)
    return int(x), int(y)


def released(a):
    """The calls some time after the pointer is up: a late one would show."""
    pointer("up")
    time.sleep(0.3)
    a.inspect.idle(5)
    return calls(a)


def press(a, id, seconds):
    begin(a, id)
    pointer("down")
    time.sleep(seconds)
    down = calls(a)
    return down, released(a)


def held(a, id, want):
    """The held press: when it was called, and what followed the release."""
    x, y = begin(a, id)
    start = time.time()
    pointer("down")
    down = wait_calls(a, 1, HOLD_S + LATE_S)
    after = round(time.time() - start, 3)
    up = released(a)
    return down == [want] and up == [want] and HOLD_S - EARLY_S <= after <= HOLD_S + LATE_S, {"at": [x, y], "while_down": down, "after_s": after, "after_release": up}


def run(a):
    down, up = press(a, "r1-both", 0.15)
    check("long-press.short", down == [] and up == ["press r1"], {"while_down": down, "after_release": up})

    ok, seen = held(a, "r1-both", "held r1")
    check("long-press.held", ok, seen)

    begin(a, "r1-both")
    pointer("down")
    time.sleep(0.15)
    before = find(a.tree(), "r1-both")["bounds"][1]
    pointer("scroll", 30)
    time.sleep(HOLD_S + 0.3)
    a.inspect.idle(5)
    moved = round(before - find(a.tree(), "r1-both")["bounds"][1], 1)
    down, up = calls(a), released(a)
    check("long-press.scrolled", moved > 0 and down == [] and up == [], {"scrolled": moved, "while_down": down, "after_release": up})

    # From the first cell to the second, both of which listen.
    x, y = begin(a, "r2-both")
    pointer("down")
    time.sleep(0.15)
    pointer("move", x + 60, y)
    time.sleep(HOLD_S + 0.3)
    down, up = calls(a), released(a)
    check("long-press.left", down == [] and up == [], {"while_down": down, "after_release": up})

    x, y = begin(a, "r2-both")
    pointer("down")
    time.sleep(0.15)
    pointer("move", x + 12, y)
    time.sleep(HOLD_S + 0.3)
    down, up = calls(a), released(a)
    check("long-press.moved-inside", down == [] and up == ["press r2"], {"while_down": down, "after_release": up})

    down, up = press(a, "r1-press", HOLD_S + 0.3)
    check("long-press.press-only", down == [] and up == ["press-only r1"], {"while_down": down, "after_release": up})

    ok, seen = held(a, "r1-held", "held-only r1")
    down, up = press(a, "r1-held", 0.15)
    check("long-press.held-only", ok and down == [] and up == [], {**seen, "short": [down, up]})

    ok, seen = held(a, "box", "held box")
    # Where the pointer is from the middle of the panel's button, both on the display.
    body = find(a.tree(), "panel-body")
    off = [round(p - q, 1) for p, q in zip(seen["at"], centre(a, "panel-body"))] if body else None
    is_under = body is not None and all(abs(d) < size / 2 for d, size in zip(off, body["bounds"][2:]))
    check("long-press.panel", ok and is_under, {**seen, "is_open": body is not None, "from_its_middle": off})


if __name__ == "__main__":
    sys.exit(main())
