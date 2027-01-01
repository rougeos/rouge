"""A control drawn over a bar that moves the window keeps its press, wherever it is in the tree; what
is drawn under the bar does not (T3014). On our compositor, which takes a press in the declared drag
region for itself, with the window of test/app/overBar.tsx, at scale 1:

- overlap: a row after the bar, pulled up over it: its button takes a click, and a drag that starts
  on the button, on the field, on the selectable text or on a measured control does not move the window; a drag beside
  them does;
- scrolled: a page that scrolls from 8 points inside the bar: a click in that strip on the page's
  button presses it, and a drag from it, or from the scroll bar's strip, does not move the window;
  a drag elsewhere in the strip does;
- scrolled-down: the same, 14 points down: the part of the button that the page cuts off is not on
  the screen, and a press there moves the window;
- behind: a page that scrolls behind a bar drawn after it: a press where the bar covers the page's
  button moves the window, and the button takes nothing;
- pulled: a long page that starts below the bar, whose controls the framework leaves unasked,
  until it is pulled into the bar: its button then keeps its press there.

UNJUDGED without the compositor's binary (KIT_COMPOSITOR), as shape.py.

    python3 packages/components/test/over_bar.py     # after building test/app/overBar.tsx
"""
import json
import os
import shutil
import sys
import tempfile
import time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
BUNDLE = os.path.join(HERE, "app", "dist", "overBar.mjs")
RESULTS = os.path.join(KIT, "tests", "results", "over-bar")
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
from kitapp import App, find  # noqa: E402
from shape import cells, start, stop, the_window  # noqa: E402

MOVE = (40, 30)


def node(app, id):
    app.inspect.idle(3)
    return find(app.tree(), id) or {}


def bounds(app, id):
    return node(app, id).get("bounds")


def presses(app):
    return node(app, "count").get("label")


def region(ctl):
    return ((the_window(ctl) or {}).get("shape") or {}).get("drag") or []


def in_region(ctl, x, y):
    return (int(x), int(y)) in cells([tuple(r) for r in region(ctl)])


def drag(ctl, at):
    """A drag from a point of the window: how far the window went."""
    # Two presses close together would be a double press.
    time.sleep(0.8)
    before = the_window(ctl)
    # Back and forth, so that the window stays on the screen.
    dx, dy = MOVE if before["x"] < 60 else (-MOVE[0], -MOVE[1])
    x, y = before["x"] + at[0], before["y"] + at[1]
    ask(ctl, {"cmd": "test_drag", "x": x, "y": y, "to_x": x + dx, "to_y": y + dy})
    time.sleep(0.6)
    after = the_window(ctl)
    return (after["x"] - before["x"], after["y"] - before["y"]), (dx, dy)


def moves(ctl, name, at):
    went, want = drag(ctl, at)
    check(name, went == want, {"at": at, "window moved": went, "want": want, "region": region(ctl)})


def stays(ctl, name, at):
    went, _ = drag(ctl, at)
    check(name, went == (0, 0), {"at": at, "window moved": went, "region": region(ctl)})


def click(ctl, at):
    time.sleep(0.8)
    window = the_window(ctl)
    ask(ctl, {"cmd": "test_click", "x": window["x"] + at[0], "y": window["y"] + at[1]})


def overlap(ctl, app, tag):
    button, field, text = (bounds(app, i) for i in ("over-button", "over-field", "over-text"))
    check(tag + ".laid-out", bool(button and field and text) and button[1] < 44, {"button": button, "field": field, "text": text})
    mid = lambda b: (b[0] + b[2] / 2, b[1] + b[3] / 2)
    click(ctl, mid(button))
    check(tag + ".button-takes-click", bool(wait_for(lambda: presses(app) == "1", 5)), {"presses": presses(app), "region": region(ctl)})
    stays(ctl, tag + ".drag-on-button-stays", mid(button))
    stays(ctl, tag + ".drag-on-field-stays", mid(field))
    stays(ctl, tag + ".drag-on-text-stays", mid(text))
    # A control whose place the app reads too (`measure`).
    stays(ctl, tag + ".drag-on-measured-stays", mid(bounds(app, "over-measured")))
    moves(ctl, tag + ".beside-moves", (text[0] + text[2] + 80, mid(button)[1]))


def scrolled(ctl, app, tag):
    button, page = bounds(app, "over-button"), bounds(app, "page")
    check(tag + ".laid-out", bool(button and page) and 30 < page[1] < 40 and abs(button[1] - page[1]) < 2, {"button": button, "page": page})
    at = (button[0] + button[2] / 2, page[1] + 4)
    click(ctl, at)
    check(tag + ".strip-takes-click", bool(wait_for(lambda: presses(app) == "1", 5)), {"at": at, "presses": presses(app), "region": region(ctl)})
    stays(ctl, tag + ".drag-in-strip-stays", at)
    stays(ctl, tag + ".drag-on-scroll-bar-stays", (page[0] + page[2] - 5, page[1] + 5))
    moves(ctl, tag + ".strip-beside-moves", (button[0] + button[2] + 80, page[1] + 4))
    moves(ctl, tag + ".above-page-moves", (at[0], page[1] - 12))


def scrolled_down(ctl, app, tag):
    button, page = bounds(app, "over-button"), bounds(app, "page")
    top = page[1]
    check(tag + ".laid-out", bool(button and page) and button[1] < top - 8 and button[1] + button[3] > top + 6, {"button": button, "page": page})
    x = button[0] + button[2] / 2
    check(tag + ".cut-off-part-is-region", in_region(ctl, x, top - 6), {"at": (x, top - 6), "region": region(ctl)})
    check(tag + ".shown-part-is-not-region", not in_region(ctl, x, top + 4), {"at": (x, top + 4), "region": region(ctl)})
    moves(ctl, tag + ".cut-off-part-moves", (x, top - 6))
    stays(ctl, tag + ".shown-part-stays", (x, top + 4))
    click(ctl, (x, top + 4))
    check(tag + ".shown-part-takes-click", bool(wait_for(lambda: presses(app) == "1", 5)), {"presses": presses(app)})


def behind(ctl, app, tag):
    button, bar = bounds(app, "over-button"), bounds(app, "bar")
    check(tag + ".laid-out", bool(button and bar) and button[1] + button[3] <= bar[1] + bar[3], {"button": button, "bar": bar})
    at = (button[0] + button[2] / 2, button[1] + button[3] / 2)
    click(ctl, at)
    time.sleep(1.0)
    check(tag + ".covered-button-takes-nothing", presses(app) == "0", {"presses": presses(app), "region": region(ctl)})
    moves(ctl, tag + ".covered-button-moves", at)


def pulled(ctl, app, tag):
    button, pull = bounds(app, "over-button"), bounds(app, "pull")
    check(tag + ".laid-out", bool(button and pull) and button[1] >= 44, {"button": button, "pull": pull})
    at = (button[0] + button[2] / 2, button[1] - 4)
    check(tag + ".before-bar-is-region", in_region(ctl, *at), {"at": at, "region": region(ctl)})
    click(ctl, (pull[0] + pull[2] / 2, pull[1] + pull[3] / 2))
    now = wait_for(lambda: (bounds(app, "over-button") or [0, 99])[1] < button[1] - 4 and bounds(app, "over-button"), 5)
    check(tag + ".pulled-up", bool(now), {"button": now})
    at = (at[0], (now or button)[1] + 3)
    check(tag + ".then-button-is-not-region", bool(wait_for(lambda: not in_region(ctl, *at), 5)), {"at": at, "region": region(ctl)})
    stays(ctl, tag + ".drag-in-strip-stays", at)
    click(ctl, at)
    check(tag + ".strip-takes-click", bool(wait_for(lambda: presses(app) == "1", 5)), {"presses": presses(app)})


CASES = {"overlap": overlap, "scrolled": scrolled, "scrolled-down": scrolled_down, "behind": behind, "pulled": pulled}


def run(work, mode, judge, n):
    name = "over-bar-" + mode
    comp, log, log_path, rt, ctl = start(1, work, name)
    tag = "over-bar." + mode
    app = None
    try:
        token = ask(ctl, {"cmd": "test_token"})["token"]
        app = App(bundle=BUNDLE, size="640x400", n=n, painter="cpu", args=("--title-bar", "hidden"),
                  env={"XDG_RUNTIME_DIR": rt, "WAYLAND_DISPLAY": name, "XDG_ACTIVATION_TOKEN": token, "OVER_BAR": mode}, cwd=KIT)
        app.wait_first_frame(30)
        app.wait_sockets()
        shaped = wait_for(lambda: region(ctl), 10)
        window = the_window(ctl)
        check(tag + ".shaped", bool(shaped) and not window.get("decorated"), {"drag": shaped})
        app.inspect.idle(5)
        os.makedirs(RESULTS, exist_ok=True)
        app.inspect.snapshot(os.path.join(RESULTS, mode + ".png"))
        print(f"NOTE {tag}.region {json.dumps(region(ctl))}", flush=True)
        judge(ctl, app, tag)
    except Exception as e:  # noqa: BLE001
        check(tag + ".ran", False, repr(e))
    finally:
        if app:
            app.stop()
            os.makedirs(RESULTS, exist_ok=True)
            shutil.copy(app.err_path, os.path.join(RESULTS, mode + ".app.log"))
        stop(comp, log, log_path, name + "-compositor.log")


def main():
    if not os.path.exists(COMPOSITOR):
        print(f"UNJUDGED over-bar: no compositor at {COMPOSITOR}", flush=True)
        return 1 if os.environ.get("CI") and os.uname().machine == "aarch64" else 0
    wanted = sys.argv[1:] or list(CASES)
    with tempfile.TemporaryDirectory(prefix="ob-") as work:
        for n, mode in enumerate(CASES):
            if mode in wanted:
                run(work, mode, CASES[mode], 40 + n)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
