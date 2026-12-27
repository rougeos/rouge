"""A chosen menu row blinks while its menu leaves, and nothing done next is lost or overtakes it
(T1592). Under our compositor, headless with its test input, test/app/menuBlink.tsx, with the menu
in its window (`menu-blink.window`) and in a surface of its own (`.surface`):

- `.gone`: the menu is in no tree right after the choice;
- `.picture` (window): the chosen row's lit copy is unseen, then seen, while the menu's picture stays;
- `.stays` (surface): the popup is destroyed about 100 ms after it is told it is finished;
- `.key`: Space right after Return is held, then goes to the trigger, which opens the menu again;
- `.press`: a press beside it right after Return arrives after the choice, once;
- `.click`: the same after a choice by the pointer;
- `.again` (surface): the menu opened again at once ends the blink;
- `.locked` (window): chosen by an assistive client while the screen is locked, when no frame is
  drawn, the choice still runs.

    python3 packages/components/test/menu_blink.py   # after building test/app/menuBlink.tsx"""
import os, re, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from kitapp import find  # noqa: E402
import overlay_surfaces as o  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "menu_blink.mjs")
ENTER, DOWN, TAB, SPACE = 28, 108, 15, 57
BLINK = "edge-menu-two-blink"


def place(work, surfaces):
    path = "surface" if surfaces else "window"
    os.environ["KIT_WATCH_DRAWN"] = f"{BLINK},edge-menu"
    comp, log, log_path, ctl, a = o.session(work, surfaces, "-blink", bundle=BUNDLE)
    try:
        w = o.window(ctl)

        def at(node):
            b = find(a.tree(), node)["bounds"]
            return w["x"] + b[0] + b[2] / 2, w["y"] + b[1] + b[3] / 2

        said = lambda: [line.split("menu-blink: ")[1] for line in o.lines(a, "menu-blink: ")]
        trigger, behind = at("edge"), at("behind")
        opened = lambda: o.is_open(a)

        def open_menu():
            o.click(ctl, *trigger)
            if not wait_for(opened, 5):
                raise RuntimeError("the menu did not open")
            time.sleep(0.4)

        def closed():
            if opened():
                o.key(ctl, o.ESC)
                wait_for(lambda: not opened(), 3)
            time.sleep(0.5)

        def did(n):
            time.sleep(0.6)
            return said()[n:]

        open_menu()
        o.key(ctl, DOWN)
        o.key(ctl, DOWN)
        time.sleep(0.3)
        if not surfaces:
            a.inspect.call("lists", record=True)
        n = len(said())
        o.key(ctl, ENTER)
        wait_for(lambda: len(said()) > n, 2, 0.01)
        # (The log has the choice before the commit that removes the menu reaches the tree.)
        gone = bool(wait_for(lambda: find(a.tree(), "edge-menu") is None, 0.3, 0.01))
        time.sleep(0.8)
        check(f"menu-blink.{path}.gone", gone and said()[n:] == ["chose two"], f"gone {gone}, said {said()[n:]}")
        if surfaces:
            wall = lambda what: [float(x) for l in o.lines(a, f"kit: overlay-{what} ") for x in re.findall(r"wall=([\d.]+)", l)]
            stayed = [round(b - a_) for a_, b in zip(wall("finishing"), wall("finished"))]
            check("menu-blink.surface.stays", len(stayed) == 1 and 90 <= stayed[0] <= 400, f"ms from finishing to finished: {stayed}")
        else:
            frames = a.inspect.call("lists", record=False).get("drawn") or []
            row = [(f["at"], f["nodes"][BLINK]["opacity"]) for f in frames if BLINK in f["nodes"]]
            menu = {f["at"]: f["nodes"]["edge-menu"]["opacity"] for f in frames if "edge-menu" in f["nodes"]}
            unseen = [t for t, v in row if v < 0.1]
            seen = [t for t, v in row if v > 0.9 and unseen and t > unseen[0]]
            held = bool(seen) and menu.get(seen[0], 0) > 0.9
            check("menu-blink.window.picture", held, f"(ms, lit copy, menu): {[(round(t - row[0][0]), round(v, 2), round(menu.get(t, -1), 2)) for t, v in row][:14]}")
        closed()

        # Opened by the keyboard, so that the trigger has the focus the menu gives back. It opens on
        # its first row. (Space presses a button; Return is the default button's.)
        if "focused" not in (find(a.tree(), "edge").get("states") or []):
            o.key(ctl, TAB)
        o.key(ctl, SPACE)
        if not wait_for(opened, 5):
            raise RuntimeError("the menu did not open from the keyboard")
        time.sleep(0.4)
        o.key(ctl, DOWN)
        time.sleep(0.3)
        n = len(said())
        o.key(ctl, ENTER)
        o.key(ctl, SPACE)
        got = did(n)
        again = bool(wait_for(opened, 3))
        check(f"menu-blink.{path}.key", got == ["chose two"] and again, f"said {got}, open again {again}")
        closed()

        open_menu()
        o.key(ctl, DOWN)
        o.key(ctl, DOWN)
        time.sleep(0.3)
        n = len(said())
        o.key(ctl, ENTER)
        o.click(ctl, *behind)
        got = did(n)
        check(f"menu-blink.{path}.press", got == ["chose two", "pressed"], f"said {got}")
        closed()

        open_menu()
        row = at("edge-menu-two")
        n = len(said())
        o.click(ctl, *row)
        o.click(ctl, *behind)
        got = did(n)
        check(f"menu-blink.{path}.click", got == ["chose two", "pressed"], f"said {got}")
        closed()

        if surfaces:
            open_menu()
            row = at("edge-menu-two")
            n = len(said())
            o.click(ctl, *row)
            o.click(ctl, *trigger)
            got = did(n)
            again = bool(wait_for(opened, 3))
            check("menu-blink.surface.again", got == ["chose two"] and again, f"said {got}, open again {again}")
            closed()
        else:
            # Locked first: nothing takes the focus from the window after, so the menu stays open.
            n = len(said())
            ask(ctl, {"cmd": "lock"})
            time.sleep(0.5)
            a.inspect.act("edge")
            wait_for(lambda: find(a.tree(), "edge-menu-two") is not None, 3)
            a.inspect.act("edge-menu-two")
            ran = bool(wait_for(lambda: said()[n:] == ["chose two"], 2, 0.02))
            ask(ctl, {"cmd": "unlock"})
            check("menu-blink.window.locked", ran, f"said {said()[n:]}")
    finally:
        o.end(comp, log, log_path, a, f"blink-{path}")


def main():
    if not os.access(COMPOSITOR, os.X_OK):
        print(f"UNJUDGED menu-blink: SKIPPED, no compositor at {os.path.relpath(COMPOSITOR, KIT)} (KIT_COMPOSITOR)", flush=True)
        return 0
    with tempfile.TemporaryDirectory(prefix="kit-menu-blink-", dir="/tmp") as work:
        for name, surfaces in (("window", False), ("surface", True)):
            try:
                place(work, surfaces)
            except Exception as e:  # one place failing still reports the other
                check(f"menu-blink.{name}.run", False, str(e)[:600])
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
