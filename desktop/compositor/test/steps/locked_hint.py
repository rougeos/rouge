"""The login service is told that the screen is locked, and only once that is seen (T2313;
lock.rs, `hint`, and login.rs). The check plays the login service and reads what it is told.

Each of these is a fault that was put back and seen here:
1. said at the order, before a locked frame was shown;
2. not taken back as the lock opens;
3. taken back only once the cover has gone;
4. a screen that comes while it locks not waited for;
5. an older word sent after a newer one.

What this cannot try, and an image's test has to: that the login service takes the word from the
session's compositor, and that a compositor that was ended leaves no mark, since its restart is in
a new login session (specs/34-session.md, section 3)."""

import os
import signal
import socket
import threading
import time

SECONDS = (36, 36)


def step(hc, renderer, target, work):
    rt = os.path.join(work, f"{renderer}-locked-hint")
    tools = os.path.join(rt, "bin")
    for d in (rt, tools):
        os.mkdir(d, 0o700)
    with open(os.path.join(tools, "systemctl"), "w") as f:
        f.write("#!/bin/sh\nexit 0\n")
    os.chmod(os.path.join(tools, "systemctl"), 0o755)
    note = socket.socket(socket.AF_UNIX, socket.SOCK_DGRAM)
    note.bind(os.path.join(rt, "notify"))

    def reads():
        while note.recv(4096):
            pass

    threading.Thread(target=reads, daemon=True).start()
    say = lambda ok, what: hc.check(ok, f"{renderer}: {what} (T2313)")

    def session(name, permit=30, kind="user", extra=None):
        bus = hc.LoginBus(os.path.join(rt, name + ".bus"))
        env = {"NOTIFY_SOCKET": note.getsockname(), "DBUS_SYSTEM_BUS_ADDRESS": f"unix:path={rt}/{name}.bus",
               "ROUGE_IDLE_AFTER_FILE": os.path.join(rt, "idle-after"), "PATH": tools + ":" + os.environ.get("PATH", ""),
               "XDG_SESSION_CLASS": kind, **(extra or {})}
        comp, ctl, _, log = hc.lock_start(renderer, target, rt, name, permit, env)
        # (It holds the line for a sleep once it has asked the login service what it asks at its start.)
        hc.wait_for(lambda: bus.sleep_lines, 5)
        return bus, comp, ctl, log

    bus, comp, ctl, log = session("wayland-hint")
    words = lambda since=0: [w for _, w in bus.locked[since:]]
    stage = lambda: hc.lock_state(ctl)["stage"]
    shown = lambda: hc.lock_state(ctl)["shown"]

    def fails(n=1000000, **of):
        hc.told_to(ctl, {"cmd": "test_fail_renders", "n": n, **of})

    def told(word, since, within=5):
        """Whether the newest word, of those from `since` on, is `word` in time."""
        return bool(hc.wait_for(lambda: words(since)[-1:] == [word], within, 0.02))

    # (These wait for the word and do not insist on it: a fault is to turn lines red, not to end the step.)
    def open_again():
        n = len(bus.locked)
        fails(0)
        hc.ask(ctl, {"cmd": "unlock"})
        assert hc.stage_is(ctl, "open"), f"not open: {stage()}"
        told(False, n)

    def lock():
        n = len(bus.locked)
        hc.ask(ctl, {"cmd": "lock"})
        assert hc.stage_is(ctl, "locked"), f"not locked: {stage()}"
        told(True, n)

    try:
        hc.stage_is(ctl, "open")
        time.sleep(0.3)
        say(words()[-1:] == [False], f"a session that opens by itself was never said to be locked: {words()}")

        # Not before the frame.
        n = len(bus.locked)
        fails()
        hc.ask(ctl, {"cmd": "lock"})
        at_locked = hc.stage_is(ctl, "locked")
        time.sleep(0.5)
        say(at_locked and not shown() and True not in words(n), f"locked and not yet shown, nothing is said: {words(n)}")
        fails(0)
        ok = told(True, n)
        say(ok and shown(), f"and it is once the cover is on the screen: {words(n)}")

        # Taken back as it opens, not as the cover has gone.
        n = len(bus.locked)
        hc.ask(ctl, {"cmd": "unlock"})
        ok = told(False, n, 0.6)
        now = stage()
        say(ok and now == "opening", f"taken back while the cover still goes: {words(n)}, {now}")
        hc.stage_is(ctl, "open")

        # A screen that comes while it locks.
        n = len(bus.locked)
        hc.ask(ctl, {"cmd": "lock"})
        second = hc.told_to(ctl, {"cmd": "test_screen_add", "width": 640, "height": 480})["output"]
        fails(output=second)
        early = stage()
        at_locked = hc.stage_is(ctl, "locked")
        time.sleep(0.5)
        say(early == "locking" and at_locked and True not in words(n), f"a screen that came while locking has shown nothing: {early}, {words(n)}")
        fails(0)
        say(told(True, n), f"and it is said once that one has the cover too: {words(n)}")

        # One that comes while locked takes nothing back.
        hc.told_to(ctl, {"cmd": "test_screen_remove", "output": second})
        n = len(bus.locked)
        fails()
        second = hc.told_to(ctl, {"cmd": "test_screen_add", "width": 640, "height": 480})["output"]
        time.sleep(0.5)
        say(not shown() and words(n) == [], f"a screen that comes while locked takes nothing back: {words(n)}, shown {shown()}")
        fails(0)
        hc.told_to(ctl, {"cmd": "test_screen_remove", "output": second})

        # Behind, and with no screen lit, at once.
        open_again()
        n = len(bus.locked)
        fails()
        hc.ask(ctl, {"cmd": "lock"})
        hc.told_to(ctl, {"cmd": "test_lock", "event": "away"})
        say(told(True, n, 1), f"behind, it is said at once, with no frame: {words(n)}")
        hc.told_to(ctl, {"cmd": "test_lock", "event": "front"})
        open_again()
        n = len(bus.locked)
        fails()
        hc.ask(ctl, {"cmd": "lock"})
        hc.told_to(ctl, {"cmd": "test_screen_remove", "output": "HEADLESS-1"})
        ok = told(True, n, 3)
        say(ok, f"with no screen lit it is said with none to wait for: {words(n)}")
        fails(0)
        hc.told_to(ctl, {"cmd": "test_screen_add", "width": hc.SIZE[0], "height": hc.SIZE[1]})
        open_again()

        # The newest word, with a call that gets no answer.
        lock()
        n = len(bus.locked)
        bus.unanswered_locked = 1
        t0 = time.monotonic()
        hc.ask(ctl, {"cmd": "unlock"})
        ok = hc.stage_is(ctl, "open", 3)
        say(ok and time.monotonic() - t0 < 3, f"an unlock does not wait for the login service: {time.monotonic() - t0:.2f} s")
        # (10 s with no answer, and a new connection.)
        again = bool(hc.wait_for(lambda: len(words(n)) >= 2, 15))
        time.sleep(0.5)
        say(again and True not in words(n), f"with no answer it is said again, and the newest: {words(n)}")

        # Quickly one after the other, the first call still under way.
        n = len(bus.locked)
        bus.unanswered_locked = 1
        hc.ask(ctl, {"cmd": "lock"})
        ok = hc.stage_is(ctl, "locked") and told(True, n)
        hc.ask(ctl, {"cmd": "unlock"})
        hc.stage_is(ctl, "open")
        ok = ok and bool(hc.wait_for(lambda: False in words(n), 15))
        time.sleep(0.5)
        say(ok and words(n)[-1] is False, f"locked and opened while the first call is under way, it ends open: {words(n)}")

        # The login service is away, and back.
        old, bus.owner = bus.owner, ""
        bus.says_owner(old, "")
        lock()
        n = len(bus.locked)
        bus.starts_again(":1.3")
        ok = told(True, n)
        say(ok, f"a login service that is back is told what holds: {words(n)}")

        # A compositor that was ended, and the one that comes after it.
        comp.send_signal(signal.SIGKILL)
        comp.wait(10)
        log.close()
        bus, comp, ctl, log = session("wayland-hint-after", None, extra={"ROUGE_COMPOSITOR_TEST_FAIL_RENDERS": "1000000"})
        time.sleep(0.5)
        say(words() and True not in words(), f"the one after a killed one says nothing of a lock before its own frame: {words()}")
        fails(0)
        say(told(True, 0), f"and then that it is locked: {words()}")
    finally:
        hc.stop(comp, log)

    # The sign-in screen's session is not one that can be locked.
    bus, comp, ctl, log = session("wayland-hint-greeter", None, "greeter")
    try:
        ok = bool(hc.wait_for(lambda: hc.lock_state(ctl)["shown"] and bus.hints, 5))
        time.sleep(0.3)
        say(ok and bus.locked == [], f"the sign-in screen's session says nothing of a lock: {words()}, {ok}")
    finally:
        hc.stop(comp, log)
