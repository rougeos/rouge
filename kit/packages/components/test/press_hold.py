#!/usr/bin/env python3
"""A short click is seen, and a menu's chosen row blinks before the menu leaves (T1592), with the
session's real pointer and keyboard, read from drawn frames of test/app/pressHold.tsx (the
backend's frame recorder, KIT_WATCH_DRAWN, read through the inspect request `lists`).

- `press-hold.tap.<what>`: a button, an icon button, a joined button and a pressable row, pressed
  and released in one send: drawn pressed, then at rest from about 80 ms after the press.
  `.bare`, a row that asked for no hold, is not: the same tap shows nothing of it, or a blink of
  what the two events' own frames give.
- `press-hold.key.space`, `.return`: the same for Space on a focused button and Return on the
  default button.
- `press-hold.action`: the press's result is drawn while the button is still drawn pressed.
- `press-hold.rest`: with the press over and drawn, no frame is drawn.
- `press-hold.cancel`: a press let go away from its button ends at once.
- `press-hold.replaced`: a row that removes itself: the one that takes its place is not pressed.
- `press-hold.blink.<how>`: a chosen row is unlit and then lit again before its menu leaves, and
  the choice is acted on only then: by a click, by Return, in a select's list. `.may-confirm`: what
  it runs may still confirm (`mayConfirm`).
- `press-hold.blink.submenu-row`: a row that opens a submenu does not blink.
- `press-hold.dialog`: a dialog opened from a menu's item has the keyboard, and gives it back to
  the field that had it.

    python3 press_hold.py   # in the headless session (tests/lib/session.sh). Linux only."""
import os, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from checks import check, failures  # noqa: E402
from interrupted import dist, drawn, send  # noqa: E402
from kitapp import App, centre, find, pointer  # noqa: E402
from reading import focused, out  # noqa: E402

ROWS = ("row-a", "row-b", "row-c")
WATCH = ("go", "icon", "joined-back", "ok", "row", "bare", *ROWS, "menu-menu-one", "menu-menu-may", "menu-menu-more", "sel-list-large", "out-go", "out-menu", "out-sel")
# The held look is 80 ms from the press; a frame or two either way on a slow machine.
SHORTEST, LONGEST = 55, 250
# A colour this far from the element's own at rest is its pressed look.
APART = 4


def settle(a):
    a.inspect.idle(5)
    time.sleep(0.4)


def record(a, act, after=0.6):
    """The frames drawn while `act` runs and for `after` seconds, [(ms, {id: node})], and the
    buttons as the window took them."""
    a.inspect.call("lists", record=True)
    time.sleep(0.05)
    act()
    time.sleep(after)
    run = a.inspect.call("lists", record=False)
    return [(f["at"], f["nodes"]) for f in run.get("drawn") or []], run.get("buttons") or []


def colour(node):
    return drawn(node.get("shown") or node.get("fill") or "#00000000")


def looks(frames, id):
    """(ms, pressed) per frame that draws `id`, pressed against its last frame, at rest."""
    seen = [(t, colour(f[id])) for t, f in frames if id in f]
    if not seen:
        return []
    rest = seen[-1][1]
    return [(t, dist(c, rest) > APART) for t, c in seen]


def held_for(frames, id):
    """How long `id` was drawn pressed: from the first such frame to the first at rest after it.
    None if no frame drew it pressed."""
    seen = looks(frames, id)
    start = next((t for t, pressed in seen if pressed), None)
    if start is None:
        return None
    return next((t - start for t, pressed in seen if t > start and not pressed), 10_000)


def over(a, id):
    x, y = centre(a, id)
    pointer("move", int(x), int(y))
    settle(a)


def tap():
    send("down\nup")


def taps(a):
    for name, id in (("button", "go"), ("icon", "icon"), ("joined", "joined-back"), ("row", "row")):
        over(a, id)
        frames, _ = record(a, tap)
        ms = held_for(frames, id)
        check(f"press-hold.tap.{name}", ms is not None and SHORTEST <= ms <= LONGEST, ms)
    over(a, "bare")
    frames, _ = record(a, tap)
    ms = held_for(frames, "bare")
    check("press-hold.tap.bare", ms is None or ms < SHORTEST, ms)


def action(a):
    over(a, "go")
    tries = []
    for _ in range(3):
        settle(a)
        was = out(a, "go")
        frames, _ = record(a, tap)
        told = next((t for t, f in frames if "out-go" in f and not f["out-go"]["label"].endswith(f"={was}")), None)
        down = [t for t, pressed in looks(frames, "go") if pressed]
        tries.append((told is not None and bool(down) and told <= down[-1] + 1, told and down and round(told - down[0])))
    check("press-hold.action", any(ok for ok, _ in tries), [ms for _, ms in tries])
    settle(a)
    frames, _ = record(a, lambda: None, 1.0)
    check("press-hold.rest", not frames, len(frames))


def cancel(a):
    over(a, "go")
    was = out(a, "go")

    def act():
        send("down")
        time.sleep(0.02)
        pointer("move", 5, 5)
        send("up")
    frames, buttons = record(a, act)
    up = next((b["at"] for b in buttons if not b["down"]), None)
    late = [round(t - up) for t, pressed in looks(frames, "go") if pressed and up is not None and t > up]
    check("press-hold.cancel", up is not None and not late and out(a, "go") == was, [up, late, was, out(a, "go")])


def keys(a):
    a.action("go", "focus")
    for name, key, id in (("space", "space", "go"), ("return", "Return", "ok")):
        if name == "return":
            # Return goes to the default button only where the focus takes none itself.
            a.action("name", "focus")
        settle(a)
        was = out(a, "go")
        frames, _ = record(a, lambda: subprocess.run(["wtype", "-k", key], check=True, timeout=10))
        ms = held_for(frames, id)
        check(f"press-hold.key.{name}", ms is not None and SHORTEST <= ms <= LONGEST and out(a, "go") != was, [ms, was, out(a, "go")])


def replaced(a):
    for gone, next_ in (("row-a", "row-b"), ("row-b", "row-c")):
        over(a, gone)
        frames, _ = record(a, tap)
        pressed = [round(t) for t, is_pressed in looks(frames, next_) if is_pressed]
        check(f"press-hold.replaced.{next_}", find(a.tree(), gone) is None and bool(looks(frames, next_)) and not pressed, pressed)


def lit(node):
    """Whether a menu's row draws a fill."""
    c = node.get("shown") or node.get("fill")
    return bool(c) and c[-2:] != "00"


def blink(a, name, row, output, want, act):
    """`act` chooses `row`: its frames go unlit, then lit, and only then is `output` told."""
    frames, _ = record(a, act)
    states = [(t, lit(f[row])) for t, f in frames if row in f and not f[row]["exiting"]]
    unlit = next((t for t, is_lit in states if not is_lit), None)
    again = unlit and next((t for t, is_lit in states if is_lit and t > unlit), None)
    told = next((t for t, f in frames if f"out-{output}" in f and f[f"out-{output}"]["label"].endswith(f"={want}")), None)
    ok = bool(unlit and again and told) and told >= again and 85 <= told - unlit <= 400
    check(f"press-hold.blink.{name}", ok and out(a, output) == want, {"unlit to lit": again and round(again - unlit), "unlit to told": told and unlit and round(told - unlit), "out": out(a, output)})


def opened(a, trigger, row):
    """`trigger` clicked, and the pointer then resting on `row` of the list it opened."""
    over(a, trigger)
    pointer("click")
    settle(a)
    over(a, row)


def blinks(a):
    opened(a, "menu", "menu-menu-one")
    blink(a, "click", "menu-menu-one", "menu", "one", lambda: pointer("click"))
    opened(a, "sel", "sel-list-large")
    blink(a, "select", "sel-list-large", "sel", "large", lambda: pointer("click"))

    # What is chosen may still confirm something: it is the click's, though it runs after the blink.
    opened(a, "menu", "menu-menu-may")
    blink(a, "may-confirm", "menu-menu-may", "menu", "may-true", lambda: pointer("click"))

    opened(a, "menu", "menu-menu-more")
    frames, _ = record(a, lambda: pointer("click"))
    states = [lit(f["menu-menu-more"]) for _, f in frames if "menu-menu-more" in f]
    check("press-hold.blink.submenu-row", find(a.tree(), "menu-menu-more-menu") is not None and all(states), states)
    for _ in range(2):
        subprocess.run(["wtype", "-k", "Escape"], check=True, timeout=10)
        settle(a)


def by_return(a):
    """Its own app, so that the choice it waits for is the first one made."""
    pointer("move", 5, 5)
    a.action("menu", "focus")
    settle(a)
    subprocess.run(["wtype", "-k", "space"], check=True, timeout=10)
    settle(a)
    blink(a, "return", "menu-menu-one", "menu", "one", lambda: subprocess.run(["wtype", "-k", "Return"], check=True, timeout=10))


def dialog(a):
    for how in ("click", "keys"):
        a.action("name", "focus")
        settle(a)
        had = focused(a)
        if how == "click":
            opened(a, "menu", "menu-menu-ask")
            pointer("click")
        else:
            a.action("menu", "press")
            settle(a)
            for key in ("Home", "Down", "Return"):
                subprocess.run(["wtype", "-k", key], check=True, timeout=10)
                time.sleep(0.1)
        settle(a)
        inside = focused(a)
        is_open = find(a.tree(), "dlg") is not None
        subprocess.run(["wtype", "-k", "Escape"], check=True, timeout=10)
        settle(a)
        check(f"press-hold.dialog.{how}", is_open and inside != had and bool(inside) and find(a.tree(), "dlg") is None and focused(a) == had,
              {"before": had, "in the dialog": inside, "after": focused(a), "opened": is_open})


def main():
    bundle = os.path.join(HERE, "app", "dist", "pressHold.mjs")
    for parts in ((by_return,), (taps, action, cancel, keys, replaced, dialog, blinks)):
        a = App(bundle=bundle, size="760x560", env={"KIT_WATCH_DRAWN": ",".join(WATCH)})
        try:
            a.wait_first_frame()
            a.wait_sockets()
            settle(a)
            for part in parts:
                part(a)
        finally:
            a.stop()
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
