"""Several keyboard layouts (T2485; src/typing.rs, `Way`, and src/layout.rs): those of the person's list stand beside
the typing methods, and the same key and the bar's item go from one to the next. A switch is another keymap, for
every app at once, with the layout in force and none of the others. A locked screen has the account's own again.

What an app types is what it makes of the keys by the keymap that it was given. It draws nothing of its own to tell,
so with gles it returns at once. (A layout beside a typing method: step `switching`.)"""
import json
import os
import socket
import time

SECONDS = (7, 0)  # pixman and gles

SPACE, CTRL, CAPS = 57, 29, 58


def step(hc, renderer, target, work):
    if renderer == "gles":
        return
    rt = os.path.join(work, renderer + "-layouts")
    config = os.path.join(rt, "config")
    for folder in (rt, config):
        os.mkdir(folder, 0o700)
    # (On the French layout a, q, w and z are elsewhere.)
    right = "vexqjypzwkbm"
    say = lambda ok, what: hc.check(ok, f"{renderer}: {what} (T2485)")
    path = os.path.join(rt, "desk.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(path)
    listener.listen(4)
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    pieces = {"desk": f"command = {probe} --connect {path}\nfeed = yes\narea = column\n"}
    env = {"ROUGE_SHORTCUT_KEY_FOLDER": config, "XDG_DATA_HOME": os.path.join(rt, "data")}
    US, FRENCH, SWISS = {"layout": "us", "name": "English (US)"}, {"layout": "fr", "name": "French"}, {"layout": "ch", "variant": "fr", "name": "French (Switzerland)"}

    def file_says(*methods):
        # (Written beside the folder: one thing happens in it then, and it is read once. A second reading would wake
        # the loop, and hide a word that waits for that.)
        with open(os.path.join(rt, "keyboard.json.new"), "w") as f:
            json.dump({"methods": methods}, f)
        os.rename(os.path.join(rt, "keyboard.json.new"), os.path.join(config, "keyboard.json"))

    with listener, hc.lock_draws(renderer, target, rt, "wayland-layouts", right, env, pieces=pieces) as (c, born):
        d, desk, other = born(), hc.ShellProbe(listener), hc.Probe(target, c.cenv)
        states = []

        def told():
            """What the bar was last told; None where its line has nothing of them."""
            states.extend(s for s in map(json.loads, json.loads(desk("feed"))["lines"]) if "area" in s)
            return states[-1].get("typing") if states else None

        def becomes(on, *methods):
            return bool(hc.wait_for(lambda: told() == {"methods": list(methods), "on": on, "plain": None}, 3, 0.01))

        def name(app):
            return app("typed").split(" ", 7)[7]

        def has(app, layout):
            return bool(hc.wait_for(lambda: name(app) == layout["name"], 3, 0.02))

        def types(text):
            """What the keys that are these letters on an American keyboard type in the window."""
            c.win("typed")
            c.type(text)
            got = []
            hc.wait_for(lambda: got.append(c.win("typed").split(" ", 7)[5].strip("-")) or len("".join(got)) >= len(text), 2)
            return "".join(got)

        def control_space(times=1):
            hc.press(c.ctl, *[SPACE] * times, held=(CTRL,))

        def chooses(**names):
            desk("feed-write " + (json.dumps({"method": names}) + "\n").encode().hex())

        def until(pred, what, timeout=5):
            """The drawer answers each state until something is so of the last."""
            assert hc.wait_for(lambda: pred(d.answers()), timeout, 0.02), f"waited for {what}: {d.told()}, {c.program()}"

        try:
            until(lambda t: t.get("stage") == "open", "its first state")
            d.up()
            hc.wait_for(lambda: c.win("kfocus") == "kfocus main", 5)
            say(has(c.win, US) and told() is None, f"without a list there is one, and the bar has no item: {name(c.win)}, {told()}")

            # The list. One that is no layout is passed over, and the account's own is there once.
            # (After a second with nothing else to do: no key, frame or line brings the word to the bar then.)
            time.sleep(1)
            began = time.monotonic()
            file_says({"layout": "fr"}, {"layout": "none"}, {"layout": "us"}, {"layout": "ch", "variant": "fr"})
            ok = becomes(0, US, FRENCH, SWISS)
            took = time.monotonic() - began
            # (Once for each time that the file is read.)
            passed = c.logged().count("a keyboard layout of the person's list cannot be used, and is passed over")
            say(ok and passed >= 1 and has(c.win, US), f"the bar is told the account's own first, and each other once by its names, but for one that is no layout: {told()}, after {took:.2f} s, {passed} in the log")
            runs = hc.ask(c.ctl, {"cmd": "test_typing"})
            say(not runs["runs"] and not runs["added"], f"with layouts alone no typing method runs, and no app is offered text input: {runs}")

            # The key.
            control_space()
            typed = types("aq")
            say(typed == "qa" and has(c.win, FRENCH) and has(other, FRENCH) and becomes(1, US, FRENCH, SWISS),
                f"Control-Space goes to the next, for the app in front with its next key, and for every other: {typed}, {name(other)}, {told()}")
            control_space()
            typed = types("aq")
            say(typed == "aq" and becomes(0, US, FRENCH, SWISS), f"and back to the one before: {typed}, {told()}")
            control_space(2)
            swiss = has(c.win, SWISS) and becomes(2, US, FRENCH, SWISS)
            control_space(3)
            say(swiss and has(c.win, SWISS), f"with Control held it goes on through the list and around: {swiss}, {name(c.win)}")

            # The bar's item.
            chooses(layout="fr")
            rows = [has(c.win, FRENCH)]
            chooses(layout="ch")
            time.sleep(0.2)
            rows.append(name(c.win) == FRENCH["name"])
            chooses(layout="ch", variant="fr")
            rows.append(has(c.win, SWISS))
            chooses(layout="us")
            rows.append(has(c.win, US))
            say(rows == [True] * 4, f"what is chosen in the bar holds, by its code and its variant: {rows}")

            # Caps Lock.
            hc.press(c.ctl, CAPS)
            chooses(layout="fr")
            has(c.win, FRENCH)
            upper = types("aq")
            hc.press(c.ctl, CAPS)
            lower = types("aq")
            say((upper, lower) == ("QA", "qa"), f"Caps Lock stays as it was over a switch: {upper}, {lower}")

            # The lock. (Its picture is made while the screen is open.)
            resting = d.answers()["layout"]
            hc.press(c.ctl, hc.KEYS["q"], hc.KEYS["a"], held=(hc.CONTROL, hc.SUPER))
            until(lambda t: t["stage"] == "locked", "the lock")
            says, its = d.told()["layout"], has(other, US)
            for sent in ("us", "fr"):
                chooses(layout=sent)
            hc.press(c.ctl, hc.ESCAPE)
            c.type(right)
            hc.press(c.ctl, hc.ENTER)
            opened = hc.wait_for(lambda: d.answers()["stage"] == "open", 5, 0.02)
            asked = [t.decode() for t in c.accounts.asked]
            say(resting == says == US["name"] and its and opened and asked == [right], f"a locked screen has the account's own from its first state on, the one at rest before it too, and nothing is chosen in the bar behind it: {resting}, {says}, {its}, opened {opened}, asked for the right one {asked == [right]}")
            hc.wait_for(lambda: c.win("kfocus") == "kfocus main", 5)
            typed = types("aq")
            say(typed == "qa" and becomes(1, US, FRENCH, SWISS), f"after the way in the one before it is on again: {typed}, {told()}")

            # The list without it.
            file_says({"layout": "ch", "variant": "fr"})
            say(becomes(0, US, SWISS) and has(c.win, US), f"the one that is on is taken out of the list: the account's own holds: {told()}, {name(c.win)}")

            # One without Latin letters comes after the American one, for other programs' shortcuts (T2376).
            RUSSIAN = {"layout": "ru", "name": "Russian"}
            file_says({"layout": "ru"})
            becomes(0, US, RUSSIAN)
            control_space()
            # (A window without the keyboard is told the group as it gets it.)
            typed, two = types("aq"), [app("groups") for app in (c.win, other)]
            say(typed == "фй" and two == [f"groups English (US)|Russian on {n}" for n in (1, 0)] and becomes(1, US, RUSSIAN),
                f"a Russian one of the list comes after the American one in the keymap, and is typed with: {typed}, {two}, {told()}")
            control_space()
            typed, one = types("aq"), c.win("groups")
            say(typed == "aq" and one == "groups English (US) on 0", f"and the one before it is alone again: {typed}, {one}")
            file_says()
            say(bool(hc.wait_for(lambda: told() is None, 3, 0.02)), f"and with none left there is no item: {told()}")
        finally:
            other.close()
            desk.close()
