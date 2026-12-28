"""The system keys on a locked screen (T2219; feed.rs and lock_program.rs): the volume's, the lights' and
the music's reach the desktop's program as ever, and no app. What that program says a key made of a level is
passed on to the program that draws the locked screen, for its pill: after such a key alone, of that level
alone, and only while it is seen on a lit screen. Nothing else of the session is on its line. With it gone,
or put aside, the keys go on.

The check is both programs. It draws nothing of its own to tell, so with gles it returns at once."""
import json
import os
import signal
import time

SECONDS = (20, 0)  # pixman and gles

NAMES = {115: "volumeUp", 114: "volumeDown", 113: "mute", 248: "micMute", 225: "brightnessUp", 224: "brightnessDown",
         230: "keyboardLightUp", 229: "keyboardLightDown", 164: "play", 163: "next", 165: "previous"}
UP, MUTE, DIM, BACKLIGHT, PLAY = 115, 113, 224, 230, 164
# All that a line to the program that draws the locked screen may have in it.
STATE = {"n", "stage", "rests", "screens", "typed", "caps", "layout", "check", "until"}
LEVEL = {"level", "at", "muted"}


def step(hc, renderer, target, work):
    if renderer == "gles":
        return
    rt = os.path.join(work, renderer + "-lock-levels")
    os.mkdir(rt, 0o700)
    right = "vexqjypzwkbm"
    say = lambda ok, what: hc.check(ok, f"{renderer}: {what} (T2219 levels)")
    level = lambda name="volume", at=4375, muted=False: {"level": name, "at": at, "muted": muted}

    with hc.lock_draws(renderer, target, rt, "wayland-lock-levels", right) as (c, born):
        d = born()
        words = lambda: [l for l in d.lines() if "level" in l]
        keys = lambda: [l["key"] for l in c.told() if "key" in l]
        asked = lambda: [l for l in c.told() if "focus" in l][-1].get("levels")
        desktop_says = lambda *lines: c.menu("feed-write " + "".join(json.dumps(l) + "\n" for l in lines).encode().hex())

        def until(pred, what, timeout=5):
            """The drawer answers each state until something is so of the last."""
            assert hc.wait_for(lambda: pred(d.answers()), timeout, 0.02), f"waited for {what}: {d.told()}, {c.program()}"

        def lock():
            hc.press(c.ctl, hc.KEYS["q"], held=(hc.CONTROL, hc.SUPER))
            until(lambda t: t["stage"] == "locked" and c.program()["shown"] == 1, "the lock")

        def passed_on(*lines, wait=0.4):
            """What the drawer is told of what the desktop's program says now."""
            n = len(words())
            assert desktop_says(*lines) == "wrote"
            hc.wait_for(lambda: len(words()) - n > len(lines), wait, 0.02)
            return words()[n:]

        until(lambda t: t.get("stage") == "open", "its first state")
        d.up()

        # Open: the bar has its own pill.
        hc.press(c.ctl, UP)
        say(hc.wait_for(lambda: keys() == ["volumeUp"], 2) and asked() is None and passed_on(level()) == [],
            f"open, the desktop's program is told of the key, and what it says of the level is not asked for and goes nowhere: {keys()}, {words()}")

        lock()
        say(hc.wait_for(lambda: asked() is True, 2), f"locked, it is asked for: {c.told()[-1]}")
        typed, had = d.told()["typed"], c.keys()
        hc.press(c.ctl, *NAMES)
        say(hc.wait_for(lambda: keys()[1:] == list(NAMES.values()), 2) and c.keys() == had and d.told()["typed"] == typed and words() == [],
            f"each system key reaches the desktop's program, and neither a window, the password nor the locked screen: {keys()[1:]}, {c.keys() - had}, {d.told()}, {words()}")

        for code, line in ((UP, level()), (MUTE, level(muted=True)), (DIM, level("brightness", 0)), (BACKLIGHT, level("keyboard", 10_000))):
            hc.press(c.ctl, code)
            got = passed_on(line)
            say(got == [line], f"{NAMES[code]}: the locked screen is told how the level stands: {got}")
        got = passed_on(level())
        say(got == [], f"not of another level than the key's: {got}")
        hc.press(c.ctl, UP)
        got = passed_on(*[level(at=i) for i in range(9)])
        say(got == [level(at=i) for i in range(4)], f"a key gives four lines at most: {got}")
        time.sleep(1.1)
        got = passed_on(level())
        say(got == [], f"a volume that no key changed is not told: {got}")
        hc.press(c.ctl, UP)
        time.sleep(1.1)
        got = passed_on(level())
        say(got == [], f"nor one long after a key: {got}")
        hc.press(c.ctl, PLAY)
        got = passed_on(level())
        say(got == [], f"nor one after a key for the music: {got}")

        # Nobody sees it.
        hc.told_to(c.ctl, {"cmd": "test_lock", "event": "away"})
        until(lambda t: t["rests"], "its rest")
        hc.press(c.ctl, UP)
        got = passed_on(level())
        hc.told_to(c.ctl, {"cmd": "test_lock", "event": "front"})
        until(lambda t: not t["rests"] and c.program()["shown"] == 1, "the end of its rest")
        say(got == [], f"at rest it is told of none, so that its picture stays without a pill: {got}")
        hc.press(c.ctl, UP)
        got = passed_on(level())
        say(got == [level()], f"and of the next after that: {got}")

        # Put aside, and gone.
        hc.press(c.ctl, *[hc.ESCAPE] * 3)
        assert hc.wait_for(lambda: c.program()["shown"] == 0, 2), "the cover"
        n = len(keys())
        hc.press(c.ctl, UP)
        got = passed_on(level())
        say(got == [] and keys()[n:] == ["volumeUp"], f"with the cover in its place the key does what it does, and it is told nothing: {got}, {keys()[n:]}")
        lines = d.lines()
        strange = [l for l in lines if "lock" not in l and not (set(l) == STATE or set(l) == LEVEL)]
        say(len(lines) > 12 and strange == [], f"in {len(lines)} lines to it there is the lock's state and a level, and nothing else: {strange}")
        os.kill(d.pid, signal.SIGKILL)
        n = len(keys())
        hc.press(c.ctl, UP)
        ok = hc.wait_for(lambda: keys()[n:] == ["volumeUp"], 2)
        wrote = desktop_says(level())
        c.type(right)
        hc.press(c.ctl, hc.ENTER)
        say(ok and wrote == "wrote" and hc.stage_is(c.ctl, "open") and hc.wait_for(lambda: asked() is None, 2),
            f"with that program killed the key does what it does, and the password opens: {keys()[n:]}, {wrote}, {c.stage()}, {asked()}")

        # What is no such line ends what the piece may say, and nothing else.
        said = desktop_says({**level(), "at": 10_001})
        ok = hc.wait_for(lambda: desktop_says(level()).startswith("refused"), 2)
        n = len(keys())
        hc.press(c.ctl, UP)
        say(ok and hc.wait_for(lambda: keys()[n:] == ["volumeUp"], 2), f"more than the whole is no level: the desktop's program is heard no more, and has its keys: {said}, {keys()[n:]}")
