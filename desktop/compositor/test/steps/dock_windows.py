"""The person's windows, as the dock is told of them, and the one it brings forward (T2390, dock.rs)."""
import json
import os
import socket
import subprocess
import time

SECONDS = (46, 46)  # pixman and gles on a hosted runner, as the check prints them

DOCK, ROW = "org.rouge.Shell.dock", "org.rouge.Shell.switcher"
MAIL, NOTES = "org.example.Mail", "org.example.Notes"
# In every title that a window here has: what no line of the log may hold.
PRIVATE = "Quarterly"
# The kernel's numbers.
ESCAPE, TAB, META = 1, 15, 125


def step(hc, renderer, target, work):
    say = lambda ok, what: hc.check(ok, f"{renderer}: the dock's windows: {what} (T2390)")
    rt = os.path.join(work, f"{renderer}-dock-windows")
    folder = os.path.join(rt, "shell.d")
    os.makedirs(folder, 0o700)
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    listeners = {}
    for name, keys in (("dock", f"order = 10\nfeed = yes\ndock = {DOCK}\nswitcher = {ROW}\n"),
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
        got = titles(comes(lambda w: len(w[0]["title"]) == 128))[0]
        say(got == f"{PRIVATE}{'x' * (128 - len(PRIVATE))}", f"a title is cleaned and cut: {len(got)} characters, {got[:12]!r}")
        n = len(lines("dock"))
        mail("title-for 1500 20")
        many = len(lines("dock")) - n
        mail(f"title {PRIVATE} mail")
        got = comes(lambda w: w[-1]["title"] == f"{PRIVATE} mail")
        say(1 <= many <= 8 and got[-1]["title"] == f"{PRIVATE} mail", f"a window behind that changes its title all the time makes a few lines a second, and the last is told: {many} in 1.5 s, {got[-1]['title']}")

        # What an app does all the time, in front or behind, makes no more than four lists a second.
        def often(what, does):
            hc.wait_for(lambda: titles(told())[-1] == f"{PRIVATE} mail", 2)
            n, made, t = len(lines("dock")), ask(cmd="feed")["feed"]["windows_made"], time.monotonic()
            does(t + 2)
            n, made, took = len(lines("dock")) - n, ask(cmd="feed")["feed"]["windows_made"] - made, time.monotonic() - t
            most = took * 4 + 2
            say(n <= most and 3 <= made <= most, f"{what}: {n} lines, and the list was made {made} times, in {took:.1f} s")

        def flips(until):
            # (One change a line's time, and another program's title with each: that has a line go out for the
            # bar, in which the list would be too.)
            while time.monotonic() < until:
                for over in ("main", "none"):
                    notes(f"d over dlg {over}")
                    plain(f"title {PRIVATE} {time.monotonic()}")
                    time.sleep(0.025)

        notes("d open dlg 120 80 cc2222")
        time.sleep(0.5)
        assert focused() not in (None, *ids.values()), "the window that flips does not have the keyboard"
        often("a window that is a dialog and none in turn", flips)
        notes("d close dlg")
        often("a program behind, in no sandbox, with a title that goes on changing", lambda _: plain("title-for 2000 20"))
        plain(f"title {PRIVATE} plain")
        # (Nobody's attention is asked for before the person's first press: one on the window in front.)
        w = next(w for w in windows() if w["focused"])
        click(w["x"] + 150, w["y"] + 100)
        mail("activate " + mail(f"token none {MAIL}").split()[-1])
        assert hc.wait_for(lambda: "attention" in lines("dock")[-1], 3), "the window behind does not ask for attention"
        often("one that asks for attention, the same", lambda _: mail("title-for 2000 20"))
        mail(f"title {PRIVATE} mail")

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

        # Past a question of the system's, which has the keyboard for itself.
        pieces["bar"]("layer org.rouge.Shell.question overlay 200 100 cc8800 keyboard=exclusive")
        time.sleep(0.4)
        press_dock()
        bring(k)
        got = focused(), [w["id"] for w in windows()][-1]
        pieces["bar"]("layer-destroy org.rouge.Shell.question")
        time.sleep(0.4)
        say(got == (None, m), f"while a question of the system's has the keyboard nothing comes forward: {got}, {m} is on top")

        # In the middle of a choice by Command-Tab: the program that draws the dock draws the row of apps too,
        # and a press on that is one on it. (Beside the row a press ends the choice.)
        ask(cmd="test_key", code=META, state="press")
        ask(cmd="test_key", code=TAB)
        pieces["dock"](f"layer {ROW} overlay 300 100 cc8800 keyboard=none")
        time.sleep(0.1)
        n = [l["switcher"]["n"] for l in lines("dock") if l.get("switcher")][-1]
        pieces["dock"]("feed-write " + (json.dumps({"switcher": "drawn", "n": n}) + "\n").encode().hex())
        is_seen = bool(hc.wait_for(lambda: ask(cmd="switcher")["switcher"]["shown"], 3))
        before = pieces["dock"]("pointer").split()[3]
        click(hc.SIZE[0] // 2, hc.SIZE[1] // 2)
        is_pressed = pieces["dock"]("pointer").split()[3] != before
        bring(k)
        got = focused(), [w["id"] for w in windows()][-1]
        ask(cmd="test_key", code=ESCAPE)
        ask(cmd="test_key", code=META, state="release")
        pieces["dock"](f"layer-destroy {ROW}")
        time.sleep(0.3)
        say(is_seen and is_pressed and (got, focused()) == ((None, m), m),
            f"nor while Command-Tab is held, with a press on its row: {got}, then {focused()}, {m} is meant; seen {is_seen}, pressed {is_pressed}")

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
    parts(hc, renderer, target, work)
    untold(hc, renderer, target, work)


def untold(hc, renderer, target, work):
    """With no dock, whose list of windows would say it anyway, a window that becomes another part is told
    all the same, and ends that part's launch (T2549)."""
    say = lambda ok, what: hc.check(ok, f"{renderer}: a package's parts: {what} (T2549)")
    rt = os.path.join(work, f"{renderer}-parts-untold")
    folder, flatpak = os.path.join(rt, "shell.d"), os.path.join(rt, "flatpak")
    os.makedirs(folder, 0o700)
    OFFICE = "org.example.Office"
    DRAW = f"{OFFICE}.draw"
    applications = os.path.join(flatpak, "app", OFFICE, "current", "active", "export", "share", "applications")
    os.makedirs(applications)
    open(os.path.join(applications, DRAW + ".desktop"), "w").close()
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    path = os.path.join(rt, "bar.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(path)
    listener.listen(4)
    with open(os.path.join(folder, "bar.shell"), "w") as f:
        f.write(f"command = {probe} --connect {path}\nfeed = yes\napps = yes\n")
    name = f"wayland-untold-{renderer}"
    comp, ctl, cenv, log = hc.start(renderer, target, rt, name, {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "FLATPAK_USER_DIR": flatpak}, ("--shell-folders", folder))
    bar, box, p, front = None, None, None, None

    def opening():
        lines = (json.loads(l) for l in json.loads(bar("feed"))["lines"])
        apps = next((l["apps"] for l in reversed(list(lines)) if "apps" in l), [])
        return any(a["id"] == DRAW and "opening" in a for a in apps)

    try:
        bar = hc.ShellProbe(listener)
        bar("layer org.rouge.Shell.strip top 0 28 222222 anchor=tlr exclusive=28 keyboard=none")
        box = hc.Sandbox(rt, "box", os.path.join(rt, name), engine="org.flatpak", app=OFFICE, instance="0")
        p = hc.Probe(target, dict(cenv, WAYLAND_DISPLAY=box.path))
        p(f"toplevel 300 200 3355aa app={OFFICE}")
        time.sleep(0.5)
        # (Another in front: of the window with the keyboard every change is told as it is.)
        front = hc.Probe(target, cenv)
        front("toplevel 200 150 aa5533")
        time.sleep(0.5)
        has_keys = next((w["app_id"] for w in hc.told_to(ctl, {"cmd": "windows"})["windows"] if w["focused"]), None)
        for state in ("press", "release"):
            hc.told_to(ctl, {"cmd": "test_button", "x": hc.SIZE[0] // 2, "y": 10, "state": state})
        time.sleep(0.2)
        bar(f"token last {DRAW}")
        before = hc.wait_for(opening, 3)
        time.sleep(0.5)
        p(f"app-id {DRAW}")
        ended = hc.wait_for(lambda: not opening(), 3)
        say(has_keys == "org.rouge.CompositorProbe" and before and ended,
            f"with no dock, a window that becomes a part ends that part's launch: in front {has_keys}, {bool(before)}, {bool(ended)}")
    finally:
        for x in (front, p, box, bar):
            if x:
                x.close()
        hc.stop(comp, log)
        listener.close()


def parts(hc, renderer, target, work):
    """A package with several entries: each window is shown under the entry of its own package that it
    names, and whatever the app may do stays the package's (T2549, parts.rs)."""
    say = lambda ok, what: hc.check(ok, f"{renderer}: a package's parts: {what} (T2549)")
    rt = os.path.join(work, f"{renderer}-dock-parts")
    folder, flatpak = os.path.join(rt, "shell.d"), os.path.join(rt, "flatpak")
    os.makedirs(folder, 0o700)
    OFFICE = "org.example.Office"
    CALC, WRITER, EXTRA = f"{OFFICE}.calc", f"{OFFICE}.writer", f"{OFFICE}.Extra"
    # (Flatpak lets a package export no name that is not below its own: the check does not rest on it.)
    for package, names in ((OFFICE, (CALC, WRITER, MAIL, f"{OFFICE}.draw")), (EXTRA, (f"{EXTRA}.view",))):
        applications = os.path.join(flatpak, "app", package, "current", "active", "export", "share", "applications")
        os.makedirs(applications)
        for name in names:
            open(os.path.join(applications, name + ".desktop"), "w").close()
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    path = os.path.join(rt, "dock.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(path)
    listener.listen(4)
    with open(os.path.join(folder, "dock.shell"), "w") as f:
        f.write(f"command = {probe} --connect {path}\nfeed = yes\napps = yes\ndock = {DOCK}\n")
    name = f"wayland-parts-{renderer}"
    comp, ctl, cenv, log = hc.start(renderer, target, rt, name, {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "FLATPAK_USER_DIR": flatpak}, ("--shell-folders", folder))
    probes, boxes, dock = {}, [], None

    def app(title, app_id, package=OFFICE):
        boxes.append(hc.Sandbox(rt, f"box-{len(boxes)}", os.path.join(rt, name), engine="org.flatpak", app=package, instance=str(len(boxes))))
        p = hc.Probe(target, dict(cenv, WAYLAND_DISPLAY=boxes[-1].path))
        probes[title] = p
        p(f"toplevel 300 200 3355aa app={app_id}")
        p(f"title {title}")
        return p

    def last(key):
        return next((l[key] for l in reversed([json.loads(l) for l in json.loads(dock("feed"))["lines"]]) if key in l), None)

    def shown():
        return {w["title"]: w.get("id") for w in last("windows") or []}

    def rows():
        return {a["id"]: (a["windows"], a.get("of"), a.get("ownWindows")) for a in last("apps") or []}

    def comes(what, wanted):
        hc.wait_for(lambda: what() == wanted, 3)
        return what()

    def closes(title):
        return int(probes[title]("pings").split()[3])

    def quit_apps(by, *ids):
        for state in ("press", "release"):
            hc.told_to(ctl, {"cmd": "test_button", "x": hc.SIZE[0] // 2, "y": hc.SIZE[1] - 30, "state": state})
        time.sleep(0.2)
        dock("feed-write " + (json.dumps({"apps": "quit", "by": by, "ids": list(ids)}) + "\n").encode().hex())
        time.sleep(0.5)

    try:
        dock = hc.ShellProbe(listener)
        dock(f"layer {DOCK} top 400 60 222222 anchor=b exclusive=60 keyboard=none")
        claims = {"calc": CALC, "writer": WRITER, "start": OFFICE, "theirs": f"{EXTRA}.view", "none": f"{OFFICE}.math", "outside": MAIL}
        for title, said in claims.items():
            app(title, said)
        wanted = {title: {"calc": CALC, "writer": WRITER}.get(title, OFFICE) for title in claims}
        got = comes(shown, wanted)
        for title, what in (("calc", "a window that names an entry of its package is shown under it"), ("writer", "and so is the other"),
                            ("start", "one that names the package is shown under it"), ("theirs", "another package's entry is not believed"),
                            ("none", "nor a name with no entry"), ("outside", "nor a name that is not below the package's")):
            say(got.get(title) == wanted[title], f"{what}: {got.get(title)}")
        wanted = {OFFICE: (6, None, 4), CALC: (1, OFFICE, None), WRITER: (1, OFFICE, None)}
        got = comes(rows, wanted)
        say(got == wanted, f"the list has each part, and the package with all its windows: {got}")
        for title in ("start", "theirs", "none", "outside"):
            probes[title].close()
        probes["calc"]("d open dlg 120 80 cc2222 over=main")
        wanted = {OFFICE: (3, None, 0), CALC: (2, OFFICE, None), WRITER: (1, OFFICE, None)}
        got = comes(rows, wanted)
        say(got == wanted, f"a dialog counts with the window it is over, and the package has none of its own: {got}")
        # (A window with a dialog is not asked: closing.rs.)
        probes["calc"]("d close dlg")
        quit_apps("dock", CALC)
        got = closes("calc"), closes("writer")
        say(got[0] >= 1 and got[1] == 0, f"Quit on a part asks that part's windows and no other's: {got}")
        quit_apps("disk", OFFICE)
        got = closes("writer")
        say(got == 1, f"Quit on the package asks the parts' windows too: {got}")
        probes["writer"](f"app-id {CALC}")
        got = comes(lambda: shown().get("writer"), CALC), comes(lambda: WRITER in rows(), False)
        say(got == (CALC, False), f"a window that changes its name is followed, in the windows and in the list: {got}")
        probes["writer"](f"app-id {EXTRA}.view")
        got = comes(lambda: shown().get("writer"), OFFICE)
        say(got == OFFICE, f"and back to the package's where it names another's: {got}")

        def opening(app_id):
            return any(a["id"] == app_id and "opening" in a for a in last("apps") or [])

        def launch(app_id):
            """As the shell does at a press: a token that names the entry."""
            for state in ("press", "release"):
                hc.told_to(ctl, {"cmd": "test_button", "x": hc.SIZE[0] // 2, "y": hc.SIZE[1] - 30, "state": state})
            time.sleep(0.2)
            dock(f"token last {app_id}")

        # The package started while only its parts have windows.
        probes["writer"](f"app-id {WRITER}")
        comes(lambda: rows().get(OFFICE, (0, 0, None))[2], 0)
        launch(OFFICE)
        got = comes(lambda: opening(OFFICE), True)
        say(got, f"the package started while its parts alone have windows is told as opening: {rows()}")
        # A launch of an entry ends as a window that is there becomes it.
        DRAW = f"{OFFICE}.draw"
        launch(DRAW)
        before = comes(lambda: opening(DRAW), True)
        probes["writer"](f"app-id {DRAW}")
        got = comes(lambda: (opening(DRAW), DRAW in rows()), (False, True))
        say(before and got == (False, True), f"a window that becomes another part ends that part's launch: {before}, {got}")
        # A window that is told as kept is told by the name that its order had for it.
        probes["writer"](f"app-id {WRITER}")
        comes(lambda: WRITER in rows(), True)
        quit_apps("dock", CALC)
        probes["calc"]("d open dlg 120 80 cc2222 over=main")
        time.sleep(0.5)
        probes["calc"](f"app-id {OFFICE}")
        probes["calc"]("d close dlg")
        kept = lambda: [l["id"] for l in (json.loads(x) for x in json.loads(dock("feed"))["lines"]) if l.get("quit") == "kept" and l["by"] == "dock"]
        hc.wait_for(lambda: kept(), 9)
        say(kept() == [CALC], f"a window that stays is told by the name it was asked by: {kept()}")
        # A program that is that id already: the window that names it is left to its package.
        app("apart", WRITER, package=WRITER)
        got = comes(lambda: (shown().get("apart"), shown().get("writer"), rows().get(WRITER)), (WRITER, OFFICE, (1, None, None)))
        say(got == (WRITER, OFFICE, (1, None, None)), f"a name that a program has already is never taken from it: {got}")
    finally:
        for x in probes.values():
            x.close()
        for b in boxes:
            b.close()
        if dock:
            dock.close()
        hc.stop(comp, log)
        listener.close()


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
            dock(f"layer {DOCK} top 400 60 222222 anchor=b exclusive=60 keyboard=none")
            other("toplevel 200 150 aa5533")
            time.sleep(0.4)
            order = lambda: [w["id"] for w in hc.told_to(c.ctl, {"cmd": "windows"})["windows"]]
            before = order()
            # (The desktop first: with no window in front, none has the list made as the screen opens.)
            for x, y in ((10, hc.SIZE[1] // 2), (hc.SIZE[0] // 2, hc.SIZE[1] - 30)):
                for state in ("press", "release"):
                    hc.told_to(c.ctl, {"cmd": "test_button", "x": x, "y": y, "state": state})
            nobody = not any(w["focused"] for w in hc.told_to(c.ctl, {"cmd": "windows"})["windows"])
            pressed = int(dock("pointer").split()[3])
            raw = lambda: json.loads(dock("feed"))["lines"]
            made = lambda: hc.told_to(c.ctl, {"cmd": "feed"})["feed"]["windows_made"]
            other(f"title {PRIVATE} before the lock")
            is_told = hc.wait_for(lambda: f"{PRIVATE} before the lock" in raw()[-1], 3)
            n = len(raw()), made()
            # (By no press, so that the dock's is still the last one.)
            hc.told_to(c.ctl, {"cmd": "lock"})
            is_locked = hc.stage_is(c.ctl, "locked")
            dock("feed-write " + (json.dumps({"bring": before[0]}) + "\n").encode().hex())
            time.sleep(0.4)
            now = order()
            other(f"title {PRIVATE} behind the lock")
            time.sleep(0.6)
            since, more = raw()[n[0]:], made() - n[1]
            say(nobody and is_told and len(since) > 0 and not any("windows" in l or PRIVATE in l for l in since) and more == 0,
                f"behind the lock no line has a window, not one from before it either, and no list is made: {len(since)} lines, {sum(PRIVATE in l for l in since)} with a title, {more} lists")
            hc.told_to(c.ctl, {"cmd": "unlock"})
            opened = hc.stage_is(c.ctl, "open") and hc.wait_for(lambda: f"{PRIVATE} behind the lock" in raw()[-1], 3)
            say(opened, f"as the screen opens it is told the windows as they are by then, with nobody in front: {opened}")
            say(pressed > 0 and is_locked and len(before) == 2 and now == before, f"while the screen is locked nothing comes forward, the press from before it included: {before}, {now}")
        finally:
            other.close()
            dock.close()
            listener.close()
