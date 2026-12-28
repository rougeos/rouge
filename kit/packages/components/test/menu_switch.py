#!/usr/bin/env python3
"""A menu's row that is a switch (`MenuEntry.isSwitchedOn`, T1897), in test/app/menuSwitch.tsx.

- `menu-switch.click`: a click on the row turns it, the menu stays open and the rows under it go;
  another brings them back.
- `menu-switch.hold`: a press on the trigger, held and let go over the row, turns it; the menu stays.
- `menu-switch.released-off`: let go beside the menu, from the trigger or from the row, turns nothing.
- `menu-switch.place`: as the rows under it go and come, the menu keeps its top and its end edge
  (`align="end"`, as the bar's), and the switch's row does not move under the pointer.
- `menu-switch.unlit`: the pointer over the row does not light it: Return then turns nothing.
- `menu-switch.keys`: an arrow reaches it; Return and Space turn it and the menu stays.
- `menu-switch.role`, `menu-switch.reader`: for an assistive client it is what a Switch is, with its
  state, and its action turns it with the menu open.
- `menu-switch.note`: the row right under it begins where its label does, not after the icons.
- `menu-switch.held`: a disabled one takes no press.

Linux, in the headless session: python3 menu_switch.py. Exit status: the number of failures."""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import App, find, centre, pointer  # noqa: E402
from atspi import Client  # noqa: E402
from checks import check, failures  # noqa: E402
from driving import click, key, wait_for  # noqa: E402
from reading import bounds, out, node, text_in  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "menuSwitch.mjs")
ROW = "menu-menu-switch"
CHECKED = 4  # ATSPI_STATE_CHECKED


def is_open(a):
    return bool(find(a.tree(), "menu-menu"))


def state(a):
    """The switch and the menu, as a check's detail shows them."""
    return [out(a, "on"), out(a, "turns"), is_open(a), out(a, "closings")]


def has_rows(a):
    return bool(find(a.tree(), "menu-menu-one"))


def started(env=None):
    a = App(bundle=BUNDLE, size="400x300", env=env or {})
    a.wait_first_frame()
    a.wait_sockets()
    a.inspect.idle(5)
    return a


def over(a, id):
    x, y = centre(a, id)
    pointer("move", int(x), int(y))
    time.sleep(0.2)


def placed(a):
    """What must not move as the menu grows and shrinks: its top and end, and the switch's row's."""
    a.inspect.idle(5)
    m, r = bounds(a, "menu-menu"), bounds(a, ROW)
    return [m[1], m[0] + m[2], r[1], r[0] + r[2]], m[2]


def pointer_checks():
    a = started()
    try:
        click(a, "menu")
        on_place, on_width = placed(a)
        click(a, ROW)
        off = state(a)
        off_rows = has_rows(a)
        off_place, off_width = placed(a)
        # The widths differ, or the edges would say nothing.
        check("menu-switch.place", on_width > off_width + 10 and all(abs(x - y) < 0.6 for x, y in zip(on_place, off_place)),
              [on_place, on_width, off_place, off_width])
        click(a, ROW)
        check("menu-switch.click", off == ["off", "1", True, "0"] and not off_rows and state(a) == ["on", "2", True, "0"] and has_rows(a),
              [off, off_rows, state(a), has_rows(a)])
        # Onto an item first: the pointer has moved over the menu, and a row is lit.
        over(a, "menu-menu-one")
        over(a, ROW)
        key("Return")
        check("menu-switch.unlit", out(a, "turns") == "2" and out(a, "picked") == "none", [out(a, "turns"), out(a, "picked")])
    finally:
        a.stop()
    a = started()
    try:
        over(a, "menu")
        pointer("down")
        time.sleep(0.4)
        over(a, "menu-menu-one")
        over(a, ROW)
        pointer("up")
        time.sleep(0.4)
        check("menu-switch.hold", state(a) == ["off", "1", True, "0"], state(a))
    finally:
        a.stop()


def released_off_checks():
    turns = []
    for start in ("menu", ROW):
        a = started()
        try:
            if start == ROW:
                click(a, "menu")
            over(a, start)
            pointer("down")
            time.sleep(0.4)
            over(a, ROW)
            pointer("move", 20, 260)
            time.sleep(0.2)
            pointer("up")
            time.sleep(0.4)
            turns.append(out(a, "turns"))
        finally:
            a.stop()
    check("menu-switch.released-off", turns == ["0", "0"], turns)


def key_checks():
    a = started()
    try:
        click(a, "menu")
        key("Down")
        key("Return")
        by_return = state(a)
        key("space")
        check("menu-switch.keys", by_return == ["off", "1", True, "0"] and state(a) == ["on", "2", True, "0"], [by_return, state(a)])
    finally:
        a.stop()


def reader_checks():
    a = started()
    try:
        client = Client(a.p.pid)
        click(a, "menu")
        time.sleep(1.0)
        row = client.find("Wi-Fi")
        plain = client.find("Plain")
        shown = node(a, ROW)
        check("menu-switch.role", row and plain and row["role"] == plain["role"] and CHECKED in row["states"]
              and shown.get("role") == "switch" and "checked" in shown.get("states", []),
              [row and [row["role"], row["states"]], plain and plain["role"], shown.get("role"), shown.get("states")])
        if row:
            client.call(row["path"], "org.a11y.atspi.Action.DoAction", "0")
        wait_for(lambda: out(a, "on") == "off")
        after = client.find("Wi-Fi")
        check("menu-switch.reader", state(a) == ["off", "1", True, "0"] and after and CHECKED not in after["states"],
              [state(a), after and after["states"]])
    finally:
        a.stop()


def look_checks():
    a = started()
    try:
        click(a, "menu")
        title = text_in(node(a, ROW), "Wi-Fi")
        note = text_in(node(a, "menu-menu-note"), "A note")
        item = text_in(node(a, "menu-menu-one"), "One")
        check("menu-switch.note", title and note and item and abs(note[0] - title[0]) < 0.6 and item[0] > title[0] + 10, [title, note, item])
    finally:
        a.stop()
    a = started({"MENU_SWITCH_HELD": "1"})
    try:
        click(a, "menu")
        shown = node(a, ROW)
        click(a, ROW)
        key("Down")
        key("Return")
        check("menu-switch.held", "disabled" in shown.get("states", []) and out(a, "turns") == "0", [shown.get("states"), out(a, "turns")])
    finally:
        a.stop()


def main():
    for part in (pointer_checks, released_off_checks, key_checks, reader_checks, look_checks):
        try:
            part()
        except Exception as e:  # a check that cannot run is a failure, and the others still run
            check(f"menu-switch.{part.__name__}", False, repr(e))
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
