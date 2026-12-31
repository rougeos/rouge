#!/usr/bin/env python3
"""A sidebar row's tooltip (`SidebarItem.tooltip`, T1974), with the pointer itself, in
test/app/sidebarTooltip.tsx.

- `sidebar-tooltip.delay`: nothing before a tooltip's delay, then the row's words;
- `.place`: above the row, on its middle;
- `.warm`: on to another row at once, and where its name is cut the tooltip says the name first;
- `.button`: none over the row's button;
- `.edges`: the row's words to its button's edges and to the row's ends, also in a window's pane;
- `.none`: none over a row without one, a heading, the list's margin, or outside;
- `.scroll`: after a scroll under a still pointer, the tooltip of the row now there;
- `.deep`: a row far down a scrolled list has its own;
- `.press`: a press closes it;
- `.said`: a screen reader has it as the row's description and not in its name; a row without one has
  no description.

Pictures, the whole window with the tooltip, light and dark: build/ci-logs/sidebar-tooltip/.
Linux, in the headless session. Exit status: the number of failures."""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.append(os.path.join(KIT, "tests", "conformance"))
from verdicts import check, failures  # noqa: E402
from kitapp import App, centre, find, pointer, window_rect  # noqa: E402

LOGS = os.path.join(KIT, "..", "build", "ci-logs", "sidebar-tooltip")
AWAY = "This disk is not connected"
LONG = "Quarterly Reports and Budgets"


def tip(a, sidebar="st"):
    """The words the sidebar's tooltip shows, or None."""
    n = find(a.tree(), f"{sidebar}-row-tip") or {}
    return n.get("label") if n.get("role") == "tooltip" else None


def move(a, id, dx=0):
    x, y = centre(a, id)
    pointer("move", int(x) + dx, int(y))


def away(a):
    """The pointer off the sidebar, past the time in which a tooltip would follow another at once."""
    window = window_rect(a.p.pid)
    pointer("move", int(window["x"] + 5), int(window["y"] + 5))
    time.sleep(0.7)


def rest(a, id):
    away(a)
    move(a, id)
    time.sleep(1.3)
    return tip(a)


def edges(a, sidebar, row):
    """What the tooltip says with the pointer just inside and just outside the row's button, and just
    inside the row's two ends."""
    box = find(a.tree(), f"{sidebar}-{row}")["bounds"]
    button = find(a.tree(), f"{sidebar}-{row}-remove")["bounds"]
    window = window_rect(a.p.pid)
    said = {}
    for name, x in (("start", box[0] + 2), ("before button", button[0] - 2), ("button start", button[0] + 2),
                    ("button end", button[0] + button[2] - 2), ("after button", button[0] + button[2] + 1)):
        away(a)
        pointer("move", int(window["x"] + x), int(window["y"] + box[1] + box[3] / 2))
        time.sleep(1.2)
        said[name] = tip(a, sidebar)
    return said


def run(a):
    said = {id: find(a.tree(), f"st-{id}") or {} for id in ("away", "long", "plain")}
    check("sidebar-tooltip.said", said["away"].get("description") == AWAY and said["away"].get("label") == "Vault"
          and said["long"].get("label") == LONG and said["long"].get("description") == "Shared with the team" and not said["plain"].get("description"),
          {k: [n.get("label"), n.get("description")] for k, n in said.items()})
    away(a)
    move(a, "st-away")
    time.sleep(0.3)
    early = tip(a)
    time.sleep(1)
    rested = tip(a)
    check("sidebar-tooltip.delay", early is None and rested == AWAY, {"early": early, "rested": rested})
    box, row = (find(a.tree(), "st-row-tip") or {}).get("bounds"), find(a.tree(), "st-away")["bounds"]
    check("sidebar-tooltip.place", bool(box) and box[1] + box[3] <= row[1] + 1 and abs(box[0] + box[2] / 2 - row[0] - row[2] / 2) < 2,
          {"tooltip": box, "row": row})
    for dark in (False, True):
        a.inspect.call("appearance", dark=dark)
        time.sleep(0.4)
        a.inspect.snapshot(os.path.join(LOGS, f"away-{'dark' if dark else 'light'}.png"))
    a.inspect.call("appearance", dark=False)
    move(a, "st-long")
    time.sleep(0.25)
    warm = tip(a)
    check("sidebar-tooltip.warm", warm == f"{LONG}: Shared with the team", warm)
    a.inspect.snapshot(os.path.join(LOGS, "cut-name.png"))
    # From a row whose tooltip shows onto its button.
    rest(a, "st-away")
    move(a, "st-away-remove")
    time.sleep(0.2)
    at_once = tip(a)
    time.sleep(1.2)
    check("sidebar-tooltip.button", at_once is None and tip(a) is None, {"at once": at_once, "rested": tip(a)})
    none = {"plain": rest(a, "st-plain"), "home": rest(a, "st-home")}
    row = find(a.tree(), "st-away")["bounds"]
    none["margin"] = None
    away(a)
    move(a, "st-away", dx=-int(row[2] / 2) - 5)
    time.sleep(1.3)
    none["margin"] = tip(a)
    # The heading, a row's height above the first row.
    away(a)
    x, y = centre(a, "st-home")
    pointer("move", int(x), int(y) - 28)
    time.sleep(1.3)
    none["heading"] = tip(a)
    rest(a, "st-away")
    away(a)
    none["left"] = tip(a)
    check("sidebar-tooltip.none", set(none.values()) == {None}, none)
    for sidebar, words in (("st", AWAY), ("pane", "Not connected")):
        found = edges(a, sidebar, "away")
        check(f"sidebar-tooltip.edges.{sidebar}", found == {"start": words, "before button": words, "button start": None,
                                                           "button end": None, "after button": words}, found)
    before = rest(a, "st-away")
    a.inspect.call("scroll", id="st-list", y=28)
    time.sleep(0.8)
    after = tip(a)
    check("sidebar-tooltip.scroll", before == AWAY and after == f"{LONG}: Shared with the team", {"before": before, "after": after})
    away(a)
    # "deep" is the 36th row, and the heading a row before them.
    a.inspect.call("scroll", id="st-list", y=30 * 28)
    a.inspect.idle(5)
    deep = rest(a, "st-deep")
    check("sidebar-tooltip.deep", deep == "Far down", deep)
    a.inspect.call("scroll", id="st-list", y=0)
    a.inspect.idle(5)
    before = rest(a, "st-kept")
    pointer("down")
    pointer("up")
    time.sleep(0.4)
    check("sidebar-tooltip.press", before == "Kept here" and tip(a) is None, {"before": before, "after": tip(a)})


def main():
    os.makedirs(LOGS, exist_ok=True)
    a = App(bundle=os.path.join(HERE, "app", "dist", "sidebarTooltip.mjs"), size="720x480", n=0, painter="cpu", cwd=KIT)
    try:
        a.wait_first_frame(30)
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.3)
        run(a)
    finally:
        a.stop()
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
