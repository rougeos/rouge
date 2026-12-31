"""A computer that wakes by its own clock lights no screen (T2683; unused.rs,
`unused_for_sleep`, lock.rs, `sleep_over`). The check plays the login service and the
base system's file that says what woke it. There is no card here: that a screen is put
out is what the compositor says of it, and nothing is drawn meanwhile.

Each of these is a fault that was put back and seen here:
1. the screens not put out before the line on a sleep is let go;
2. lit at the word of a wake by the clock;
3. told there that somebody is there before that nobody is;
4. a screen that comes lighting them;
5. an input lighting them before the computer has slept;
6. a sleep that was called off taken for a wake by the clock;
7. left lit where the locked screen was not shown in time;
8. what keeps the screen on taken for somebody being there.

And the key that wakes it is not typed (T2772), whichever of it and the word is read first."""

import os
import select
import time
import types

SECONDS = (40, 0)

# (A second or two more than the compositor's own limit on the line.)
HELD = (1.9, 3.5)


def wake_keys(hc, renderer, target, scene, Machine):
    """T2772: the key that woke the computer only lights the screen, and only that one."""
    say = lambda ok, what: hc.check(ok, f"{renderer}: {what} (T2772)")
    rt, bus, note, env, woke = scene("keys")
    now = lambda: time.clock_gettime_ns(time.CLOCK_MONOTONIC) // 1000
    with note, hc.lock_draws(renderer, target, rt, "wayland-wake-keys", "right", env) as (c, born):
        m = Machine(c, bus, woke)
        d = born()
        assert hc.wait_for(lambda: d.answers().get("stage") == "open", 5), d.told()
        d.up()

        def key(state=None, at=None):
            """A key, a made-up letter; `at`: pressed then, in µs."""
            more = ({"state": state} if state else {}) | ({"time_us": at} if at else {})
            hc.told_to(c.ctl, {"cmd": "test_key", "code": hc.KEYS["q"], **more})

        def typed():
            time.sleep(0.3)
            return d.answers()["typed"]

        def asleep():
            m.sleeps()
            m.slept()
            assert hc.wait_for(lambda: d.answers()["rests"], 3), d.told()

        # The word is read first; the key was pressed before the computer had a picture to show, and is read late.
        asleep()
        then = now()
        m.wakes(False)
        time.sleep(0.5)
        key("press", then)
        time.sleep(1)
        held = typed()
        key("release")
        none = typed()
        key()
        say((held, none, typed()) == (0, 0, 1), f"the word first: the key that woke it is not typed, held or let go, and the next is: {held}, {none}, {d.told()['typed']}")

        # The key is read first.
        asleep()
        key()
        first = typed()
        m.wakes(False)
        key()
        say((first, typed()) == (0, 1), f"the key first: it is not typed, and the one after the word is: {first}, {d.told()['typed']}")

        # No picture yet: the first key is not typed, the second is, at once.
        asleep()
        hc.told_to(c.ctl, {"cmd": "test_fail_renders", "n": 1000000})
        m.wakes(False)
        time.sleep(0.5)
        key()
        first = typed()
        key()
        second = typed()
        hc.told_to(c.ctl, {"cmd": "test_fail_renders", "n": 0})
        say((first, second) == (0, 1), f"before the picture is there only the first key is not typed: {first}, {second}")

        # A key pressed once the picture has been seen, after a wake that no key made.
        asleep()
        m.wakes(False)
        time.sleep(0.5)
        key()
        say(typed() == 1, f"a key pressed once the picture is up is typed: {d.told()['typed']}")

        # Something else woke it: the pointer, read after the word and before it.
        for before in (False, True):
            asleep()
            then = now()
            if before:
                m.move(300)
            m.wakes(False)
            if not before:
                m.move(320)
            key(at=then)
            say(typed() == 1, f"lit by the pointer ({'before' if before else 'after'} the word), the first key is typed: {d.told()['typed']}")

        # The pointer still moved as the computer went to sleep.
        m.sleeps()
        m.move(340)
        m.slept()
        assert hc.wait_for(lambda: d.answers()["rests"], 3), d.told()
        then = now()
        m.wakes(False)
        key(at=then)
        say(typed() == 0, f"a pointer that moved on the way to sleep leaves the key that wakes it untyped: {d.told()['typed']}")


def step(hc, renderer, target, work):
    # Nothing of it depends on the renderer.
    if renderer != "pixman":
        return
    say = lambda ok, what: hc.check(ok, f"{renderer}: {what} (T2683)")

    def scene(name):
        rt = os.path.join(work, f"{renderer}-dark-wake-{name}")
        os.mkdir(rt, 0o700)
        bus, note, env = hc.as_session(rt)
        woke = os.path.join(rt, "woke-by")
        env["ROUGE_COMPOSITOR_TEST_WOKE_BY_FILE"] = woke
        return rt, bus, note, env, woke

    class Machine:
        def __init__(self, c, bus, woke):
            self.c, self.bus, self.woke = c, bus, woke
            hc.wait_for(lambda: bus.sleep_lines and bus.hints, 5)

        def is_off(self):
            return hc.ask(self.c.ctl, {"cmd": "test_idle"})["screen"]["is_off"]

        def passes(self):
            f = hc.ask(self.c.ctl, {"cmd": "frames"})["frames"]
            return f["drawn"] + f["empty"]

        def move(self, x=300):
            hc.told_to(self.c.ctl, {"cmd": "test_motion", "x": x, "y": 300})

        def hints(self, since):
            return [h for _, h in self.bus.hints[since:]]

        def sleeps(self, within=1.0):
            """A sleep is coming: how long until our line is let go (None: never), and whether
            the screens were out by then."""
            t0 = time.monotonic()
            self.bus.sleeps(True)
            if not select.select([self.bus.sleep_lines[-1]], [], [], within)[0]:
                return None, False
            return time.monotonic() - t0, self.is_off()

        def slept(self):
            hc.ask(self.c.ctl, {"cmd": "test_idle", "slept_ms": 5000})

        def wakes(self, by_clock):
            """The login service's word, and the next line taken."""
            if by_clock:
                with open(self.woke + ".new", "w") as f:
                    f.write('{"woke_by":"clock"}\n')
                os.rename(self.woke + ".new", self.woke)
            elif os.path.exists(self.woke):
                os.remove(self.woke)
            n = len(self.bus.sleep_lines)
            self.bus.sleeps(False)
            assert hc.wait_for(lambda: len(self.bus.sleep_lines) > n, 3), "no new line"
            # (What it says is on the bus by then, or follows at once.)
            time.sleep(0.4)

    wake_keys(hc, renderer, target, scene, Machine)

    rt, bus, note, env, woke = scene("locked")
    with note, hc.lock_draws(renderer, target, rt, "wayland-dark", "right", env) as (c, born):
        m = Machine(c, bus, woke)
        d = born()
        assert hc.wait_for(lambda: d.answers().get("stage") == "open", 5), d.told()
        d.up()
        rests = lambda want: bool(hc.wait_for(lambda: d.answers()["rests"] == want, 3))

        # A person's wake.
        took, was_out = m.sleeps()
        say(took is not None and was_out and c.stage() == "locked", f"the screens are out before the line on a sleep is let go: {took}, {was_out}")
        m.slept()
        n = len(bus.hints)
        m.wakes(False)
        say(not m.is_off() and m.hints(n) == [True] and rests(False), f"a person's wake lights them at the word: {m.is_off()}, {m.hints(n)}, {d.told()}")

        # A wake by the clock.
        m.move()
        hc.wait_for(lambda: m.hints(0)[-1:] == [False], 3)
        m.sleeps()
        m.slept()
        assert rests(True)
        before, n = m.passes(), len(bus.hints)
        m.wakes(True)
        say(m.is_off() and m.hints(n) == [True], f"a wake by the clock lights nothing, and says that nobody is there, with no \"somebody\" first: {m.is_off()}, {m.hints(n)}")
        say(d.answers()["rests"] and m.passes() == before, f"nothing is drawn, and the locked screen's program rests: {d.told()['rests']}, {m.passes() - before} passes")
        c.menu("layer note top 0 40 884422 anchor=tlr exclusive=40 keyboard=none")
        added = hc.told_to(c.ctl, {"cmd": "test_screen_add", "width": hc.SIZE[0], "height": hc.SIZE[1]})["output"]
        time.sleep(0.3)
        say(m.is_off() and d.answers()["rests"], f"neither what a program draws nor a screen that comes lights them: {m.is_off()}")
        held = hc.told_to(c.ctl, {"cmd": "test_screen_leaves", "output": added})["held"]
        hc.told_to(c.ctl, {"cmd": "test_screen_back", "output": added})
        say(held and m.is_off(), f"a screen that is pulled and put back meanwhile is kept, in the dark: {held}")

        # The next one, a day later.
        m.sleeps()
        m.slept()
        n = len(bus.hints)
        m.wakes(True)
        say(m.is_off() and m.hints(n) == [True], f"and so a second time in a row: {m.is_off()}, {m.hints(n)}")

        # The person comes.
        n = len(bus.hints)
        m.move(320)
        lit = not m.is_off()
        say(lit and bool(hc.wait_for(lambda: m.hints(n) == [False], 3)) and rests(False), f"an input then lights them, and says at once that somebody is there: {lit}, {m.hints(n)}")

        # The person and the clock at once: the input is read before the word.
        m.sleeps()
        m.slept()
        m.wakes(True)
        m.sleeps()
        m.slept()
        n = len(bus.hints)
        m.move(340)
        lit = not m.is_off()
        m.wakes(True)
        say(lit and not m.is_off() and m.hints(n) == [False], f"an input read before the word of a wake by the clock: lit, and nothing says that nobody is there: {lit}, {m.hints(n)}")

        # A sleep that is called off: the file of the last wake still there.
        m.sleeps()
        m.move(360)
        say(m.is_off(), "an input before the computer has slept lights nothing: it would wake lit")
        m.wakes(True)
        say(not m.is_off(), "a sleep that is called off lights them at once, whatever the file says")

        # The locked screen is never shown.
        hc.ask(c.ctl, {"cmd": "unlock"})
        assert hc.stage_is(c.ctl, "open")
        m.move(380)
        hc.told_to(c.ctl, {"cmd": "test_fail_renders", "n": 1000000})
        took, was_out = m.sleeps(5)
        say(took is not None and HELD[0] <= took <= HELD[1] and was_out, f"where it is not shown in time the screens are put out all the same, before the line goes: {took}, {was_out}")
        hc.told_to(c.ctl, {"cmd": "test_fail_renders", "n": 0})
        m.slept()
        m.wakes(True)
        say(m.is_off(), "and stay so at a wake by the clock")
        m.move(400)
        say(not m.is_off() and c.stage() == "locked", f"lit by the person, locked: {c.stage()}")

    # A session that started open and cannot check a password: not locked, and out all the same.
    rt, bus, note, env, woke = scene("open")
    with note:
        comp, ctl, _, log = hc.lock_start(renderer, target, rt, "wayland-dark-open", None, env, how="open")
        try:
            m = Machine(types.SimpleNamespace(ctl=ctl), bus, woke)
            took, was_out = m.sleeps()
            m.slept()
            n = len(bus.hints)
            m.wakes(True)
            stage = hc.lock_state(ctl)["stage"]
            say(was_out and took < 0.5 and m.is_off() and stage == "open" and m.hints(n) == [True],
                f"a screen that stays open at a sleep is put out too, and stays so at a wake by the clock: {took}, {was_out}, {stage}, {m.hints(n)}")
        finally:
            hc.stop(comp, log)
            log.close()

    # A video that keeps the screen on as the computer goes to sleep: at a wake by the clock nobody
    # is there all the same. The base system reads that hint, and would stay awake in a bag.
    rt, bus, note, env, woke = scene("film")
    with open(env["ROUGE_IDLE_AFTER_FILE"], "w") as f:
        # (Long, as a computer's is: a short one would say it soon after the screens go dark, whatever the wake did.)
        f.write("600\n")
    with note, hc.lock_with(renderer, target, rt, "wayland-dark-film", "right", env) as c:
        m = Machine(c, bus, woke)
        idle = lambda: hc.ask(c.ctl, {"cmd": "test_idle"})
        c.menu("toplevel 500 400 aa5533")
        c.menu("keep-awake on")
        assert hc.wait_for(lambda: idle()["awake"], 5), idle()
        m.move()
        time.sleep(0.5)
        held = m.hints(0)[-1:] == [False]
        m.sleeps()
        m.slept()
        n = len(bus.hints)
        m.wakes(True)
        time.sleep(2)
        keepers = idle()["keepers"]
        say(held and keepers == 1 and m.hints(n) == [True] and m.is_off(),
            f"an app that keeps the screen on does not say that somebody is there at a wake by the clock: {held}, {keepers}, {m.hints(n)}")
        n = len(bus.hints)
        m.move(320)
        say(bool(hc.wait_for(lambda: m.hints(n)[:1] == [False], 3)), f"the person does: {m.hints(n)}")
