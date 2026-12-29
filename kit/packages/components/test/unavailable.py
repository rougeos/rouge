"""An item that cannot be used says so to an assistive client, in the icon grid, a list and a table
(T2463). Over AT-SPI, what a screen reader on Linux reads: the item with `isDisabled` has no ENABLED and
no SENSITIVE state (Orca's "grayed"), the one beside it has both.

    python3 packages/components/test/unavailable.py   # after building test/app (unavailable.tsx)
"""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from assistive import assistive  # noqa: E402
from atspi import Client  # noqa: E402
from checks import check, failures  # noqa: E402
from kitapp import App  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "unavailable.mjs")
# AT-SPI's numbers of the two states.
ENABLED, SENSITIVE = 8, 24
# What holds the two items of each view, by its accessible name.
VIEWS = {"grid": "Icons", "list": "Lines", "table": "Rows"}


def read(objects, view):
    """The states of each thing named "Ready" or "Locked" inside `view`."""
    at = next((i for i, n in enumerate(objects) if n["name"] == view), None)
    found = {"Ready": [], "Locked": []}
    if at is None:
        return found
    for n in objects[at + 1:]:
        if n["depth"] <= objects[at]["depth"]:
            break
        if n["name"] in found:
            found[n["name"]].append(sorted(n["states"]))
    return found


def main():
    if not os.path.exists(BUNDLE):
        check("unavailable.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (its part builds it)")
        return len(failures)
    assistive(True)
    a = App(bundle=BUNDLE, size="420x520", n=0, painter="cpu", cwd=KIT)
    try:
        a.wait_first_frame(30)
        a.wait_sockets()
        a.inspect.idle(5)
        c = Client(a.p.pid)
        time.sleep(1.0)
        objects = c.walk()
        for kind, view in VIEWS.items():
            found = read(objects, view)
            said = {name: found[name] for name in found}
            check(f"unavailable.{kind}.the-one-that-can-be-used", bool(found["Ready"]) and all({ENABLED, SENSITIVE} <= set(s) for s in found["Ready"]), said)
            check(f"unavailable.{kind}.the-one-that-cannot", bool(found["Locked"]) and not any({ENABLED, SENSITIVE} & set(s) for s in found["Locked"]), said)
    finally:
        a.stop()
        assistive(False)
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
