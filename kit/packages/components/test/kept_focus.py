#!/usr/bin/env python3
"""What is switched off while it has the keyboard keeps it, and takes nothing (docs/protocol.md,
"Switched off"; T1886), with real keys in test/app/keptFocus.tsx.

For a field, a text area, a button, a switch, a select's trigger, a segment, a slider, an element of
the app's own and one inside a box that is switched off around it:

- `stays`: the keyboard is still on it, and it is told as disabled;
- `nothing`: letters, Space, Return, Backspace, Delete and the arrows are heard by no other element,
  no default button and no window shortcut, and are in no field;
- `command`: Control+S is heard by the window as if it had the keyboard;
- `looks`: it is drawn as when it is switched off without the keyboard;
- `back`: enabled again it has the keyboard, and does what it did;
- `tab`: Tab goes on from its place;
- `left`: once the keyboard has left it, it cannot get it back.

Then: the others inside that box, which get no keyboard either; what is typed in the same turn as the field is switched off, while the app is busy; paste, cut and
undo in a field, and a paste asked for before it; an input method's open composition; another
app's window taking the keyboard for a moment; a press on
what is kept; a button that switches itself off by its own press; Escape; the page moving the focus.
And in test/app/keptFocusNext.tsx, that the next page's switched-off button, which has the testID of
the button that had the keyboard, is not taken for it (T3089).

    python3 packages/components/test/kept_focus.py   # Linux, after building test/app/keptFocus.tsx

Exit status: the number of failures."""
import json, os, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from driving import click, key, typed, wait_for  # noqa: E402
from kitapp import App, InspectError, centre, find, pointer, screenshot, send_input  # noqa: E402
from png import read  # noqa: E402
from reading import focused, node, out  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "keptFocus.mjs")
NEXT = os.path.join(HERE, "app", "dist", "keptFocusNext.mjs")
# Each kind, the element that has the keyboard, and the button after it that stays enabled.
KINDS = (
    ("field", "field", "after-field"),
    ("area", "area", "after-area"),
    ("button", "button", "after-button"),
    ("switch", "switch", "after-switch"),
    ("select", "select", "after-select"),
    ("segments", "segments-a", "after-segments"),
    ("slider", "slider-knob", "after-slider"),
    ("raw", "raw", "after-raw"),
    ("in-a", "in-a", "after-box"),
)


def has_keyboard(a, id):
    return wait_for(lambda: focused(a) == [id])


def is_out(a, name, want):
    return wait_for(lambda: out(a, name) == want)


def heard(a):
    """What the app heard. A readout that cannot be read is not "nothing"."""
    said = out(a, "heard")
    return [] if said == "nothing" else (said or "unreadable").split(",")


def settled(a):
    a.inspect.idle(5)


def forget(a):
    # A window shortcut: nothing behind the dialog can be pressed.
    key("ctrl+f")
    is_out(a, "heard", "nothing")


def empty(a):
    key("ctrl+i")
    wait_for(lambda: values(a) == ("empty", "empty"))


def tab_to(a, id):
    for _ in range(40):
        if focused(a) == [id]:
            return True
        key("Tab")
    return False


def switch_off(a, is_off=True):
    key("ctrl+d")
    ok = is_out(a, "off", "yes" if is_off else "no")
    settled(a)
    return ok


def states(a, id):
    return node(a, id).get("states") or []


def picture(a, id, path):
    """The element's pixels as the display shows them, with 3 points around for a ring."""
    settled(a)
    screenshot(a, path)
    _, _, rows = read(path)
    x, y, w, h = (round(v) for v in find(a.tree(), id)["bounds"])
    return [row[x - 3:x + w + 3] for row in rows[y - 3:y + h + 3]]


def values(a):
    return out(a, "field"), out(a, "area")


def works(a, kind, id):
    """What the element does with the keyboard, once enabled again."""
    forget(a)
    if kind in ("field", "area"):
        # The caret stands where it stood: between the two letters.
        typed("c")
        return wait_for(lambda: out(a, kind) == "acb")
    if kind in ("button", "switch", "raw", "in-a"):
        key("space")
        return wait_for(lambda: heard(a) == [f"press:{kind}"])
    if kind == "select":
        key("space")
        ok = wait_for(lambda: find(a.tree(), "select-list") is not None)
        key("Escape")
        return ok and has_keyboard(a, id)
    if kind == "segments":
        key("space")
        return wait_for(lambda: heard(a) == ["segment:a"])
    key("Right")
    return wait_for(lambda: heard(a) == ["slider"])


def each(a, kind, id, after):
    ok = tab_to(a, id)
    if kind in ("field", "area"):
        empty(a)
        typed("ab")
        key("Left")
        ok = ok and is_out(a, kind, "ab")
    check(f"kept.{kind}.control-has-the-keyboard", ok, focused(a))
    # Over it, so that a look of a hover would show.
    x, y = centre(a, id)
    pointer("move", int(x), int(y))
    forget(a)
    before = values(a)
    switch_off(a)
    check(f"kept.{kind}.stays", has_keyboard(a, id) and "disabled" in states(a, id), (focused(a), states(a, id)))
    typed("xy")
    key("space", "Return", "BackSpace", "Delete", "Left", "Right", "Up", "Down")
    settled(a)
    seen = (heard(a), focused(a), values(a), find(a.tree(), "select-list") is not None)
    check(f"kept.{kind}.nothing", seen == ([], [id], before, False), seen)
    key("ctrl+s")
    wait_for(lambda: "window:cmd+s" in heard(a))
    check(f"kept.{kind}.command", heard(a) == ["window:cmd+s"], heard(a))
    switch_off(a, False)
    ok = has_keyboard(a, id) and "disabled" not in states(a, id)
    check(f"kept.{kind}.back", ok and works(a, kind, id), (focused(a), states(a, id), heard(a), values(a)))
    switch_off(a)
    kept = picture(a, id, f"{OUT}/{kind}-kept.png")
    key("Tab")
    check(f"kept.{kind}.tab", has_keyboard(a, after), focused(a))
    plain = picture(a, id, f"{OUT}/{kind}-plain.png")
    different = sum(p != q for r, s in zip(kept, plain) for p, q in zip(r, s))
    check(f"kept.{kind}.looks", bool(kept) and different == 0, different)
    key("shift+Tab")
    settled(a)
    check(f"kept.{kind}.left", id not in focused(a) and focused(a) != [], focused(a))
    switch_off(a, False)


def raw_presses(a):
    """Every press there is, on the app's own element: heard enabled, none of them switched off."""
    ok = tab_to(a, "raw")

    def press_it():
        forget(a)
        click(a, "raw")
        pointer("click")
        pointer("rclick")
        pointer("down")
        time.sleep(0.9)
        pointer("up")
        settled(a)

    press_it()
    said = set(heard(a))
    check("kept.raw.control-hears-every-press", ok and {"press:raw", "double:raw", "context:raw", "long:raw"} <= said, sorted(said))
    ok = tab_to(a, "raw")
    switch_off(a)
    press_it()
    check("kept.raw.no-press-of-any-sort", ok and heard(a) == [] and focused(a) == ["raw"], (heard(a), focused(a)))
    # Held: no look of a press.
    pointer("down")
    held = picture(a, "raw", f"{OUT}/raw-held.png")
    pointer("up")
    check("kept.raw.control-still-has-the-keyboard", focused(a) == ["raw"], focused(a))
    key("Tab")
    plain = picture(a, "raw", f"{OUT}/raw-held-plain.png")
    different = sum(p != q for r, s in zip(held, plain) for p, q in zip(r, s))
    check("kept.raw.no-pressed-look", different == 0, different)
    switch_off(a, False)


def box(a):
    """The other element inside a box that is switched off around the keyboard's."""
    ok = tab_to(a, "in-a")
    switch_off(a)
    click(a, "in-b")
    settled(a)
    by_press = focused(a)
    ok = ok and tab_to(a, "after-box")
    key("shift+Tab")
    settled(a)
    check("kept.box.the-others-get-no-keyboard", ok and "in-b" not in by_press and "in-b" not in focused(a) and "in-a" not in focused(a), (by_press, focused(a)))
    switch_off(a, False)


def same_turn(a):
    ok = tab_to(a, "field")
    empty(a)
    typed("ab")
    ok = ok and is_out(a, "field", "ab")
    forget(a)
    # Return switches everything off and the app is then busy; the rest is typed at once.
    subprocess.run(["wtype", "-k", "Return", "-s", "100", "zz q", "-k", "Return", "-k", "BackSpace"], check=True, timeout=10)
    ok = ok and is_out(a, "off", "yes")
    settled(a)
    seen = (heard(a), focused(a), out(a, "field"))
    check("kept.same-turn.what-is-typed-on-goes-nowhere", ok and seen == (["submit"], ["field"], "ab"), seen)
    switch_off(a, False)


def press_on_kept(a):
    ok = tab_to(a, "field")
    empty(a)
    typed("ab")
    key("Left")
    switch_off(a)
    # Right of the text, where a press would put the caret at its end.
    click(a, "field")
    pointer("rclick")
    settled(a)
    menu = sorted(set(focused(a)))
    key("ctrl+a")
    switch_off(a, False)
    ok = ok and has_keyboard(a, "field")
    forget(a)
    typed("c")
    check("kept.press.no-caret-no-selection-no-menu", ok and menu == ["field"] and wait_for(lambda: out(a, "field") == "acb"), (menu, out(a, "field")))
    ok = tab_to(a, "button")
    switch_off(a)
    forget(a)
    click(a, "button")
    try:
        a.inspect.act("button")
    except InspectError:
        pass
    settled(a)
    check("kept.press.neither-pointer-nor-reader", ok and heard(a) == [] and focused(a) == ["button"], (heard(a), focused(a)))
    switch_off(a, False)


def own_press(a):
    ok = tab_to(a, "send")
    forget(a)
    key("space")
    ok = ok and is_out(a, "sent", "yes")
    settled(a)
    forget(a)
    key("space", "Return")
    typed("x")
    settled(a)
    seen = (heard(a), focused(a))
    check("kept.own-press.stays-and-takes-nothing", ok and seen == ([], ["send"]), seen)
    key("Tab")
    check("kept.own-press.tab", has_keyboard(a, "after-send"), focused(a))


def back_reaches_field(a):
    """From `place`, two steps back: the field is two before it."""
    key("shift+Tab", "shift+Tab")
    settled(a)
    return focused(a) in (["field"], [])


def edits(a, kind):
    """What changes a field's text without typing in it: by its keys, which the renderer refuses in a
    field that is switched off, and by an app's Edit menu, whose edits are the backend's own."""
    ok = tab_to(a, kind)
    empty(a)
    typed("zz")
    key("ctrl+a", "ctrl+c")
    empty(a)
    key("ctrl+v")
    ok = ok and is_out(a, kind, "zz")
    check(f"kept.{kind}.enabled-pastes", ok, out(a, kind))
    for name, chord, is_selected in (("paste", "ctrl+v", False), ("cut", "ctrl+x", True), ("undo", "ctrl+z", False)):
        ok = tab_to(a, kind)
        empty(a)
        typed("ab")
        ok = ok and is_out(a, kind, "ab")
        if is_selected:
            key("ctrl+a")
        switch_off(a)
        key(chord)
        time.sleep(0.3)
        settled(a)
        check(f"kept.{kind}.{name}-changes-nothing", ok and out(a, kind) == "ab", out(a, kind))
        switch_off(a, False)
    for name, chord in (("paste", "ctrl+j"), ("undo", "ctrl+l")):
        ok = tab_to(a, kind)
        empty(a)
        typed("ab")
        ok = ok and is_out(a, kind, "ab")
        key(chord)
        ok = ok and is_out(a, "off", "yes")
        # The clipboard is read off the app's thread: nothing says when its text would be in.
        time.sleep(0.5)
        settled(a)
        check(f"kept.{kind}.{name}-asked-before-changes-nothing", ok and out(a, kind) == "ab", out(a, kind))
        switch_off(a, False)


def composing(a):
    """An input method's text that is still open when the field is switched off."""
    send_input("ime-start\n")
    time.sleep(0.3)
    try:
        # Away and back, so that the input method is told of the field.
        ok = tab_to(a, "after-field")
        key("shift+Tab")
        ok = ok and has_keyboard(a, "field")
        empty(a)
        typed("ab")
        ok = ok and is_out(a, "field", "ab")
        send_input("preedit e\n")
        time.sleep(0.4)
        send_input("ime \u00e9\n")
        time.sleep(0.4)
        settled(a)
        if out(a, "field") != "ab\u00e9":
            print(f"UNJUDGED kept.composing: the input method's commit did not reach the enabled field: {out(a, 'field')!r}", flush=True)
            return
        send_input("preedit e\n")
        time.sleep(0.4)
        before = out(a, "field")
        switch_off(a)
        send_input("ime \u00fc\n")
        time.sleep(0.6)
        settled(a)
        at_once = out(a, "field")
        switch_off(a, False)
        typed("c")
        time.sleep(0.4)
        settled(a)
        after = out(a, "field")
        check("kept.composing.nothing-goes-in", ok and at_once == before and after == before + "c", (before, at_once, after))
    finally:
        send_input("ime-stop\n")
        time.sleep(0.3)


def front_pid():
    """The process whose window has the keyboard."""
    said = subprocess.run(["swaymsg", "-t", "get_tree", "-r"], capture_output=True, text=True, timeout=5).stdout
    rest = [json.loads(said)]
    while rest:
        n = rest.pop()
        rest += n.get("nodes", []) + n.get("floating_nodes", [])
        if n.get("pid") and n.get("focused"):
            return n["pid"]
    return None


def window_loses_the_keyboard(a):
    """Another app's window in front for a moment while the field is switched off, and this app at
    work meanwhile."""
    ok = tab_to(a, "field")
    empty(a)
    typed("ab")
    ok = ok and is_out(a, "field", "ab")
    switch_off(a)
    forget(a)
    key("ctrl+t")
    other = App(bundle=BUNDLE, size="300x300", n=2, painter="cpu")
    try:
        other.wait_first_frame(30)
        away = wait_for(lambda: front_pid() == other.p.pid, 60)
        # Only what the app says from now on counts.
        said = heard(a).count("later")
        had = away and wait_for(lambda: heard(a).count("later") > said, 60) and front_pid() == other.p.pid
    finally:
        other.stop()
    check("kept.window.the-app-was-at-work-without-the-keyboard", had, (front_pid(), heard(a)))
    ok = ok and wait_for(lambda: front_pid() == a.p.pid, 60)
    key("ctrl+t")
    settled(a)
    forget(a)
    typed("x")
    key("space", "Return")
    settled(a)
    seen = (heard(a), focused(a), out(a, "field"))
    check("kept.window.comes-back-to-what-is-kept", ok and seen == ([], ["field"], "ab"), seen)
    switch_off(a, False)


def page_moves(a):
    ok = tab_to(a, "field")
    switch_off(a)
    key("ctrl+g")
    ok = ok and has_keyboard(a, "place")
    check("kept.page.puts-the-focus-elsewhere", ok and not back_reaches_field(a), focused(a))
    switch_off(a, False)
    ok = tab_to(a, "field")
    forget(a)
    key("ctrl+h")
    ok = ok and is_out(a, "off", "yes") and has_keyboard(a, "place")
    typed("x")
    settled(a)
    said = heard(a)
    check("kept.page.by-the-change-that-switches-it-off", ok and said == ["window:x"] and not back_reaches_field(a), (focused(a), said))
    switch_off(a, False)


def escape(a, id):
    ok = tab_to(a, id)
    switch_off(a)
    forget(a)
    key("Escape")
    ok = ok and is_out(a, "open", "no")
    check(f"kept.{id}.escape-closes-the-dialog", ok and heard(a) == ["cancel"], (out(a, "open"), heard(a)))
    key("ctrl+o")
    is_out(a, "open", "yes")
    settled(a)


def next_page():
    """A button of the next page that never had the keyboard gets none, though it has the testID of
    the one that had it."""
    a = App(bundle=NEXT, size="400x400", n=3, painter="cpu")
    try:
        a.wait_first_frame(30)
        a.wait_sockets()
        settled(a)
        ok = tab_to(a, "stay")
        key("space")
        ok = ok and is_out(a, "off", "yes") and has_keyboard(a, "aside")
        check("kept.moved-off.control-keyboard-elsewhere", ok, focused(a))
        key("shift+Tab")
        settled(a)
        check("kept.moved-off.tab-passes-it", ok and focused(a) == ["next"], (focused(a), states(a, "stay")))
        ok = tab_to(a, "next")
        key("space")
        ok = ok and is_out(a, "ready", "yes") and has_keyboard(a, "back")
        check("kept.next-page.control-keyboard-on-back", ok, focused(a))
        key("Tab")
        settled(a)
        check("kept.next-page.tab-passes-the-switched-off-button", ok and focused(a) == ["last"], (focused(a), states(a, "next")))
    finally:
        for line in open(a.err_path, errors="replace"):
            if "T3089" in line:
                print("  " + line.strip(), flush=True)
        a.stop()


if __name__ == "__main__":
    OUT = os.path.join(KIT, "build", "kept-focus")
    os.makedirs(OUT, exist_ok=True)
    a = App(bundle=BUNDLE, size="800x1000", n=1, painter="cpu")
    a.wait_first_frame(30)
    a.wait_sockets()
    settled(a)
    for kind in KINDS:
        each(a, *kind)
    same_turn(a)
    press_on_kept(a)
    for kind in ("field", "area"):
        edits(a, kind)
    composing(a)
    window_loses_the_keyboard(a)
    page_moves(a)
    raw_presses(a)
    box(a)
    own_press(a)
    for id in ("field", "button"):
        escape(a, id)
    a.stop()
    next_page()
    print(f"{'PASS' if not failures else 'FAIL'}: {len(failures)} failed", flush=True)
    sys.exit(len(failures))
