#!/usr/bin/env python3
"""A sidebar's rows dragged into another order (T2060; `Sidebar` with `onReorder`), with the session's
pointer and keyboard in test/app/reorderSidebar.tsx.

- a release between two rows asks the app once for that place; a row goes with its children; the
  selection stays on its row, and a screen reader is told the new place;
- a press that first travels sideways takes its row as one that goes down does;
- a release where the row already is, far beside the list, over another section or after Escape asks
  nothing, and the window is then as it was; a press of 2 points selects;
- a row that is not movable is not taken, and nothing goes before it;
- records that change while a row is held: the place is named by the rows there are at the release, and
  a held row that is gone asks nothing and leaves no room;
- a row held near the bottom scrolls the list, and can be dropped at the end.

Linux, in the shard's session:

    python3 packages/components/test/row_reorder_sidebar.py
"""
import os, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from assistive import assistive  # noqa: E402
from checks import check, failures  # noqa: E402
from driving import key, wait_for  # noqa: E402
from kitapp import App, centre, find, pointer, screenshot, window_rect  # noqa: E402
from reading import bounds, out  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "reorderSidebar.mjs")
ORDER = "documents projects downloads backup"
# The rows' menu (ContextMenu's testID, and its own suffix).
MENU = "places-menu"


def state(a):
    a.inspect.idle(5)
    return {name: out(a, name) for name in ("order", "selected", "asked")}


def said(node):
    """What the window tells a screen reader of its own accord."""
    own = [node.get("label")] if node.get("role") == "status" else []
    return own + [text for child in node.get("children", []) for text in said(child)]


def at(a, row, dx=0, dy=0):
    """A screen point by the middle of a row."""
    x, y, w, h = bounds(a, f"sb-{row}")
    window = window_rect(a.p.pid)
    return int(window["x"] + x + w / 2 + dx), int(window["y"] + y + h / 2 + dy)


def take(a, row, to, steps=8, first=(0, 6)):
    """Presses on `row`, travels `first`, drags on to the screen point `to`, and holds."""
    x, y = at(a, row)
    tx, ty = to
    pointer("move", x, y)
    pointer("down")
    x, y = x + first[0], y + first[1]
    pointer("move", x, y)
    time.sleep(0.03)
    for i in range(1, steps + 1):
        pointer("move", x + (tx - x) * i // steps, y + (ty - y) * i // steps)
        time.sleep(0.03)
    a.inspect.idle(5)


def drop(a):
    pointer("up")
    time.sleep(0.4)
    a.inspect.idle(5)


def shown(a, folder, name):
    """The window as shown, with the pointer where it is."""
    path = os.path.join(folder, f"{name}.png")
    screenshot(a, path)
    with open(path, "rb") as file:
        return file.read()


def reset(a):
    a.inspect.act("do-reset")
    wait_for(lambda: out(a, "order") == ORDER and out(a, "asked") == "" and out(a, "selected") == "projects" and find(a.tree(), "sb-downloads"))
    a.inspect.idle(5)


def pixels(a, folder, name):
    """The window as shown, with the pointer away from the rows."""
    window = window_rect(a.p.pid)
    pointer("move", int(window["x"] + window["width"] - 4), int(window["y"] + 4))
    # A row's hover fades out.
    time.sleep(0.6)
    return shown(a, folder, name)


def moves(a, folder):
    reset(a)
    # The boxes that take the drag are around the list, and cost it none of its pane's height.
    check("row-reorder-sidebar.list.fills-its-pane", bounds(a, "sb-list")[3] == 330, bounds(a, "sb-list"))
    take(a, "downloads", at(a, "projects", dy=-10))
    held = state(a)["asked"]
    drop(a)
    now = state(a)
    check("row-reorder-sidebar.between.asked-once-at-the-release", held == "" and now["asked"] == "downloads>projects" and now["order"] == "documents downloads projects backup", {"held": held, **now})
    check("row-reorder-sidebar.between.the-selection-stays", now["selected"] == "projects", now)
    # Home is the first of the section's five rows.
    told = wait_for(lambda: "Downloads, 3 of 5" in said(a.tree()))
    check("row-reorder-sidebar.between.the-new-place-is-said", bool(told), said(a.tree()))
    reset(a)
    # Its two children close under it, so what was below is two rows higher.
    height = bounds(a, "sb-projects")[3]
    take(a, "documents", at(a, "backup", dy=-10 - 2 * height))
    drop(a)
    now = state(a)
    check("row-reorder-sidebar.parent.goes-with-its-children", now["asked"] == "documents>backup" and now["order"] == "projects downloads documents backup" and bool(find(a.tree(), "sb-invoices")), now)


def sideways(a, folder):
    """A hand that sets off towards the content takes the row too."""
    reset(a)
    take(a, "downloads", at(a, "projects", dy=-10), first=(12, 0))
    drop(a)
    now = state(a)
    check("row-reorder-sidebar.sideways.takes-the-row", now["asked"] == "downloads>projects" and now["selected"] == "projects", now)


def fixed(a, folder):
    reset(a)
    take(a, "projects", at(a, "home", dy=-6))
    drop(a)
    now = state(a)
    check("row-reorder-sidebar.fixed.nothing-goes-before-it", now["asked"] == "projects>documents" and now["order"] == "projects documents downloads backup", now)
    reset(a)
    rest = pixels(a, folder, "fixed-rest")
    window = window_rect(a.p.pid)
    # Held, with the pointer where `pixels` has it: a row that had been taken would be drawn there.
    take(a, "home", (int(window["x"] + window["width"] - 4), int(window["y"] + 4)))
    time.sleep(0.6)
    held = shown(a, folder, "fixed-held")
    drop(a)
    now = state(a)
    check("row-reorder-sidebar.fixed.is-not-drawn-while-held", held == rest, "the window differs from the one at rest")
    check("row-reorder-sidebar.fixed.is-not-taken", now["asked"] == "" and now["order"] == ORDER and now["selected"] == "projects", now)
    check("row-reorder-sidebar.fixed.leaves-the-window-as-it-was", pixels(a, folder, "fixed-after") == rest, now)


def nothing(a, folder):
    reset(a)
    rest = pixels(a, folder, "rest")

    def unchanged(name):
        now = state(a)
        check(f"row-reorder-sidebar.{name}.asks-nothing", now["asked"] == "" and now["order"] == ORDER and now["selected"] == "projects", now)
        check(f"row-reorder-sidebar.{name}.the-window-as-it-was", pixels(a, folder, name) == rest, now)

    take(a, "downloads", at(a, "downloads", dy=8))
    drop(a)
    unchanged("own-place")
    reset(a)
    take(a, "downloads", at(a, "projects", dx=300))
    time.sleep(0.6)
    held = shown(a, folder, "far-aside-held")
    drop(a)
    check("row-reorder-sidebar.far-aside.a-row-was-held", held != rest, "the window while held is the window at rest")
    unchanged("far-aside")
    reset(a)
    take(a, "downloads", at(a, "m0"))
    drop(a)
    unchanged("another-section")
    reset(a)
    take(a, "downloads", at(a, "projects", dy=-10))
    held = shown(a, folder, "escape-held")
    key("Escape")
    time.sleep(0.3)
    drop(a)
    check("row-reorder-sidebar.escape.had-something-to-undo", held != rest, "the window while held is the window at rest")
    unchanged("escape")

    reset(a)
    x, y = at(a, "downloads")
    pointer("move", x, y)
    pointer("down")
    pointer("move", x, y + 2)
    pointer("up")
    now = wait_for(lambda: out(a, "selected") == "downloads") and state(a)
    check("row-reorder-sidebar.short.a-press-of-2-points-selects", bool(now) and now["asked"] == "", state(a))


def changed(a, folder):
    """The records change under a held row."""
    reset(a)
    a.inspect.act("soon-add")
    # Read before the drag: a row standing aside is drawn, and read, away from its place.
    x, y = at(a, "projects", dy=-10)
    height = int(bounds(a, "sb-projects")[3])
    take(a, "downloads", (x, y))
    added = wait_for(lambda: find(a.tree(), "sb-inbox"))
    a.inspect.idle(5)
    # The new row pushed the others down by one, and the pointer goes down with them.
    pointer("move", x, y + height)
    drop(a)
    now = state(a)
    check("row-reorder-sidebar.changed.a-row-added", bool(added) and now["asked"] == "downloads>projects" and now["order"] == "inbox documents downloads projects backup", now)

    reset(a)
    a.inspect.act("soon-gone-before")
    # Held before Projects, which then goes: the pointer does not move again.
    take(a, "downloads", at(a, "projects", dy=-10))
    gone = wait_for(lambda: not find(a.tree(), "sb-projects"))
    a.inspect.idle(5)
    drop(a)
    now = state(a)
    check("row-reorder-sidebar.changed.the-next-row-gone", bool(gone) and now["asked"] == "" and now["order"] == "documents downloads backup", now)

    reset(a)
    a.inspect.act("soon-gone-held")
    x, y = at(a, "projects", dy=-10)
    take(a, "downloads", (x, y))
    gone = wait_for(lambda: not find(a.tree(), "sb-downloads"))
    a.inspect.idle(5)
    # The button is still down as the pointer goes away, so this is what the drag draws.
    held = pixels(a, folder, "gone-held")
    # Released over the rows, where a held row would have named a place.
    pointer("move", x, y)
    drop(a)
    now = state(a)
    check("row-reorder-sidebar.changed.the-held-row-gone-asks-nothing", bool(gone) and now["asked"] == "" and now["order"] == "documents projects backup", now)
    check("row-reorder-sidebar.changed.the-held-row-gone-leaves-no-room", held == pixels(a, folder, "gone-after"), now)


def edge(a, folder):
    reset(a)
    x, _ = at(a, "m0")
    _, top, _, height = bounds(a, "sb-list")
    bottom = int(window_rect(a.p.pid)["y"] + top + height - 6)

    def is_last_shown():
        row = bounds(a, "sb-m29")
        return bool(row) and row[1] + row[3] <= top + height

    before = is_last_shown()
    take(a, "m0", (x, bottom))
    reached = wait_for(is_last_shown)
    check("row-reorder-sidebar.edge.the-list-scrolls-under-a-still-pointer", not before and bool(reached), {"last shown before": before, "last": bounds(a, "sb-m29")})
    drop(a)
    now = state(a)
    check("row-reorder-sidebar.edge.dropped-at-the-end", now["asked"] == "m0>end", now)


def on_menu(a, row, *keys):
    """A secondary press on a row, and these keys in the menu it opens."""
    x, y = centre(a, f"sb-{row}")
    pointer("move", int(x), int(y))
    pointer("rclick")
    there = wait_for(lambda: find(a.tree(), MENU))
    key(*keys)
    return bool(there) and bool(wait_for(lambda: not find(a.tree(), MENU)))


def places_said(a):
    return [text for text in said(a.tree()) if text and " of " in text]


def from_menu(a, folder):
    reset(a)
    went = on_menu(a, "downloads", "Down", "Return")
    told = wait_for(lambda: "Downloads, 3 of 5" in places_said(a))
    check("row-reorder-sidebar.menu.a-move-is-said", went and bool(told), {"said": places_said(a), **state(a)})
    reset(a)
    # A menu closed with nothing chosen: the row another one pushes down later is not said to have moved.
    before = places_said(a)
    went = on_menu(a, "projects", "Escape")
    a.inspect.act("soon-add")
    added = wait_for(lambda: out(a, "order").startswith("inbox"), tries=30)
    a.inspect.idle(5)
    check("row-reorder-sidebar.menu.closed-then-pushed-is-not-said", went and bool(added) and places_said(a) == before, {"before": before, "said": places_said(a), "added": bool(added), "went": went})


def main():
    if not os.path.exists(BUNDLE):
        check("row-reorder-sidebar.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (its part builds it)")
        return len(failures)
    assistive(True)
    a = App(bundle=BUNDLE, size="460x520", n=0, painter="cpu", cwd=KIT)
    try:
        a.wait_first_frame(30)
        a.wait_sockets()
        a.inspect.idle(5)
        with tempfile.TemporaryDirectory() as folder:
            for part in (moves, sideways, fixed, nothing, changed, from_menu, edge):
                try:
                    part(a, folder)
                except Exception as e:  # noqa: BLE001
                    check(f"row-reorder-sidebar.{part.__name__}", False, {"error": repr(e)[:800]})
                    # The next part starts with no button held.
                    pointer("up")
    finally:
        a.stop()
        assistive(False)
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
