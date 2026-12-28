"""From the password's field to the bar of the locked screen and back, by the keys (T2219; lock_program.rs).
Tab goes there, and the program that draws the locked screen is then told of the arrows, of Tab and of Return.
It costs the password nothing: the first character that is typed goes to the field, and so does the Return
after it. Return in the bar is a press on the program, for one thing. Each key that it is told of has to be
answered as a state has. No letter is ever on its line.

The check is that program. It draws nothing of its own to tell, so with gles it returns at once."""
import json
import os
import time

SECONDS = (10, 0)  # pixman and gles

TAB, LEFT, RIGHT, SHIFT = 15, 105, 106, 42
CLOSED, MENU_CLOSED = {"bar": "closed"}, {"menu": "closed"}


def step(hc, renderer, target, work):
    if renderer == "gles":
        return
    rt = os.path.join(work, renderer + "-lock-bar")
    os.mkdir(rt, 0o700)
    right = "vexqjypzwkbm"
    say = lambda ok, what: hc.check(ok, f"{renderer}: {what} (T2219 bar)")
    key = lambda name: {"key": name}

    with hc.lock_draws(renderer, target, rt, "wayland-lock-bar", right) as (c, born):
        d = born()
        words = lambda: [l for l in d.lines() if "n" not in l]
        asked = lambda: [t.decode() for t in c.accounts.asked]
        has = lambda what: c.program()[what]

        def until(pred, what, timeout=5):
            """The drawer answers each state until something is so of the last."""
            assert hc.wait_for(lambda: pred(d.answers()), timeout, 0.02), f"waited for {what}: {d.told()}, {c.program()}"

        def lock():
            hc.press(c.ctl, hc.KEYS["q"], held=(hc.CONTROL, hc.SUPER))
            until(lambda t: t["stage"] == "locked" and c.program()["shown"] == 1, "the lock")

        def hears(does, *want):
            """That it is told these at what is done now, and nothing else. (It draws meanwhile: were it
            late, the cover would come, and close the bar by itself.)"""
            n = len(words())
            does()
            hc.wait_for(lambda: d.answers() and len(words()) - n >= len(want), 1, 0.01)
            time.sleep(0.1)
            got = words()[n:]
            return got == list(want), got

        def typed(n):
            """That so many characters are in the field."""
            return bool(hc.wait_for(lambda: d.answers()["typed"] == n, 2, 0.02))

        press = lambda *keys, **how: lambda: hc.press(c.ctl, *keys, **how)

        until(lambda t: t.get("stage") == "open", "its first state")
        d.up()
        ok, got = hears(press(TAB, hc.ENTER))
        say(ok and not has("bar"), f"open, Tab and Return are an app's: {got}")
        lock()

        ok, got = hears(press(LEFT, RIGHT, hc.ENTER))
        say(ok, f"at the field the arrows and Return are the password's: {got}")
        c.type(right[:3])
        ok, got = hears(press(TAB, RIGHT, LEFT, TAB), key("tab"), key("right"), key("left"), key("tab"))
        say(ok and has("bar") and typed(3), f"Tab goes to the bar, and the arrows and Tab are said, with what was typed still there: {got}, {d.told()['typed']}")
        ok, got = hears(press(TAB, held=(SHIFT,)), key("backtab"))
        say(ok and has("bar"), f"and Shift with Tab: {got}")

        # The password as if nothing had been.
        ok, got = hears(lambda: c.type(right[3:]), CLOSED)
        say(ok and typed(12) and not has("bar"), f"the first letter goes to the field, with the ones before it, and the bar is told that it has no keys, not which letter: {got}, {d.told()['typed']}")
        ok, got = hears(press(hc.ENTER))
        opened = hc.wait_for(lambda: d.answers()["stage"] == "open", 5, 0.02)
        say(ok and opened and asked() == [right], f"and the Return after it asks for the password, and opens: {got}, {asked() == [right]}, {c.stage()}")

        # Return in the bar.
        lock()
        n = len(asked())
        c.type(right[:3])
        ok, got = hears(press(TAB, hc.ENTER), key("tab"), key("return"))
        say(ok and len(asked()) == n and typed(3), f"Return in the bar is said, and asks for no password: {got}, {len(asked()) - n}")
        ok, got = hears(lambda: d.says({"menu": "open"}))
        say(ok and hc.wait_for(lambda: has("menu"), 2), f"it is a press: a menu may open: {got}")
        d.says({"start": "restart"})
        time.sleep(0.2)
        say("leave" not in d.answers(), f"and nothing in it is chosen by the same Return: {d.told().get('leave')}")
        ok, got = hears(press(hc.ESCAPE), MENU_CLOSED)
        say(ok and has("bar") and typed(3), f"Escape closes the menu, and is back in the bar: {got}")
        ok, got = hears(lambda: d.says({"menu": "open"}), MENU_CLOSED)
        say(ok and not has("menu"), f"the press was good for one: {got}")
        ok, got = hears(lambda: (hc.press(c.ctl, hc.ENTER), d.says({"menu": "open"}), hc.wait_for(lambda: has("menu"), 2), hc.press(c.ctl, hc.ENTER)),
                        key("return"), key("return"), MENU_CLOSED, CLOSED)
        say(ok and not has("bar") and len(asked()) == n, f"Return on something in the menu ends both: {got}")
        ok, got = hears(lambda: d.says({"menu": "open"}))
        say(ok and hc.wait_for(lambda: has("menu"), 2), f"and that Return is a press, for what it was on: {got}")
        d.says({"menu": "closed"})
        c.type(right[3:4])
        ok, got = hears(press(TAB, hc.ENTER, hc.KEYS[right[4]]), key("tab"), key("return"), CLOSED)
        d.says({"menu": "open"})
        time.sleep(0.2)
        say(ok and typed(5) and not has("menu"), f"a letter after Return ends what Return began: {got}, {d.told()['typed']}")

        # Back to the field.
        ok, got = hears(press(TAB, hc.ESCAPE), key("tab"), CLOSED)
        say(ok and typed(5) and not has("bar"), f"Escape in the bar goes to the field, and leaves what is typed: {got}, {d.told()['typed']}")
        press(hc.ESCAPE)()
        say(typed(0), f"and the next is the field's: {d.told()['typed']}")
        press(TAB)()
        ok, got = hears(lambda: d.says({"bar": "closed"}))
        say(ok and hc.wait_for(lambda: not has("bar"), 2), f"it says that its last stop was passed: {got}")
        press(TAB)()
        ok, got = hears(lambda: [hc.told_to(c.ctl, {"cmd": "test_button", "x": 40, "y": 300, "state": s}) for s in ("press", "release")], CLOSED)
        say(ok and not has("bar"), f"a press of the pointer is back at the field: {got}")
        press(TAB)()
        ok, got = hears(lambda: hc.told_to(c.ctl, {"cmd": "test_lock", "event": "away"}), CLOSED)
        say(ok and not has("bar"), f"and so is another person's session: {got}")
        until(lambda t: t["rests"], "its rest")
        hc.told_to(c.ctl, {"cmd": "test_lock", "event": "front"})
        until(lambda t: not t["rests"] and c.program()["shown"] == 1, "the end of its rest")

        # The button chooses in the menu that it opened as it is let go, whichever comes first here.
        button = lambda state: hc.told_to(c.ctl, {"cmd": "test_button", "x": 40, "y": 300, "state": state})
        asks = lambda: bool(hc.wait_for(lambda: d.answers().get("leave", {}).get("is") == "asks", 1, 0.02))
        def button_opens():
            button("press")
            d.says({"menu": "open"})
            assert hc.wait_for(lambda: has("menu"), 2), f"no menu: {c.program()}"

        def ends():
            press(hc.ESCAPE)()
            d.says({"menu": "closed"})
            until(lambda t: "leave" not in t and not has("menu"), "the question's end")

        button_opens()
        d.says({"start": "restart"})
        say(not asks(), f"held down it chooses nothing in it: {d.told().get('leave')}")
        button("release")
        d.says({"menu": "closed"})
        until(lambda t: not has("menu"), "the menu's end")
        button_opens()
        button("release")
        d.says({"start": "restart"})
        say(asks(), f"let go it does: {d.told().get('leave')}")
        ends()
        button("press")
        button("release")
        d.says({"menu": "open"})
        d.says({"start": "restart"})
        say(asks(), f"let go before the menu has said that it is open, too: {d.told().get('leave')}")
        ends()

        # It hangs with the bar.
        press(TAB)()
        until(lambda t: has("bar") and has("drawn") == has("told"), "the bar")
        press(RIGHT)()
        late = hc.wait_for(lambda: has("late"), 3, 0.02)
        say(late and hc.wait_for(lambda: not has("bar") and has("shown") == 0, 1), f"a key that it does not answer shows the cover, and the keys are the field's: {c.program()}")
        until(lambda t: not has("late") and has("shown") == 1, "its answer")

        # The cover in its place.
        press(TAB)()
        time.sleep(0.1)
        press(hc.ESCAPE, hc.ESCAPE, hc.ESCAPE)()
        assert hc.wait_for(lambda: has("aside"), 3), f"it is not put aside: {c.program()}"
        n, t = len(asked()), len(words())
        hc.press(c.ctl, TAB)
        c.type(right)
        press(TAB, hc.ENTER)()
        opened = hc.wait_for(lambda: d.answers()["stage"] == "open", 5, 0.02)
        say(opened and asked()[n:] == [right] and words()[t:] == [], f"with the cover seen in its place Tab goes nowhere, and the password opens: {words()[t:]}, {c.stage()}")
        text = json.dumps(d.lines())
        say(all(right[i:i + 3] not in text for i in range(10)), "and no three letters of the password were on its line")
