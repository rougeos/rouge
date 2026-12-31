#!/usr/bin/env python3
"""A press on the Bluetooth tile (src/bluetoothTile.tsx, T2224), in test/app/bluetoothTile.tsx.

- `bluetooth-tile.warns`: with the only keyboard connected, a press opens the menu with "Turn Off
  Anyway" and switches nothing.
- `bluetooth-tile.off`: that row switches Bluetooth off, once.
- `bluetooth-tile.again`: a second press after the menu was shut switches nothing either.
- `bluetooth-tile.other`: where another keyboard stays, a press switches off and opens nothing.

Linux, in the headless session: python3 bluetooth_tile.py. Exit status: the number of failures."""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", "..", "..", "kit"))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import App, find  # noqa: E402
from checks import check, failures  # noqa: E402
from driving import click, key  # noqa: E402
from reading import out  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "bluetoothTile.mjs")
OFF = "tile-detail-menu-off"


def has_off(a):
    return bool(find(a.tree(), OFF))


def started(env=None):
    a = App(bundle=BUNDLE, size="400x400", env=env or {})
    a.wait_first_frame()
    a.wait_sockets()
    a.inspect.idle(5)
    return a


def settled(a):
    time.sleep(0.4)
    a.inspect.idle(5)


def shut(a):
    key("Escape")
    settled(a)


def warning_checks():
    a = started()
    try:
        click(a, "tile")
        settled(a)
        shown = has_off(a)
        told = (find(a.tree(), OFF) or {}).get("description")
        check("bluetooth-tile.the-item-says-the-warning", told == "Your keyboard will stop working.", told)
        shut(a)
        check("bluetooth-tile.warns", shown and out(a, "asked") == "nothing", [shown, out(a, "asked")])
        click(a, "tile")
        settled(a)
        again = has_off(a)
        check("bluetooth-tile.again", again, again)
        click(a, OFF)
        settled(a)
        shut(a)
        check("bluetooth-tile.off", out(a, "asked") == "off;", out(a, "asked"))
    finally:
        a.stop()


def other_checks():
    a = started({"OTHER_KEYBOARD": "1"})
    try:
        click(a, "tile")
        settled(a)
        is_open = bool(find(a.tree(), "tile-detail-menu"))
        check("bluetooth-tile.other", not is_open and out(a, "asked") == "off;", [is_open, out(a, "asked")])
    finally:
        a.stop()


def main():
    for part in (warning_checks, other_checks):
        try:
            part()
        except Exception as e:  # a check that cannot run is a failure, and the others still run
            check(f"bluetooth-tile.{part.__name__}", False, repr(e))
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
