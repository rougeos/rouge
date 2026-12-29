#!/usr/bin/env python3
"""With no row chosen, the keyboard stands on the first row that can be chosen (T2571), in a List, a
Table and a Sidebar (test/app/firstRow.tsx): a row scrolled out of sight comes into it as the keyboard
arrives, with the ring on it and none around the control; Down, Return and Space choose it; a pointer's
press neither scrolls nor rings.

Linux, in the headless session (tests/lib/session.sh), after building test/app/firstRow.tsx."""
import os
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from checks import check, failures  # noqa: E402
from driving import click, key, wait_for  # noqa: E402
from kitapp import App  # noqa: E402
from reading import bounds, focused, in_view, out  # noqa: E402
from row_menu import apart, painted, ringed  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "firstRow.mjs")


def sides(a, id):
    """The colors across the middle of a control's two side edges, clear of its rows: a ring of its
    own would be on one side of an edge or the other."""
    x, y, w, h = bounds(a, id)
    at = painted(a)
    return [at(edge + d, y + h / 2) for edge in (x, x + w) for d in range(-4, 4)]


def scroll(a, id, y):
    a.inspect.call("scroll", id=f"{id}-list", y=y)
    a.inspect.idle(5)


def shows(a, id, row):
    """Whether the whole row is in the control's viewport, as it is now."""
    lb, rb = bounds(a, f"{id}-list"), bounds(a, f"{id}-{row}")
    return bool(lb and rb and rb[1] >= lb[1] - 0.5 and rb[1] + rb[3] <= lb[1] + lb[3] + 0.5)


def arrive(a, id, y=5000):
    """Nothing chosen, the control scrolled (to its end), the focus brought to it by Tab."""
    click(a, f"before-{id}")
    a.inspect.act("do-none")
    wait_for(lambda: out(a, id) == "")
    scroll(a, id, y)
    gone = not shows(a, id, "r1")
    key("Tab")
    wait_for(lambda: focused(a) == [id], tries=4)
    a.inspect.idle(5)
    return gone


def control(a, id):
    name = f"first-row.{id}"
    click(a, f"before-{id}")
    scroll(a, id, 0)
    rest = sides(a, id)
    arrive(a, id, 0)
    rings = ringed(a, {"r1": bounds(a, f"{id}-r1")})
    around = [i for i, (p, q) in enumerate(zip(rest, sides(a, id))) if apart(p, q) > 8]
    check(f"{name}.ring-on-the-first-row", focused(a) == [id] and rings == ["r1"], {"focused": focused(a), "rings": rings})
    check(f"{name}.no-ring-around", around == [], around)
    gone = arrive(a, id)
    seen, rects = in_view(a, f"{id}-list", f"{id}-r1")
    check(f"{name}.comes-into-sight", gone and focused(a) == [id] and seen, {"was-out": gone, "focused": focused(a), "rects": rects})
    rings = ringed(a, {"r1": bounds(a, f"{id}-r1")}) if seen else []
    check(f"{name}.ring-once-in-sight", rings == ["r1"], rings)
    for way, press in (("down", "Down"), ("return", "Return"), ("space", "space")):
        arrive(a, id)
        key(press)
        wait_for(lambda: out(a, id) == "r1")
        check(f"{name}.{way}-chooses-it", out(a, id) == "r1", out(a, id))
    # The pointer: a press on a row that cannot be chosen brings the focus and no more.
    a.inspect.act("do-none")
    click(a, f"before-{id}")
    scroll(a, id, 5000)
    was = bounds(a, f"{id}-r58")
    click(a, f"{id}-r58")
    time.sleep(0.3)
    a.inspect.idle(5)
    now = bounds(a, f"{id}-r58")
    rings = ringed(a, {"r58": now})
    check(f"{name}.pointer-neither-scrolls-nor-rings", focused(a) == [id] and was == now and rings == [] and out(a, id) == "",
          {"focused": focused(a), "was": was, "now": now, "rings": rings, "chosen": out(a, id)})


def main():
    if not os.path.exists(BUNDLE):
        check("first-row.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (its part builds it)")
        print(f"\n{len(failures)} failures: {', '.join(failures)}")
        return len(failures)
    a = App(bundle=BUNDLE, size="720x460", n=0, painter="cpu", cwd=KIT)
    try:
        a.wait_first_frame(30)
        a.wait_sockets()
        a.inspect.idle(5)
        for id in ("list", "table", "side"):
            try:
                control(a, id)
            except Exception as e:  # noqa: BLE001
                check(f"first-row.{id}", False, {"error": repr(e)[:800]})
    finally:
        a.stop()
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
