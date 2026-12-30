"""A sign-in's desktop arrives (T2765; lock.rs, between.rs, `arrival_starts`): where the session opens as it comes
to the front, the program of the locked screen draws the sign-in screen's picture behind, and the lock's own
opening takes it away. The service is the check's own, the program a surface of one color, and the move is held
where it starts."""
import json
import os
import time

SECONDS = (12, 0)


def step(hc, renderer, target, work):
    if renderer == "gles":
        return
    rt = os.path.join(work, renderer + "-arrival")
    os.mkdir(rt, 0o700)
    say = lambda ok, what: hc.check(bool(ok), f"{renderer}: {what} (T2765)")
    right, blue = "vexqjypzwkbm", (32, 64, 160)
    with hc.lock_draws(renderer, target, rt, "wayland-arrival", right) as (c, born):
        d, a = born(), c.accounts
        event = lambda name: hc.told_to(c.ctl, {"cmd": "test_lock", "event": name})
        hold = lambda at: hc.told_to(c.ctl, {"cmd": "test_lock_move", "at": at})
        stage = lambda: hc.lock_state(c.ctl)["stage"]
        told = lambda pred, within=3: bool(hc.wait_for(lambda: pred(d.answers()), within, 0.02))
        opened = lambda since: [(o["op"], o.get("change")) for _, o in a.words[since:] if o["op"] == "will_open"]
        is_blue = lambda: hc.close(hc.pixel(c.look(), 40, 40), blue)
        assert told(lambda t: t.get("stage") == "open"), f"its first state: {d.told()}"
        assert d.up() == "configured %d %d" % hc.SIZE, "its surface"
        a.stop()
        a.knows = 1
        a.start()
        assert hc.wait_for(lambda: any(o["op"] == "people" for _, o in a.words), 8, 0.02), "the service does not hear of it"

        def behind():
            hold(None)
            event("away")
            assert told(lambda t: t.get("stage") == "locked" and t["rests"] and not t.get("arriving")), f"no rest behind: {d.told()}"

        def arrives(change):
            """Behind, `open`, a picture drawn, and held where the move starts."""
            behind()
            n = len(a.words)
            a.say(say="open", change=change)
            assert hc.wait_for(lambda: d.told().get("arriving"), 2, 0.01), f"not told to draw it: {d.told()}"
            d.answers()
            assert hc.wait_for(lambda: opened(n), 2, 0.01), "no `will_open`"
            hold(1.0)
            event("front")

        behind()
        n = len(a.words)
        a.say(say="open", change=1)
        ok = bool(hc.wait_for(lambda: d.told().get("arriving"), 2, 0.01))
        t = d.told()
        time.sleep(0.05)
        early = opened(n)
        say(ok and t["stage"] == "locked" and not t["rests"] and t["typed"] == 0 and not early,
            f"`open` behind: the program is told to draw what the desktop arrives with, with no character of a password, and `will_open` waits for that: {t}, {early}")
        since = time.monotonic()
        d.answers()
        ok = bool(hc.wait_for(lambda: opened(n), 1, 0.005))
        say(ok and time.monotonic() - since < 0.2, f"it has drawn, and `will_open` is said: {opened(n)} after {time.monotonic() - since:.3f} s")
        hold(1.0)
        event("front")
        say(stage() == "opening" and is_blue(), f"at the front the lock's own opening begins, with the program's picture: {stage()}, {hc.pixel(c.look(), 40, 40)}")
        keys = c.keys()
        c.type("ve")
        time.sleep(0.2)
        kept = c.keys() == keys
        hold(None)
        assert hc.stage_is(c.ctl, "open"), f"it does not end: {stage()}"
        c.type("ve")
        say(kept and hc.wait_for(lambda: c.keys() > keys, 2, 0.02), f"no app hears a key until it is over, and then does: {kept}, {c.keys() - keys}")

        arrives(2)
        assert stage() == "opening", f"no arrival: {stage()}"
        hc.press(c.ctl, hc.KEYS["q"], held=(hc.CONTROL, hc.SUPER))
        hold(None)
        say(hc.stage_is(c.ctl, "locked"), f"the key that locks, as it arrives: it turns round: {stage()}")
        c.type(right)
        hc.press(c.ctl, hc.ENTER)
        assert hc.stage_is(c.ctl, "open"), f"the password does not open it: {stage()}"

        arrives(3)
        assert stage() == "opening", f"no arrival: {stage()}"
        event("sleep")
        say(stage() == "locked", f"a sleep as it arrives: locked at once: {stage()}")

        behind()
        event("front")
        time.sleep(0.2)
        say(stage() == "locked" and not d.told().get("arriving"), f"with no `open` nothing arrives, and it is locked: {stage()}, {d.told()}")

        behind()
        n, since = len(a.words), time.monotonic()
        a.say(say="open", change=4)
        ok = bool(hc.wait_for(lambda: opened(n), 2, 0.005))
        waited = time.monotonic() - since
        event("front")
        say(ok and 0.25 < waited < 0.8 and stage() == "open", f"a program that draws nothing holds `will_open` for {waited:.2f} s, and then the session opens as ever: {stage()}")
