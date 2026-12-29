"""A service asks whether the person has just pressed something in an app (rouge_press_v1), as the portal
service does for a web link: once for a press, in that app alone, and the token it is given brings a
browser's window forward (T625)."""
import os
import time

SECONDS = (4, 4)  # pixman and gles on a hosted runner, as the check prints them

APP, OTHER = "org.example.Mail", "org.example.Film"
MANAGER = "/user.slice/user-1000.slice/user@1000.service"
KEY_A, ENTER, SPACE, TAB, CTRL = 30, 28, 57, 15, 29


def step(hc, renderer, target, work):
    say = lambda ok, what: hc.check(ok, f"{renderer}: a press asked about by a service: {what} (T625)")
    rt = os.path.join(work, f"{renderer}-press-asked")
    os.mkdir(rt, 0o700)
    name = "wayland-press-asked"
    comp, ctl, cenv, log = hc.start(renderer, target, rt, name, {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_PRESS_MS": "3000"})
    probes, boxes = [], []

    def do(cmd, **args):
        r = hc.ask(ctl, dict(args, cmd=cmd))
        assert r.get("ok"), (cmd, args, r)
        return r

    def windows():
        return [w for w in do("windows")["windows"] if w["mapped"]]

    def probe(env):
        p = hc.Probe(target, env)
        probes.append(p)
        return p

    def opened(p, rgb, width=300):
        before = {w["id"] for w in windows()}
        r = p(f"toplevel {width} 200 {rgb}")
        new = hc.wait_for(lambda: next((w["id"] for w in windows() if w["id"] not in before), None), 5)
        assert new is not None, r
        return new

    def sandbox(app, engine="org.flatpak"):
        box = hc.Sandbox(rt, f"box-{len(boxes)}", os.path.join(rt, name), engine=engine, app=app, instance=str(len(boxes) + 1))
        boxes.append(box)
        return probe(dict(cenv, WAYLAND_DISPLAY=box.path))

    def focused():
        return [w["id"] for w in windows() if w["focused"]]

    def presses(p):
        return int(p("pointer").split()[3])

    def click(p, i):
        """The person clicks in the window `i` of `p`, at a point where no other window is over it."""
        ws = windows()
        at = next(n for n, w in enumerate(ws) if w["id"] == i)
        w, over = ws[at], ws[at + 1:]
        inside = lambda o, x, y: o["x"] <= x < o["x"] + o["width"] and o["y"] <= y < o["y"] + o["height"]
        points = ((w["x"] + dx, w["y"] + dy) for dx in range(5, w["width"], 10) for dy in range(5, w["height"], 10))
        x, y = next(point for point in points if not any(inside(o, *point) for o in over))
        n = presses(p)
        do("test_click", x=x, y=y)
        assert hc.wait_for(lambda: presses(p) > n, 3), f"the click at {x},{y} did not reach window {i}"

    try:
        browser = probe(cenv)
        b = opened(browser, "3355aa", 500)
        other = probe(cenv)
        r = other(f"press-ask {APP}")
        say(r.startswith("refused"), f"a program outside the portal service's unit is offered nothing to ask with: {r[:60]}")
        # (The compositor takes what connects from here on to be in that unit, until it is told again.)
        unit = lambda group, entries="/usr/share/applications": do("test_units", entries=entries, group=group)
        unit(f"{MANAGER}/session.slice/rouge-portal.service")
        service = probe(cenv)
        service("globals")
        unit(None)
        app, film = sandbox(APP), sandbox(OTHER)
        a = opened(app, "aa3355")
        f = opened(film, "55aa33", 200)
        ask = lambda id=APP: service(f"press-ask {id}")

        r = ask()
        say(r == "not", f"with no press of the person's since the app opened, no: {r}")
        click(app, a)
        r, mine = ask(OTHER), ask()
        say(r == "not" and mine.startswith("pressed "), f"a press in one app is not another's: {r}, and the app's own is told: {mine.split()[0]}")
        r = ask()
        say(r == "not", f"the same press is told once: {r}")
        browser(f"activate {mine.split()[-1]}")
        ok = hc.wait_for(lambda: focused() == [b], 3)
        say(ok, f"and the token it gave brings the browser's window forward: {focused()}, not {[b]}")
        # A program in no sandbox whose unit is named like the app: the press in it is not the app's.
        entries = os.path.join(rt, "entries")
        os.mkdir(entries)
        with open(os.path.join(entries, f"{APP}.desktop"), "w") as f:
            f.write("[Desktop Entry]\nType=Application\n")
        unit(f"{MANAGER}/app.slice/app-{APP}-1.scope", entries)
        named = probe(cenv)
        n = opened(named, "aaaa33", 250)
        unit(None)
        click(named, n)
        r = ask()
        say(r == "not", f"a press in a program in no sandbox, its unit named like the app, is not the app's: {r.split()[0]}")
        named("close")
        foreign = sandbox(APP, "org.example.Sandbox")
        o = opened(foreign, "33aaaa", 250)
        click(foreign, o)
        r = ask()
        say(r == "not", f"nor one in another maker's sandbox with the app's id: {r.split()[0]}")
        foreign("close")
        click(app, a)
        click(browser, b)
        r = ask()
        say(r == "not", f"the person has pressed elsewhere since: {r}")
        r = ask("org.example.Nothing")
        say(r == "not", f"an app with no window: {r}")
        for what, keys, is_press in (("a letter that is typed", (KEY_A,), False), ("a space that is typed", (KEY_A, SPACE), False), ("Enter", (ENTER,), True),
                                     ("Space on a button that Tab went to", (TAB, SPACE), True), ("and once more", (SPACE,), True)):
            if keys != (SPACE,):
                click(app, a)
            for code in keys:
                do("test_key", code=code)
            r = ask().split()[0]
            say(r == ("pressed" if is_press else "not"), f"{what}: {r}")
        click(app, a)
        do("test_key", code=CTRL, state="press")
        do("test_key", code=KEY_A)
        do("test_key", code=CTRL, state="release")
        r = ask().split()[0]
        say(r == "pressed", f"a shortcut: {r}")
        click(app, a)
        time.sleep(3.2)
        r = ask()
        say(r == "not", f"a press that is over: {r}")
        # The browser's window on another desktop: the token brings the person there.
        row = do("desktops")["rows"][0]
        here, there = row["in_sight"], do("test_desktop_add", output=row["output"])["desktop"]
        do("test_desktop_go", desktop=there)
        far = probe(cenv)
        c = opened(far, "aa33aa")
        do("test_desktop_go", desktop=here)
        click(app, a)
        r = ask()
        far(f"activate {r.split()[-1]}")
        ok = hc.wait_for(lambda: focused() == [c] and do("desktops")["rows"][0]["in_sight"] == there, 3)
        say(ok, f"the token brings the person to the desktop the browser's window is on: {focused()}, desktop {do('desktops')['rows'][0]['in_sight']}, not {[c]}, {there}")
        do("test_desktop_go", desktop=here)
        click(app, a)
        app("close")
        hc.wait_for(lambda: a not in [w["id"] for w in windows()], 3)
        r = ask()
        say(r == "not", f"the app's window is gone: {r}")
        a = opened(app, "aa3355")
        click(app, a)
        r = film(f"press-ask {APP}")
        say(r.startswith("refused"), f"an app in a sandbox cannot ask: {r[:60]}")
        do("lock")
        r = ask()
        say(r == "not", f"a locked screen: {r}")
    finally:
        for p in probes:
            p.close()
        for box in boxes:
            box.close()
        hc.stop(comp, log)
