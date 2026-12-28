"""T2389: a popup that follows a bar's menu. A bar never takes the keyboard, so with its menu closed its
app has neither the keyboard nor the pointer. What the person chose in that menu may ask them something
all the same (a network's password): one popup out of the same bar is given its grab, for the press or the
key that chose, right after the menu. Refused: a second one for that press, one that comes late, one after
a press or a key that went elsewhere or a menu that a press outside closed, one of an app's window, and
one past a surface that holds the keyboard. Asking spends the press, also when it is refused."""
import os
import socket
import time

SECONDS = (18, 18)  # pixman and gles on a hosted runner

RETURN, LETTER = 28, 30
W, H = 100, 60


def step(hc, renderer, target, work):
    rt = os.path.join(work, f"{renderer}-menu-followed")
    folder = os.path.join(rt, "shell.d")
    os.makedirs(folder, 0o700)
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    listeners = []
    for i, name in enumerate(("bar", "holder")):
        path = os.path.join(rt, f"{name}.sock")
        listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        listener.bind(path)
        listener.listen(4)
        listeners.append(listener)
        with open(os.path.join(folder, f"{name}.shell"), "w") as f:
            f.write(f"command = {probe} --connect {path}\norder = {10 + i}\n")
    comp, ctl, cenv, log = hc.start(renderer, target, rt, "menu-followed", {
        "ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_LOG": "warn,rouge_compositor=info,rouge_compositor::popup_grab=debug"}, ("--shell-folders", folder))
    probes, pieces = [], []
    menu_x = hc.SIZE[0] - 160
    in_menu, desk = (menu_x + 20, 28 + 20), (hc.SIZE[0] - 10, hc.SIZE[1] - 10)
    say = lambda ok, what: hc.check(ok, f"{renderer}: {what} (T2389)")  # noqa: E731
    stack = lambda: [w for w in hc.ask(ctl, {"cmd": "windows"})["windows"] if w["mapped"]]  # noqa: E731
    focused = lambda: [w["id"] for w in stack() if w["focused"]]  # noqa: E731
    free = lambda: hc.ask(ctl, {"cmd": "info"})["grabs"] == {"pointer": False, "keyboard": False}  # noqa: E731

    def button(at, *states):
        for state in states or ("press", "release"):
            hc.told_to(ctl, {"cmd": "test_button", "x": at[0], "y": at[1], "state": state})

    def key(code):
        hc.told_to(ctl, {"cmd": "test_key", "code": code})

    def opened(*states):
        """The bar's menu, opened by a press on the bar. The serial of that press, or None."""
        button((menu_x + 10, 10), *states)
        serial = bar("serial").split()[1]
        return serial if bar(f"popup-of bar {menu_x} {W} {H} 22aa22 grab last") == "ok done 0" else None

    def chosen(by, closed):
        """Something chosen in the menu: by a press in it, by the release of the press that opened it, or
        by a key with the pointer on the desktop. The menu is then "destroyed" by its app, or "finished"
        and still drawn. The serial that opened it."""
        serial = opened(*(("press",) if by == "release" else ()))
        if by == "press":
            button(in_menu)
        elif by == "release":
            button(in_menu, "release")
        else:
            hc.told_to(ctl, {"cmd": "test_motion", "x": desk[0], "y": desk[1]})
            key(RETURN)
        bar("serial")
        bar("popup-destroy" if closed == "destroyed" else "popup-finish")
        return serial

    def asked(serial="last"):
        return bar(f"popup-of bar {menu_x - 60} {W} {H} 2222aa grab {serial}")

    def refused(what, r):
        """The popup was told to go, and the window has the keyboard: a letter arrives there."""
        window("keys-on")
        key(LETTER)
        kf, k = bar("kfocus"), window("keys-on")
        bar("popup-destroy")
        say(r == "ok done 1" and kf == "kfocus none" and k == "keys-on main" and free(), f"refused: {what}: {r}, the bar {kf}, a letter to the window: {k}")

    try:
        for listener in listeners:
            pieces.append(hc.ShellProbe(listener))
        bar, holder = pieces
        r = bar("layer bar top 0 28 222222 anchor=tlr exclusive=28 keyboard=none")
        window = hc.Probe(target, cenv)
        probes.append(window)
        window("toplevel 300 200 3355aa")
        window("frame 300")
        w = stack()[0]
        on_window = (w["x"] + 10, w["y"] + 10)
        # The pointer is not on the bar's app where the row was, so that only the rule can give the grab.
        clear = w["y"] >= 28 and not (w["x"] <= in_menu[0] < w["x"] + w["width"] and w["y"] <= in_menu[1] < w["y"] + w["height"]) \
            and not (w["x"] <= desk[0] < w["x"] + w["width"] and w["y"] <= desk[1] < w["y"] + w["height"])
        say(r.startswith("configured") and focused() == [w["id"]] and clear, f"a bar, a window with the keyboard, and the places pressed clear of it (set-up: {r}, {w})")
        if not clear:
            return

        for by, closed in (("press", "destroyed"), ("press", "finished"), ("release", "destroyed"), ("key", "destroyed"), ("key", "finished")):
            serial = chosen(by, closed)
            back = window("kfocus")
            # With the serial of the press that opened the menu, as our renderer names it.
            r = asked(serial)
            bar("keys-on")
            key(LETTER)
            kf, k, active = bar("kfocus"), bar("keys-on"), focused()
            bar("popup-destroy")
            window("keys-on")
            key(LETTER)
            after = window("keys-on")
            say(serial and back == "kfocus main" and r == "ok done 0" and kf == "kfocus popup" and k == "keys-on popup" and after == "keys-on main" and free(),
                f"chosen by a {by}, the menu {closed}: a popup of the bar follows it with the keyboard: {r}, {kf}, a letter: {k}, "
                f"the window active {active}; before it the window {back}, and after it a letter: {after}")

        chosen("press", "destroyed")
        first = asked()
        bar("popup-destroy")
        refused(f"a second popup for one press (the first: {first})", asked() if first == "ok done 0" else "no first")

        chosen("press", "destroyed")
        began = time.monotonic()
        first = asked("0")
        waited = time.monotonic() - began
        refused(f"a second popup, {waited:.2f} s after the menu, where the first was refused (it named no press: {first})", asked() if first == "ok done 1" and waited < 0.8 else "no first")

        chosen("press", "destroyed")
        time.sleep(1.2)
        refused("one that comes 1.2 s after the menu", asked())

        for what, other in (("a press on the window", lambda: button(on_window)), ("a key typed in the window", lambda: key(LETTER)), ("a press on the desktop's bare ground", lambda: button(desk))):
            chosen("press", "destroyed")
            other()
            r = asked()
            if focused() != [w["id"]]:
                button(on_window)
            refused(f"one after {what}", r)

        opened()
        button(in_menu)
        button(desk)
        refused("one after a menu that a press outside closed", asked())

        # Another piece's surface holds the keyboard, as the system's question does. The bar's menu opens
        # over it, for the press on the bar, and the keyboard is that surface's again after it.
        holder("layer holder overlay 100 100 00ff00 keyboard=exclusive")
        serial = chosen("press", "destroyed")
        r, kf = asked(), holder("kfocus")
        say(serial and r == "ok done 1" and kf == "kfocus other", f"refused: one past a surface that holds the keyboard (the menu opened: {bool(serial)}): {r}, that surface {kf}")
        bar("popup-destroy")
        holder("layer-destroy holder")

        # An app's window: its menu reaches out of it, over the bare desktop, and the press is there. The
        # keyboard then goes to another window by itself.
        other = hc.Probe(target, cenv)
        probes.append(other)
        other("toplevel 60 60 aa5533")
        other("frame 300")
        o = next(v for v in stack() if v["id"] != w["id"])
        button(on_window)
        mine = focused()
        # The popup stands about the point 10 in and 10 down, moved by what is given.
        r = window(f"popup-at 0 {w['height'] + 20} 60 60 ff0000 grab last")
        at = (w["x"] + 10, w["y"] + 10 + w["height"] + 20)
        button(at)
        window("serial")
        began = time.monotonic()
        window("popup-destroy")
        hc.told_to(ctl, {"cmd": "test_focus", "id": o["id"]})
        waited = time.monotonic() - began
        r2 = window("popup 40 40 ff0000 grab last")
        apart = not any(v["x"] <= at[0] < v["x"] + v["width"] and v["y"] <= at[1] < v["y"] + v["height"] for v in (w, o))
        say(mine == [w["id"]] and r == "ok done 0" and apart and waited < 0.8 and r2 == "ok done 1" and focused() == [o["id"]],
            f"refused: an app's window without the keyboard, {waited:.2f} s after its own menu: {r}, then {r2}, focused {focused()}, the press clear of both windows: {apart}")
    finally:
        for p in (*probes, *pieces):
            p.close()
        hc.stop(comp, log)
        for listener in listeners:
            listener.close()
