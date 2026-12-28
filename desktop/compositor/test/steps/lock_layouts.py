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

SECONDS = (8, 0)  # pixman and gles

SPACE, CTRL = 57, 29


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
    env = {"ROUGE_SHORTCUT_KEY_FOLDER": config, "ROUGE_COMPOSITOR_TEST_ENGINE": program, "XDG_DATA_HOME": os.path.join(rt, "data")}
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

        def press():
            for state in ("press", "release"):
                hc.told_to(c.ctl, {"cmd": "test_button", "x": 40, "y": 300, "state": state})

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
        say(went == [True] * 4, f"Control-Space goes from one to the next, and never to a method: {went}, {d.told()}")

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
        file_says({"layout": "ch", "variant": "fr"})
        say(on and is_on(0, [US, SWISS]), f"the one that is on is taken out of the list: {on}, {d.told()}")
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
