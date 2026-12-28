"""A network that the computer has saved, joined from a locked screen without the password (T2219; leave.rs). The
program that draws the locked screen names it after a press, the desktop's program joins it, and one word comes
back. The check is both programs.

It draws nothing of its own to tell, so with gles it returns at once."""
import json
import os
import socket
import time

SECONDS = (45, 0)  # pixman and gles

AGAIN = 5  # leave.rs, JOINS_AGAIN


def step(hc, renderer, target, work):
    if renderer == "gles":
        return
    rt = os.path.join(work, renderer + "-lock-join")
    os.mkdir(rt, 0o700)
    right = "vexqjypzwkbm"
    say = lambda ok, what: hc.check(ok, f"{renderer}: {what} (T2219 join)")
    path = os.path.join(rt, "desk.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(path)
    listener.listen(4)
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    pieces = {"desk": f"command = {probe} --connect {path}\nfeed = yes\nends = yes\n"}

    with listener, hc.lock_draws(renderer, target, rt, "wayland-lock-join", right, pieces=pieces) as (c, born):
        d, desks, last = born(), [hc.ShellProbe(listener)], [0.0]
        heard = lambda: [json.loads(l) for l in json.loads(desks[-1]("feed"))["lines"]]
        orders = lambda: [l.get("join") or l.get("leave") for l in heard() if "join" in l or "leave" in l]
        number = lambda: [l["n"] for l in heard() if "join" in l][-1]
        # How long it has to begin the last one: by the clock that it has too (Node's `process.hrtime`).
        by = lambda: [l.get("by", 0) for l in heard() if "join" in l][-1] / 1000 - time.clock_gettime(time.CLOCK_MONOTONIC)

        def ends(word, n=None):
            desks[-1]("feed-write " + (json.dumps({"joins": word, "n": n or number()}) + "\n").encode().hex())

        def until(pred, what, timeout=5):
            """The drawer answers each state until something is so of the last."""
            assert hc.wait_for(lambda: pred(d.answers()), timeout, 0.02), f"waited for {what}: {d.told()}, {c.program()}"

        def lock():
            hc.press(c.ctl, hc.KEYS["q"], held=(hc.CONTROL, hc.SUPER))
            until(lambda t: t["stage"] == "locked" and c.program()["shown"] == 1, "the lock")

        def is_(want=None):
            """That the state comes to say this of it."""
            return bool(hc.wait_for(lambda: d.answers().get("join") == want, 2, 0.02))

        def stays(want=None):
            """And that it goes on saying it."""
            time.sleep(0.3)
            return is_(want)

        def press():
            for state in ("press", "release"):
                hc.told_to(c.ctl, {"cmd": "test_button", "x": 40, "y": 300, "state": state})

        def joins(network):
            """Once the pause after the last one is over."""
            # (It answers meanwhile: one that does not is ended for that.)
            hc.wait_for(lambda: d.answers() and time.monotonic() > last[0] + AGAIN + 0.2, AGAIN + 1, 0.02)
            press()
            d.says({"join": network})
            last[0] = time.monotonic()

        until(lambda t: t.get("stage") == "open", "its first state")
        d.up()
        press()
        d.says({"join": "n1"})
        say(stays() and orders() == [], f"open, no network is joined: {d.told().get('join')}, {orders()}")
        lock()
        d.says({"join": "n1"})
        say(stays() and orders() == [], f"with no press neither: {d.told().get('join')}, {orders()}")

        joins("n1")
        say(is_("goes") and orders() == ["n1"], f"with one it is the desktop's program's: {d.told().get('join')}, {orders()}")
        left = by()
        say(AGAIN - 3 < left <= AGAIN, f"which is told by when it has to begin, {AGAIN} s from the press at most: {left:.2f} s")
        press()
        d.says({"join": "n2"})
        say(stays("goes") and orders() == ["n1"], f"another one within {AGAIN} s is not passed on: {d.told().get('join')}, {orders()}")
        first = number()
        joins("n2")
        say(stays("goes") and orders() == ["n1", "n2"], f"after that it is: {d.told().get('join')}, {orders()}")
        ends("failed", first)
        say(stays("goes") and number() > first, f"what became of the one before means nothing: {d.told().get('join')}, {first} and {number()}")
        ends("done")
        say(is_() and c.stage() == "locked", f"joined, and nothing more is said of it: {d.told().get('join')}, {c.stage()}")
        ends("failed")
        say(stays(), f"nor of one that nobody asked for: {d.told().get('join')}")

        joins("n1")
        ok = is_("goes")
        ends("failed")
        say(ok and is_("failed"), f"it was not joined: {ok}, {d.told().get('join')}")
        c.type("a")
        say(is_() and d.told()["typed"] == 1, f"the next key ends the sentence, and is the password's: {d.told().get('join')}, {d.told()['typed']}")
        hc.press(c.ctl, hc.ESCAPE)
        joins("n1")
        is_("goes")
        ends("failed")
        ok = is_("failed")
        say(ok and hc.wait_for(lambda: "join" not in d.answers(), 11, 0.05), f"and it goes by itself: {d.told().get('join')}")

        # What the bar's other things are does not wait for it.
        joins("n1")
        ok = is_("goes")
        press()
        d.says({"start": "restart"})
        say(ok and hc.wait_for(lambda: (d.answers().get("leave") or {}).get("is") == "asks", 2, 0.02), f"Restart is asked for meanwhile: {d.told().get('leave')}")
        hc.press(c.ctl, hc.ESCAPE)

        # One under way goes on as the person comes in, and as another session is in front. No word takes it back.
        n = len(orders())
        for event in ("away", "front"):
            hc.told_to(c.ctl, {"cmd": "test_lock", "event": event})
        until(lambda t: not t["rests"] and c.program()["shown"] == 1, "the end of its rest")
        say(is_() and orders()[n:] == [], f"another person's session: nothing more is said of it: {d.told().get('join')}, {orders()[n:]}")
        press()
        d.says({"join": "n2"})
        last[0] = time.monotonic()
        say(is_("goes"), f"back from it, the next does not wait for the one before: {d.told().get('join')}")
        n = len(orders())
        c.type(right)
        hc.press(c.ctl, hc.ENTER)
        until(lambda t: t["stage"] == "open", "the way in")
        lock()
        say(is_() and orders()[n:] == [], f"and so as the person comes in: {d.told().get('join')}, {orders()[n:]}")

        joins("n1")
        ok = is_("goes")
        desks[0].close()
        say(ok and is_("failed"), f"the desktop's program ends with it in hand: {d.told().get('join')}")
        desks.append(hc.ShellProbe(listener))
        say(orders() == [], f"and the next is asked for nothing: {orders()}")

        # What is no saved network's id.
        pid = d.pid
        joins("../n1")
        # (It goes on answering: one that does not is ended for that.)
        was = hc.wait_for(lambda: d.answers().get("join") == "goes", 1, 0.02)
        is_ended = not was and born().pid != pid
        say(is_ended and orders() == [], f"a word that is no id ends it: {is_ended}, {orders()}")
        for p in desks[1:]:
            p.close()
