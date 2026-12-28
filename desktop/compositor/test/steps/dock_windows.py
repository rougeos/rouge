"""The person's windows, as the dock is told of them, and the one it brings forward (T2390, dock.rs)."""
import json
import os
import socket
import subprocess
import time

SECONDS = (16, 17)  # pixman and gles on a hosted runner, as the check prints them

DOCK = "org.rouge.Shell.dock"
MAIL, NOTES = "org.example.Mail", "org.example.Notes"
# In every title that a window here has: what no line of the log may hold.
PRIVATE = "Quarterly"


def step(hc, renderer, target, work):
    say = lambda ok, what: hc.check(ok, f"{renderer}: the dock's windows: {what} (T2390)")
    rt = os.path.join(work, f"{renderer}-dock-windows")
    folder = os.path.join(rt, "shell.d")
    os.makedirs(folder, 0o700)
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    listeners = {}
    for name, keys in (("dock", f"order = 10\nfeed = yes\ndock = {DOCK}\n"),
                       ("bar", "order = 20\nfeed = yes\napps = yes\n"),
                       ("late", f"order = 30\nfeed = yes\ndock = {DOCK}\n")):
        path = os.path.join(rt, name + ".sock")
        listeners[name] = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        listeners[name].bind(path)
        listeners[name].listen(4)
        with open(os.path.join(folder, name + ".shell"), "w") as f:
            f.write(f"command = {probe} --connect {path}\n{keys}")
    name = f"wayland-dock-{renderer}"
    # (Its log as full as it gets: no title is in it all the same.)
    comp, ctl, cenv, log = hc.start(renderer, target, rt, name, {
        "ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_LOG": "warn,rouge_compositor=trace"}, ("--shell-folders", folder))
    pieces, probes, boxes, second = {}, [], [], None
    ask = lambda **req: hc.told_to(ctl, req)

    def lines(piece):
        return [json.loads(l) for l in json.loads(pieces[piece]("feed"))["lines"]]

    def told():
        """The windows, as the dock was last told."""
        return next((l["windows"] for l in reversed(lines("dock")) if "windows" in l), None)

    def comes(is_so, seconds=3):
        hc.wait_for(lambda: is_so(told() or []), seconds)
        return told()

    def titles(windows):
        return [w["title"] for w in windows]

    def windows():
        return ask(cmd="windows")["windows"]

    def focused():
        return next((w["id"] for w in windows() if w["focused"]), None)

    def app(app_id, title, box=True):
        env = cenv
        if box:
            boxes.append(hc.Sandbox(rt, f"box-{len(boxes)}", os.path.join(rt, name), engine="org.example.Sandbox", app=app_id, instance=str(len(boxes))))
            env = dict(cenv, WAYLAND_DISPLAY=boxes[-1].path)
        p = hc.Probe(target, env)
        probes.append(p)
        p(f"toplevel 300 200 3355aa app={app_id}")
        p(f"title {title}")
        return p

    def click(x, y):
        for state in ("press", "release"):
            ask(cmd="test_button", x=x, y=y, state=state)
        time.sleep(0.2)

    def press_dock():
        before = pieces["dock"]("pointer").split()[3]
        click(hc.SIZE[0] // 2, hc.SIZE[1] - 30)
        assert pieces["dock"]("pointer").split()[3] != before, "the press did not reach the dock"

    def bring(number):
        r = pieces["dock"]("feed-write " + (json.dumps({"bring": number}) + "\n").encode().hex())
        assert r == "wrote", r
        time.sleep(0.4)

    def the_log():
        return open(os.path.join(rt, name + ".log"), errors="replace").read()

    try:
        for k, l in listeners.items():
            pieces[k] = hc.ShellProbe(l)
        pieces["dock"](f"layer {DOCK} top 400 60 222222 anchor=b exclusive=60 keyboard=none")
        say(comes(lambda w: w == []) == [], f"with none open it is told so: {told()}")

        # Who and what: an app by its sandbox's name whatever it claims, a program by a number of ours.
        mail = app(MAIL, f"{PRIVATE} inbox")
        notes = app(NOTES, f"{PRIVATE} notes")
        plain = app("org.example.Claims", f"{PRIVATE} plain", box=False)
        got = comes(lambda w: titles(w) == [f"{PRIVATE} plain", f"{PRIVATE} notes", f"{PRIVATE} inbox"])
        ids = {w["title"]: w["id"] for w in windows()}
        say(titles(got) == [f"{PRIVATE} plain", f"{PRIVATE} notes", f"{PRIVATE} inbox"], f"every window, the one used last first: {got}")
        say([w.get("id") for w in got] == [None, NOTES, MAIL] and isinstance(got[0].get("program"), int), f"an app by its name, what is none by a number: {got}")
        say([w["window"] for w in got] == [ids[w["title"]] for w in got] and [w.get("front") for w in got] == [True, None, None],
            f"each with its number, and the front one marked: {got}")

        # Nobody else has any of it.
        others = [k for k in ("bar", "late") if any("windows" in l for l in lines(k))]
        say(others == [] and the_log().count("`dock` refused, an earlier piece has it") == 1, f"another piece's feed has nothing of it, one whose file asks too: {others}")
        second = subprocess.Popen([probe, "--connect", os.path.join(rt, "dock.sock")], env=cenv)
        copy = hc.ShellProbe(listeners["dock"])
        got = copy("feed"), copy("feed-write " + b'{"bring":1}\n'.hex()), sorted(set(copy("globals").split()) & hc.SHELLS)
        say(got == ("feed none", "feed none", []), f"the dock's own command, started by somebody else, has no feed and no place in the desktop: {got}")
        copy.close()

        # Titles.
        plain("title-hex " + f"{PRIVATE}\u202e\n{'x' * 600}".encode().hex())
        got = titles(comes(lambda w: len(w[0]["title"]) == 256))[0]
        say(got == f"{PRIVATE}{'x' * (256 - len(PRIVATE))}", f"a title is cleaned and cut: {len(got)} characters, {got[:12]!r}")
        n = len(lines("dock"))
        mail("title-for 1500 20")
        many = len(lines("dock")) - n
        mail(f"title {PRIVATE} mail")
        got = comes(lambda w: w[-1]["title"] == f"{PRIVATE} mail")
        say(1 <= many <= 8 and got[-1]["title"] == f"{PRIVATE} mail", f"a window behind that changes its title all the time makes a few lines a second, and the last is told: {many} in 1.5 s, {got[-1]['title']}")

        # A dialog is its window's.
        r = notes("d open dlg 120 80 cc2222 over=main")
        time.sleep(0.5)
        dialog = next((w["id"] for w in windows() if w["id"] not in ids.values()), None)
        got = [w["window"] for w in told()]
        say(dialog is not None and sorted(got) == sorted(ids.values()), f"a dialog is not in it: {got}, the dialog is {dialog}: {r}")
        notes("d close dlg")
        time.sleep(0.3)

        # One brought forward.
        m, k, p = (ids[f"{PRIVATE} {w}"] for w in ("inbox", "notes", "plain"))
        here = focused()
        bring(m)
        say(focused() == here, f"with no press on it nothing comes: {focused()}, from {here}")
        press_dock()
        bring(m)
        got = focused(), [w["window"] for w in told()][0], [w["id"] for w in windows()][-1]
        say(got == (m, m, m), f"with one that window has the keyboard, is the first in the list and on top: {got}, {m} is meant")
        bring(k)
        say(focused() == m, f"a press is good for one: {focused()}")
        w = next(w for w in windows() if w["id"] == m)
        click(w["x"] + 150, w["y"] + 100)
        bring(k)
        say(focused() == m, f"a press on a window is none on the dock: {focused()}")
        press_dock()
        bring(10 ** 9)
        bring(k)
        got = focused()
        press_dock()
        bring(k)
        say((got, focused()) == (m, k), f"a number that nobody has does nothing, takes the press, and the dock is still heard: {got}, {focused()}")
        # From a menu of the dock's, which ends only after its line was said.
        press_dock()
        r = pieces["dock"](f"popup-of {DOCK} 100 100 60 22aa22 grab last")
        held = ask(cmd="info")["grabs"]
        bring(m)
        pieces["dock"]("popup-destroy")
        time.sleep(0.3)
        say(held["keyboard"] and focused() == m, f"one chosen in a menu of the dock keeps the keyboard as the menu goes: {focused()}, {m} is meant: {r}, {held}")

        # On another desktop.
        one = next(w["desktop"] for w in windows() if w["id"] == p)
        two = ask(cmd="test_desktop_add")["desktop"]
        ask(cmd="test_desktop_go", desktop=two)
        time.sleep(0.5)
        far = app(MAIL, f"{PRIVATE} far")
        got = comes(lambda w: len(w) == 4)
        at = next((w for w in windows() if w["id"] == p), None)
        press_dock()
        bring(p)
        now = next(w for w in windows() if w["id"] == p)
        say(len(got) == 4 and at["desktop"] == one and not at["in_sight"], f"it is told of the windows of every desktop: {len(got)}")
        say(now["in_sight"] and now["focused"] and (now["desktop"], now["x"], now["y"]) == (one, at["x"], at["y"]),
            f"a window on another desktop is brought by its desktop coming: {now['desktop']}, in sight {now['in_sight']}, has the keyboard {now['focused']}")
        far.close()
        got = comes(lambda w: len(w) == 3)
        say(len(got) == 3, f"one that has gone is in it no more: {len(got)}")

        # Its program ends: the next one has the same.
        before = told()
        pieces["dock"].close()
        pieces["dock"] = hc.ShellProbe(listeners["dock"])
        hc.wait_for(lambda: len(lines("dock")) > 1, 5)
        first = lines("dock")[1].get("windows")
        say(first == before, f"the dock's next start is told the same at once: {first}")

        text = the_log()
        say(PRIVATE not in text and "\U0001d54f" not in text and "a window with no press on it" in text, f"no title is in the log, at its fullest: {len(text.splitlines())} lines, {text.count(PRIVATE)} with one")
        report = json.dumps(ask(cmd="feed"))
        say(PRIVATE not in report, "nor in what the control socket says of the feed")
    finally:
        for x in probes:
            x.close()
        for b in boxes:
            b.close()
        for s in pieces.values():
            s.close()
        if second:
            second.wait(5)
        hc.stop(comp, log)
        for l in listeners.values():
            l.close()
    locked(hc, renderer, target, work, say)


def locked(hc, renderer, target, work, say):
    rt = os.path.join(work, f"{renderer}-dock-locked")
    os.mkdir(rt, 0o700)
    sock = os.path.join(rt, "dock.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(sock)
    listener.listen(1)
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    piece = f"command = {probe} --connect {sock}\nfeed = yes\ndock = {DOCK}\n"
    with hc.lock_with(renderer, target, rt, "wayland-dock-locked", "right", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"}, pieces={"dock": piece}) as c:
        dock, other = hc.ShellProbe(listener), hc.Probe(target, c.cenv)
        try:
            dock(f"layer {DOCK} top 400 60 222222 anchor=b keyboard=none")
            other("toplevel 200 150 aa5533")
            time.sleep(0.4)
            order = lambda: [w["id"] for w in hc.told_to(c.ctl, {"cmd": "windows"})["windows"]]
            before = order()
            for state in ("press", "release"):
                hc.told_to(c.ctl, {"cmd": "test_button", "x": hc.SIZE[0] // 2, "y": hc.SIZE[1] - 30, "state": state})
            pressed = int(dock("pointer").split()[3])
            # (By no press, so that the dock's is still the last one.)
            hc.told_to(c.ctl, {"cmd": "lock"})
            is_locked = hc.stage_is(c.ctl, "locked")
            dock("feed-write " + (json.dumps({"bring": before[0]}) + "\n").encode().hex())
            time.sleep(0.4)
            say(pressed > 0 and is_locked and len(before) == 2 and order() == before, f"while the screen is locked nothing comes forward, the press from before it included: {before}, {order()}")
        finally:
            other.close()
            dock.close()
            listener.close()
