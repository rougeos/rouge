"""Where the front window's menus are, for the one piece that asks (T741, app_menus.rs)."""
import json
import os
import socket
import time

SECONDS = (3, 3)  # pixman and gles on a hosted runner

BAR = "org.rouge.Shell.menu-bar"
KDE = "org_kde_kwin_appmenu_manager"


def step(hc, renderer, target, work):
    rt = os.path.join(work, f"{renderer}-app-menus")
    folder = os.path.join(rt, "shell.d")
    os.makedirs(folder, 0o700)
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    listeners = {}
    for order, name in ((10, "bar"), (20, "late")):  # (Both ask, and one piece has it.)
        path = os.path.join(rt, name + ".sock")
        listeners[name] = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        listeners[name].bind(path)
        listeners[name].listen(4)
        with open(os.path.join(folder, name + ".shell"), "w") as f:
            f.write(f"command = {probe} --connect {path}\norder = {order}\nfeed = yes\napp_menus = yes\n")
    name = f"wayland-app-menus-{renderer}"
    comp, ctl, cenv, log = hc.start(renderer, target, rt, name, {"ROUGE_COMPOSITOR_TEST_INPUT": "1"}, ("--shell-folders", folder))
    probes, box, bar, late = [], None, None, None
    say = lambda ok, what: hc.check(ok, f"{renderer}: {what} (T741)")

    def lines(piece):
        return [v for v in map(json.loads, json.loads(piece("feed"))["lines"]) if "focus" in v]

    def focus():
        return lines(bar)[-1]["focus"] or {}

    def menus():
        m = focus().get("menus")
        return m and (m["service"], m["path"])

    def becomes(want):
        return hc.wait_for(lambda: menus() == want, 3)

    def press_window(but):
        """A press at the edge of the window that is not so wide."""
        w = next(w for w in hc.ask(ctl, {"cmd": "windows"})["windows"] if w["width"] != but)
        for s in ("press", "release"):
            hc.told_to(ctl, {"cmd": "test_button", "x": w["x"] + 5, "y": w["y"] + w["height"] - 5, "state": s})

    def window(more="", env=cenv):
        p = hc.Probe(target, env)
        probes.append(p)
        p(f"toplevel 300 200 3355aa {more}")
        return p

    try:
        bar, late = hc.ShellProbe(listeners["bar"]), hc.ShellProbe(listeners["late"])
        bar(f"layer {BAR} top 0 28 222222 anchor=tlr exclusive=28 keyboard=none")
        late("layer org.rouge.Shell.other bottom 10 10 222222 keyboard=none")

        a = window("menus=:1.7,/MenuBar/1")
        say(becomes((":1.7", "/MenuBar/1")), f"an address given before the surface is a window is the window's: {focus()}")
        say(focus().get("client") == {"process": a.p.pid}, f"and the piece is told whose window it is, {a.p.pid}: {focus().get('client')}")
        # The bar's key opens the app's menu over a full screen window (T1639).
        a("fullscreen on")
        say(hc.wait_for(lambda: focus().get("isFullScreen") is True, 3), f"a window over its whole screen is said to be: {focus()} (T1639)")
        a("fullscreen off")
        say(hc.wait_for(lambda: "isFullScreen" not in focus(), 3), f"and no longer as it leaves it: {focus()} (T1639)")

        # As Qt does while its window opens: another object, and the first goes.
        a("app-menus give :1.7 /MenuBar/2")
        say(becomes((":1.7", "/MenuBar/2")), f"the address given last counts: {menus()}")
        a("app-menus drop 0")
        time.sleep(0.2)
        say(menus() == (":1.7", "/MenuBar/2"), f"the object of an address that no longer counts goes, and nothing changes: {menus()}")
        a("app-menus set 0 org.example.App /a/b")
        say(becomes(("org.example.App", "/a/b")), f"an object says another address: {menus()}")
        a("app-menus set 0 org.example.App no-path")
        say(becomes(None), f"what is no address is none: {menus()}")
        a("app-menus set 0 :1.7 /MenuBar/3")
        say(becomes((":1.7", "/MenuBar/3")), f"and a good one after it counts: {menus()}")
        a("app-menus give :1.7 no-path")
        say(becomes(None), f"what is no address, from another object, is none too: {menus()}")
        a("app-menus drop 1")
        a("app-menus set 0 :1.7 /MenuBar/3")
        say(becomes((":1.7", "/MenuBar/3")), f"until a good one: {menus()}")
        # An app that says another address without end: the piece hears of some 60 a second, and of the last.
        n, start = len(lines(bar)), time.monotonic()
        a("app-menus flood 0 20000")
        is_last = becomes((":1.7", "/flood/20000"))
        took, n = time.monotonic() - start, len(lines(bar)) - n
        say(is_last and 0 < n <= 65 * took + 3, f"20000 addresses in {took:.2f} s are {n} lines, the last among them: {menus()}")
        a("app-menus drop 0")
        say(becomes(None) and "client" in focus(), f"the object goes, and its address with it; whose window it is is still said: {focus()}")

        # A window behind.
        b = window()
        say(hc.wait_for(lambda: focus().get("client") == {"process": b.p.pid}, 3) and menus() is None, f"a window with no menus is in front: {focus()}")
        n = len(lines(bar))
        a("app-menus give :1.7 /behind")
        time.sleep(0.3)
        say(len(lines(bar)) == n, f"nothing is said of a window behind: {lines(bar)[n:]}")
        b.close()
        say(becomes((":1.7", "/behind")), f"it comes forward, and its menus are known: {menus()}")
        say(focus().get("isOnly") is True, f"it is its program's only window: {focus()}")
        a("extra 1 150 80 33aa55 child")
        ok = hc.wait_for(lambda: focus().get("isOnly") is False, 3)
        press_window(150)
        say(ok and hc.wait_for(lambda: focus().get("isOnly") is True and menus() == (":1.7", "/behind"), 3),
            f"a dialog in front is not that, and the window under it still is: {focus()}")
        a("extra 1 200 100 aa3355")
        a("app-menus give :1.7 /second extra")
        say(becomes((":1.7", "/second")), f"each window of an app has its own: {menus()}")
        say(focus().get("isOnly") is False, f"and none of the two is the only one: {focus()}")

        # An app in a sandbox is not offered the interface. Whose window it is comes from its sandbox.
        box = hc.Sandbox(rt, "app.sock", os.path.join(rt, name), app="org.example.Boxed", instance="77")
        c = window("app=org.example.App", dict(cenv, WAYLAND_DISPLAY=box.path))
        ok = hc.wait_for(lambda: (focus().get("client") or {}).get("sandbox"), 3)
        said = focus().get("client", {}).get("sandbox") or {}
        say(ok and (said.get("app"), said.get("instance")) == ("org.example.Boxed", "77") and "process" not in focus()["client"] and menus() is None,
            f"an app in a sandbox is told of as its sandbox has it: {focus()}")
        d = window("app=org.example.App", dict(cenv, WAYLAND_DISPLAY=box.path))
        ok = hc.wait_for(lambda: focus().get("isOnly") is False, 3)
        said = focus().get("client", {}).get("sandbox") or {}
        d.close()
        say(ok and said.get("instance") == "77" and hc.wait_for(lambda: focus().get("isOnly") is True, 3),
            f"a window of another process in that sandbox is one more of its windows: {said}, then {focus()}")
        offered = [KDE in p("globals").split() for p in (a, c)]
        say(offered == [True, False], f"a program of the person's is offered the interface, an app in a sandbox is not: {offered}")
        c.close()
        a.close()
        say(hc.wait_for(lambda: lines(bar)[-1]["focus"] is None, 3) and hc.ask(ctl, {"cmd": "windows"})["windows"] == [], f"the apps go, and nothing is left: {lines(bar)[-1]}")

        told = [v["focus"] for v in lines(late) if v["focus"]]
        say(told and not any("menus" in f or "client" in f for f in told), f"a second piece that asks is told of no menus: {told[-1:]}, of {len(told)} lines")
        with open(log.name) as f:
            said = f.read()
        say("`app_menus = yes` refused" in said, "and the log says so")
        say("/MenuBar" not in said and "/behind" not in said, "no address is in the log")
    finally:
        for p in probes:
            p.close()
        if box:
            box.close()
        for l in listeners.values():
            l.close()
        hc.stop(comp, log)
