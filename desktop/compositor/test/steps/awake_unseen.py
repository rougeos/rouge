"""What nobody can see does not keep the screen on (T868, awake.rs): a window that is covered whole, one that is
minimized, one behind the locked screen, one of a session behind another person's, and one that has no lit screen
to be on. The screen's
time starts again as the window goes, and the login service, which lets the machine sleep, hears that nobody
is there.

A window that its app hides is in `kept_awake` and `nobody_there`. There is one
compositor here, and `test_lock` sends it behind another session."""
import json
import os
import socket
import threading
import time

SECONDS = (31, 6)  # pixman and gles on a hosted runner, as the check prints them
FILM, DOCK = "org.example.Film", "org.rouge.Shell.dock"
TIME_MS = 500  # without input, until the bar is told that nobody is there


def step(hc, renderer, target, work):
    rt = os.path.join(work, renderer + "-awake-unseen")
    folder, home, tools = (os.path.join(rt, d) for d in ("shell.d", "home", "bin"))
    for d in (rt, folder, home, tools):
        os.mkdir(d, 0o700)
    # What makes it a session's compositor, which tells the login service: after 1 s with nobody there.
    with open(os.path.join(tools, "systemctl"), "w") as f:
        f.write("#!/bin/sh\nexit 0\n")
    os.chmod(os.path.join(tools, "systemctl"), 0o755)
    with open(os.path.join(rt, "idle-after"), "w") as f:
        f.write("1\n")
    note = socket.socket(socket.AF_UNIX, socket.SOCK_DGRAM)
    note.bind(os.path.join(rt, "notify"))

    def reads():
        while note.recv(4096):
            pass

    threading.Thread(target=reads, daemon=True).start()

    def choose(after):
        """The person's time until the screen goes dark by itself: 10 of these seconds are one here."""
        with open(os.path.join(home, "screen.new"), "w") as f:
            json.dump({"lockAfter": after}, f)
        os.rename(os.path.join(home, "screen.new"), os.path.join(home, "screen.json"))
        assert hc.wait_for(lambda: idle()["screen"]["after"] == (None if after == "never" else after), 3), f"the choice is not read: {idle()}"

    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    listeners = {}
    for name, keys in (("bar", "order = 10\nfeed = yes\nawake = yes\n"), ("dock", f"order = 20\nfeed = yes\ndock = {DOCK}\n")):
        path = os.path.join(rt, name + ".sock")
        listeners[name] = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        listeners[name].bind(path)
        listeners[name].listen(4)
        with open(os.path.join(folder, name + ".shell"), "w") as f:
            f.write(f"command = {probe} --connect {path}\n{keys}")
    bus = hc.LoginBus(os.path.join(rt, "bus"))
    env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_SHORTCUT_KEY_FOLDER": home, "ROUGE_COMPOSITOR_TEST_SCREEN_SECOND_MS": "100",
           "DBUS_SYSTEM_BUS_ADDRESS": f"unix:path={rt}/bus", "ROUGE_IDLE_AFTER_FILE": os.path.join(rt, "idle-after"),
           "NOTIFY_SOCKET": note.getsockname(), "PATH": tools + ":" + os.environ.get("PATH", "")}
    comp, ctl, cenv, log = hc.start(renderer, target, rt, "wayland-awake-unseen", env, ("--shell-folders", folder))
    opened, n = [], 0

    def say(ok, what):
        hc.check(bool(ok), f"{renderer}: {what} (T868)")

    def do(cmd, **words):
        return hc.told_to(ctl, {"cmd": cmd, **words})

    def idle():
        return hc.ask(ctl, {"cmd": "test_idle"})

    def is_now(want):
        """What the bar was told last, by app whether it is stopped, and whether the screen is kept on."""
        def now():
            states = [l for l in map(json.loads, json.loads(bar("feed"))["lines"]) if "awake" in l]
            return {a["id"]: a["stopped"] for a in states[-1]["awake"]} if states else None, idle()["awake"]
        hc.wait_for(lambda: now() == want, 3)
        got = now()
        return got == want, got

    HOLDS, NOTHING = ({FILM: False}, True), ({}, False)

    def touch():
        """The person is there."""
        nonlocal n
        n += 1
        do("test_motion", x=300 + n, y=60)

    def nobody():
        """What the login service was told last."""
        return bus.hints[-1][1] if bus.hints else None

    def case(what, goes, back):
        """The app keeps the screen on, then the window goes, with no input, and then it is back."""
        touch()
        held, now = is_now(HOLDS)
        name = f"time-{n}"
        bar(f"idle-ask {name} {TIME_MS}")
        time.sleep(1.2)
        words = bar(f"idle-told {name}"), nobody()
        assert held and words == ("-", False), f"{what}: it does not keep the screen on before: {now}, {words}"
        t0 = time.monotonic()
        goes()
        off, now = is_now(NOTHING)
        told = hc.wait_for(lambda: bar(f"idle-told {name}").startswith("idled "), 4, 0.02)
        took = time.monotonic() - t0
        sleeps = hc.wait_for(lambda: nobody() is True, 4)
        say(off and told and took >= TIME_MS / 1000 and sleeps,
            f"{what} holds nothing: {now}; the screen's time runs from then: {took * 1000:.0f} ms ({bool(told)}); the login service hears that nobody is there: {bool(sleeps)}")
        bar(f"idle-drop {name}")
        back()
        touch()
        again, now = is_now(HOLDS)
        say(again, f"{what}, and then back, keeps it on again: {now}")

    bar = dock = box = None
    try:
        bar, dock = hc.ShellProbe(listeners["bar"]), hc.ShellProbe(listeners["dock"])
        choose("never")
        dock(f"layer {DOCK} top 400 50 222222 anchor=b exclusive=50 keyboard=none")
        box = hc.Sandbox(rt, "film", os.path.join(rt, "wayland-awake-unseen"), engine="org.example.Sandbox", app=FILM)
        film, portal = hc.Probe(target, dict(cenv, WAYLAND_DISPLAY=box.path)), hc.Probe(target, cenv)
        opened += [film, portal]
        film("toplevel 300 200 aa5533")
        film("frame 1000")
        window = next(w["id"] for w in do("windows")["windows"] if w["mapped"])
        assert hc.wait_for(lambda: film("can-minimize") == "can 1", 5), "the dock is not there"

        def brings():
            """By the dock, which the person has pressed."""
            for state in ("press", "release"):
                do("test_button", x=hc.SIZE[0] // 2, y=hc.SIZE[1] - 25, state=state)
            assert dock("feed-write " + (json.dumps({"bring": window}) + "\n").encode().hex()) == "wrote"

        def fails():
            """No screen takes the cover's frame."""
            do("test_fail_renders", n=1000000)
            do("lock")

        def takes():
            do("test_fail_renders", n=0)
            do("unlock")

        ways = ("a window that asks", lambda: film("keep-awake on"), lambda: film("keep-awake off")), \
               ("a window whose app asks through the portal", lambda: portal(f"awake-ask {FILM}"), lambda: portal("awake-ask-drop 0"))
        for who, asks, asks_no_longer in ways[:1] if renderer == "gles" else ways:
            asks()
            # (By its app's own word: a press would be input.)
            case(f"{who} and is minimized", lambda: film("minimize"), brings)
            case(f"{who} behind the locked screen", lambda: do("lock"), lambda: do("unlock"))
            if renderer == "gles":
                continue
            case(f"{who} and is covered whole", lambda: bar(f"layer cover overlay {hc.SIZE[0]} {hc.SIZE[1]} 202020 anchor=tblr"),
                 lambda: bar("layer-destroy cover"))
            case(f"{who} behind a lock that no screen shows yet", fails, takes)
            case(f"{who} in a session behind another", lambda: do("test_lock", event="away"), lambda: do("test_lock", event="front"))
            case(f"{who} with the last screen gone", lambda: do("test_screen_remove", output="HEADLESS-1"),
                 lambda: do("test_screen_add", width=hc.SIZE[0], height=hc.SIZE[1]))
            asks_no_longer()
            assert is_now(NOTHING)[0], f"it asks no longer: {is_now(NOTHING)[1]}"
        if renderer == "gles":
            return

        # Dark, and not locked: nobody is there to check a password here. The last frame had the window, which
        # asks only now, and the bar's word has it looked at.
        choose(30)
        touch()
        assert hc.wait_for(lambda: idle()["screen"]["is_off"], 6), f"it does not go dark: {idle()}"
        film("keep-awake on")
        bar("feed-write " + (json.dumps({"awake": "allow", "id": FILM}) + "\n").encode().hex())
        time.sleep(0.3)
        now, stage = is_now(NOTHING)[1], hc.lock_state(ctl)["stage"]
        touch()
        ok, lit = is_now(HOLDS)
        say(now == NOTHING and stage == "open" and ok, f"a window on a dark screen holds nothing: {now}, {stage}; and once somebody lights it, it does: {lit}")
    finally:
        for p in (*opened, bar, dock, box):
            if p:
                p.close()
        for l in listeners.values():
            l.close()
        hc.stop(comp, log)
