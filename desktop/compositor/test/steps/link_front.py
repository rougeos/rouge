"""The app that a web link goes to comes to the front, though the token the portal got for the press never
reaches its window (T2879): an X11 browser, whose bridge reads none, and a running one that drops it. The
portal says which app it is (rouge_press_v1, goes_to). The browser here shows no token, as those do; with
the real bridge it is `test/x11/link.py`."""
import os
import time

SECONDS = (6, 6)  # pixman and gles on a hosted runner, as the check prints them

APP, BROWSER, FILM = "org.example.Mail", "org.example.Browser", "org.example.Film"
MANAGER = "/user.slice/user-1000.slice/user@1000.service"


def step(hc, renderer, target, work):
    say = lambda ok, what: hc.check(ok, f"{renderer}: the app a link goes to: {what} (T2879)")
    rt = os.path.join(work, f"{renderer}-link-front")
    os.mkdir(rt, 0o700)
    name = "wayland-link-front"
    comp, ctl, cenv, log = hc.start(renderer, target, rt, name, {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_PRESS_MS": "3000"})
    probes, boxes = [], []
    # A window of these opens as one that nobody asked for.
    bare = {k: v for k, v in cenv.items() if k != "PROBE_CONTROL"}

    def do(cmd, **args):
        r = hc.ask(ctl, dict(args, cmd=cmd))
        assert r.get("ok"), (cmd, args, r)
        return r

    def windows():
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
        ws = windows()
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
    finally:
        for p in probes:
            p.close()
        for box in boxes:
            box.close()
        hc.stop(comp, log)
