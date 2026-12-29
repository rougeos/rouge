#!/usr/bin/env python3
"""The menu of a list's rows and of a grid of icons' items (T2539), as the table's (row_menu.py, whose
helpers these are), with the session's pointer and keyboard in test/app/rowMenuItems.tsx. Each check
runs for the list and then for the grid:

- a secondary press on an item that is not selected is about that item alone: the selection stays, and
  the item is outlined, the only ring there is; on one of several selected it is about all of them;
- under the last item, beside it in the grid's last line, between two lines of the grid and with no
  items it is about none, and never about the selection; a disabled item opens no menu;
- in a list or grid that has just scrolled it is about the item under the pointer;
- the menu key and Shift F10 are about the selection, under the keyboard's item, which comes into view;
- an item that goes or is disabled closes the menu about it, as other content does; another one does
  not; items in another order leave it with the items it opened for;
- while a name is edited a press in the field or on the edited item opens nothing, and one on another
  item ends the edit, keeps the typed text and opens nothing.

Linux, in the shard's session:

    python3 packages/components/test/row_menu_items.py
"""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from row_menu import (KIT, MENU, SOON_S, about, apart, choose, dismiss, is_under, none_opens, opened, painted,  # noqa: E402
                      places, secondary, secondary_on)
from assistive import assistive  # noqa: E402
from checks import check, failures  # noqa: E402
from driving import click, key, modclick, typed, wait_for  # noqa: E402
from kitapp import App, find, pointer, window_rect  # noqa: E402
from reading import bounds, focused, in_view, node, out, walk  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "rowMenuItems.mjs")
# The control under test, as its checks name it, and the role of one of its items.
KIND = ["list", "option"]


def named(name):
    return f"row-menu-{KIND[0]}.{name}"


def ringed(a, items):
    """Which of these items (`places`) have a ring at their start edge."""
    at = painted(a)
    return [k for k, (x, y, _, h) in items.items() if apart(at(x + 1, y + h / 2), at(x + 5, y + h / 2)) > 8]


def about_none(a, name, x, y):
    """A press at a point where there is no item."""
    a.inspect.act("do-forget")
    secondary(a, x, y)
    seen = opened(a)
    did = seen and choose(a)
    check(named(name), seen == "none" and did == "new:", {"about": seen, "done": did, "selected": out(a, "selected")})


def pressed(a):
    click(a, "t-r1")
    items = places(a, "r0", "r1", "r3", "r4", "r5")
    had = focused(a)
    at = secondary_on(a, "t-r5")
    seen, menu, rings = opened(a), bounds(a, MENU), ringed(a, items)
    check(named("unselected.about-that-item"), seen == "r5", seen)
    check(named("opens-at-the-pointer"), bool(menu) and abs(menu[0] - at[0]) < 1.5 and abs(menu[1] - at[1]) < 1.5, {"pointer": at, "menu": menu})
    check(named("unselected.outlined-alone"), rings == ["r5"], rings)
    did = choose(a)
    check(named("unselected.acts-on-that-item"), did == "act:r5" and out(a, "selected") == "r1", {"done": did, "selected": out(a, "selected")})
    rings = ringed(a, items)
    check(named("closed.no-outline"), rings == [] and focused(a) == ["t"], {"rings": rings, "had": had, "focused": focused(a)})
    modclick(a, "t-r3", "ctrl"), modclick(a, "t-r4", "ctrl")
    before = out(a, "selected")
    secondary_on(a, "t-r3")
    seen, rings = opened(a), ringed(a, items)
    check(named("selected.about-all"), seen == "r1+r3+r4" and rings == [], {"about": seen, "rings": rings})
    did = choose(a)
    check(named("selected.acts-on-all"), did == "act:r1+r3+r4" and out(a, "selected") == before == "r1+r3+r4", {"done": did, "selected": out(a, "selected")})
    secondary_on(a, "t-r5")
    seen = opened(a)
    dismiss(a)
    check(named("beside-several.about-that-item"), seen == "r5" and out(a, "selected") == before, {"about": seen, "selected": out(a, "selected")})
    ok, seen = none_opens(a, lambda: secondary_on(a, "t-r2"))
    check(named("disabled.no-menu"), ok, seen)


def nothing_there(a):
    click(a, "t-r1")
    a.inspect.act("do-few")
    wait_for(lambda: not find(a.tree(), "t-r4"))
    a.inspect.idle(5)
    x, y, w, h = bounds(a, "t")
    about_none(a, "under-the-items.about-none", x + w / 2, y + h - 30)
    if KIND[0] == "grid":
        first, last = bounds(a, "t-r0"), bounds(a, "t-r3")
        about_none(a, "beside-the-last.about-none", last[0] + last[2] * 2.5, last[1] + last[3] / 2)
        about_none(a, "between-two-lines.about-none", first[0] + first[2] / 2, first[1] + first[3] + 4)
    a.inspect.act("do-empty")
    wait_for(lambda: not find(a.tree(), "t-r1"))
    x, y, w, h = bounds(a, "t")
    about_none(a, "no-items.about-none", x + w / 2, y + h - 40)
    a.inspect.act("do-forget")
    key("shift+F10")
    seen = opened(a)
    did = seen and choose(a)
    check(named("no-items.by-the-key"), seen == "none" and did == "new:", {"about": seen, "done": did})
    a.inspect.act("do-all")
    wait_for(lambda: find(a.tree(), "t-r5"))


def scrolled(a):
    click(a, "t-r1")
    lx, ly, lw, _ = bounds(a, "t-list")
    seen = []
    for turn, y in enumerate([240, 720, 96, 456, 312, 0, 576, 168]):
        px, py = lx + lw / 2, ly + 60 + 13 * turn
        o = window_rect(a.p.pid)
        pointer("move", int(o["x"] + px), int(o["y"] + py))
        a.inspect.idle(5)
        a.inspect.call("scroll", id="t-list", y=y)
        pointer("rclick")
        item = opened(a)
        dismiss(a)
        a.inspect.idle(5)
        under = next((c["id"][2:] for c in walk(node(a, "t-list")) if c.get("role") == KIND[1]
                      and c["bounds"][0] <= int(px) < c["bounds"][0] + c["bounds"][2] and c["bounds"][1] <= int(py) < c["bounds"][1] + c["bounds"][3]), "none")
        seen.append({"about": item, "under": under})
    check(named("scrolled.the-item-under-the-pointer"), all(s["about"] == s["under"] for s in seen) and len({s["about"] for s in seen} - {"none"}) > 3, seen)
    check(named("scrolled.the-selection-stays"), out(a, "selected") == "r1", out(a, "selected"))
    a.inspect.call("scroll", id="t-list", y=0)
    a.inspect.idle(5)


def keyboard(a):
    click(a, "t-r3"), modclick(a, "t-r4", "ctrl")
    items = places(a, "r1", "r3", "r4", "r5")
    for name, keys in (("shift-f10", "shift+F10"), ("menu-key", "Menu")):
        a.inspect.act("do-forget")
        key(keys)
        seen, menu, rings = opened(a), bounds(a, MENU), ringed(a, items)
        check(named(f"{name}.about-the-selection"), seen == "r3+r4", seen)
        check(named(f"{name}.under-the-keyboards-item"), is_under(menu, items["r4"]), {"menu": menu, "item": items["r4"]})
        check(named(f"{name}.no-ring"), rings == [], rings)
        key("Return")
        went, did = bool(wait_for(lambda: not find(a.tree(), MENU))), out(a, "done")
        check(named(f"{name}.acts-on-the-selection"), went and did == "act:r3+r4" and focused(a) == ["t"], {"closed": went, "done": did, "focused": focused(a)})
        if not went:
            dismiss(a)
    a.inspect.call("scroll", id="t-list", y=900)
    a.inspect.idle(5)
    away = bool(wait_for(lambda: not in_view(a, "t-list", "t-r4")[0]))
    key("shift+F10")
    seen, menu = opened(a), bounds(a, MENU)
    dismiss(a)
    is_shown, where = in_view(a, "t-list", "t-r4")
    check(named("key.brings-the-item-into-view"), away and seen == "r3+r4" and is_shown and is_under(menu, where[1]), {"was away": away, "about": seen, "menu": menu, "list, item": where})
    a.inspect.call("scroll", id="t-list", y=0)
    a.inspect.act("do-none")
    wait_for(lambda: out(a, "selected") == "")
    a.inspect.act("do-forget")
    key("shift+F10")
    seen = opened(a)
    did = seen and choose(a)
    check(named("key.nothing-selected"), seen == "none" and did == "new:", {"focused": focused(a), "about": seen, "done": did})


def changes(a):
    click(a, "t-r1")
    a.inspect.act("soon-remove-r9")
    secondary_on(a, "t-r5")
    first = opened(a)
    time.sleep(SOON_S)
    then = about(a)
    dismiss(a)
    check(named("another-item-goes.stays"), first == then == "r5" and not find(a.tree(), "t-r9"), {"first": first, "then": then})
    a.inspect.act("do-forget")
    for name, button, item in (("its-item-goes", "soon-remove-r5", "r5"), ("its-item-is-disabled", "soon-shut-r6", "r6")):
        a.inspect.act(button)
        secondary_on(a, f"t-{item}")
        first = opened(a)
        gone = wait_for(lambda: not find(a.tree(), MENU), 20)
        check(named(f"{name}.closes"), first == item and gone and out(a, "done") == "", {"first": first, "after": about(a), "done": out(a, "done")})
        if not gone:
            dismiss(a)
    a.inspect.act("do-all")
    wait_for(lambda: find(a.tree(), "t-r5"))
    click(a, "t-r3"), modclick(a, "t-r4", "ctrl")
    a.inspect.act("soon-reverse")
    secondary_on(a, "t-r3")
    first = opened(a)
    time.sleep(SOON_S)
    then = about(a)
    did = then and choose(a)
    check(named("reversed.the-same-items"), first == then == "r3+r4" and did == "act:r3+r4", {"first": first, "then": then, "done": did})
    key("shift+F10")
    seen = opened(a)
    dismiss(a)
    check(named("reversed.the-order-shown"), seen == "r4+r3", seen)
    a.inspect.act("do-all")
    a.inspect.call("scroll", id="t-list", y=0)
    wait_for(lambda: find(a.tree(), "t-r5"))
    a.inspect.act("do-forget")
    a.inspect.act("soon-folder")
    secondary_on(a, "t-r5")
    first = opened(a)
    gone = wait_for(lambda: not find(a.tree(), MENU), 20)
    check(named("other-content.closes"), first == "r5" and gone and out(a, "done") == "" and bool(find(a.tree(), "t-n5")), {"first": first, "after": about(a), "done": out(a, "done")})
    if not gone:
        dismiss(a)
    a.inspect.act("do-all")
    wait_for(lambda: find(a.tree(), "t-r5"))


def edited(a):
    a.inspect.act("do-edit")
    wait_for(lambda: focused(a) == ["t-edit"])
    typed("xy")
    draft = out(a, "draft")
    check(named("edited.typed"), "xy" in draft, draft)
    # In the field, the press is the field's, whose own menu may open: not the items'.
    secondary_on(a, "t-edit")
    time.sleep(0.5)
    seen = about(a)
    check(named("edited.in-the-field.not-the-items-menu"), seen is None and out(a, "draft") == draft, {"menu": seen, "draft": out(a, "draft")})
    key("Escape")
    time.sleep(0.3)
    if not find(a.tree(), "t-edit"):
        a.inspect.act("do-edit")
        wait_for(lambda: focused(a) == ["t-edit"])
        typed("xy")
        draft = out(a, "draft")
    # On the edited item, clear of the field: the list's start, the grid's icon.
    x, y, w, h = bounds(a, "t-r1")
    point = (x + 2, y + h / 2) if KIND[0] == "list" else (x + w / 2, y + 24)
    ok, seen = none_opens(a, lambda: secondary(a, *point))
    kept = out(a, "draft") or out(a, "saved")
    check(named("edited.on-its-item.no-menu"), ok and kept == draft, {**seen, "text": kept, "typed": draft})
    if not find(a.tree(), "t-edit"):
        a.inspect.act("do-edit")
        wait_for(lambda: focused(a) == ["t-edit"])
        typed("xy")
        draft = out(a, "draft")
    ok, seen = none_opens(a, lambda: secondary_on(a, "t-r5"))
    check(named("edited.another-item.ends-the-edit"), ok and not find(a.tree(), "t-edit") and out(a, "saved") == draft, {**seen, "saved": out(a, "saved"), "typed": draft})
    secondary_on(a, "t-r5")
    check(named("edited.then-opens"), opened(a) == "r5", about(a))
    dismiss(a)


def main():
    if not os.path.exists(BUNDLE):
        check("row-menu-items.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (its part builds it)")
        return len(failures)
    assistive(True)
    a = App(bundle=BUNDLE, size="640x620", n=0, painter="cpu", cwd=KIT)
    try:
        a.wait_first_frame(30)
        a.wait_sockets()
        a.inspect.idle(5)
        for kind, role in (("list", "option"), ("grid", "gridcell" if sys.platform == "darwin" else "option")):
            KIND[:] = [kind, role]
            if kind == "grid":
                a.inspect.act("do-grid")
                wait_for(lambda: find(a.tree(), "t-r5"))
                a.inspect.idle(5)
            for part in (pressed, nothing_there, scrolled, keyboard, changes, edited):
                try:
                    part(a)
                except Exception as e:  # noqa: BLE001
                    check(named(part.__name__), False, {"error": repr(e)[:800]})
                    key("Escape")
                    a.inspect.act("do-all")
    finally:
        a.stop()
        assistive(False)
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
