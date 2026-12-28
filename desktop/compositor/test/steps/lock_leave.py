"""What a locked screen starts without the password: Sleep, Restart and Shut Down, and nothing else (T2219;
leave.rs). The program that draws the locked screen asks for one with a press, the person is asked once before
apps are closed, and the desktop's program does it. The check is both programs, and an app with a window.

It draws nothing of its own to tell, so with gles it returns at once."""
import json
import os
import socket
import time

SECONDS = (42, 0)  # pixman and gles

TAB, RIGHT, SHIFT = 15, 106, 42


def step(hc, renderer, target, work):
    if renderer == "gles":
        return
    rt = os.path.join(work, renderer + "-lock-leave")
    os.mkdir(rt, 0o700)
    right = "vexqjypzwkbm"
    say = lambda ok, what: hc.check(ok, f"{renderer}: {what} (T2219 leave)")
    path = os.path.join(rt, "desk.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(path)
    listener.listen(4)
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    pieces = {"desk": f"command = {probe} --connect {path}\nfeed = yes\nends = yes\n"}

    with listener, hc.lock_draws(renderer, target, rt, "wayland-lock-leave", right, pieces=pieces) as (c, born):
        d, desks = born(), [hc.ShellProbe(listener)]
        heard = lambda: [json.loads(l) for l in json.loads(desks[-1]("feed"))["lines"]]
        orders = lambda: [l["leave"] for l in heard() if "leave" in l]
        number = lambda: [l["n"] for l in heard() if "leave" in l][-1]
        left = lambda: ([l for l in heard() if "focus" in l][-1].get("ending") or {}).get("left")
        refused = lambda: sum(l.get("end") == "refused" for l in heard())
        desk_says = lambda line: desks[-1]("feed-write " + (json.dumps(line) + "\n").encode().hex())
        closes = lambda: int(c.win("pings").split()[3])
        asked = lambda: len(c.accounts.asked)

        def until(pred, what, timeout=5):
            """The drawer answers each state until something is so of the last."""
            assert hc.wait_for(lambda: pred(d.answers()), timeout, 0.02), f"waited for {what}: {d.told()}, {c.program()}"

        def lock():
            hc.press(c.ctl, hc.KEYS["q"], held=(hc.CONTROL, hc.SUPER))
            until(lambda t: t["stage"] == "locked" and c.program()["shown"] == 1, "the lock")

        def is_(what=None, **how):
            """That the state comes to say this of it, and nothing else, and that it is on the screen."""
            want = what and {"what": what, "closed": False, **how}
            is_drawn = lambda p: p["drawn"] == p["told"]
            return bool(hc.wait_for(lambda: d.answers().get("leave") == want and is_drawn(c.program()), 2, 0.02))

        def stays(what=None, **how):
            """And that it goes on saying it."""
            time.sleep(0.3)
            return is_(what, **how)

        def press(*states):
            for state in states or ("press", "release"):
                hc.told_to(c.ctl, {"cmd": "test_button", "x": 40, "y": 300, "state": state})

        def starts(what):
            press()
            d.says({"start": what})

        until(lambda t: t.get("stage") == "open", "its first state")
        d.up()
        d.says({"start": "restart"}, {"start": "sleep"})
        say(stays() and orders() == [], f"open, nothing is started: {d.told().get('leave')}, {orders()}")
        lock()

        # A press for each word.
        d.says({"start": "sleep"}, {"start": "restart"})
        say(stays() and orders() == [], f"with no press neither: {d.told().get('leave')}, {orders()}")
        starts("restart")
        say(is_("restart", **{"is": "asks"}) and orders() == [], f"Restart asks first: {d.told().get('leave')}, {orders()}")
        d.says({"answer": "yes"})
        say(stays("restart", **{"is": "asks"}) and orders() == [], f"and yes needs a press of its own: {d.told().get('leave')}, {orders()}")
        hc.press(c.ctl, hc.ESCAPE)
        is_()
        press("press")
        d.says({"start": "restart"})
        is_("restart", **{"is": "asks"})
        press("release")
        d.says({"answer": "yes"})
        say(stays("restart", **{"is": "asks"}) and orders() == [], f"nor does the same press count again for yes as it is let go: {d.told().get('leave')}, {orders()}")

        # Nothing answers it that began before it could be read.
        def told_of(does):
            """Which keys the program is told of meanwhile."""
            n = len([l for l in d.lines() if "key" in l])
            does()
            time.sleep(0.1)
            return [l["key"] for l in d.lines() if "key" in l][n:]

        hc.press(c.ctl, hc.ESCAPE)
        is_()
        hc.press(c.ctl, TAB, hc.ENTER)
        d.says({"start": "restart"})
        hc.wait_for(lambda: "leave" in d.told(), 1, 0.01)
        keys = told_of(lambda: hc.press(c.ctl, hc.ENTER, TAB))
        d.says({"answer": "yes"})
        press("press")
        is_drawn = is_("restart", **{"is": "asks"})
        press("release")
        d.says({"answer": "yes"})
        say(is_drawn and keys == [] and stays("restart", **{"is": "asks"}) and orders() == [],
            f"a second Return behind the first is nobody's, and a click that began before it could be read is no yes: {keys}, {d.told().get('leave')}, {orders()}")

        # The question is over.
        keys = told_of(lambda: hc.press(c.ctl, TAB, RIGHT))
        say(keys == ["tab", "right"] and is_("restart", **{"is": "asks"}) and not c.program()["bar"], f"it has the arrows and Tab: {keys}, {c.program()['bar']}")
        hc.press(c.ctl, hc.ESCAPE)
        say(is_() and orders() == [], f"Escape takes it back: {d.told().get('leave')}")
        starts("restart")
        is_("restart", **{"is": "asks"})
        press()
        hc.press(c.ctl, hc.ESCAPE)
        d.says({"start": "sleep"})
        say(stays() and orders() == [], f"and the press before that Escape is used up: {d.told().get('leave')}, {orders()}")
        # (Of three within 2 s it would be put aside.)
        hc.press(c.ctl, SHIFT)
        starts("restart")
        is_("restart", **{"is": "asks"})
        press()
        d.says({"menu": "open"})
        say(is_() and c.program()["menu"], f"a menu that opens ends it: {d.told().get('leave')}, {c.program()['menu']}")
        hc.press(c.ctl, hc.ESCAPE)
        c.type("a")
        starts("restart")
        is_("restart", **{"is": "asks"})
        n = asked()
        press()
        d.says({"submit": "now"})
        say(is_() and hc.wait_for(lambda: asked() == n + 1, 2), f"and so does a password that is checked: {d.told().get('leave')}, {asked() - n}")
        until(lambda t: t["check"] == "wrong", "the answer")
        c.type(right[:3])
        hc.press(c.ctl, TAB, hc.ENTER)
        d.says({"start": "shutDown"})
        was = is_("shutDown", **{"is": "asks"})
        c.type(right[3])
        say(was and is_() and d.told()["typed"] == 4, f"what is typed is the password's, and ends it: {was}, {d.told().get('leave')}, {d.told()['typed']}")
        starts("restart")
        is_("restart", **{"is": "asks"})
        press()
        d.says({"answer": "no"})
        say(is_() and orders() == [], f"and so does no: {d.told().get('leave')}")
        starts("restart")
        is_("restart", **{"is": "asks"})
        def away():
            for event in ("away", "front"):
                hc.told_to(c.ctl, {"cmd": "test_lock", "event": event})
            until(lambda t: not t["rests"] and c.program()["shown"] == 1, "the end of its rest")

        away()
        say(is_() and orders() == [], f"another person's session: {d.told().get('leave')}")
        starts("restart")
        is_("restart", **{"is": "asks"})
        time.sleep(6)
        hc.press(c.ctl, RIGHT)
        is_("restart", **{"is": "asks"})
        time.sleep(6)
        was = is_("restart", **{"is": "asks"})
        hc.press(c.ctl, SHIFT)
        over = hc.wait_for(lambda: "leave" not in d.answers(), 5, 0.05)
        say(was and over and orders() == [], f"10 s without a key of its own, and not before: {was}, {over}, {orders()}")

        # Escape three times puts the program aside whatever stands.
        starts("restart")
        is_("restart", **{"is": "asks"})
        hc.press(c.ctl, hc.ESCAPE, hc.ESCAPE, hc.ESCAPE)
        say(bool(hc.wait_for(lambda: c.program()["aside"] and "leave" not in d.answers(), 2)), f"Escape three times shows the cover, from the question too: {c.program()}, {d.told().get('leave')}")
        c.type(right)
        hc.press(c.ctl, hc.ENTER)
        until(lambda t: t["stage"] == "open", "the way in")
        lock()

        # Sleep needs no question.
        starts("sleep")
        say(is_("sleep", **{"is": "goes"}) and orders() == ["sleep"], f"Sleep is the desktop's program's at once: {d.told().get('leave')}, {orders()}")
        left_s = [l.get("by", 0) for l in heard() if "leave" in l][-1] / 1000 - time.clock_gettime(time.CLOCK_MONOTONIC)
        say(2 < left_s <= 5, f"which is told by when it has to begin, 5 s from the press at most: {left_s:.2f} s")
        press()
        n_sleep = number()
        desk_says({"end": "begins", "n": n_sleep})
        time.sleep(0.3)
        say(refused() == 1 and closes() == 0, f"and closes nothing: {refused()}, {closes()}")
        desk_says({"leaves": "failed", "n": n_sleep})
        say(is_("sleep", **{"is": "failed"}), f"it could not: {d.told().get('leave')}")
        c.type("a")
        say(is_() and d.told()["typed"] == 1, f"the next key ends the sentence, and is the password's: {d.told().get('leave')}, {d.told()['typed']}")
        hc.press(c.ctl, hc.ESCAPE)

        # Restart, by the keys alone, as far as the question of the app.
        desk_says({"end": "begins"})
        time.sleep(0.3)
        say(refused() == 2 and closes() == 0 and left() is None, f"the desktop's program closes nothing of its own accord: {refused()}, {closes()}, {left()}")
        n = asked()
        hc.press(c.ctl, TAB, hc.ENTER)
        d.says({"start": "restart"})
        is_("restart", **{"is": "asks"})
        hc.press(c.ctl, hc.ENTER)
        d.says({"answer": "yes"})
        say(is_("restart", **{"is": "goes"}) and orders()[1:] == ["back", "restart"] and asked() == n, f"with yes it is the desktop's program's: {d.told().get('leave')}, {orders()}, {asked() - n}")
        c.win("nopong on")
        keys, n = c.keys(), number()
        desk_says({"leaves": "failed", "n": n_sleep})
        desk_says({"end": "begins", "n": n_sleep})
        say(stays("restart", **{"is": "goes"}) and closes() == 0 and refused() == 2 and n > n_sleep,
            f"a late word of the order before this one means nothing: {d.told().get('leave')}, {closes()}, {refused()}, {n_sleep} and {n}")
        desk_says({"end": "begins", "n": n})
        ok = hc.wait_for(lambda: closes() == 1 and left(), 2)
        say(bool(ok) and c.stage() == "locked" and c.keys() == keys, f"which may close the windows behind the lock: {closes()}, {left()}, {c.stage()}")
        desk_says({"end": "back", "n": n_sleep})
        time.sleep(0.2)
        say(bool(left()), f"nor does its back end the closing: {left()}")
        starts("shutDown")
        say(stays("restart", **{"is": "goes", "closed": True}), f"nothing else is started meanwhile: {d.told().get('leave')}")
        desk_says({"leaves": "work", "n": n})
        say(is_("restart", **{"is": "work", "closed": True}) and hc.wait_for(lambda: left() is None, 2) is not None and left() is None,
            f"an app has work: the order is taken back, and it says that some were closed: {d.told().get('leave')}, {left()}")
        text = json.dumps(d.lines())
        say("ff0000" not in text and "left" not in text and "id" not in json.dumps(d.told().get("leave")), "and nothing of which app")
        time.sleep(10.5)
        say(is_(), f"the sentence goes by itself: {d.told().get('leave')}")

        # The way in, with one under way.
        def goes():
            starts("shutDown")
            is_("shutDown", **{"is": "asks"})
            press()
            d.says({"answer": "yes"})
            return is_("shutDown", **{"is": "goes"})

        ok = goes()
        desk_says({"leaves": "people", "n": number()})
        say(ok and is_("shutDown", **{"is": "people"}), f"others are signed in: {d.told().get('leave')}")
        ok, n = goes(), len(orders())
        away()
        say(ok and is_() and orders()[n:] == ["back"], f"and with one under way it is taken back: {d.told().get('leave')}, {orders()[n:]}")
        ok, n = goes(), len(orders())
        c.win("kevents")
        c.win("d open dlg 120 80 cc2222 over=main")
        keys = c.keys()
        desk_says({"end": "begins", "n": number()})
        hc.wait_for(lambda: left(), 2)
        time.sleep(0.2)
        c.type(right)
        events = c.win("kevents")
        say(is_("shutDown", **{"is": "goes", "closed": True}) and d.told()["typed"] == 12 and c.keys() == keys and "enter" not in events,
            f"an app's dialog that comes forward for it has no key, all are the password's: {d.told()['typed']}, {c.keys() - keys}, {events}")
        hc.press(c.ctl, hc.ENTER)
        until(lambda t: t["stage"] == "open", "the way in")
        say(ok and hc.wait_for(lambda: orders()[n:] == ["back"] and left() is None, 2), f"the person comes in: it is taken back: {orders()[n:]}, {left()}")
        lock()
        ok = goes()
        desks[0].close()
        say(ok and is_("shutDown", **{"is": "failed"}), f"the desktop's program ends with it in hand: {d.told().get('leave')}")
        desks.append(hc.ShellProbe(listener))
        say(orders() == [], f"and the next is asked for nothing: {orders()}")

        # Not on the list.
        press()
        pid = d.pid
        d.says({"start": "signOut"})
        # (It goes on answering: one that does not is ended for that.)
        was = hc.wait_for(lambda: d.answers().get("leave", {}).get("what") == "signOut", 1, 0.02)
        is_ended = not was and born().pid != pid
        say(is_ended and orders() == [], f"Sign Out is none of its words, and ends it: {is_ended}, {orders()}")
        for p in desks[1:]:
            p.close()
