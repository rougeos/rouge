"""A chosen menu row blinks while its menu leaves, and nothing done next is lost or overtakes it
(T1592). Under our compositor, headless with its test input, test/app/menuBlink.tsx, with the menu
in its window (`menu-blink.window`) and in a surface of its own (`.surface`):

- `.gone`: the menu is in no tree right after the choice;
- `.picture` (window): the chosen row's lit copy is unseen, then seen, while the menu's picture stays;
- `.stays` (surface): the popup is destroyed about 100 ms after it is told it is finished;
- `.key`: Space right after Return goes to the trigger, which opens the menu again;
- `.reopened` (surface): that menu, opened while the last one still blinks, has the keyboard and
  keeps it past the other's end;
- `.typed`: Tab and Space right after Return press the button beside, in that order;
- `.letter`: two Tabs and a letter after it reach the field;
- `.submenu`: the same after a choice in a submenu, whose menus end one after the other;
- `.popover`: a popover that the choice opens takes Tab and Space, and Escape closes it;

  In a surface of its own these keys are sent once the window has the keyboard back. One sent in
  the same instant as Return is already on its way to the menu's surface, and is lost (T2001);
- `.press`: a press beside it right after Return arrives after the choice, once;
- `.click`: the same after a choice by the pointer;
- `.again` (surface): the menu opened again at once ends the blink, and the picture goes then.

A window that draws nothing is packages/react/test/after-drawn.test.mjs.

    python3 packages/components/test/menu_blink.py   # after building test/app/menuBlink.tsx"""
import os, re, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from kitapp import find  # noqa: E402
import overlay_surfaces as o  # noqa: E402
from compositor import COMPOSITOR, wait_for  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "menu_blink.mjs")
ENTER, DOWN, RIGHT, TAB, SPACE, KEY_A = 28, 108, 106, 15, 57, 30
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

        has_back = lambda: len(o.lines(a, "kit: overlay-window-focus focused=true"))

        def choose_by_keyboard(submenu=False, first=False):
            """Opened by the keyboard, so that the trigger has the focus the menu gives back, and its
            second row chosen. (Space presses a button; Return is the default button's.) Returns with
            the window holding the keyboard again (not after `first`, whose popover takes it), and what was
            said before the choice."""
            for _ in range(4):
                if "focused" in (find(a.tree(), "edge").get("states") or []):
                    break
                o.key(ctl, TAB)
                time.sleep(0.2)
            o.key(ctl, SPACE)
            if not wait_for(opened, 5):
                raise RuntimeError("the menu did not open from the keyboard")
            time.sleep(0.4)
            if not first:
                o.key(ctl, DOWN)
                time.sleep(0.3)
            if submenu:
                o.key(ctl, DOWN)
                time.sleep(0.2)
                o.key(ctl, RIGHT)
                time.sleep(0.5)
            n, back = len(said()), has_back() if surfaces else 0
            o.key(ctl, ENTER)
            if surfaces and not first and not wait_for(lambda: has_back() > back, 2, 0.002):
                raise RuntimeError("the window did not get the keyboard back")
            return n

        n = choose_by_keyboard()
        took = lambda: sum("focused=true" in l for l in o.lines(a, "kit: overlay-keyboard ")) if surfaces else 0
        before = took()
        o.key(ctl, SPACE)
        again = bool(wait_for(opened, 3))
        # The menu opened while the last one still blinks has a grab of its own, and the keyboard
        # (keys typed at the window would reach a menu without one all the same).
        held = bool(wait_for(lambda: took() > before, 2)) if surfaces else True
        got = did(n)
        check(f"menu-blink.{path}.key", got == ["chose two"] and again, f"said {got}, open again {again}")
        if surfaces:
            o.key(ctl, DOWN)
            time.sleep(0.3)
            o.key(ctl, ENTER)
            got = did(n)
            check("menu-blink.surface.reopened", held and got == ["chose two", "chose two"], f"keyboard {held}, said {got}")
        closed()

        n = choose_by_keyboard()
        o.key(ctl, TAB)
        o.key(ctl, SPACE)
        got = did(n)
        check(f"menu-blink.{path}.typed", got == ["chose two", "pressed"], f"said {got}")
        closed()

        n = choose_by_keyboard()
        o.key(ctl, TAB)
        o.key(ctl, TAB)
        o.key(ctl, KEY_A)
        got = did(n)
        check(f"menu-blink.{path}.letter", got == ["chose two", "typed a"], f"said {got}")
        closed()

        n = choose_by_keyboard(submenu=True)
        o.key(ctl, TAB)
        o.key(ctl, TAB)
        o.key(ctl, KEY_A)
        got = did(n)
        typed = len(got) == 2 and got[0] == "chose deep" and got[1].startswith("typed a")
        stayed = [l.split("kit: ")[1] for l in o.lines(a, "kit: overlay-finish")[-4:]] if surfaces else []
        check(f"menu-blink.{path}.submenu", typed, f"said {got} {stayed}")
        closed()

        # What a choice opens, a popover with two buttons, has the keyboard while the menu still
        # blinks. (No field: one in a popover with a surface of its own stops the app, on main too.)
        n = choose_by_keyboard(first=True)
        if not wait_for(opened, 5):
            raise RuntimeError("the popover did not open")
        time.sleep(0.4)
        o.key(ctl, TAB)
        o.key(ctl, TAB)
        o.key(ctl, SPACE)
        got = did(n)
        check(f"menu-blink.{path}.popover", got == ["chose one", "second"], f"said {got}")
        o.key(ctl, o.ESC)
        if not wait_for(lambda: not opened() if surfaces else find(a.tree(), "asking") is None, 3):
            raise RuntimeError("the popover did not close")
        time.sleep(0.5)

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
            start = len(o.lines(a, "kit: overlay-finish"))
            o.click(ctl, *row)
            o.click(ctl, *trigger)
            got = did(n)
            again = bool(wait_for(opened, 3))
            walls = [float(x) for l in o.lines(a, "kit: overlay-finish")[start:] for x in re.findall(r"wall=([\d.]+)", l)]
            stayed = round(walls[1] - walls[0]) if len(walls) == 2 else None
            check("menu-blink.surface.again", got == ["chose two"] and again and stayed is not None and stayed < 85,
                  f"said {got}, open again {again}, ms the finished one stayed: {stayed}")
            closed()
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
