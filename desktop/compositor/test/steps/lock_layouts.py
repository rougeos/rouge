"""Several keyboard layouts on a locked screen (T2485, T2219; src/typing.rs, `typing_at_lock`, and src/lock_program.rs):
a password is typed in the account's own until the person goes to another there, by the key or by the menu of the
program that draws the screen, which is told which one is on. No typing method is among them. The check is that
program.

It draws nothing of its own to tell, so with gles it returns at once."""
import json
import os
import shutil
import signal
import time

SECONDS = (25, 0)  # pixman and gles

SPACE, CTRL, HANGUL = 57, 29, 122


def step(hc, renderer, target, work):
    if renderer == "gles":
        return
    rt = os.path.join(work, renderer + "-lock-layouts")
    config = os.path.join(rt, "config")
    for folder in (rt, config):
        os.mkdir(folder, 0o700)
    right = "vexqjypzwkbm"
    # Where the French layout has the letters that are elsewhere there, by their American keys.
    FRENCH_KEYS = {"q": "a", "a": "q", "z": "w", "w": "z", "m": ";"}
    say = lambda ok, what: hc.check(ok, f"{renderer}: {what} (T2485 lock)")
    program = shutil.copy(os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "engine-stand-in.py"), os.path.join(rt, "bwrap"))
    os.chmod(program, 0o700)
    refuse = os.path.join(rt, "refuse")
    # (A locked screen goes dark after 60 seconds of these: 3.6.)
    with open(os.path.join(config, "screen.json"), "w") as f:
        f.write('{"lockAfter":"never"}')
    env = {"ROUGE_SHORTCUT_KEY_FOLDER": config, "ROUGE_COMPOSITOR_TEST_ENGINE": program, "XDG_DATA_HOME": os.path.join(rt, "data"),
           "ROUGE_COMPOSITOR_TEST_SCREEN_SECOND_MS": "60", "ROUGE_KEYBOARD_REFUSE": refuse}
    US, FRENCH, SWISS = "English (US)", "French", "French (Switzerland)"
    ALL = [US, FRENCH, SWISS]

    def file_says(*methods):
        with open(os.path.join(config, "keyboard.json.new"), "w") as f:
            json.dump({"methods": methods}, f)
        os.rename(os.path.join(config, "keyboard.json.new"), os.path.join(config, "keyboard.json"))

    with hc.lock_draws(renderer, target, rt, "wayland-lock-layouts", right, env) as (c, born):
        d = born()

        def until(pred, what, timeout=5):
            """The drawer answers each state until something is so of the last."""
            assert hc.wait_for(lambda: pred(d.answers()), timeout, 0.02), f"waited for {what}: {d.told()}, {c.program()}"

        def is_on(place, names=ALL):
            """That the state comes to say this of them, and the layout with it."""
            return bool(hc.wait_for(lambda: d.answers().get("layouts") == {"names": names, "on": place} and d.told()["layout"] == names[place], 2, 0.02))

        def lock():
            hc.press(c.ctl, hc.KEYS["q"], hc.KEYS["a"], held=(hc.CONTROL, hc.SUPER))
            until(lambda t: t["stage"] == "locked" and c.program()["shown"] == 1, "the lock")

        def control_space(times=1):
            hc.press(c.ctl, *[SPACE] * times, held=(CTRL,))

        def key(code, state=None):
            hc.told_to(c.ctl, {"cmd": "test_key", "code": code, **({"state": state} if state else {})})

        def press():
            for state in ("press", "release"):
                hc.told_to(c.ctl, {"cmd": "test_button", "x": 40, "y": 300, "state": state})

        def goes_to(place, names=ALL):
            """By the menu."""
            press()
            d.says({"layout": place})
            return is_on(place, names)

        def happens(*events):
            for event in events:
                hc.told_to(c.ctl, {"cmd": "test_lock", "event": event})
            until(lambda t: not t["rests"] and c.program()["shown"] == 1, "its picture")

        def opens(text):
            """What the account service was asked with these keys, and whether they opened the screen."""
            n = len(c.accounts.asked)
            c.type(text)
            hc.press(c.ctl, hc.ENTER)
            hc.wait_for(lambda: d.answers() and len(c.accounts.asked) > n, 3, 0.02)
            opened = hc.wait_for(lambda: d.answers()["stage"] == "open", 3, 0.02)
            return [t.decode() for t in c.accounts.asked[n:]] == [right], bool(opened)

        until(lambda t: t.get("stage") == "open", "its first state")
        d.up()

        # One alone.
        file_says({"typing": "korean"})
        hc.wait_for(lambda: hc.ask(c.ctl, {"cmd": "test_typing"})["is_ready"], 5)
        lock()
        control_space()
        time.sleep(0.2)
        alone = d.answers()
        say("layouts" not in alone and alone["layout"] == US, f"with one layout and a method there is nothing to choose, and Control-Space does nothing: {alone}")
        opens(right)

        # Several, and a method between them.
        file_says({"layout": "fr"}, {"typing": "korean"}, {"layout": "ch", "variant": "fr"})
        at_rest = is_on(0)
        control_space()
        kept = is_on(0)
        lock()
        say(at_rest and kept and is_on(0), f"a lock begins with the account's own, and its picture at rest has it too, whatever is on in the session: {at_rest}, {kept}, {d.told()}")
        control_space()
        went = [is_on(1)]
        control_space()
        went.append(is_on(0))
        control_space(2)
        went.append(is_on(2))
        control_space(4)
        went.append(is_on(0))
        hc.press(c.ctl, HANGUL)
        time.sleep(0.1)
        went.append(is_on(0))
        say(went == [True] * 5, f"Control-Space goes from one to the next, and never to a method, whose key does nothing: {went}, {d.told()}")

        # The menu.
        d.says({"layout": 1})
        time.sleep(0.2)
        chosen = [is_on(0)]
        for place, comes in ((1, 1), (3, 1), (2, 2)):
            press()
            d.says({"layout": place})
            time.sleep(0.1)
            chosen.append(is_on(comes))
        say(chosen == [True] * 4, f"one is chosen by its place, after a press alone, and none that is not there: {chosen}, {d.told()}")

        # What is pressed one after the other, with Control held.
        begins = goes_to(1) and goes_to(0)
        key(CTRL, "press")
        press()
        key(SPACE)
        on = is_on(1)
        d.says({"layout": 2})
        time.sleep(0.1)
        say(begins and on and is_on(1), f"Control-Space is a key: a press before it chooses nothing after it: {begins}, {on}, {d.told()}")
        chosen = goes_to(2)
        key(SPACE)
        say(chosen and is_on(1), f"after a choice in the menu it goes to the one before, though Control was held all along: {chosen}, {d.told()}")
        key(CTRL, "release")

        # The list changes under the menu.
        reset = goes_to(0)
        file_says({"layout": "ch", "variant": "fr"}, {"layout": "fr"})
        turned = [US, SWISS, FRENCH]
        assert hc.wait_for(lambda: d.told()["layouts"]["names"] == turned, 5, 0.02), f"no other list: {d.told()}"
        press()
        d.says({"layout": 1})
        time.sleep(0.1)
        kept = d.told()["layouts"] == {"names": turned, "on": 0}
        shown = not c.program()["late"] and is_on(0, turned)
        say(reset and kept and shown and goes_to(1, turned), f"a place counts for the list that is drawn, and not for one that came since: {reset}, {kept}, {shown}, {d.told()}")
        file_says({"layout": "fr"}, {"typing": "korean"}, {"layout": "ch", "variant": "fr"})
        is_on(2)
        goes_to(0)

        # While a password is checked, and on a dark screen.
        c.accounts.takes = 0.6
        c.type("ab")
        hc.press(c.ctl, hc.ENTER)
        until(lambda t: t["check"] == "checking", "the check")
        control_space()
        checked = d.answers()["check"] == "checking"
        until(lambda t: t["check"] != "checking", "its end")
        c.accounts.takes = 0
        say(checked and is_on(0), f"while a password is checked it does nothing: {checked}, {d.told()}")
        is_off = lambda: hc.ask(c.ctl, {"cmd": "test_idle"})["screen"]["is_off"]
        dark = hc.wait_for(lambda: d.answers() and is_off(), 10, 0.05)
        control_space()
        until(lambda t: not t["rests"], "the light")
        lit = is_on(0)
        control_space()
        say(bool(dark) and lit and is_on(2), f"on a dark screen it lights it and does nothing else, and the next one switches: {dark}, {lit}, {d.told()}")

        # Another session in front, and a sleep.
        was = []
        for events in (("away", "front"), ("sleep",)):
            was.append(goes_to(1))
            happens(*events)
            was.append(is_on(0))
        say(was == [True] * 4, f"and it begins with the account's own again after another session, and with a sleep: {was}, {d.told()}")

        # The password.
        press()
        d.says({"layout": 1})
        is_on(1)
        r = opens("".join(FRENCH_KEYS.get(letter, letter) for letter in right))
        say(r == (True, True), f"the password is typed in the one that is on: asked for the right one, and opened: {r}")
        lock()
        again = is_on(0)
        r = opens(right)
        say(again and r == (True, True), f"the next lock begins with the account's own again: {again}, {r}")

        # The list, and the cover.
        lock()
        control_space()
        on = is_on(1)
        c.type("ab")
        file_says({"layout": "ch", "variant": "fr"})
        out = is_on(0, [US, SWISS])
        say(on and out, f"the one that is on is taken out of the list: {on}, {d.told()}")
        say(out and d.told()["typed"] == 0, f"and what was typed in it goes: {d.told()['typed']}")

        # One that the seat does not take, first the account's own.
        file_says({"layout": "fr"}, {"layout": "ch", "variant": "fr"})
        is_on(0)
        r = opens(right)
        control_space()
        session = hc.wait_for(lambda: hc.ask(c.ctl, {"cmd": "lock_state"})["layout"] == FRENCH, 2, 0.02)
        open(refuse, "w").close()
        lock()
        stays = is_on(1)
        os.remove(refuse)
        happens("away", "front")
        taken = is_on(0)
        open(refuse, "w").close()
        control_space()
        time.sleep(0.1)
        say(r == (True, True) and session and stays and is_on(0), f"where the keys do not go to another, what is said is the one that they have: {r}, {session}, {stays}, {d.told()}")
        say(stays and taken, f"and it is asked of them again: {taken}")
        os.remove(refuse)
        happens("away", "front")

        # The cover where the field is.
        on = goes_to(1)
        n = d.told()["n"]
        d.p("layer-unmap one")
        told = d.told()["layouts"]["on"], d.told()["n"] > n
        d.p("layer-map one %d %d 2040a0 argb opaque" % hc.SIZE)
        time.sleep(0.1)
        still = c.program()
        until(lambda t: c.program()["shown"] == 1, "its picture")
        say(on and told == (0, True) and still["shown"] == 0 and not still["late"],
            f"its picture taken away, the account's own holds, and the one that says another is not shown again: {on}, {told}, {still}")
        on, n = goes_to(1), d.told()["n"]
        c.type("a")
        assert hc.wait_for(lambda: c.program()["late"], 3, 0.01), f"it is not late: {c.program()}"
        old = d.told()["n"]
        d.says({"drawn": n + 1})
        time.sleep(0.1)
        still = c.program()
        say(on and old == n + 2 and still["shown"] == 0 and is_on(0), f"nor when it draws that one late: {on}, {n}, {old}, {still}")
        until(lambda t: c.program()["shown"] == 1, "its picture")
        hc.press(c.ctl, hc.ESCAPE)
        second = hc.told_to(c.ctl, {"cmd": "test_screen_add", "width": 640, "height": 480})["output"]
        until(lambda t: t["screens"][-1] == second, "the second screen")
        d.up("two", 1)
        until(lambda t: c.program()["shown"] == 2, "its picture on both")
        on = goes_to(1)
        d.p("layer-unmap one")
        until(lambda t: c.program()["shown"] == 1, "the cover on the main screen")
        own = is_on(0)
        control_space()
        time.sleep(0.1)
        say(on and own and is_on(0), f"with the cover on the main screen alone it is the account's own too, and the key does nothing: {on}, {own}, {d.told()}")
        d.p("layer-map one %d %d 2040a0 argb opaque" % hc.SIZE)
        hc.told_to(c.ctl, {"cmd": "test_screen_remove", "output": second})
        until(lambda t: t["screens"] != [] and second not in t["screens"] and c.program()["shown"] == 1, "one screen")
        file_says({"layout": "ch", "variant": "fr"})
        is_on(0, [US, SWISS])
        control_space()
        on = is_on(1, [US, SWISS])
        os.kill(d.pid, signal.SIGKILL)
        hc.wait_for(lambda: c.program()["shown"] == 0, 2, 0.01)
        control_space()
        n = len(c.accounts.asked)
        c.type(right)
        hc.press(c.ctl, hc.ENTER)
        opened = hc.wait_for(lambda: hc.ask(c.ctl, {"cmd": "lock_state"})["lock"]["stage"] == "open", 5, 0.02)
        asked = [t.decode() for t in c.accounts.asked[n:]] == [right]
        say(on and asked and bool(opened), f"with that program gone the cover cannot say which is on: it is the account's own, and stays so: {on}, asked for the right one {asked}, opened {bool(opened)}")
