"""A piece of the desktop says that what it started did not open, and the keyboard goes back at once
(T2848, opening.rs). The dock says it: `{"starts":N}` at the press, `{"unopened":N}` when nothing comes. Only
for the opening that it started with that word, not for an older or another one."""

import json
import os
import socket
import time

SECONDS = (8, 0)

DOCK = "org.rouge.Shell.dock"
# Long, so that a keyboard that is back soon is back by the word.
LIFE = 4.0


def step(hc, renderer, target, work):
    if renderer == "gles":  # nothing of it is drawn
        return
    say = lambda ok, what: hc.check(bool(ok), f"{renderer}: unopened: {what} (T2848)")
    rt = os.path.join(work, f"{renderer}-unopened")
    folder = os.path.join(rt, "shell.d")
    os.makedirs(folder, 0o700)
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(os.path.join(rt, "dock.sock"))
    listener.listen(4)
    with open(os.path.join(folder, "dock.shell"), "w") as f:
        f.write(f"command = {probe} --connect {rt}/dock.sock\norder = 10\nfeed = yes\ndock = {DOCK}\n")

    comp = dock = None
    probes = []
    try:
        comp, ctl, asked, log = hc.start(renderer, target, rt, "wayland-unopened",
                                         {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_OPENING_MS": str(int(LIFE * 1000))},
                                         ("--shell-folders", folder))
        cenv = {k: v for k, v in asked.items() if k != "PROBE_CONTROL"}
        W, H = hc.SIZE
        dock = hc.ShellProbe(listener)
        # (One that keeps no room hides: hiding.rs.)
        dock(f"layer {DOCK} top 400 56 222222 anchor=b exclusive=56 keyboard=none")

        def windows():
            return [w for w in hc.told_to(ctl, {"cmd": "windows"})["windows"] if w["mapped"]]

        focused = lambda: [w["id"] for w in windows() if w["focused"]]

        def opened(env, rgb):
            p = hc.Probe(target, env)
            probes.append(p)
            before = {w["id"] for w in windows()}
            p(f"toplevel 300 200 {rgb}")
            return p, next(w["id"] for w in windows() if w["id"] not in before)

        def word(**line):
            # (A compositor that does not know the word hears the piece no more: the checks say what it did.)
            dock("feed-write " + (json.dumps(line, separators=(",", ":")) + "\n").encode().hex())

        def press():
            before = presses()
            hc.told_to(ctl, {"cmd": "test_click", "x": W // 2, "y": H - 28})
            # (Without it the press fell on the desktop, which takes the keyboard from the windows too.)
            assert hc.wait_for(lambda: presses() == before + 2, 2), "the press is not the dock's"

        def presses():
            return int(dock("pointer").split()[3])

        def token():
            return dock("token last").split()[-1]

        def goes_to(i, within=0.5):
            return hc.wait_for(lambda: focused() == [i], within)

        def click_on(i):
            """At the corner of each that the other does not cover."""
            w = next(w for w in windows() if w["id"] == i)
            x, y = (w["x"] + 8, w["y"] + 8) if i == ia else (w["x"] + w["width"] - 8, w["y"] + w["height"] - 8)
            hc.told_to(ctl, {"cmd": "test_click", "x": x, "y": y})

        a, ia = opened(cenv, "3355aa")
        b, ib = opened(asked, "aa5533")

        def starts(n):
            """A press on the dock that starts something: nobody has the keyboard."""
            press()
            word(starts=n)
            t = token()
            assert hc.wait_for(lambda: focused() == [], 2), f"nobody has the keyboard while it opens: {focused()}"
            return t

        def settle():
            """Whatever still waits is over, and the second window has the keyboard."""
            hc.wait_for(lambda: focused() != [], LIFE + 1)
            click_on(ib)
            assert goes_to(ib, 2), focused()

        settle()
        starts(1)
        word(unopened=1)
        back = goes_to(ib)
        say(back, f"said, the keyboard goes back at once to the window that had it: {focused()}, want {[ib]}")

        settle()
        starts(2)
        click_on(ia)
        assert goes_to(ia, 2), focused()
        word(unopened=2)
        time.sleep(0.5)
        say(focused() == [ia], f"a window chosen meanwhile keeps it: {focused()}, want {[ia]}")

        settle()
        starts(3)
        starts(4)
        word(unopened=3)
        time.sleep(0.5)
        held = focused()
        word(unopened=4)
        say(held == [] and goes_to(ib), f"a late word of an older opening does nothing to the newer one, whose own ends it: {held}, then {focused()}")

        settle()
        starts(5)
        press()  # another's opening: nothing is said at its press
        token()
        assert hc.wait_for(lambda: focused() == [], 2), focused()
        word(unopened=5)
        time.sleep(0.5)
        say(focused() == [], f"nor to one that was started with no such word: {focused()}")

        settle()
        press()
        word(starts=6)
        word(unopened=6)
        t = token()
        time.sleep(0.3)
        say(focused() == [ib], f"said before the token is asked for: nobody's keyboard is never taken: {focused()}, want {[ib]}")

        settle()
        t = starts(7)
        a(f"activate {t}")
        there = goes_to(ia, 2)
        word(unopened=7)
        time.sleep(0.3)
        say(there and focused() == [ia], f"what opens has the keyboard as ever, and a word after that does nothing: {there}, {focused()}")
    finally:
        for p in probes:
            p.close()
        if dock:
            dock.close()
        listener.close()
        if comp:
            hc.stop(comp, log)
