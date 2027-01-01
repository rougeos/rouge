#!/usr/bin/env python3
"""The menu of a sidebar's rows (T2060; `ContextMenu` with `entries` made for the rows, around a
`Sidebar`), with the session's pointer and keyboard in test/app/rowMenuSidebar.tsx.

- a secondary press on a row that is not selected is about that row alone: the selection stays, the app
  is told of none, and the row is outlined, the only ring there is, until the menu closes; so on a
  nested row, and with `chevron="icon"` under a `topInset`; on the selected row nothing is outlined;
- on a heading and on a disabled row no menu opens and no entries are asked for, and a press on a
  disabled row selects nothing; under the rows the menu is about none;
- the chevron and a trailing action keep what a press on them does;
- a row that opens nothing (`isOpenable`) is never selected, by the pointer or the keys; it has its
  menu; the keyboard's ring goes there alone, the menu key is about it, and it goes back to the
  selection when the app selects another row, when the sidebar loses the focus, and when the row opens
  again or goes;
- with no row selected, the keyboard's focus is on the first row: its ring, no ring of the sidebar's, the
  reader told of that row, not selected; Down, Return and Space choose it, Up goes to the last row, a
  pointer's press shows no ring; an empty sidebar draws the ring inside its edge (T2560);
- the menu moves neither the scroll nor the selection, and a cell edited elsewhere ends as usual;
- in no frame as the menu goes does the selection of an `accent` sidebar lose the focused look (T2863);
- a sidebar in a ContextMenu with a plain list opens that list as before.

Linux, in the shard's session:

    python3 packages/components/test/row_menu_sidebar.py
"""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from assistive import assistive  # noqa: E402
from atspi import Client  # noqa: E402
from checks import check, failures  # noqa: E402
from driving import click, key, wait_for  # noqa: E402
from kitapp import App, find, pointer, window_rect  # noqa: E402
from reading import bounds, focused, in_view, out  # noqa: E402
from row_menu import (  # noqa: E402
    MENU, about, apart, choose, closed, dismiss, ground, kept_focus, menu_by_client, none_opens, opened, painted, ringed, secondary, secondary_on,
)

BUNDLE = os.path.join(HERE, "app", "dist", "rowMenuSidebar.mjs")
# What the app does "soon", and the frames that follow (SOON_MS, rowMenuSidebar.tsx).
SOON_S = 2.2
ROWS = ("home", "docs", "a", "b", "projects", "vault", "off", "downloads")


def places(a, *rows):
    """Where these rows are. An open menu is all that the tree holds: read it before."""
    return {row: bounds(a, f"sb-{row}") for row in rows or ROWS if bounds(a, f"sb-{row}")}


def state(a):
    return {"selected": out(a, "selected"), "told": out(a, "told")}


def forget(a):
    a.inspect.act("do-forget")
    wait_for(lambda: out(a, "told") == "" and out(a, "done") == "")


def is_under(menu, row):
    return bool(menu and row) and abs(menu[0] - row[0]) <= 2 and 0 <= menu[1] - (row[1] + row[3]) <= 4


def outline_of(a, row, rows):
    """The rows ringed while the menu a secondary press on `row` opens is there, and what it is about."""
    secondary_on(a, f"sb-{row}")
    seen, rings = opened(a), ringed(a, rows)
    dismiss(a)
    return seen, rings


def pressed(a):
    rows = places(a)
    at = secondary_on(a, "sb-projects")
    seen, menu, rings = opened(a), bounds(a, MENU), ringed(a, rows)
    check("row-menu-sidebar.unselected.about-that-row", seen == "projects", seen)
    check("row-menu-sidebar.opens-at-the-pointer", bool(menu) and abs(menu[0] - at[0]) < 1.5 and abs(menu[1] - at[1]) < 1.5, {"pointer": at, "menu": menu})
    check("row-menu-sidebar.unselected.outlined-alone", rings == ["projects"], rings)
    did, rings = choose(a), ringed(a, rows)
    check("row-menu-sidebar.unselected.acts-on-that-row", did == "act:projects" and state(a) == {"selected": "home", "told": ""}, {"done": did, **state(a)})
    check("row-menu-sidebar.closed.no-outline", rings == [] and focused(a) == ["sb"], {"rings": rings, "focused": focused(a)})

    seen, rings = outline_of(a, "home", rows)
    check("row-menu-sidebar.selected.about-it-no-ring", seen == "home" and rings == [], {"about": seen, "rings": rings})
    seen, rings = outline_of(a, "b", rows)
    check("row-menu-sidebar.nested.outlined", seen == "b" and rings == ["b"], {"about": seen, "rings": rings})

    # The room beside the selection's fill is the row's.
    x, y, _, h = bounds(a, "sb-projects")
    secondary(a, x - 6, y + h / 2)
    check("row-menu-sidebar.beside-the-fill.is-the-rows", opened(a) == "projects", about(a))
    dismiss(a)


def client(a):
    c = Client(a.p.pid)
    time.sleep(1.0)
    objects = c.walk()
    row = lambda name: next((n for n in objects if n["name"] == name and "Action" in n["ifaces"]), None)
    held = state(a)
    got = menu_by_client(a, c, row("Projects"), "sb-projects")
    check("row-menu-sidebar.client.show-menu.about-that-row", got.get("about") == "projects" and state(a) == held, got)
    check("row-menu-sidebar.client.show-menu.under-that-row", got.get("under") is True, got)


def nothing_there(a):
    x, y, w, _ = bounds(a, "sb-home")
    ok, seen = none_opens(a, lambda: secondary(a, x + w / 2, y - 8))
    check("row-menu-sidebar.heading.no-menu", ok, seen)
    ok, seen = none_opens(a, lambda: secondary_on(a, "sb-off"))
    check("row-menu-sidebar.disabled.no-menu", ok, seen)
    forget(a)
    click(a, "sb-off")
    a.inspect.idle(5)
    check("row-menu-sidebar.disabled.a-press-selects-nothing", state(a) == {"selected": "home", "told": ""}, state(a))


def leaving(a):
    """With the `accent` look, the one whose selection shows the focus (T2863)."""
    a.inspect.act("do-variant")
    a.inspect.idle(5)
    click(a, "sb-home")
    kept_focus(a, "row-menu-sidebar.closing", "sb-home", (("another-row", "sb-projects"), ("selected-row", "sb-home")), (420, 100))


def primary(a):
    """The chevron and a trailing action, by both buttons."""
    forget(a)
    secondary_on(a, "sb-docs-disclosure")
    seen = opened(a)
    dismiss(a)
    a.inspect.idle(5)
    check("row-menu-sidebar.chevron.secondary-is-the-rows", seen == "docs" and bool(find(a.tree(), "sb-a")), {"about": seen})
    click(a, "sb-docs-disclosure")
    shut = wait_for(lambda: not find(a.tree(), "sb-a"))
    click(a, "sb-docs-disclosure")
    again = wait_for(lambda: find(a.tree(), "sb-a"))
    check("row-menu-sidebar.chevron.primary-as-before", bool(shut and again) and state(a) == {"selected": "home", "told": ""}, state(a))
    click(a, "sb-vault-eject")
    did = wait_for(lambda: out(a, "done"))
    check("row-menu-sidebar.action.primary-as-before", did == "eject:vault" and state(a) == {"selected": "home", "told": ""}, {"done": did, **state(a)})


def away_pointer(a):
    forget(a)
    rows = places(a)
    click(a, "sb-vault")
    a.inspect.idle(5)
    check("row-menu-sidebar.away.a-press-selects-nothing", state(a) == {"selected": "home", "told": ""} and focused(a) == ["sb"], {**state(a), "focused": focused(a)})
    secondary_on(a, "sb-vault")
    seen, rings = opened(a), ringed(a, rows)
    check("row-menu-sidebar.away.has-its-menu", seen == "vault" and rings == ["vault"], {"about": seen, "rings": rings})
    did = choose(a)
    check("row-menu-sidebar.away.acts-on-it", did == "act:vault" and state(a) == {"selected": "home", "told": ""}, {"done": did, **state(a)})


def away_keys(a):
    a.inspect.act("do-projects")
    wait_for(lambda: out(a, "selected") == "projects")
    click(a, "sb-projects")
    forget(a)
    rows = places(a)
    key("Down")
    rings = wait_for(lambda: ringed(a, rows) == ["vault"]) and ringed(a, rows)
    check("row-menu-sidebar.keys.ring-alone-on-the-away-row", rings == ["vault"] and state(a) == {"selected": "projects", "told": ""}, {"rings": ringed(a, rows), **state(a)})
    key("Return")
    key("space")
    a.inspect.idle(5)
    check("row-menu-sidebar.keys.return-and-space-do-nothing", state(a) == {"selected": "projects", "told": ""} and out(a, "done") == "" and not find(a.tree(), MENU), {**state(a), "done": out(a, "done")})
    for name, keys in (("shift-f10", "shift+F10"), ("menu-key", "Menu")):
        forget(a)
        key(keys)
        # The menu covers the rows under the one it is about.
        seen, menu, rings = opened(a), bounds(a, MENU), ringed(a, {row: rows[row] for row in ROWS[:6]})
        check(f"row-menu-sidebar.{name}.about-the-ringed-row", seen == "vault" and is_under(menu, rows["vault"]), {"about": seen, "menu": menu, "row": rows["vault"]})
        check(f"row-menu-sidebar.{name}.its-ring", rings == ["vault"], rings)
        key("Return")
        went, did = bool(closed(a)), out(a, "done")
        check(f"row-menu-sidebar.{name}.acts-on-it", went and did == "act:vault" and ringed(a, rows) == ["vault"], {"done": did, "rings": ringed(a, rows)})
        if not went:
            dismiss(a)
    # Under a menu about no row, the ring is nowhere.
    a.inspect.act("do-few")
    wait_for(lambda: not find(a.tree(), "sb-m0"))
    few = places(a)
    x, y, w, h = bounds(a, "sb")
    secondary(a, x + w / 2, y + h - 6)
    under = opened(a), ringed(a, few)
    dismiss(a)
    a.inspect.act("do-all")
    wait_for(lambda: find(a.tree(), "sb-m0"))
    check("row-menu-sidebar.under-the-rows.about-none", under == ("none", []), under)
    # Down goes on from the ring, over the disabled row; the selection follows again.
    click(a, "sb-projects")
    forget(a)
    key("Down")
    key("Down")
    wait_for(lambda: out(a, "selected") == "downloads")
    check("row-menu-sidebar.keys.down-goes-on-from-the-ring", state(a) == {"selected": "downloads", "told": "downloads,"} and ringed(a, rows) == ["downloads"], {**state(a), "rings": ringed(a, rows)})
    forget(a)
    key("Up")
    a.inspect.idle(5)
    check("row-menu-sidebar.keys.up-stops-there-too", ringed(a, rows) == ["vault"] and state(a) == {"selected": "downloads", "told": ""}, {**state(a), "rings": ringed(a, rows)})
    forget(a)
    key("Home")
    wait_for(lambda: out(a, "selected") == "home")
    key("v")
    a.inspect.idle(5)
    check("row-menu-sidebar.keys.typing-stops-there", ringed(a, rows) == ["vault"] and out(a, "selected") == "home", {**state(a), "rings": ringed(a, rows)})


def stand_on_vault(a):
    """The selection on Projects, the keyboard's ring on the away row under it."""
    a.inspect.act("do-away")
    a.inspect.act("do-projects")
    wait_for(lambda: out(a, "selected") == "projects" and find(a.tree(), "sb-vault"))
    click(a, "sb-projects")
    key("Down")
    a.inspect.idle(5)
    return places(a)


def ring_returns(a):
    rows = stand_on_vault(a)
    had = ringed(a, rows)
    # The table takes the focus, and the away row gives it back without selecting.
    click(a, "t-f0")
    click(a, "sb-vault")
    forget(a)
    key("Down")
    a.inspect.idle(5)
    check("row-menu-sidebar.ring.starts-at-the-selection-after-focus-left", had == ["vault"] and ringed(a, rows) == ["vault"] and out(a, "told") == "", {"had": had, "rings": ringed(a, rows), **state(a)})
    rows = stand_on_vault(a)
    a.inspect.act("soon-home")
    time.sleep(SOON_S)
    a.inspect.idle(5)
    check("row-menu-sidebar.ring.follows-the-apps-selection", ringed(a, rows) == ["home"], ringed(a, rows))
    rows = stand_on_vault(a)
    a.inspect.act("soon-here")
    time.sleep(SOON_S)
    a.inspect.idle(5)
    opens = ringed(a, rows)
    # It opens nothing again: the ring does not come back to it by itself.
    a.inspect.act("do-away")
    a.inspect.idle(5)
    check("row-menu-sidebar.ring.back-when-the-row-opens", opens == ["projects"] and ringed(a, rows) == ["projects"], {"open": opens, "away again": ringed(a, rows)})
    stand_on_vault(a)
    a.inspect.act("soon-gone")
    time.sleep(SOON_S)
    a.inspect.idle(5)
    rows = places(a)
    check("row-menu-sidebar.ring.back-when-the-row-goes", "vault" not in rows and ringed(a, rows) == ["projects"], ringed(a, rows))
    a.inspect.act("do-away")
    wait_for(lambda: find(a.tree(), "sb-vault"))


def scrolled(a):
    a.inspect.act("do-home")
    a.inspect.call("scroll", id="sb-list", y=300)
    a.inspect.idle(5)
    forget(a)
    before = bounds(a, "sb-m8")
    secondary_on(a, "sb-m8")
    seen = opened(a)
    dismiss(a)
    a.inspect.idle(5)
    after = bounds(a, "sb-m8")
    check("row-menu-sidebar.scrolled.neither-scroll-nor-selection-moves", seen == "m8" and before == after and state(a) == {"selected": "home", "told": ""}, {"about": seen, "before": before, "after": after, **state(a)})
    # The keyboard's row is out of view: the key brings it back.
    click(a, "sb-m8")
    a.inspect.call("scroll", id="sb-list", y=0)
    a.inspect.idle(5)
    away = bool(wait_for(lambda: not in_view(a, "sb-list", "sb-m8")[0]))
    key("shift+F10")
    seen, menu = opened(a), bounds(a, MENU)
    dismiss(a)
    is_shown, where = in_view(a, "sb-list", "sb-m8")
    check("row-menu-sidebar.key.brings-the-row-into-view", away and seen == "m8" and is_shown and is_under(menu, where[1]), {"was away": away, "about": seen, "menu": menu, "list, row": where})
    a.inspect.call("scroll", id="sb-list", y=0)
    a.inspect.act("do-none")
    wait_for(lambda: out(a, "selected") == "")
    forget(a)
    key("shift+F10")
    seen = opened(a)
    did = choose(a)
    check("row-menu-sidebar.key.nothing-selected", seen == "none" and did == "new:", {"about": seen, "done": did})


def edited(a):
    a.inspect.act("do-home")
    a.inspect.act("do-edit")
    wait_for(lambda: focused(a) == ["t-edit"])
    before = out(a, "commits")
    secondary_on(a, "sb-projects")
    seen = opened(a)
    dismiss(a)
    a.inspect.idle(5)
    check("row-menu-sidebar.a-field-elsewhere-ends-as-usual", seen == "projects" and before == "0" and out(a, "commits") == "1" and not find(a.tree(), "t-edit") and focused(a) == ["sb"], {"about": seen, "commits": out(a, "commits"), "focused": focused(a)})


def variant(a):
    """`chevron="icon"` under a `topInset`: the outline is still the row's."""
    a.inspect.act("do-variant")
    a.inspect.idle(5)
    wait_for(lambda: find(a.tree(), "sb-a"))
    rows = places(a)
    seen = [outline_of(a, row, rows) for row in ("docs", "b")]
    check("row-menu-sidebar.icon-chevron-and-top-inset.outlined", seen == [("docs", ["docs"]), ("b", ["b"])], seen)
    accent(a)


def accent(a):
    """The accent look (`variant`): while the ring is on the away row, the selected row gives up the
    accent, which would be a second mark of the keyboard."""
    a.inspect.act("do-projects")
    wait_for(lambda: out(a, "selected") == "projects")
    click(a, "sb-projects")
    rows = places(a)
    held = ground(a, rows["projects"])
    key("Down")
    a.inspect.idle(5)
    gray, rings = ground(a, rows["projects"]), ringed(a, rows)
    key("Up")
    a.inspect.idle(5)
    back = ground(a, rows["projects"])
    check("row-menu-sidebar.accent.one-mark-of-the-keyboard", apart(held, gray) > 40 and apart(held, back) <= 2 and rings == ["vault"], {"focused": held, "ring away": gray, "back": back, "rings": rings})


def plain(a):
    at = secondary_on(a, "p-one")
    menu = wait_for(lambda: bounds(a, "plain-menu"))
    key("Down", "Return")
    chose = wait_for(lambda: out(a, "plain"))
    check("row-menu-sidebar.plain-list.as-before", bool(menu) and abs(menu[0] - at[0]) < 1.5 and abs(menu[1] - at[1]) < 1.5 and chose == "cut", {"pointer": at, "menu": menu, "chose": chose})


def edges(a):
    """The colors on both sides of the middle of the sidebar's four edges, clear of its rows."""
    x, y, w, h = bounds(a, "sb")
    at = painted(a)
    spots = {"left": [(x + d, y + h / 2) for d in range(-4, 5)], "right": [(x + w + d, y + h / 2) for d in range(-4, 5)],
             "top": [(x + 4, y + d) for d in range(-4, 5)], "bottom": [(x + 4, y + h + d) for d in range(-4, 5)]}
    return {side: [at(px, py) for px, py in points] for side, points in spots.items()}


def ringed_edges(a, rest):
    now = edges(a)
    return [side for side in rest if any(apart(p, q) > 8 for p, q in zip(rest[side], now[side]))]


def unplaced(a):
    """No row selected, the focus brought to the sidebar by the keyboard."""
    a.inspect.act("do-away")
    a.inspect.act("do-home")
    wait_for(lambda: out(a, "selected") == "home")

    def arrive():
        a.inspect.act("do-none")
        wait_for(lambda: out(a, "selected") == "")
        forget(a)
        key("shift+Tab")
        key("Tab")
        wait_for(lambda: focused(a) != [], tries=4)
        a.inspect.idle(5)

    a.inspect.act("do-none")
    click(a, "t-f0")
    a.inspect.idle(5)
    rest = edges(a)
    click(a, "sb-home")
    c = Client(a.p.pid)
    time.sleep(1.0)
    a.inspect.act("do-none")
    forget(a)
    key("shift+Tab")
    with c.events() as events:
        key("Tab")
        a.inspect.idle(5)
    heard = [line.split(":")[0].strip() for line in events.lines if "StateChanged ('focused', 1" in line]
    rows = places(a)
    rings, around = ringed(a, rows), ringed_edges(a, rest)
    check("row-menu-sidebar.unplaced.ring-on-the-first-row", rings == ["home"] and state(a) == {"selected": "", "told": ""}, {"rings": rings, **state(a)})
    check("row-menu-sidebar.unplaced.no-ring-around", around == [], around)
    # AT-SPI's state 23 is "selected".
    # Read again: its states as they are now, with nothing selected.
    row = c.node(heard[-1]) if heard else None
    check("row-menu-sidebar.unplaced.reader-hears-the-row", bool(row) and row["name"] == "Home" and 23 not in row["states"], row)
    for name, press in (("down", "Down"), ("return", "Return"), ("space", "space")):
        arrive()
        # A space within a second of a typed letter goes on that name.
        time.sleep(1.2)
        key(press)
        wait_for(lambda: out(a, "told") == "home,")
        check(f"row-menu-sidebar.unplaced.{name}-chooses-it", state(a) == {"selected": "home", "told": "home,"}, state(a))
    arrive()
    key("Up")
    wait_for(lambda: out(a, "selected") == "m29")
    check("row-menu-sidebar.unplaced.up-goes-to-the-last", out(a, "selected") == "m29", state(a))
    a.inspect.call("scroll", id="sb-list", y=0)
    a.inspect.act("do-none")
    click(a, "t-f0")
    x, y, w, h = bounds(a, "sb-off")
    pointer("move", int(window_rect(a.p.pid)["x"] + x + w / 2), int(window_rect(a.p.pid)["y"] + y + h / 2))
    pointer("click")
    a.inspect.idle(5)
    rings = ringed(a, places(a))
    check("row-menu-sidebar.unplaced.pointer-shows-no-ring", focused(a) == ["sb"] and rings == [] and ringed_edges(a, rest) == [], {"focused": focused(a), "rings": rings})
    # Nothing to stand on.
    a.inspect.act("do-empty")
    wait_for(lambda: not find(a.tree(), "sb-home"))
    click(a, "t-f0")
    a.inspect.idle(5)
    rest = edges(a)
    key("shift+Tab")
    wait_for(lambda: focused(a) == ["sb"], tries=4)
    a.inspect.idle(5)
    around = ringed_edges(a, rest)
    check("row-menu-sidebar.empty.ring-inside-all-four-edges", focused(a) == ["sb"] and around == ["left", "right", "top", "bottom"], {"focused": focused(a), "edges": around})


def main():
    if not os.path.exists(BUNDLE):
        check("row-menu-sidebar.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (its part builds it)")
        return len(failures)
    assistive(True)
    a = App(bundle=BUNDLE, size="460x900", n=0, painter="cpu", cwd=KIT, env={"KIT_WATCH_DRAWN": "sb-home"})
    try:
        a.wait_first_frame(30)
        a.wait_sockets()
        a.inspect.idle(5)
        for part in (client, pressed, nothing_there, primary, away_pointer, away_keys, ring_returns, scrolled, edited, variant, leaving, plain, unplaced):
            try:
                part(a)
            except Exception as e:  # noqa: BLE001
                check(f"row-menu-sidebar.{part.__name__}", False, {"error": repr(e)[:800]})
                # The next part starts with no menu open.
                key("Escape")
    finally:
        a.stop()
        assistive(False)
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
