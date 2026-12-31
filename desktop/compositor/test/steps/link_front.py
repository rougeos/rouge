"""The app that a web link goes to comes to the front, though the token the portal got for the press never
reaches its window (T2879): an X11 browser, whose bridge reads none, and a running one that drops it. The
portal says which app it is (rouge_press_v1, goes_to). The browser here shows no token, as those do; with
the real bridge it is `test/x11/link.py`."""
import os
import socket
import time

SECONDS = (30, 30)  # pixman and gles on a hosted runner, as the check prints them

APP, BROWSER, FILM = "org.example.Mail", "org.example.Browser", "org.example.Film"
DOCK = "org.rouge.Shell.dock"
MANAGER = "/user.slice/user-1000.slice/user@1000.service"


def step(hc, renderer, target, work):
    say = lambda ok, what: hc.check(ok, f"{renderer}: the app a link goes to: {what} (T2879)")
    rt = os.path.join(work, f"{renderer}-link-front")
    os.mkdir(rt, 0o700)
    name = "wayland-link-front"
    # (A dock, without which nothing is minimized.)
    folder = os.path.join(rt, "shell.d")
    os.mkdir(folder, 0o700)
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(os.path.join(rt, "dock.sock"))
    listener.listen(4)
    probe_path, painter = (os.path.abspath(os.path.join(target, "examples", e)) for e in ("probe-client", "test-painter"))
    with open(os.path.join(folder, "dock.shell"), "w") as f:
        f.write(f"command = {probe_path} --connect {rt}/dock.sock\norder = 10\nfeed = yes\ndock = {DOCK}\n")
    comp, ctl, cenv, log = hc.start(renderer, target, rt, name, {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_PRESS_MS": "3000"},
                                    ("--shell-folders", folder, "--shell", f"{painter} --set s --styled"), corners=False)
    probes, boxes = [], []
    # A window of these opens as one that nobody asked for.
    bare = {k: v for k, v in cenv.items() if k != "PROBE_CONTROL"}

    def do(cmd, **args):
        r = hc.ask(ctl, dict(args, cmd=cmd))
        assert r.get("ok"), (cmd, args, r)
        return r

    def windows():
        """Those shown and those out of sight, the latter first."""
        return [w for w in do("windows")["windows"] if w["mapped"]]

    def focused():
        return [w["id"] for w in windows() if w["focused"]]

    def probe(env):
        p = hc.Probe(target, env)
        probes.append(p)
        return p

    def sandbox(app):
        box = hc.Sandbox(rt, f"box-{len(boxes)}", os.path.join(rt, name), engine="org.flatpak", app=app, instance=str(len(boxes) + 1))
        boxes.append(box)
        return probe(dict(bare, WAYLAND_DISPLAY=box.path))

    def opened(p, rgb, width=300, flags=""):
        before = {w["id"] for w in windows()}
        r = p(f"toplevel {width} 200 {rgb} {flags}".strip())
        new = hc.wait_for(lambda: next((w["id"] for w in windows() if w["id"] not in before), None), 5)
        assert new is not None, r
        return new

    def click(i):
        """The person clicks in the window `i`, at a point where no other window is over it."""
        do("test_focus", id=i)
        ws = [w for w in windows() if w["in_sight"]]
        at = next(n for n, w in enumerate(ws) if w["id"] == i)
        w, over = ws[at], ws[at + 1:]
        inside = lambda o, x, y: o["x"] <= x < o["x"] + o["width"] and o["y"] <= y < o["y"] + o["height"]
        points = ((w["x"] + dx, w["y"] + dy) for dx in range(5, w["width"], 10) for dy in range(5, w["height"], 10))
        x, y = next(point for point in points if not any(inside(o, *point) for o in over))
        do("test_click", x=x, y=y)
        assert hc.wait_for(lambda: focused() == [i], 3), f"window {i} has not the keyboard: {focused()}"

    def stays(i, seconds=0.5):
        time.sleep(seconds)
        return focused() == [i]

    def close(p, i):
        p("close")
        assert hc.wait_for(lambda: i not in [w["id"] for w in windows()], 3)

    try:
        entries = os.path.join(rt, "entries")
        os.mkdir(entries)
        do("test_units", entries=entries, group=f"{MANAGER}/session.slice/rouge-portal.service")
        service = probe(cenv)
        service("globals")
        do("test_units", entries=entries, group=None)
        app, film = sandbox(APP), sandbox(FILM)
        f = opened(film, "55aa33", 500)
        do("test_focus", id=f)
        a = opened(app, "aa3355")

        def pressed():
            """A press in the app's window, and the portal's token for it."""
            click(a)
            r = service(f"press-ask {APP}")
            assert r.startswith("pressed "), r
            return r.split()[-1]

        goes = lambda token, to=BROWSER: service(f"press-goes-to {token} {to}")

        r = film(f"press-goes-to x {BROWSER}")
        say(r.startswith("refused"), f"an app cannot say it: {r[:60]}")

        # Closed before: the browser starts, and shows no token.
        token = pressed()
        r = goes(token)
        say(r == "ok" and stays(a), f"while it has no window, the keyboard stays where it is: {r}, {focused()}")
        browser = sandbox(BROWSER)
        b = opened(browser, "3355aa", 400)
        say(hc.wait_for(lambda: focused() == [b] and windows()[-1]["id"] == b, 3), f"closed before, its first window comes to the front: {focused()}, not {[b]}")

        # Already open: it comes forward, and what it asks for itself afterwards changes nothing.
        token = pressed()
        goes(token)
        say(hc.wait_for(lambda: focused() == [b] and windows()[-1]["id"] == b, 3), f"already open, it comes to the front: {focused()}, not {[b]}")
        browser("activate none")
        say(stays(b), f"and stays there when it then asks with a token of nothing: {focused()}")
        click(a)
        goes(token)
        goes(token, FILM)
        say(stays(a), f"a press counts once, also for another app: {focused()}, not {[a]}")

        # Nothing without a press, or after one elsewhere.
        click(a)
        goes("nobodys-token")
        say(stays(a), f"with no token of a press, nothing comes: {focused()}")
        token = pressed()
        click(f)
        goes(token)
        say(stays(f), f"the person has pressed elsewhere since: {focused()}, not {[f]}")
        token = pressed()
        click(f)
        click(a)
        goes(token)
        say(stays(a), f"nor after a press elsewhere and one back: {focused()}")
        token = pressed()
        time.sleep(3.2)
        goes(token)
        say(stays(a), f"a press that is over: {focused()}")

        # Only the app that was named.
        close(browser, b)
        token = pressed()
        goes(token)
        other = sandbox(f"{BROWSER}.Other")
        o = opened(other, "aaaa33", 250)
        say(stays(a), f"another app's window, opened meanwhile, does not take the keyboard: {focused()}, not {[a]}")
        claims = probe(bare)
        opened(claims, "33aaaa", 200, f"app={BROWSER}")
        say(stays(a), f"nor a program in no sandbox that calls itself the browser: {focused()}")
        b = opened(browser, "3355aa", 400)
        say(hc.wait_for(lambda: focused() == [b], 3), f"the named app's does, one that runs with no window too: {focused()}, not {[b]}")

        # Pressed elsewhere while the browser starts.
        close(browser, b)
        token = pressed()
        goes(token)
        click(f)
        b = opened(browser, "3355aa", 400)
        say(stays(f), f"a press elsewhere while it starts: {focused()}, not {[f]}")

        # On another desktop.
        row = do("desktops")["rows"][0]
        here, there = row["in_sight"], do("test_desktop_add", output=row["output"])["desktop"]
        close(browser, b)
        do("test_desktop_go", desktop=there)
        do("test_focus", id=a)
        do("test_desktop_go", desktop=here)
        do("test_desktop_go", desktop=there)
        b = opened(browser, "3355aa", 400)
        do("test_desktop_go", desktop=here)
        token = pressed()
        goes(token)
        ok = hc.wait_for(lambda: focused() == [b] and do("desktops")["rows"][0]["in_sight"] == there, 3)
        say(ok, f"open on another desktop, the person is brought there: {focused()}, desktop {do('desktops')['rows'][0]['in_sight']}, not {[b]}, {there}")

        # The app knows better than our guess. It shows the same token for another window, or opens one for
        # it, as a browser does that puts a link in a new window or in the window it was last in.
        do("test_desktop_go", desktop=here)
        close(browser, b)
        dock = hc.ShellProbe(listener)
        probes.append(dock)
        dock(f"layer {DOCK} top 400 50 222222 anchor=b exclusive=50 keyboard=none")
        time.sleep(0.4)

        def one_more(rgb, token=None, seconds=3):
            """One more window of the browser's, which shows `token` as it appears."""
            before = {w["id"] for w in windows()}
            r = browser(f"extra 1 300 200 {rgb}" + (f" token={token}" if token else ""))
            new = hc.wait_for(lambda: next((w["id"] for w in windows() if w["id"] not in before), None), seconds)
            assert new is not None, r
            return new

        def is_front(i):
            def look():
                w = next((w for w in windows() if w["id"] == i), None)
                return w and w["focused"] and w["in_sight"]
            return bool(hc.wait_for(look, 3))

        def gone_extras(n=1):
            for _ in range(n):
                browser("extra-gone")
            time.sleep(0.2)

        def seen():
            return f"{focused()}, desktop {do('desktops')['rows'][0]['in_sight']}"

        b = opened(browser, "3355aa", 400)

        token = pressed()
        goes(token)
        n = one_more("11cc11", token)
        say(is_front(n), f"(a) a new window with the token, beside an open one, comes to the front: {seen()}, not {n}")
        gone_extras()

        token = pressed()
        goes(token)
        n = one_more("11cc11")
        say(is_front(n), f"(c) a new window with no token, beside an open one, comes to the front: {seen()}, not {n}")
        gone_extras()

        # Its window on another desktop only.
        do("test_desktop_go", desktop=there)
        do("test_focus", id=a)
        close(browser, b)
        b = opened(browser, "3355aa", 400)
        do("test_desktop_go", desktop=here)
        token = pressed()
        goes(token)
        n = one_more("11cc11", token)
        say(is_front(n) and do("desktops")["rows"][0]["in_sight"] == here,
            f"(a) its window on another desktop, the new one with the token opens here with the keyboard: {seen()}, not {n}, {here}")
        gone_extras()
        do("test_desktop_go", desktop=here)
        token = pressed()
        goes(token)
        n = one_more("11cc11")
        say(is_front(n), f"(c) its window on another desktop, a new one with no token has the keyboard: {seen()}, not {n}")
        gone_extras()

        # Two windows: our guess is the one in front, the app puts the page in the other.
        do("test_desktop_go", desktop=there)
        do("test_focus", id=b)
        do("test_desktop_go", desktop=here)
        n = one_more("11cc11")
        token = pressed()
        goes(token)
        browser(f"activate {token}")
        say(is_front(b), f"(b) the window on another desktop that it names with the token comes: {seen()}, not {b}")
        gone_extras()
        do("test_desktop_go", desktop=here)

        close(browser, b)
        b = opened(browser, "3355aa", 400)
        do("test_focus", id=b)
        browser("minimize")
        assert hc.wait_for(lambda: next(w for w in windows() if w["id"] == b)["minimized"], 3), "not minimized"
        n = one_more("11cc11")
        token = pressed()
        goes(token)
        browser(f"activate {token}")
        say(is_front(b), f"(b) a minimized window that it names with the token comes back: {seen()}, not {b}")
        browser("minimize")
        gone_extras()

        # The same with the guess on another desktop: that we took the person there does not count against them.
        do("test_desktop_go", desktop=there)
        far = one_more("11cc11")
        do("test_desktop_go", desktop=here)
        token = pressed()
        goes(token)
        browser(f"activate {token}")
        say(is_front(b) and do("desktops")["rows"][0]["in_sight"] == here,
            f"(b) minimized here and another window elsewhere, the minimized one comes back here: {seen()}, not {b}, {here}")

        gone_extras()

        # One step more, to the same app only, and not after a press. (The newest window is the one elsewhere.)
        browser("minimize")
        assert hc.wait_for(lambda: next(w for w in windows() if w["id"] == b)["minimized"], 3), "not minimized"
        n = one_more("11cc11")
        do("test_desktop_go", desktop=there)
        far = one_more("11cc11")
        do("test_desktop_go", desktop=here)
        token = pressed()
        goes(token)
        film(f"activate {token}")
        time.sleep(0.5)
        say(focused() != [f], f"another app that shows the token gets nothing: {seen()}, not {[f]}")
        click(a)
        browser(f"activate {token}")
        say(stays(a), f"after a press elsewhere the app's word counts for nothing: {seen()}")
        token = pressed()
        goes(token)
        browser(f"activate {token}")
        first = is_front(b)
        browser(f"activate-extra {token}")
        time.sleep(0.5)
        say(first and focused() == [b] and do("desktops")["rows"][0]["in_sight"] == here,
            f"the app's word counts once: its second names nothing more: {first}, {seen()}, not {b}, {here}; {far}")

        # What was noted before the link's press, or between it and the window, does not get in its way.
        others = [browser, other, claims]

        def fresh():
            """The browser with no window and no connection, on the first desktop, nothing held."""
            do("test_launched_hold", hold=False)
            for p in others:
                p.close()
            others.clear()
            assert hc.wait_for(lambda: {w["id"] for w in windows()} <= {a, f}, 3), windows()
            do("test_desktop_go", desktop=here)

        def one_browser():
            others.append(sandbox(BROWSER))
            return others[-1]

        programs = os.path.join(rt, "programs.sock")
        started = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        started.bind(programs)
        started.listen(4)

        def program(parent):
            """One that `parent` starts after the person's press, in the same sandbox."""
            r = parent(f"start {programs}")
            assert r.startswith("started "), r
            others.append(hc.ShellProbe(started))
            probes.append(others[-1])
            return others[-1]

        # Started from the desktop once, and closed: the note of that start is older than the link.
        fresh()
        dock("layer bar top 800 28 336699 anchor=tlr")
        time.sleep(0.3)
        before = int(dock("pointer").split()[3])
        do("test_click", x=10, y=10)
        assert hc.wait_for(lambda: int(dock("pointer").split()[3]) > before, 3), "the bar has not the press"
        r = dock(f"token last {BROWSER}")
        assert r.startswith("token "), r
        browser = one_browser()
        opened(browser, "3355aa", 400)
        dock("layer-destroy bar")
        fresh()
        token = pressed()
        goes(token)
        browser = one_browser()
        b = opened(browser, "3355aa", 400)
        say(is_front(b), f"(1) started from the desktop before and closed, its window for the link comes to the front: {seen()}, not {b}")

        # It runs with no window, started by a press that is long over.
        fresh()
        parent = one_browser()
        pw = opened(parent, "3355aa", 400)
        click(pw)
        child = program(parent)
        close(parent, pw)
        token = pressed()
        goes(token)
        b = opened(child, "3355aa", 400)
        say(is_front(b), f"(2) running with no window since a start that a press made, its window for the link comes to the front: {seen()}, not {b}")

        # It is not known yet who started it, and it turns out that the press's app did not.
        fresh()
        do("test_launched_hold", hold=True)
        token = pressed()
        goes(token)
        browser = one_browser()
        b = opened(browser, "3355aa", 400)
        # (Well before the press is 3 s old, at which a waiting window is judged with no answer.)
        first = bool(hc.wait_for(lambda: focused() == [b], 1))
        do("test_launched_hold", hold=False)
        time.sleep(0.3)
        say(first and focused() == [b], f"(2) no answer yet on who started the browser: the link's press counts without it: {first}, {seen()}, not {b}")

        # A window at its start, and then the one that it names for the link.
        fresh()
        token = pressed()
        goes(token)
        browser = one_browser()
        b = opened(browser, "3355aa", 400)
        first = is_front(b)
        second = one_browser()
        n = opened(second, "11cc11")
        second(f"activate {token}")
        say(first and is_front(n), f"(3) closed before, the window that it then names with the token comes to the front: {first}, {seen()}, not {n}")
        browser(f"activate {token}")
        say(stays(n), f"(3) and that once: {seen()}, not {n}")

        # Its own token, made before it was known whether it was started for the press.
        for names in (True, False):
            fresh()
            parent = one_browser()
            pw = opened(parent, "3355aa", 400)
            do("test_launched_hold", hold=True)
            click(pw)
            child = program(parent)
            own = child("token none")
            assert own.startswith("token "), own
            r = service(f"press-ask {BROWSER}")
            assert r.startswith("pressed "), r
            goes(r.split()[-1])
            n = opened(child, "11cc11")
            if names:
                child(f"activate {own.split()[1]}")
            do("test_launched_hold", hold=False)
            if names:
                say(is_front(n), f"(4) a token that could be judged only later counts as the app's word: {seen()}, not {n}")
            else:
                say(stays(pw), f"(4) a window that names none gets nothing more: {seen()}, not {pw}")

        # A browser with no window has as long as a start from the desktop.
        fresh()
        token = pressed()
        time.sleep(3.2)
        goes(token)
        browser = one_browser()
        b = opened(browser, "3355aa", 400)
        say(is_front(b), f"(6) it has no window and the portal answers late, its window still comes to the front: {seen()}, not {b}")

        # The window we guessed closes, and the app names another.
        fresh()
        there = do("test_desktop_add", output=row["output"])["desktop"]
        browser = one_browser()
        b = opened(browser, "3355aa", 400)
        do("test_focus", id=b)
        browser("minimize")
        assert hc.wait_for(lambda: next(w for w in windows() if w["id"] == b)["minimized"], 3), "not minimized"
        do("test_desktop_go", desktop=there)
        far = one_more("11cc11")
        do("test_desktop_go", desktop=here)
        token = pressed()
        goes(token)
        assert hc.wait_for(lambda: do("desktops")["rows"][0]["in_sight"] == there, 3), "not there"
        gone_extras()
        browser(f"activate {token}")
        say(is_front(b) and do("desktops")["rows"][0]["in_sight"] == here,
            f"(7) we took the person elsewhere and that window closed, the one it names here comes back: {seen()}, not {b}, {here}")

        # The asking app cannot take the press back once the link's app is said.
        fresh()
        token = pressed()
        own = app("token last")
        assert own.startswith("token "), own
        goes(token)
        app(f"activate {own.split()[1]}")
        browser = one_browser()
        b = opened(browser, "3355aa", 400)
        say(is_front(b), f"(n5) the app that asked uses its own token of that press meanwhile, the link's app comes to the front all the same: {seen()}, not {b}")

        # Once a window took the link, a later one is not held to the desktop of that press.
        do("test_desktop_go", desktop=here)
        there = do("test_desktop_add", output=row["output"])["desktop"]
        do("test_desktop_go", desktop=there)
        n = opened(one_browser(), "11cc11")
        w = next(w for w in windows() if w["id"] == n)
        say(w["in_sight"], f"(n5) a later window opens where the person is, not on the desktop of that press: {w['in_sight']}, desktop {do('desktops')['rows'][0]['in_sight']}")

        # The app names the very window that we guessed: that is all.
        fresh()
        browser = one_browser()
        b = opened(browser, "3355aa", 400)
        browser("minimize")
        assert hc.wait_for(lambda: next(w for w in windows() if w["id"] == b)["minimized"], 3), "not minimized"
        n = one_more("11cc11")
        token = pressed()
        goes(token)
        assert is_front(n), seen()
        dock("layer keys overlay 200 60 444444 keyboard=exclusive")
        time.sleep(0.3)
        browser(f"activate-extra {token}")
        time.sleep(0.3)
        marked = next(w for w in windows() if w["id"] == n)["attention"]
        say(not marked, f"(n2) it names the window that we guessed, while a panel has the keyboard: that window does not ask for attention: {marked}")
        dock("layer-destroy keys")
        time.sleep(0.3)
        browser(f"activate {token}")
        time.sleep(0.5)
        still_minimized = next(w for w in windows() if w["id"] == b)["minimized"]
        say(still_minimized, f"(n2) and after that it names no other: {still_minimized}, {seen()}")

        # Two screens: a guess on the second one does not count as our having moved the first.
        fresh()
        second = do("test_screen_add", width=800, height=600)["output"]
        time.sleep(0.5)
        low, high = one_browser(), one_browser()
        b = opened(low, "3355aa", 300)
        n = opened(high, "11cc11", 300)
        do("test_focus", id=n)
        w = next(w for w in windows() if w["id"] == n)
        # (At its right edge, where no other window is over it.)
        do("test_button", x=w["x"] + w["width"] - 10, y=w["y"] + 30, state="press")
        time.sleep(0.2)
        high("move")
        do("test_motion", x=1200, y=300)
        do("test_button", x=1200, y=300, state="release")
        assert hc.wait_for(lambda: next(w for w in windows() if w["id"] == n)["x"] >= 800, 3), windows()
        there = do("test_desktop_add", output=row["output"])["desktop"]
        do("test_desktop_go", desktop=here)
        token = pressed()
        goes(token)
        assert is_front(n), seen()
        do("test_desktop_go", desktop=there)
        low(f"activate {token}")
        time.sleep(0.5)
        say(do("desktops")["rows"][0]["in_sight"] == there,
            f"(n4) the window we guessed is on the second screen, the person turns the first one's desktop: it is not turned back: {seen()}, not {there}; {b}")
        fresh()
        do("test_screen_remove", output=second)
        time.sleep(0.5)

        # Another sandbox than Flatpak's, or a unit's name, is not the app.
        fresh()
        token = pressed()
        goes(token)
        box = hc.Sandbox(rt, f"box-{len(boxes)}", os.path.join(rt, name), engine="org.example.box", app=BROWSER, instance="99")
        boxes.append(box)
        false = probe(dict(bare, WAYLAND_DISPLAY=box.path))
        others.append(false)
        n = opened(false, "33aaaa", 200)
        say(stays(a), f"(n6) a sandbox that is not Flatpak's, with the browser's id, gets nothing: {seen()}, not {[a]}")

        fresh()
        token = pressed()
        goes(token)
        browser = one_browser()
        b = opened(browser, "3355aa", 400)
        assert is_front(b), seen()
        close(browser, b)
        open(os.path.join(entries, BROWSER + ".desktop"), "w").close()
        do("test_units", entries=entries, group=f"{MANAGER}/app.slice/app-{BROWSER}-1.scope")
        named = probe(bare)
        named("globals")
        do("test_units", entries=entries, group=None)
        others.append(named)
        click(a)
        token = pressed()
        goes(token)
        browser = one_browser()
        b = opened(browser, "3355aa", 400)
        assert is_front(b), seen()
        close(browser, b)
        opened(named, "33aaaa", 200)
        say(stays(a), f"(n6) after the browser's window closed, a program in a unit of that name does not take its place: {seen()}, not {[a]}")

        def minimized(i):
            return next(w for w in windows() if w["id"] == i)["minimized"]

        def put_away(p, i):
            do("test_focus", id=i)
            p("minimize")
            assert hc.wait_for(lambda: minimized(i), 3), "not minimized"

        def in_sight():
            return do("desktops")["rows"][0]["in_sight"]

        # A guess that was minimized and is of another desktop: what our choice then shows is noted all the same.
        fresh()
        there = do("test_desktop_add", output=row["output"])["desktop"]
        near, far = one_browser(), one_browser()
        b = opened(near, "3355aa", 400)
        put_away(near, b)
        do("test_desktop_go", desktop=there)
        n = opened(far, "11cc11")
        put_away(far, n)
        do("test_desktop_go", desktop=here)
        token = pressed()
        goes(token)
        assert hc.wait_for(lambda: in_sight() == there and focused() == [n], 3), f"the guess is another: {seen()}, not {n}"
        near(f"activate {token}")
        say(is_front(b) and in_sight() == here,
            f"(a) our guess was minimized and on another desktop: the minimized window that the app names here comes back: {seen()}, not {b}, {here}")

        # The app's first window has the keyboard in another way than by the link's own consent.
        fresh()
        token = pressed()
        goes(token)
        # (No window has the keyboard: a new one takes it by itself.)
        app("minimize")
        film("minimize")
        assert hc.wait_for(lambda: not focused(), 3), focused()
        b = opened(one_browser(), "3355aa", 400)
        assert hc.wait_for(lambda: focused() == [b], 3), seen()
        opened(one_browser(), "11cc11")
        say(stays(b), f"(b) its first window had the keyboard by itself: a later one is not brought forward for that press: {seen()}, not {b}")
        close(app, a)
        close(film, f)
        f = opened(film, "55aa33", 500)
        a = opened(app, "aa3355")

        # Our guess could not be brought: the person's desktop was turned meanwhile. Named, it is tried again.
        fresh()
        there = do("test_desktop_add", output=row["output"])["desktop"]
        browser = one_browser()
        b = opened(browser, "3355aa", 400)
        token = pressed()
        do("test_desktop_go", desktop=there)
        goes(token)
        time.sleep(0.3)
        assert in_sight() == there, seen()
        do("test_desktop_go", desktop=here)
        browser(f"activate {token}")
        say(is_front(b), f"(g) the window we guessed could not be shown, the app names it: it is tried once more: {seen()}, not {b}")

        # The word is for one window, for a while, and gives the app nothing else.
        fresh()
        browser = one_browser()
        b = opened(browser, "3355aa", 400)
        put_away(browser, b)
        n = one_more("11cc11")
        token = pressed()
        goes(token)
        assert is_front(n), seen()
        r = service(f"press-ask {BROWSER}")
        say(not r.startswith("pressed "), f"(p3) the app that came has no press of its own: {r.split()[0]}")
        own = browser("token last")
        assert own.startswith("token "), own
        browser(f"activate {own.split()[1]}")
        say(stays(n) and minimized(b), f"(p3) its own token then brings no window of its: {seen()}, not {n}")
        click(a)
        token = pressed()
        goes(token)
        assert is_front(n), seen()
        time.sleep(3.2)
        browser(f"activate {token}")
        say(stays(n) and minimized(b), f"(p3) the app's word after the press's time names no window: {seen()}, not {n}")
        gone_extras()

        # Only the portal's unit says where a link goes, by what the kernel says of the connection.
        fresh()
        browser = one_browser()
        b = opened(browser, "3355aa", 400)
        click(a)
        engine = f"{MANAGER}/app.slice/rouge-environments-engine@dev.service"
        portal = f"{MANAGER}/session.slice/rouge-portal.service"
        for who, group, sandboxed in (("a program in a development environment", f"{engine}/libpod-1.scope/container", False),
                                      ("one there under a unit named like the portal's", f"{engine}/user@1000.service/session.slice/rouge-portal.service", False),
                                      ("an app in a sandbox whose process is in the portal's unit", portal, True)):
            do("test_units", entries=entries, group=group)
            other = sandbox(FILM) if sandboxed else probe(bare)
            offered = other("globals")
            do("test_units", entries=entries, group=None)
            others.append(other)
            token = pressed()
            r = other(f"press-goes-to {token} {BROWSER}")
            say("rouge_press_manager_v1" not in offered and r.startswith("refused") and stays(a), f"(p2) {who} is not offered it and is refused: {r[:40]}, {seen()}")

        # A lock ends it.
        fresh()
        token = pressed()
        goes(token)
        do("lock")
        time.sleep(0.5)
        do("unlock")
        time.sleep(0.5)
        browser = one_browser()
        b = opened(browser, "3355aa", 400)
        say(focused() != [b], f"(n8) locked and unlocked before the app's window: it does not take the keyboard: {seen()}, not {b}")
    finally:
        do("test_launched_hold", hold=False)
        for p in probes:
            p.close()
        for box in boxes:
            box.close()
        hc.stop(comp, log)
    restored(hc, renderer, target, rt, say)


def restored(hc, renderer, target, rt, say):
    """A window of the app's last session comes back while a link waits for it."""
    name = "wayland-link-back"
    state = os.path.join(rt, "state")
    os.mkdir(state, 0o700)
    entries = os.path.join(rt, "entries")
    env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_PLACES_MS": "100", "STATE_DIRECTORY": state}
    runs, starts = [], []

    def begin():
        comp, ctl, cenv, log = hc.start(renderer, target, rt, name, env)
        probes, boxes = [], []
        starts.append(True)
        runs.append((comp, log, probes, boxes))

        def do(cmd, **args):
            r = hc.ask(ctl, dict(args, cmd=cmd))
            assert r.get("ok"), (cmd, args, r)
            return r

        def sandbox(app):
            box = hc.Sandbox(rt, f"back-{len(starts)}-{len(boxes)}", os.path.join(rt, name), engine="org.flatpak", app=app, instance=str(len(boxes) + 1))
            boxes.append(box)
            p = hc.Probe(target, dict({k: v for k, v in cenv.items() if k != "PROBE_CONTROL"}, WAYLAND_DISPLAY=box.path))
            probes.append(p)
            return p

        return do, sandbox, cenv

    def end():
        comp, log, probes, boxes = runs.pop()
        for p in probes:
            p.close()
        for box in boxes:
            box.close()
        hc.stop(comp, log)

    def shown(do):
        return [w for w in do("windows")["windows"] if w["mapped"]]

    try:
        do, sandbox, _ = begin()
        browser = sandbox(BROWSER)
        session = browser("s get one - 1").split()[-1]
        r = browser("s open b 400 200 3355aa in=one server name=page")
        assert hc.wait_for(lambda: len(shown(do)) == 1 and not do("test_places")["due"], 5), (r, shown(do))
        end()

        for is_turned in (True, False):
            do, sandbox, cenv = begin()
            row = do("desktops")["rows"][0]
            here, there = row["in_sight"], do("test_desktop_add", output=row["output"])["desktop"]
            do("test_units", entries=entries, group=f"{MANAGER}/session.slice/rouge-portal.service")
            service = hc.Probe(target, cenv)
            runs[-1][2].append(service)
            service("globals")
            do("test_units", entries=entries, group=None)
            app = sandbox(APP)
            app("toplevel 300 200 aa3355")
            assert hc.wait_for(lambda: len(shown(do)) == 1, 5)
            a = shown(do)[0]
            do("test_focus", id=a["id"])
            do("test_click", x=a["x"] + 5, y=a["y"] + 5)
            r = service(f"press-ask {APP}")
            assert r.startswith("pressed "), r
            service(f"press-goes-to {r.split()[-1]} {BROWSER}")
            if is_turned:
                do("test_desktop_go", desktop=there)
            browser = sandbox(BROWSER)
            browser(f"s get one {session} 1")
            r = browser("s open b 400 200 3355aa in=one server name=page")
            time.sleep(0.5)
            back = next(w for w in shown(do) if w["id"] != a["id"])
            assert "window-restored" in r, r
            if not is_turned:
                say(back["focused"] and back["in_sight"], f"(c) a window of its last session comes back where the link was pressed: it comes to the front: {back['focused']}")
                end()
                continue
            say(not back["focused"], f"(c) a window of its last session comes back on another desktop than the press's: it does not take the keyboard: {back['focused']}")
            say(back["attention"] and do("desktops")["rows"][0]["in_sight"] == there, f"(c) and it asks for attention, and no desktop is turned: {back['attention']}")
            do("test_desktop_go", desktop=here)
            browser("extra 1 300 200 11cc11")
            new = hc.wait_for(lambda: next((w for w in shown(do) if w["id"] not in (a["id"], back["id"])), None), 5)
            say(bool(new) and bool(hc.wait_for(lambda: next(w for w in shown(do) if w["id"] == new["id"])["focused"], 3)),
                f"(c) and its new window still has the link's press: {[w['id'] for w in shown(do) if w['focused']]}, not {new and new['id']}")
            end()
    finally:
        while runs:
            end()
