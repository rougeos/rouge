"""A window comes back after a restart where it stood (T2793; restore.rs): one that stepped aside as it was opened,
so as not to bury a title bar (T2589), one that the person moved just before the end, and one that they moved a
while before it. The end is told (the account service's call) or not (the compositor alone is stopped). The step
aside is still not the person's place. After the end the desktop's program starts the apps again, as it is told to, so
that their windows come back by themselves (T426)."""
import json
import os
import select
import socket
import time

SECONDS = (17, 0)

FILES, SETTINGS = "org.example.Files", "org.example.Settings"
SMALL, LARGE = (680, 360), (980, 600)
STEP = 32
CTRL, META = 29, 125
ENDING = b'{"method":"com.rougeos.Session.Ending","parameters":{}}\0'


def step(hc, renderer, target, work):
    # (Where windows go is the same with either.)
    if renderer == "gles":
        return
    rt = os.path.join(work, f"{renderer}-window-places")
    kept, entries, folder = (os.path.join(rt, d) for d in ("state", "entries", "shell.d"))
    for d in (rt, kept, entries, folder):
        os.makedirs(d, 0o700)
    for who in (FILES, SETTINGS):
        open(os.path.join(entries, who + ".desktop"), "w").close()
    # (The socket that an end is told on is there only for a unit of the session: it says it is ready.)
    note = socket.socket(socket.AF_UNIX, socket.SOCK_DGRAM)
    note.bind(os.path.join(rt, "notify"))
    with open(os.path.join(rt, "systemctl"), "w") as f:
        f.write("#!/bin/sh\nexit 0\n")
    os.chmod(os.path.join(rt, "systemctl"), 0o755)
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(os.path.join(rt, "desk.sock"))
    listener.listen(4)
    with open(os.path.join(folder, "desk.shell"), "w") as f:
        probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
        f.write(f"command = {probe} --connect {os.path.join(rt, 'desk.sock')}\nfeed = yes\nrestores = yes\n")
    say = lambda ok, what: hc.check(bool(ok), f"{renderer}: window places: {what} (T2793)")
    now, apps, n = {}, [], [0]

    def ask(cmd, **more):
        return hc.told_to(now["ctl"], {"cmd": cmd, **more})

    def begin():
        n[0] += 1
        env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_PLACES_MS": "100",
               "ROUGE_COMPOSITOR_TEST_RESTORE_SPEED": "20", "STATE_DIRECTORY": kept,
               "NOTIFY_SOCKET": note.getsockname(), "PATH": rt + ":" + os.environ.get("PATH", ""), "DBUS_SYSTEM_BUS_ADDRESS": f"unix:path={rt}/no-bus"}
        now["comp"], now["ctl"], now["env"], now["log"] = hc.start(renderer, target, rt, f"wayland-places-{n[0]}", env, ("--shell-folders", folder))
        now["desk"] = hc.ShellProbe(listener)
        assert hc.wait_for(lambda: len(lines()) > 1, 5), "the desktop's program hears nothing"
        name = ask("scale")["outputs"][0]["name"]
        ask("test_screen_set", output=name, width=2560, height=1440)
        ask("set_scale", output=name, scale=1, nudge=True)
        assert hc.wait_for(lambda: ask("scale")["outputs"][0]["usable"][2] == 2560, 5), ask("scale")

    def end(is_told=False):
        if is_told:
            s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
            s.connect(os.path.join(rt, "rouge-compositor", "session"))
            s.settimeout(3)
            s.sendall(ENDING)
            assert s.recv(100), "the end was not answered"
            s.close()
        # (The apps are still there as it stops: what goes after it says nothing.)
        hc.stop(now["comp"], now["log"])
        for p in apps + [now["desk"]]:
            p.close()
        apps.clear()
        now.clear()
        # (What it told who started it is read.)
        while select.select([note], [], [], 0)[0]:
            note.recv(4096)

    def lines():
        r = now["desk"]("feed")
        return [json.loads(line) for line in json.loads(r)["lines"]] if r.startswith("{") else []

    def is_to_start(who):
        """The desktop's program is told to start it, and says that it has."""
        told = lambda: who in lines()[-1]["restore"]["start"]
        assert hc.wait_for(told, 5), f"{who} is not to be started: {lines()[-1]['restore']}"
        now["desk"]("feed-write " + (json.dumps({"restore": "started", "id": who}) + "\n").encode().hex())

    def settled():
        """The restore is over: an end that nobody told, in the middle of one, would only offer it all."""
        # (While the guard is being written nobody knows what it says, and it is None.)
        guard = lambda: ask("test_places")["restore"]["guard"]
        assert hc.wait_for(lambda: (guard() or {}).get("is_restoring") is False, 10), ask("test_places")["restore"]

    def windows():
        return [w for w in ask("windows")["windows"] if w["mapped"]]

    def window(key):
        return next(w for w in windows() if w["title"] == f"title of {key}")

    def at(key):
        w = window(key)
        return w["x"], w["y"]

    def seen(*keys):
        ok = lambda: all(window(k)["seen"] for k in keys)
        assert hc.wait_for(ok, 5), f"not all of {keys} have been in sight: {windows()}"

    def app(who, session="-"):
        ask("test_units", entries=entries, group=f"/user.slice/user-1000.slice/user@1000.service/app.slice/app-{who}-{len(apps)}.scope")
        p = hc.Probe(target, now["env"])
        p("s told")
        apps.append(p)
        p.says = who
        said = p(f"s get one {session} 1").split()
        return p, said[-1] if session == "-" else session

    def opens(p, key, name, wh):
        # (Its window says which app it is of, as an app's own does: only such a one comes back.)
        p(f"s open {key} {wh[0]} {wh[1]} 3355aa in=one name={name} app={p.says}")

    def move(key, to):
        """The person puts a window's top left corner there, with the keys that move it, taken at its middle."""
        w = window(key)
        x, y = w["x"] + w["width"] / 2, w["y"] + w["height"] / 2
        for c in (CTRL, META):
            ask("test_key", code=c, state="press")
        ask("test_drag", x=x, y=y, to_x=x + to[0] - w["x"], to_y=y + to[1] - w["y"])
        for c in (META, CTRL):
            ask("test_key", code=c, state="release")
        assert hc.wait_for(lambda: at(key) == tuple(to), 3), f"{key} was not moved to {to}: {at(key)}"

    def files(session="-"):
        p, sid = app(FILES, session)
        opens(p, "f1", "one", SMALL)
        opens(p, "f2", "two", SMALL)
        return p, sid

    def settings(session="-"):
        p, sid = app(SETTINGS, session)
        opens(p, "s", "window", LARGE)
        return p, sid

    try:
        # The person's place of Settings, then two Files windows with their bars there: Settings, opened again,
        # steps two down, and both Files windows are where they were put.
        begin()
        s, sid = app(SETTINGS)
        opens(s, "s", "window", LARGE)
        place = (700, 300)
        move("s", place)
        s("s close s")
        f, fid = app(FILES)
        opens(f, "f1", "one", SMALL)
        move("f1", place)
        opens(f, "f2", "two", SMALL)
        move("f2", (place[0], place[1] + STEP))
        opens(s, "s", "window", LARGE)
        stands = (place[0], place[1] + 2 * STEP)
        say(at("s") == stands, f"opened again, it steps two down so that no bar is buried: {at('s')}, the place {place}")
        seen("s", "f1", "f2")
        was = {k: at(k) for k in ("s", "f1", "f2")}
        for is_told in (True, False):
            end(is_told)
            begin()
            is_to_start(FILES)
            f, _ = files(fid)
            is_to_start(SETTINGS)
            s, _ = settings(sid)
            got = {k: at(k) for k in was}
            say(got == was, f"after an end that was {'told' if is_told else 'not told'} all stand where they did: {got}, was {was}")
            seen("s", "f1", "f2")
            settled()

        # The step is still not the person's place.
        for key in ("f1", "f2"):
            f(f"s close {key}")
        s("s close s")
        opens(s, "s", "window", LARGE)
        say(at("s") == place, f"with nothing to bury it is opened at the person's place again: {at('s')}, {place}")
        seen("s")

        # Moved just before the end, and a while before it.
        for wait, is_told, to in ((0, True, (311, 222)), (0, False, (411, 333)), (0.5, True, (511, 444))):
            move("s", to)
            time.sleep(wait)
            end(is_told)
            begin()
            is_to_start(SETTINGS)
            s, _ = settings(sid)
            say(at("s") == to, f"moved {wait} s before an end that was {'told' if is_told else 'not told'}, it comes back there: {at('s')}, {to}")
            seen("s")
            settled()
    finally:
        if now:
            end()
        note.close()
        listener.close()
