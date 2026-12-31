"""After the session's end and start the window that had the keyboard has it again, and typing goes there (T2827;
restore.rs). The end is that of a session: the apps go first, one after another, then the desktop's program, then
the compositor is stopped; before that the end is told (a sign-out) or not. At the start a program that is no app
of the last session's opens a window first, as one that opens at every session's start does, and takes the keyboard."""
import json
import os
import select
import socket

SECONDS = (9, 0)

FILES, SETTINGS = "org.example.Files", "org.example.Settings"
ENDING = b'{"method":"com.rougeos.Session.Ending","parameters":{}}\0'
DOCK = "org.rouge.Shell.dock"
OWNER = {"f1": FILES, "f2": FILES, "s": SETTINGS, "auto": None}
# (A, S: keys that type and ask for nothing.)
A, S = 30, 31


def step(hc, renderer, target, work):
    # (Who has the keyboard is the same with either.)
    if renderer == "gles":
        return
    rt = os.path.join(work, f"{renderer}-keyboard-back")
    kept, entries, folder = (os.path.join(rt, d) for d in ("state", "entries", "shell.d"))
    for d in (rt, kept, entries, folder):
        os.makedirs(d, 0o700)
    for who in (FILES, SETTINGS):
        open(os.path.join(entries, who + ".desktop"), "w").close()
    record = os.path.join(kept, "windows.json")
    note = socket.socket(socket.AF_UNIX, socket.SOCK_DGRAM)
    note.bind(os.path.join(rt, "notify"))
    with open(os.path.join(rt, "systemctl"), "w") as f:
        f.write("#!/bin/sh\nexit 0\n")
    os.chmod(os.path.join(rt, "systemctl"), 0o755)
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(os.path.join(rt, "desk.sock"))
    listener.listen(4)
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    with open(os.path.join(folder, "desk.shell"), "w") as f:
        f.write(f"command = {probe} --connect {os.path.join(rt, 'desk.sock')}\nfeed = yes\nrestores = yes\ndock = {DOCK}\n")
    say = lambda ok, what: hc.check(bool(ok), f"{renderer}: keyboard back: {what} (T2827)")
    now, apps, ids, n = {}, {}, {}, [0]

    def ask(cmd, **more):
        return hc.told_to(now["ctl"], {"cmd": cmd, **more})

    def lines():
        r = now["desk"]("feed")
        return [json.loads(line) for line in json.loads(r)["lines"]] if r.startswith("{") else []

    def begin():
        n[0] += 1
        env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_PLACES_MS": "50", "STATE_DIRECTORY": kept,
               "NOTIFY_SOCKET": note.getsockname(), "PATH": rt + ":" + os.environ.get("PATH", ""), "DBUS_SYSTEM_BUS_ADDRESS": f"unix:path={rt}/no-bus"}
        now["comp"], now["ctl"], now["env"], now["log"] = hc.start(renderer, target, rt, f"wayland-keys-{n[0]}", env, ("--shell-folders", folder))
        now["desk"] = hc.ShellProbe(listener)
        assert hc.wait_for(lambda: len(lines()) > 1, 5), "the desktop's program hears nothing"

    def windows():
        return [w for w in ask("windows")["windows"] if w["mapped"]]

    def titled():
        return {w["title"].removeprefix("title of ") for w in windows()}

    def focused():
        return next((w["title"].removeprefix("title of ") for w in windows() if w["focused"]), None)

    def app(who):
        """A program in the unit of `who`; None: in no app's."""
        unit = f"app.slice/app-{who}-{len(apps)}.scope" if who else "background.slice"
        ask("test_units", entries=entries, group="/user.slice/user-1000.slice/user@1000.service/" + unit)
        p = hc.Probe(target, now["env"])
        p("s told")
        apps[who] = p
        if who:
            said = p(f"s get one {ids.get(who, '-')} 1").split()[-1]
            ids.setdefault(who, said)
        return p

    def opens(who, key):
        apps[who](f"s open {key} 300 200 3355aa " + (f"in=one server name={key} app={who}" if who else "server"))
        assert hc.wait_for(lambda: key in titled(), 5), f"{key} is not there: {titled()}"

    def started(who):
        """The desktop's program says that it has started the app, if it was told to. (One that comes before its
        turn has it by coming: entries.rs.)"""
        if hc.wait_for(lambda: who in lines()[-1]["restore"]["start"], 1):
            now["desk"]("feed-write " + (json.dumps({"restore": "started", "id": who}) + "\n").encode().hex())

    def press_bar(key):
        w = next(w for w in windows() if w["title"] == f"title of {key}")
        ask("test_click", x=w["x"] + w["width"] - 20, y=w["y"] - 14)
        assert hc.wait_for(lambda: focused() == key, 3), f"{key} has not the keyboard: {focused()}"

    def drag(key, x, y):
        w = next(w for w in windows() if w["title"] == f"title of {key}")
        ask("test_drag", x=w["x"] + 100, y=w["y"] - 10, to_x=x + 100, to_y=y - 10)

    def typed(code):
        """Which of the programs was sent the key."""
        for p in apps.values():
            p("keylog")
        for state in ("press", "release"):
            ask("test_key", code=code, state=state)
        got = []
        hc.wait_for(lambda: got.extend(who for who, p in apps.items() if f"{code}+" in p("keylog")) or got, 3)
        return got

    def had():
        """The names of the windows that the record says had the keyboard."""
        with open(record) as f:
            return [e["name"]["name"] for e in json.load(f)["entries"] if e["had_keyboard"]]

    def end(is_told=False):
        if is_told:
            s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
            s.connect(os.path.join(rt, "rouge-compositor", "session"))
            s.settimeout(3)
            s.sendall(ENDING)
            assert s.recv(100), "the end was not answered"
            s.close()
        # The one that has the keyboard goes first: it goes on to each of the others in turn.
        first = OWNER.get(focused())
        for who in sorted(apps, key=lambda who: who != first):
            left = titled() - {key for key, its in OWNER.items() if its == who}
            apps.pop(who).close()
            assert hc.wait_for(lambda: titled() == left, 5), f"{who} has not gone: {titled()}"
        now["desk"].close()
        hc.stop(now["comp"], now["log"])
        now.clear()
        while select.select([note], [], [], 0)[0]:
            note.recv(4096)
        # (An end that nobody told in the middle of a restore would only offer all of it the next time: the
        # guard is taken away, so that each start is judged by itself.)
        if os.path.exists(os.path.join(kept, "guard.json")):
            os.remove(os.path.join(kept, "guard.json"))

    def read():
        """The last session's record is read: a window that opens before that sets all of it aside."""
        assert hc.wait_for(lambda: lines()[-1]["restore"]["start"], 5), f"nothing is to be started: {lines()[-1]['restore']}"

    def autostart():
        read()
        app(None)
        opens(None, "auto")
        assert hc.wait_for(lambda: focused() == "auto", 3), f"what opens at the start has not the keyboard: {focused()}"

    def files():
        started(FILES)
        app(FILES)
        opens(FILES, "f2")
        opens(FILES, "f1")

    def settings():
        app(SETTINGS)
        opens(SETTINGS, "s")

    try:
        begin()
        app(FILES)
        opens(FILES, "f1")
        opens(FILES, "f2")
        app(SETTINGS)
        opens(SETTINGS, "s")
        for key, x, y in (("f1", 20, 60), ("f2", 340, 60), ("s", 660, 60)):
            drag(key, x, y)
        press_bar("f1")
        for is_told, is_locked, first in ((False, False, "files"), (True, False, "settings"), (False, True, "settings")):
            end(is_told)
            ways = f"after an end that was {'told' if is_told else 'not told'}"
            say(had() == ["f1"], f"{ways}, one window is written as having it, the one that had it, though it went on as the apps went: {had()}")
            begin()
            if is_locked:
                read()
                ask("lock")
                app(None)
                opens(None, "auto")
            else:
                autostart()
            if first == "files":
                files()
                settings()
            else:
                settings()
                files()
            if is_locked:
                say(focused() is None, f"{ways}, nothing has it while the screen is locked: {focused()}")
                ask("unlock")
            hc.wait_for(lambda: focused() == "f1", 3)
            got = typed(A)
            say(focused() == "f1" and got == [FILES], f"{ways}{', behind the lock' if is_locked else ''}, what had it has it, with {first} first, "
                f"over what opened at the start, and what is typed goes there: {focused()}, {got}")
            apps.pop(None).close()
            assert hc.wait_for(lambda: "auto" not in titled(), 5)

        # The person has begun something: they typed where they are.
        end()
        begin()
        autostart()
        got = typed(A)
        files()
        settings()
        got = got, typed(S)
        say(focused() == "auto" and got == ([None], [None]), f"once the person has typed, it stays where they are: {focused()}, {got}")

        # Nobody had it: the person was on another desktop, with nothing on it.
        apps.pop(None).close()
        press_bar("f1")
        first_desktop = ask("desktops")["rows"][0]["in_sight"]
        ask("test_desktop_go", desktop=ask("test_desktop_add")["desktop"])
        assert hc.wait_for(lambda: focused() is None, 3), focused()
        end()
        say(had() == [], f"with the person on another desktop no window is written as having it: {had()}")
        begin()
        autostart()
        files()
        settings()
        say(focused() == "auto", f"and none takes it as it comes back: {focused()}")

        # One that the person minimized does not get it: the one they were left with does.
        apps.pop(None).close()
        now["desk"](f"layer {DOCK} top 400 50 222222 anchor=b exclusive=50 keyboard=none")
        press_bar("f1")
        w = next(w for w in windows() if w["title"] == "title of f1")
        ask("test_click", x=w["x"] + 36, y=w["y"] - 16)
        assert hc.wait_for(lambda: focused() not in (None, "f1"), 3), f"f1 is not minimized: {focused()}"
        left = focused()
        end()
        say(had() == [left], f"with f1 minimized, the window that the person was left with is written as having it: {had()}, {left}")
        begin()
        autostart()
        files()
        settings()
        hc.wait_for(lambda: focused() == left, 3)
        say(focused() == left, f"and it has it, not the one that was minimized: {focused()}, {left}")
    finally:
        for p in apps.values():
            p.close()
        apps.clear()
        if now:
            now["desk"].close()
            hc.stop(now["comp"], now["log"])
        note.close()
        listener.close()
