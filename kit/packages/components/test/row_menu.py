#!/usr/bin/env python3
"""The menu of a table's rows (T1670; `ContextMenu` with `entries` made for the rows, src/row-menu.ts),
with the session's pointer and keyboard in test/app/rowMenu.tsx.

- a secondary press on a row that is not selected is about that row alone: the selection stays, the
  action gets the row, and the row is outlined, the only ring there is, until the menu closes;
- on one of several selected rows it is about all of them, in the order shown, and nothing is outlined;
- the table has the focus from the press on, whatever had it, and its selection stays in the accent under
  the menu, which has the keyboard here;
- in a list that has just scrolled, it is about the row under the pointer, and the menu is there too;
- beside a row's band it is that row's; under the last row it is about none, and with no entries for
  none, no menu opens; on the header and on a disabled row none does, and no entries are asked for;
- the menu key and Shift F10 are about the selection, under the keyboard's row, which comes into view;
  with nothing selected, about none, at the start of the rows; its first item is highlighted, and none
  in a menu that the pointer opened;
- a row that goes or is disabled closes the menu about it, and another one does not; rows in another
  order leave it, with the rows it opened for, and the next menu has them in the order shown then; a row
  that goes in the frame a choice waits for (T1592) is not acted on;
- while a cell is edited, a press on another row ends the edit and opens nothing;
- in no frame as the menu goes does the selection lose the focused look, and after a choice that takes
  the keyboard elsewhere it does (T2863);
- a ContextMenu with a plain list opens over a table's rows as before;
- an assistive client on Linux finds the rows where it finds those of a table without such a menu.

Linux, in the shard's session:

    python3 packages/components/test/row_menu.py
"""
import os, re, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
import png  # noqa: E402
from assistive import assistive  # noqa: E402
from atspi import Client  # noqa: E402
from checks import check, failures  # noqa: E402
from driving import click, key, modclick, wait_for  # noqa: E402
from kitapp import App, centre, find, pointer, window_rect  # noqa: E402
from reading import bounds, focused, in_view, node, out, walk  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "rowMenu.mjs")
MENU = "area-menu"
# What the app does "soon", and the frames that follow (SOON_MS, rowMenu.tsx).
SOON_S = 2.2


def secondary(a, x, y):
    """A secondary press at a point of the window."""
    o = window_rect(a.p.pid)
    pointer("move", int(o["x"] + x), int(o["y"] + y))
    pointer("rclick")


def secondary_on(a, id):
    """The same, in the middle of an element; the point, in the window."""
    x, y = centre(a, id)
    o = window_rect(a.p.pid)
    pointer("move", int(x), int(y))
    pointer("rclick")
    return int(x) - o["x"], int(y) - o["y"]


def about(a, menu=MENU):
    """The rows the open menu is about, as its first item says; "none", or None with no menu."""
    n = find(a.tree(), menu)
    names = [c.get("label") for c in walk(n) if c.get("role") == "menuitem"] if n else []
    return names and names[0].removeprefix("Act on ").replace("New Folder", "none") or None


def opened(a):
    return wait_for(lambda: about(a))


def closed(a):
    return wait_for(lambda: not find(a.tree(), MENU))


def choose(a):
    """Chooses the first item, and what the app then did."""
    key("Down", "Return")
    closed(a)
    return out(a, "done")


def dismiss(a):
    key("Escape")
    closed(a)


def none_opens(a, act):
    """`act` opens no menu; what the entries were asked for meanwhile."""
    a.inspect.act("do-tell")
    wait_for(lambda: not out(a, "asked"))
    act()
    time.sleep(0.5)
    seen = about(a)
    if seen:
        dismiss(a)
    a.inspect.act("do-tell")
    time.sleep(0.3)
    a.inspect.idle(5)
    return seen is None and not out(a, "asked"), {"menu": seen, "asked": out(a, "asked")}


def places(a, *rows):
    """Where these rows are. An open menu is all that the tree holds: read it before."""
    return {row: bounds(a, f"t-{row}") for row in rows}


def painted(a):
    """The window as it is drawn now: the color at a point of it."""
    a.inspect.idle(5)
    with tempfile.TemporaryDirectory() as folder:
        path = os.path.join(folder, "rows.png")
        a.inspect.snapshot(path)
        w, _, pixels = png.read(path)
    scale = w / window_rect(a.p.pid)["width"]
    return lambda x, y: pixels[int(y * scale)][int(x * scale)]


def apart(one, other):
    return max(abs(p - q) for p, q in zip(one, other))


def ringed(a, rows):
    """Which of these rows (`places`) have a ring: the 2 points inside its start edge are not its fill."""
    at = painted(a)
    return [row for row, (x, y, _, h) in rows.items() if apart(at(x + 1, y + h / 2), at(x + 5, y + h / 2)) > 8]


def ground(a, place):
    """The color behind a row, clear of its name."""
    x, y, w, h = place
    return painted(a)(x + w * 0.75, y + h / 2)[:3]


def fills(a, row, act):
    """The fill of `row` in every frame drawn from `act` until the window is idle again."""
    a.inspect.idle(5)
    a.inspect.call("lists", record=True)
    act()
    time.sleep(0.6)
    a.inspect.idle(5)
    frames = a.inspect.call("lists", record=False).get("drawn", [])
    return [f["nodes"][row]["shown"] for f in frames if row in f["nodes"]]


def click_on(a, id):
    """A click in the middle of an element whose place is known though the menu is over the window."""
    x, y = centre(a, id)
    pointer("move", int(x), int(y))
    pointer("click")


def ways_out(a, row, outside, menu=MENU):
    """Each way of leaving the menu a secondary press on `row` opens, by name."""
    def item():
        click_on(a, f"{menu}-act")

    def keys():
        key("Return")

    def escape():
        key("Escape")

    def beside():
        o = window_rect(a.p.pid)
        pointer("move", int(o["x"] + outside[0]), int(o["y"] + outside[1]))
        pointer("click")

    for name, act in (("item", item), ("return", keys), ("escape", escape), ("outside", beside)):
        secondary_on(a, row)
        opened(a)
        if name == "return":
            key("Down")
        yield name, act


def kept_focus(a, check_name, sel, others, outside, menu=MENU):
    """No frame shows the selected row's fill other than as it is with the keyboard, whichever row
    the menu was about and however it was left (T2863)."""
    for where, row in others:
        for name, act in ways_out(a, row, outside, menu):
            seen = fills(a, sel, act)
            closed(a)
            # The first frame is of the menu still open, with the focused look.
            check(f"{check_name}.{where}.{name}.no-frame-unfocused", len(seen) > 1 and len(set(seen)) == 1, {"fills": sorted(set(seen)), "frames": len(seen), "odd": [i for i, f in enumerate(seen) if f != seen[0]]})


def leaving(a):
    click(a, "t-r1")
    kept_focus(a, "row-menu.closing", "t-r1", (("another-row", "t-r5"), ("selected-row", "t-r1")), (440, 290))
    # "Rename" opens a dialog here: the list loses the look, once, and does not stay lit.
    secondary_on(a, "t-r5")
    opened(a)
    key("Down", "Down")
    seen = fills(a, "t-r1", lambda: key("Return"))
    lost = next((i for i, f in enumerate(seen) if f != seen[0]), None)
    there = focused(a)
    check("row-menu.closing.keyboard-elsewhere.not-lit", lost is not None and all(f != seen[0] for f in seen[lost:]) and there != ["t"],
          {"fills": seen, "focused": there})
    key("Escape")
    wait_for(lambda: focused(a) == ["t"])


def pressed(a):
    click(a, "t-r1")
    rows = places(a, "r0", "r1", "r3", "r4", "r5", "r6")
    at = secondary_on(a, "t-r5")
    seen, menu, rings = opened(a), bounds(a, MENU), ringed(a, rows)
    check("row-menu.unselected.about-that-row", seen == "r5", seen)
    check("row-menu.opens-at-the-pointer", bool(menu) and abs(menu[0] - at[0]) < 1.5 and abs(menu[1] - at[1]) < 1.5, {"pointer": at, "menu": menu})
    check("row-menu.unselected.outlined-alone", rings == ["r5"], rings)
    did, rings = choose(a), ringed(a, rows)
    check("row-menu.unselected.acts-on-that-row", did == "act:r5" and out(a, "selected") == "r1", {"done": did, "selected": out(a, "selected")})
    check("row-menu.closed.no-outline", rings == [] and focused(a) == ["t"], {"rings": rings, "focused": focused(a)})

    # Selected from the bottom up: the rows come in the order shown.
    click(a, "t-r4"), modclick(a, "t-r3", "ctrl"), modclick(a, "t-r1", "ctrl")
    before = out(a, "selected")
    secondary_on(a, "t-r3")
    seen, rings = opened(a), ringed(a, rows)
    check("row-menu.selected.about-all", seen == "r1+r3+r4" and rings == [], {"about": seen, "rings": rings})
    did = choose(a)
    check("row-menu.selected.acts-on-all", did == "act:r1+r3+r4" and out(a, "selected") == before == "r1+r3+r4", {"done": did, "selected": out(a, "selected")})
    secondary_on(a, "t-r5")
    seen = opened(a)
    dismiss(a)
    check("row-menu.beside-several.about-that-row", seen == "r5" and out(a, "selected") == before, {"about": seen, "selected": out(a, "selected")})

    # From another table, which had the focus: the selection is gray until the press, and in the accent
    # from then on, under the menu too.
    held = ground(a, rows["r1"])
    click(a, "p-r1")
    had, gray = focused(a), ground(a, rows["r1"])
    secondary_on(a, "t-r5")
    opened(a)
    under = ground(a, rows["r1"])
    dismiss(a)
    check("row-menu.takes-the-focus", had == ["p"] and focused(a) == ["t"], {"before": had, "after": focused(a)})
    check("row-menu.the-selection-keeps-its-color", apart(held, under) <= 2 and apart(held, gray) > 40, {"focused": held, "under the menu": under, "not focused": gray})

    # The band's inset at the sides is the row's.
    x, y, _, h = bounds(a, "t-r5")
    secondary(a, x - 6, y + h / 2)
    check("row-menu.beside-the-band.is-the-rows", opened(a) == "r5", about(a))
    dismiss(a)


def nothing_there(a):
    ok, seen = none_opens(a, lambda: secondary_on(a, "t-header"))
    check("row-menu.header.no-menu", ok, seen)
    ok, seen = none_opens(a, lambda: secondary_on(a, "t-r2"))
    check("row-menu.disabled.no-menu", ok, seen)
    a.inspect.act("do-few")
    wait_for(lambda: not find(a.tree(), "t-r4"))
    x, y, w, h = bounds(a, "t-list")
    secondary(a, x + w / 2, y + h - 20)
    seen = opened(a)
    did = choose(a)
    check("row-menu.under-the-rows.about-none", seen == "none" and did == "new:", {"about": seen, "done": did})
    a.inspect.act("do-empty")
    wait_for(lambda: not find(a.tree(), "t-r1"))
    x, y, w, h = bounds(a, "t")
    secondary(a, x + w / 2, y + h - 40)
    check("row-menu.no-rows.about-none", opened(a) == "none", about(a))
    dismiss(a)
    a.inspect.act("do-all")
    wait_for(lambda: find(a.tree(), "t-r5"))


def scrolled(a):
    """The list is somewhere else in the frame the press comes in: the press waits for nothing."""
    click(a, "t-r1")
    lx, ly, lw, _ = bounds(a, "t-list")
    seen = []
    for turn, y in enumerate([240, 720, 96, 1008, 480, 0, 600, 168]):
        px, py = lx + lw / 2, ly + 60 + 13 * turn
        o = window_rect(a.p.pid)
        pointer("move", int(o["x"] + px), int(o["y"] + py))
        a.inspect.idle(5)
        a.inspect.call("scroll", id="t-list", y=y)
        pointer("rclick")
        row, menu = opened(a), bounds(a, MENU)
        dismiss(a)
        a.inspect.idle(5)
        under = next((c["id"][2:] for c in walk(node(a, "t-list")) if c.get("role") == "row" and c["bounds"][1] <= int(py) < c["bounds"][1] + c["bounds"][3]), None)
        seen.append({"about": row, "under": under, "menu": menu and [round(menu[0] - px), round(menu[1] - py)]})
    check("row-menu.scrolled.the-row-under-the-pointer", all(s["about"] and s["about"] == s["under"] for s in seen) and len({s["about"] for s in seen}) > 5, seen)
    check("row-menu.scrolled.the-menu-is-there-too", all(s["menu"] and abs(s["menu"][0]) <= 2 and abs(s["menu"][1]) <= 2 for s in seen), seen)
    check("row-menu.scrolled.the-selection-stays", out(a, "selected") == "r1", out(a, "selected"))
    a.inspect.call("scroll", id="t-list", y=0)
    a.inspect.idle(5)


def is_under(menu, row):
    """The menu is under this row, at its start."""
    return bool(menu and row) and abs(menu[0] - row[0]) <= 2 and 0 <= menu[1] - (row[1] + row[3]) <= 4


def keyboard(a):
    click(a, "t-r3"), modclick(a, "t-r4", "ctrl")
    rows = places(a, "r1", "r3", "r4", "r5")
    for name, keys in (("shift-f10", "shift+F10"), ("menu-key", "Menu")):
        a.inspect.act("do-forget")
        key(keys)
        seen, menu, rings = opened(a), bounds(a, MENU), ringed(a, rows)
        check(f"row-menu.{name}.about-the-selection", seen == "r3+r4", seen)
        check(f"row-menu.{name}.under-the-keyboards-row", is_under(menu, rows["r4"]), {"menu": menu, "row": rows["r4"]})
        check(f"row-menu.{name}.no-ring", rings == [], rings)
        # Its first item is highlighted already: Return alone chooses it.
        key("Return")
        went, did = bool(closed(a)), out(a, "done")
        check(f"row-menu.{name}.acts-on-the-selection", went and did == "act:r3+r4" and focused(a) == ["t"], {"closed": went, "done": did, "focused": focused(a)})
        if not went:
            dismiss(a)
    a.inspect.call("scroll", id="t-list", y=900)
    a.inspect.idle(5)
    away = bool(wait_for(lambda: not in_view(a, "t-list", "t-r4")[0]))
    key("shift+F10")
    seen, menu = opened(a), bounds(a, MENU)
    dismiss(a)
    is_shown, where = in_view(a, "t-list", "t-r4")
    check("row-menu.key.brings-the-row-into-view", away and seen == "r3+r4" and is_shown and is_under(menu, where[1]), {"was away": away, "about": seen, "menu": menu, "list, row": where})
    a.inspect.call("scroll", id="t-list", y=0)
    a.inspect.act("do-forget")
    a.inspect.act("do-none")
    wait_for(lambda: out(a, "selected") == "")
    first = bounds(a, "t-r0")
    # The button that was pressed has not taken the focus: it is still the table's.
    held = focused(a)
    key("shift+F10")
    seen, menu = opened(a), bounds(a, MENU)
    key("Return")
    did = closed(a) and out(a, "done")
    check("row-menu.key.nothing-selected", seen == "none" and did == "new:" and bool(menu) and abs(menu[0] - first[0]) <= 2 and abs(menu[1] - first[1]) <= 2, {"focused": held, "about": seen, "done": did, "menu": menu, "first row": first})
    if not did:
        dismiss(a)


def changes(a):
    click(a, "t-r1")
    # Another row goes: the menu stays. Then its own.
    a.inspect.act("soon-remove-r9")
    secondary_on(a, "t-r5")
    first = opened(a)
    time.sleep(SOON_S)
    then = about(a)
    dismiss(a)
    check("row-menu.another-row-goes.stays", first == then == "r5" and not find(a.tree(), "t-r9"), {"first": first, "then": then})
    before = out(a, "done")
    a.inspect.act("soon-remove-r5")
    secondary_on(a, "t-r5")
    first = opened(a)
    gone = wait_for(lambda: not find(a.tree(), MENU), 20)
    check("row-menu.its-row-goes.closes", first == "r5" and gone and not find(a.tree(), "t-r5") and out(a, "done") == before, {"first": first, "after": about(a), "done": out(a, "done")})
    a.inspect.act("soon-shut-r6")
    secondary_on(a, "t-r6")
    first = opened(a)
    gone = wait_for(lambda: not find(a.tree(), MENU), 20)
    check("row-menu.its-row-is-disabled.closes", first == "r6" and gone and bool(find(a.tree(), "t-r6")), {"first": first, "after": about(a)})
    # Gone after the choice and before what it does.
    a.inspect.act("on-choice-remove-r7")
    secondary_on(a, "t-r7")
    first, did = opened(a), choose(a)
    time.sleep(0.3)
    a.inspect.idle(5)
    check("row-menu.its-row-goes-after-the-choice.nothing-done", first == "r7" and not find(a.tree(), "t-r7") and did == out(a, "done") == before, {"first": first, "done": out(a, "done")})
    # Reversed under the open menu: the rows it opened for, whatever is at their place now.
    click(a, "t-r3"), modclick(a, "t-r4", "ctrl")
    a.inspect.act("soon-reverse")
    secondary_on(a, "t-r3")
    first = opened(a)
    time.sleep(SOON_S)
    did = choose(a)
    check("row-menu.reversed.the-same-rows", first == "r3+r4" and did == "act:r3+r4" and bool(find(a.tree(), "t-r59")), {"first": first, "done": did})
    # Asked again, either way, the same selection comes in the order shown now.
    key("shift+F10")
    by_key = opened(a)
    dismiss(a)
    secondary_on(a, "t-r4")
    by_press = opened(a)
    dismiss(a)
    check("row-menu.reversed.the-order-shown", by_key == by_press == "r4+r3", {"by the key": by_key, "by a press": by_press})
    a.inspect.act("do-all")
    a.inspect.call("scroll", id="t-list", y=0)
    wait_for(lambda: find(a.tree(), "t-r5"))


def edited(a):
    a.inspect.act("do-edit")
    wait_for(lambda: focused(a) == ["t-edit"])
    ok, seen = none_opens(a, lambda: secondary_on(a, "t-r5"))
    check("row-menu.edited.ends-the-edit", ok and out(a, "draft") == "" and not find(a.tree(), "t-edit"), {**seen, "draft": out(a, "draft"), "focused": focused(a)})
    secondary_on(a, "t-r5")
    check("row-menu.edited.then-opens", opened(a) == "r5", about(a))
    dismiss(a)


def plain(a):
    at = secondary_on(a, "p-r1")
    menu = wait_for(lambda: bounds(a, "plain-menu"))
    key("Down", "Return")
    chose = wait_for(lambda: out(a, "plain"))
    check("row-menu.plain-list.as-before", bool(menu) and abs(menu[0] - at[0]) < 1.5 and abs(menu[1] - at[1]) < 1.5 and chose == "cut", {"pointer": at, "menu": menu, "chose": chose})
    # Last: with no entries for the space beside the rows, no menu opens there.
    a.inspect.act("do-no-blank")
    a.inspect.act("do-few")
    wait_for(lambda: not find(a.tree(), "t-r4"))
    x, y, w, h = bounds(a, "t-list")
    secondary(a, x + w / 2, y + h - 20)
    time.sleep(0.5)
    check("row-menu.no-entries.no-menu", not find(a.tree(), MENU), about(a))
    secondary_on(a, "t-r1")
    check("row-menu.no-entries.the-rows-keep-theirs", opened(a) == "r1", about(a))
    dismiss(a)


def offered(c, one):
    """The names of the actions an assistive client is offered on an object."""
    return re.findall(r"\('([^']*)', '[^']*', '[^']*'\)", c.call(one["path"], "org.a11y.atspi.Action.GetActions"))


def menu_by_client(a, c, one, element):
    """A screen reader's own command for a menu, on the row it is on: what was offered, the rows the
    menu is about, and whether it opened under that row. The menu is dismissed."""
    names = offered(c, one) if one else []
    if "show menu" not in names:
        return {"offered": names}
    row = bounds(a, element)
    c.call(one["path"], "org.a11y.atspi.Action.DoAction", str(names.index("show menu")))
    seen, menu = opened(a), bounds(a, MENU)
    if seen:
        dismiss(a)
    return {"offered": names, "about": seen, "under": is_under(menu, row), "menu": menu, "row": row}


def client(a):
    c = Client(a.p.pid)
    time.sleep(1.0)
    objects = c.walk()

    def first_row(table):
        """The roles from a table to its first row that is not the header, and what that row holds."""
        at = next(i for i, n in enumerate(objects) if n["name"] == table and "Table" in n["ifaces"])
        way, top = [], objects[at]["depth"]
        for i in range(at + 1, len(objects)):
            n = objects[i]
            if n["depth"] <= top:
                return None
            del way[n["depth"] - top - 1:]
            way.append(n["role"])
            if n["name"] == "File 0" and n["role"] == "90":
                return way, [m["role"] for m in objects[i + 1:i + 3] if m["depth"] > n["depth"]]
        return None

    files, others = first_row("Files"), first_row("Others")
    check("row-menu.client.the-same-rows", files is not None and files == others, {"with the menu": files, "without": others})

    row = lambda name: next((n for n in objects if n["name"] == name and n["role"] == "90"), None)
    held = out(a, "selected")
    got = menu_by_client(a, c, row("File 5"), "t-r5")
    check("row-menu.client.show-menu.about-that-row", got.get("about") == "r5" and out(a, "selected") == held, got)
    check("row-menu.client.show-menu.under-that-row", got.get("under") is True, got)
    # A chosen row is told as chosen and takes no press from a client; its menu it keeps.
    click(a, "t-r4")
    wait_for(lambda: out(a, "selected") == "r4")
    got = menu_by_client(a, c, row("File 4"), "t-r4")
    check("row-menu.client.show-menu.on-a-chosen-row", got.get("about") == "r4" and "click" not in got["offered"] and out(a, "selected") == "r4", got)
    disabled = row("File 2")
    names = offered(c, disabled) if disabled else None
    check("row-menu.client.show-menu.not-on-a-disabled-row", names is not None and "show menu" not in names, names)


def main():
    if not os.path.exists(BUNDLE):
        check("row-menu.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (its part builds it)")
        return len(failures)
    assistive(True)
    a = App(bundle=BUNDLE, size="460x620", n=0, painter="cpu", cwd=KIT, env={"KIT_WATCH_DRAWN": "t-r1"})
    try:
        a.wait_first_frame(30)
        a.wait_sockets()
        a.inspect.idle(5)
        for part in (client, pressed, nothing_there, scrolled, keyboard, changes, edited, leaving, plain):
            try:
                part(a)
            except Exception as e:  # noqa: BLE001
                check(f"row-menu.{part.__name__}", False, {"error": repr(e)[:800]})
                # The next part starts with no menu open.
                key("Escape")
    finally:
        a.stop()
        assistive(False)
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
