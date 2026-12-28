"""A session with another one in front costs next to nothing (T2314; unseen.rs, and
docs/proposals/several-people.md, section 6): ten apps, two of them on a desktop out of sight and six
that draw all the time, the bar, and the program that draws the locked screen.

There is one compositor here, and `test_lock` sends it behind and brings it back; nothing of a card's
is in it. On a card, with two real sessions, is test/shown-check.py."""
import os
import signal
import socket
import subprocess
import threading
import time

SECONDS = (30, 0)
DRAWING, HERE = 6, 4  # apps that draw all the time, and how many of them on the desktop in sight
STILL = 4


class Runs:
    """examples/test-client that draws at each word that it may: one thread, which waits for the word."""

    def __init__(self, target, env, rt, i):
        self.file = os.path.join(rt, f"runs-{i}")
        with open(self.file, "w") as f:
            self.p = subprocess.Popen([os.path.join(target, "examples", "test-client"), "200", "140", f"3355{i:x}0", f"runs {i}", "animate"], env=env, stdout=f)

    def count(self):
        """The words it had so far."""
        with open(self.file) as f:
            return f.read().count("frame ")

    def close(self):
        self.p.kill()
        self.p.wait()


def step(hc, renderer, target, work):
    # (It draws nothing of its own.)
    if renderer == "gles":
        return
    rt = os.path.join(work, renderer + "-session-behind")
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
    say = lambda ok, what: hc.check(bool(ok), f"{renderer}: {what} (T2314)")
    bus = hc.LoginBus(os.path.join(rt, "bus"))
    env = {"NOTIFY_SOCKET": note.getsockname(), "DBUS_SYSTEM_BUS_ADDRESS": f"unix:path={rt}/bus", "PATH": tools + ":" + os.environ.get("PATH", ""),
           "ROUGE_IDLE_AFTER_FILE": os.path.join(rt, "idle-after")}
    apps, runs = [], []
    try:
        with hc.lock_draws(renderer, target, rt, "wayland-session-behind", "vexq", env) as (c, born):
            do = lambda cmd, **words: hc.told_to(c.ctl, {"cmd": cmd, **words})
            run = lambda: runs.append(Runs(target, c.cenv, rt, len(runs)))
            windows = lambda: [w for w in hc.ask(c.ctl, {"cmd": "windows"})["windows"] if w["mapped"]]
            told = lambda: [p("suspended").split()[-1] for p in apps]
            wakes = lambda: hc.ask(c.ctl, {"cmd": "info"})["behind"]["wakes"]

            def app(rgb):
                apps.append(hc.Probe(target, c.cenv))
                apps[-1](f"toplevel 240 160 {rgb}")
                return apps[-1]

            def passes():
                f = hc.ask(c.ctl, {"cmd": "frames"})["frames"]
                return f["drawn"], f["empty"]

            def switches():
                """How often the kernel woke the thread that does it all."""
                with open(f"/proc/{c.comp.pid}/status") as f:
                    return next(int(l.split()[1]) for l in f if l.startswith("voluntary_ctxt"))

            def over(seconds):
                """What happened in that time: words to each app that draws, our wake-ups, passes, the kernel's count."""
                was = [r.count() for r in runs], wakes(), passes(), switches()
                time.sleep(seconds)
                now = switches(), passes(), wakes(), [r.count() for r in runs]
                return [b - a for a, b in zip(was[0], now[3])], now[2] - was[1], [b - a for a, b in zip(was[2], now[1])], now[0] - was[3]

            def picture():
                """What is on the screen, once nothing is waited for."""
                time.sleep(0.3)
                return c.look()

            d = born()
            d.up()
            d.answers()
            # Two that stand still and two that draw on another desktop, and the rest here. One keeps the screen on.
            one = hc.ask(c.ctl, {"cmd": "desktops"})["rows"][0]["in_sight"]
            two = do("test_desktop_add")["desktop"]
            do("test_desktop_go", desktop=two)
            app("22aa44")
            for _ in range(DRAWING - HERE):
                run()
            assert hc.wait_for(lambda: len(windows()) == 1 + 1 + DRAWING - HERE, 10), f"on the other desktop: {windows()}"
            do("test_desktop_go", desktop=one)
            for rgb in ("aa3322", "aa33aa"):
                app(rgb)
            apps.append(c.win)
            assert len(apps) == STILL
            for _ in range(HERE):
                run()
            assert hc.wait_for(lambda: len(windows()) == DRAWING + STILL, 10), f"the ten: {windows()}"
            c.win("keep-awake on")
            before = told()
            words, _, drawn, _ = over(1)
            say(before == ["1", "0", "0", "0"] and min(words[DRAWING - HERE:]) > 20 and drawn[0] > 20,
                f"in front the apps in sight draw at the screen's pace, and are told that somebody sees them (set-up): {before}, {words}, {drawn}")
            # (None of them moves in the picture: each draws the same again.)
            desktop = picture()
            hc.wait_for(lambda: bus.hints and bus.hints[-1][1] is False, 5)
            said = len(bus.hints)

            # Behind.
            at = time.monotonic()
            do("test_lock", event="away")
            ok = hc.wait_for(lambda: bus.hints[said:], 3, 0.01)
            say(ok and [h for _, h in bus.hints[said:]] == [True] and bus.hints[-1][0] - at < 1,
                f"the login service is told at once that nobody is there, though an app keeps the screen on: {[(round(t - at, 2), h) for t, h in bus.hints[said:]]}")
            say(hc.wait_for(lambda: told() == ["1"] * STILL, 2), f"every app is told that nobody sees it: {told()}")
            time.sleep(1.2)
            words, woke, drawn, kernel = over(6)
            say(drawn == [0, 0], f"with six apps that draw all the time no picture is made, and none begun: {drawn} in 6 s")
            say(all(5 <= n <= 7 for n in words), f"each of the six goes on, one word a second, also those on a desktop out of sight: {words} in 6 s")
            say(5 <= woke <= 7, f"and all of them hear it in one wake-up: {woke} in 6 s (the kernel woke us {kernel} times, the apps' answers with them)")

            # What is no window.
            for who, surface in ((c.menu, "bar"), (d.p, "one")):
                who(f"layer-commit {surface} damage")
            got = [who("layer-first 1500 1 0") for who in (c.menu, d.p)]
            say(all(g.startswith("done 1 ") for g in got), f"the bar and the program that draws the locked screen hear it too: {got}")

            # A window that comes, and a key let go as another session takes the keyboard.
            late = app("118811")
            shown = len(windows()) == DRAWING + STILL + 1
            say(shown and hc.wait_for(lambda: late("suspended") == "suspended 1", 2), f"a window that opens behind is there, and its app is told: {shown}, {late('suspended')}")
            apps.remove(late)
            late.close()
            do("test_key", code=30, state="release")
            time.sleep(0.3)
            say([h for _, h in bus.hints[said:]] == [True], f"what the keyboard still says is nobody's: {[h for _, h in bus.hints[said:]]}")

            # Nobody asks.
            for r in runs:
                r.p.send_signal(signal.SIGSTOP)
            time.sleep(1.5)
            words, woke, drawn, kernel = over(4)
            say(woke == 0 and drawn == [0, 0], f"once all have stopped asking nothing wakes us: {woke} wake-ups in 4 s, {drawn} (the kernel woke us {kernel} times, for these questions too)")
            for r in runs:
                r.p.send_signal(signal.SIGCONT)
            words = over(2.5)[0]
            say(min(words) >= 1, f"and one that asks again is heard: {words}")

            # Back.
            said, (was, _) = len(bus.hints), passes()
            at = time.monotonic()
            do("test_lock", event="front")
            ok = hc.wait_for(lambda: passes()[0] > was, 3, 0.001)
            took = (time.monotonic() - at) * 1000
            say(ok and took < 500, f"back in front its first picture is there after {took:.0f} ms, with ten apps")
            say(hc.wait_for(lambda: told() == ["1", "0", "0", "0"], 2) and [w["suspended"] for w in windows()] == [not w["in_sight"] for w in windows()],
                f"every app in sight is told that somebody sees it, and the one on the other desktop is not: {told()}")
            say(hc.wait_for(lambda: bus.hints[said:], 3) and bus.hints[-1][1] is False, f"and the login service that somebody may be there, before any input: {[h for _, h in bus.hints[said:]]}")
            do("unlock")
            hc.stage_is(c.ctl, "open")
            same = hc.wait_for(lambda: picture() == desktop, 3)
            words = over(1)[0]
            say(same and min(words[DRAWING - HERE:]) > 20, f"the desktop is as it was left, and its apps draw at the screen's pace: {bool(same)}, {words} in 1 s")
    finally:
        for p in (*runs, *apps):
            p.close()
