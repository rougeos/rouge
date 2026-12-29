"""The dock's key, Control-F3 (T2613, dock_keys.rs): the dock, which never takes the keyboard by itself, is given
it and then the key, is told so on its feed, keeps it through a popup of its own, and gives it back at the key,
at Escape, at a press elsewhere and at its word. No window is sent the key; behind the lock it is any key. Also
with a screen reader that takes every key (reader.rs).

Each of these was seen red with the fault put in: the key also sent to the window; the keyboard not given back
at Escape, at the key again, at a press; the dock not given it again after its popup; the reader taking the key."""

import importlib.util
import json
import os
import socket
import subprocess
import time

SECONDS = (30, 0)

DOCK = "org.rouge.Shell.dock"
WIDTH, HEIGHT, OVER = 400, 56, 8
COLOR = (0x22, 0x22, 0x22)
CTRL, SHIFT, META, ESC, A, F3, SCALE, Q = 29, 42, 125, 1, 30, 61, 120, 16


def step(hc, renderer, target, work):
    if renderer == "gles":  # nothing of it is drawn
        return
    say = lambda ok, what: hc.check(bool(ok), f"{renderer}: dock_key: {what} (T2613)")
    rt = os.path.join(work, f"{renderer}-dock-key")
    folder = os.path.join(rt, "shell.d")
    os.makedirs(folder, 0o700)
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(os.path.join(rt, "dock.sock"))
    listener.listen(4)
    with open(os.path.join(folder, "dock.shell"), "w") as f:
        f.write(f"command = {probe} --connect {rt}/dock.sock\norder = 10\nreserves = yes\nzones = {DOCK}\nfeed = yes\ndock = {DOCK}\n")

    # A screen reader that takes every key, over a session bus of the check's (steps/screen_reader.py).
    spec = importlib.util.spec_from_file_location("screen_reader", os.path.join(os.path.dirname(__file__), "screen_reader.py"))
    reader = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(reader)
    bus = reader.bus_with(hc)(os.path.join(rt, "bus"))
    sleeper = subprocess.Popen(["sleep", "600"])
    bus.pids, bus.main = {reader.READER: sleeper.pid}, sleeper.pid
    with open(os.path.join(rt, "reader.pid"), "w") as f:
        f.write(str(sleeper.pid))
    env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "DBUS_SESSION_BUS_ADDRESS": f"unix:path={rt}/bus",
           "ROUGE_COMPOSITOR_TEST_READER_PID": os.path.join(rt, "reader.pid"),
           # A service that checks passwords, without which the screen is not locked.
           "ROUGE_COMPOSITOR_TEST_CHECK": os.path.join(rt, "accounts")}
    hc.Accounts(env["ROUGE_COMPOSITOR_TEST_CHECK"], "right")

    comp = app = dock = None
    try:
        comp, ctl, cenv, log = hc.start(renderer, target, rt, "wayland-dock-key", env, ("--shell-folders", folder))
        W, H = hc.SIZE
        MID, EDGE, REST = W // 2, H - 1, H - OVER - HEIGHT
        ask = lambda **req: hc.told_to(ctl, req)
        dock = hc.ShellProbe(listener)

        def key(code, state=None):
            ask(cmd="test_key", code=code, **({"state": state} if state else {}))

        def chord(code=F3, held=CTRL):
            key(held, "press")
            key(code)
            key(held, "release")

        def shows(zone):
            return dock(f"layer {DOCK} top {WIDTH} {HEIGHT} 222222 anchor=b margin=0,0,{OVER},0 exclusive={zone} keyboard=none")

        def told():
            """What the dock was last told of its keyboard."""
            lines = [json.loads(l) for l in json.loads(dock("feed"))["lines"]]
            states = [l for l in lines if "focus" in l]
            return states[-1].get("dockKeys") if states else None

        def tells(want):
            return hc.wait_for(lambda: told() == want, 3)

        focused = lambda: [w["id"] for w in ask(cmd="windows")["windows"] if w["focused"]]
        count = lambda p: int(p("keys").split()[1])

        def top():
            column = hc.png_rgba(ask(cmd="picture", rect=[MID - WIDTH // 2 + 20, REST - 4, 4, H - REST + 4])["png"])[2]
            return next((REST - 4 + y for y in range(H - REST + 4) if hc.close(hc.pixel(column, 1, y), COLOR)), None)

        def click(x, y):
            for state in ("press", "release"):
                ask(cmd="test_button", x=x, y=y, state=state)

        shows(88)
        app = hc.Probe(target, cenv)
        app("toplevel 300 200 3355aa app=one")
        hc.wait_for(lambda: focused())
        had = focused()

        def is_in(before):
            """The keyboard came to the dock with the key: no window has it, the dock has the key alone."""
            return focused() == [] and count(dock) == before[0] + 1 and count(app) == before[1] + 1  # (Control went down in the window.)

        def is_out():
            """The window that had it has it again, and what is typed goes there."""
            if not hc.wait_for(lambda: focused() == had, 3):
                return False
            before = count(dock), count(app)
            key(A)
            return (count(dock), count(app)) == (before[0], before[1] + 1)

        def bring():
            before = count(dock), count(app)
            chord()
            return is_in(before)

        came = bring()
        say(came and tells(1), f"Control-F3 gives the dock the keyboard and then the key, which the window is not sent, and the dock is told: {came}, {told()}")
        before = count(app)
        key(A)
        say(count(app) == before, "what is typed then is not the window's")
        before = count(dock), count(app)
        chord()
        # (The dock has Control, which went down with the keyboard on it.)
        say(is_out() and tells(None) and count(app) == before[1] + 1, f"the key again gives the window the keyboard back, and nobody is sent that key: {count(dock) - before[0]}, {told()}")

        came = bring()
        before = count(app)
        key(ESC)
        left = is_out()
        say(came and left and count(app) == before + 1 and tells(None), f"Escape gives it back and is not the window's: {came}, {left}")

        # A press on a piece that takes no keyboard (a bar), on the window, and on the desktop, which takes the
        # keyboard from the windows as it always does (T560).
        dock("layer bar top 0 28 444444 anchor=tlr keyboard=none")
        win = ask(cmd="windows")["windows"][0]
        left = []
        for at in ((MID, 14), (win["x"] + win["width"] // 2, win["y"] + win["height"] // 2)):
            came = bring()
            click(*at)
            left.append(came and is_out() and tells(None))
        dock("layer-destroy bar")
        came = bring()
        click(20, H // 2)
        on_desktop = tells(None) and focused() == []
        click(win["x"] + win["width"] // 2, win["y"] + win["height"] // 2)
        say(left == [True, True] and came and on_desktop and is_out(),
            f"a press on a bar or on the window gives it back, and one on the desktop leaves the dock as it takes the keyboard from the windows: {left}, {came}, {on_desktop}")

        came = bring()
        assert dock("feed-write " + b'{"dock":"leave"}\n'.hex()) == "wrote"
        say(came and is_out(), "the dock's word gives it back")

        # A menu or a folder of the dock's, opened with a key in it.
        came = bring()
        key(Q)
        opened = dock(f"popup-of {DOCK} 4 100 100 cc2222 grab last")
        before = count(dock), count(app)
        key(A)
        in_popup = (count(dock) - before[0], count(app) - before[1])
        kept = told()
        dock("popup-destroy")
        before = count(dock), count(app)
        key(A)
        back = (focused(), count(dock) - before[0], count(app) - before[1])
        say(came and opened == "ok done 0" and in_popup == (1, 0) and kept is not None and back == ([], 1, 0),
            f"a popup of the dock's takes its grab with a key, and as it closes the dock has the keyboard again: {opened}, {in_popup}, told {kept}, {back}")
        key(ESC)
        is_out()
        came = bring()
        key(Q)
        opened = dock(f"popup-of {DOCK} 4 100 100 cc2222 grab last")
        chord()
        say(came and opened == "ok done 0" and is_out() and dock("popup-done").startswith("done 1"), f"the key again with a popup open closes it and gives the window the keyboard: {opened}, {dock('popup-done')}")
        dock("popup-destroy")

        # The key that a Mac's keyboard sends without Fn.
        before = count(dock), count(app)
        chord(SCALE)
        say(is_in(before), "Control with the key that F3 is without Fn does the same")
        key(ESC)
        is_out()

        # Other keys are the window's.
        before = count(dock), count(app)
        key(F3)
        key(CTRL, "press"), key(SHIFT, "press"), key(F3), key(SHIFT, "release"), key(CTRL, "release")
        say((count(dock) - before[0], count(app) - before[1]) == (0, 4) and focused() == had, f"F3 alone and Control-Shift-F3 are the window's: {count(app) - before[1]}")

        # Over a full-screen window the dock is not seen: the key is nobody's.
        app("fullscreen on")
        app("frame 500")
        hc.wait_for(lambda: any(w.get("mode") == "fullscreen" for w in ask(cmd="windows")["windows"]), 3)
        before = count(dock), count(app)
        chord()
        say(focused() == had and count(dock) == before[0] and count(app) == before[1] + 1,
            f"over a full-screen window the key is nobody's: the window got {count(app) - before[1]} (Control alone), the dock {count(dock) - before[0]}")
        app("fullscreen off")
        app("frame 500")

        # A dock that hides comes, and stays while it has the keyboard.
        dock(f"layer-destroy {DOCK}")
        shows(0)
        ask(cmd="test_motion", x=MID, y=100)
        gone = hc.wait_for(lambda: top() is None, 6)
        chord()
        comes = hc.wait_for(lambda: top() == REST, 3)
        time.sleep(1.2)
        stays = top()
        key(ESC)
        goes = hc.wait_for(lambda: top() is None, 3)
        say(gone and comes and stays == REST and goes, f"a dock that hides comes with the key, stays, and goes after Escape: {gone}, {comes}, {stays}, {goes}")
        dock(f"layer-destroy {DOCK}")
        shows(88)

        # Behind the lock.
        before = count(dock), count(app)
        dock("kevents")
        ask(cmd="lock")
        chord()
        locked = hc.stage_is(ctl, "locked")
        chord()
        had_then = focused(), dock("kevents")
        ask(cmd="unlock")
        opened = hc.stage_is(ctl, "open")
        say(locked and opened and had_then == ([], "kevents -") and (count(dock), count(app)) == before and is_out(),
            f"on the locked screen the key goes to nobody and gives nobody the keyboard: {locked}, {had_then}")

        # With a screen reader that takes every key.
        error = bus.call(reader.READER, "GrabKeyboard")
        ask(cmd="windows")
        before = count(app)
        key(A)
        taken = count(app) == before
        came = bring()
        told_then = told()
        chord()
        left = hc.wait_for(lambda: focused() == had, 3)
        say(error is None and taken and came and told_then is not None and left, f"with a reader that takes every key the dock's key still works: {error}, {taken}, {came}, {told_then}, {left}")
    finally:
        for p in (app, dock):
            if p:
                p.close()
        listener.close()
        sleeper.kill()
        if comp:
            hc.stop(comp, log)
