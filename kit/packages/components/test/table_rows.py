#!/usr/bin/env python3
"""Rows of a table that open (`childRows`, src/table.tsx, T1661), with the session's pointer and
keyboard in test/app/tableRows.tsx.

- the chevron opens and closes, and selects nothing; a press beside it selects and opens nothing; a
  double press there is `onOpen`;
- the arrow toward the end opens the selected row, toward the start closes it or goes to the parent;
  in an app written from right to left they turn round;
- a row that closes over the selection takes it, at either level; closed by its chevron with the
  pointer, the table keeps the keyboard and the arrows go on from that row;
- a range goes over the rows of both levels, and typing finds no hidden row;
- a row with nothing under it yet has a chevron; a disabled row's chevron does nothing;
- a row is named by its cells, and says whether it is open, and an assistive client on Linux opens
  and closes it by its chevron, over AT-SPI;
- where no row can open, the first column starts where it does in a table without `childRows`;
- inside a menu for its rows, the arrows still open and the menu key asks about the selection.

Linux, in the shard's session:

    python3 packages/components/test/table_rows.py
"""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from assistive import assistive  # noqa: E402
from atspi import Client  # noqa: E402
from checks import check, failures  # noqa: E402
from driving import click, key, typed, modclick, wait_for  # noqa: E402
from kitapp import App, find  # noqa: E402
from reading import bounds, focused, node, out, walk  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "tableRows.mjs")


def state(a):
    return {k: out(a, k) for k in ("selected", "expanded", "entered")}


def is_(a, name, **want):
    wait_for(lambda: all(state(a)[k] == v for k, v in want.items()))
    s = state(a)
    check(f"table-rows.{name}", all(s[k] == v for k, v in want.items()), s)


def press(a, id):
    time.sleep(0.8)  # past the double press's interval
    click(a, id)


def reset(a):
    a.inspect.act("do-reset")
    wait_for(lambda: state(a) == {"selected": "", "expanded": "", "entered": ""})


def shown(a):
    return [id for id in ("a", "a1", "a11", "a2", "b", "e", "d", "d1") if find(a.tree(), f"t-{id}")]


def pointer(a):
    press(a, "t-b")
    press(a, "t-a-disclosure")
    is_(a, "the-chevron-opens-and-selects-nothing", expanded="a", selected="b", entered="")
    check("table-rows.the-rows-under-it-show", shown(a) == ["a", "a1", "a2", "b", "e", "d"], shown(a))
    press(a, "t-a-disclosure")
    is_(a, "the-chevron-closes", expanded="", selected="b")
    press(a, "t-a")
    is_(a, "a-press-beside-it-selects-and-opens-nothing", expanded="", selected="a")
    press(a, "t-b")
    time.sleep(0.8)
    click(a, "t-a"), click(a, "t-a")
    is_(a, "a-double-press-is-the-apps", expanded="", selected="a", entered="a")


def keys(a):
    reset(a)
    press(a, "t-a")
    key("Right")
    is_(a, "right-opens", expanded="a", selected="a")
    key("Right")
    time.sleep(0.3)
    is_(a, "right-on-an-open-row-does-nothing", expanded="a", selected="a")
    key("Down")
    key("Right")
    is_(a, "right-opens-the-second-level", expanded="a,a1", selected="a1")
    key("Down")
    key("Left")
    is_(a, "left-goes-to-the-parent", expanded="a,a1", selected="a1")
    key("Left")
    is_(a, "left-closes", expanded="a", selected="a1")
    key("Left"), key("Left")
    is_(a, "left-goes-up-and-closes", expanded="", selected="a")


def goes_on(a, name, below):
    """The table still has the keyboard, and the arrows start at the row that was closed."""
    has = focused(a)
    check(f"table-rows.{name}-keeps-the-keyboard", has == ["t"], has)
    key("Down")
    is_(a, f"the-arrows-go-on-from-{name}", selected=below)


def closing(a):
    reset(a)
    press(a, "t-a-disclosure")
    press(a, "t-a1-disclosure")
    press(a, "t-a11")
    press(a, "t-a1-disclosure")
    is_(a, "a-closing-row-takes-the-selection", expanded="a", selected="a1")
    goes_on(a, "a-closed-row", "a2")
    press(a, "t-a1-disclosure")
    press(a, "t-a11")
    press(a, "t-a-disclosure")
    is_(a, "the-outermost-takes-it", selected="a")
    goes_on(a, "the-closed-outermost", "b")


def across(a):
    reset(a)
    press(a, "t-a-disclosure")
    press(a, "t-a1")
    key("shift+Down"), key("shift+Down")
    is_(a, "a-range-goes-over-both-levels", selected="a1,a2,b")
    press(a, "t-b")
    time.sleep(1.2)
    typed("mea")
    is_(a, "typing-finds-a-row-under-an-open-one", selected="a2")
    press(a, "t-a-disclosure")
    press(a, "t-b")
    time.sleep(1.2)
    typed("mea")
    time.sleep(0.4)
    is_(a, "typing-finds-no-hidden-row", selected="b")


def empty_and_disabled(a):
    reset(a)
    check("table-rows.an-empty-list-has-a-chevron-and-none-has-none",
          bool(find(a.tree(), "t-e-disclosure")) and not find(a.tree(), "t-b-disclosure"), [bounds(a, "t-e-disclosure"), bounds(a, "t-b-disclosure")])
    press(a, "t-e-disclosure")
    is_(a, "an-empty-one-opens", expanded="e")
    press(a, "t-d-disclosure")
    time.sleep(0.4)
    is_(a, "a-disabled-rows-chevron-does-nothing", expanded="e", selected="")


def said(a):
    reset(a)
    row, button = node(a, "t-a"), node(a, "t-a-disclosure")
    closed = [row.get("label"), button.get("label"), row.get("states")]
    press(a, "t-a-disclosure")
    wait_for(lambda: "expanded" in (node(a, "t-a").get("states") or []))
    opened = [node(a, "t-a").get("label"), node(a, "t-a-disclosure").get("label"), node(a, "t-a").get("states")]
    check("table-rows.a-row-is-named-by-its-cells", closed[0] == "Alpha a" and opened[0] == "Alpha a", [closed, opened])
    check("table-rows.a-row-says-whether-it-is-open", "collapsed" in closed[2] and "expanded" in opened[2], [closed, opened])
    check("table-rows.the-chevron-is-named", [closed[1], opened[1]] == ["Expand Alpha", "Collapse Alpha"], [closed, opened])


def client(a):
    reset(a)
    c = Client(a.p.pid)
    time.sleep(1.0)

    def invoke(name):
        n = next((n for n in c.walk() if n["name"] == name), None)
        return bool(n) and c.call(n["path"], "org.a11y.atspi.Action.DoAction", "0")

    asked = invoke("Expand Alpha")
    is_(a, "a-client-opens-a-row", expanded="a", selected="")
    time.sleep(0.5)
    asked = [asked, invoke("Collapse Alpha")]
    is_(a, "a-client-closes-it", expanded="", selected="")
    check("table-rows.the-client-found-the-chevron", all(asked), asked)


def places(a):
    def start(row):
        n = node(a, row)
        text = next(c for c in walk(n) if c.get("role") == "text")
        return text["bounds"][0]
    flat, none, tree = start("f-b"), start("n-b"), start("t-b")
    check("table-rows.no-room-where-none-can-open", abs(none - flat) < 0.5, [flat, none])
    check("table-rows.a-row-without-a-chevron-lines-up", tree > flat + 8 and abs(tree - start("t-a")) < 0.5, [flat, tree, start("t-a")])


def menu(a):
    reset(a)
    press(a, "t-a")
    key("Right")
    is_(a, "arrows-open-inside-a-menu-for-rows", expanded="a", selected="a")
    key("shift+F10")
    def items():
        return [c.get("label") for c in walk(find(a.tree(), "area-menu") or {}) if c.get("role") == "menuitem"]
    got = wait_for(items)
    check("table-rows.the-menu-key-asks-about-the-selection", got == ["Act on a"], got)
    key("Escape")
    wait_for(lambda: not find(a.tree(), "area-menu"))


def turned():
    # A language is taken only with a catalog beside the bundle; an empty one keeps the English words.
    locales = os.path.splitext(BUNDLE)[0] + ".locales"
    os.makedirs(locales, exist_ok=True)
    with open(os.path.join(locales, "ar.json"), "w") as f:
        f.write('{"messages":{}}')
    a = App(bundle=BUNDLE, size="460x560", n=0, painter="cpu", cwd=KIT, env={"KIT_LANG": "ar"})
    try:
        a.wait_first_frame(30)
        a.wait_sockets()
        a.inspect.idle(5)
        press(a, "t-a")
        key("Left")
        is_(a, "left-opens-from-right-to-left", expanded="a", selected="a")
        key("Right")
        is_(a, "right-closes-from-right-to-left", expanded="", selected="a")
    finally:
        a.stop()


def main():
    if not os.path.exists(BUNDLE):
        check("table-rows.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (its part builds it)")
        return len(failures)
    assistive(True)
    a = App(bundle=BUNDLE, size="460x560", n=0, painter="cpu", cwd=KIT)
    try:
        a.wait_first_frame(30)
        a.wait_sockets()
        a.inspect.idle(5)
        for part in (pointer, keys, closing, across, empty_and_disabled, said, client, places, menu):
            try:
                part(a)
            except Exception as e:  # noqa: BLE001
                check(f"table-rows.{part.__name__}", False, {"error": repr(e)[:800]})
    finally:
        a.stop()
        assistive(False)
    try:
        turned()
    except Exception as e:  # noqa: BLE001
        check("table-rows.turned", False, {"error": repr(e)[:800]})
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
