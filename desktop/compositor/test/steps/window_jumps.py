"""A window that jumps from one screen to another belongs to that one at once, whichever of the two draws first
(T2504, render.rs `update_primary_outputs`)."""
import json
import os
import socket
import threading
import time

SECONDS = (12, 13)  # pixman and gles on a hosted runner, as the check prints them
DOCK = "org.rouge.Shell.dock"


def step(hc, renderer, target, work):
    say = lambda ok, what: hc.check(ok, f"{renderer}: a window that jumps: {what} (T2504)")
    rt = os.path.join(work, f"{renderer}-window-jumps")
    folder, file = os.path.join(rt, "shell.d"), os.path.join(rt, "dock.sock")
    os.makedirs(folder, 0o700)
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(file)
    listener.listen(4)
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    with open(os.path.join(folder, "dock.shell"), "w") as f:
        f.write(f"command = {probe} --connect {file}\norder = 10\nfeed = yes\ndock = {DOCK}\n")
    comp, ctl, cenv, log = hc.start(renderer, target, rt, "window-jumps", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"}, ("--shell-folders", folder), corners=False)
    dock = hc.ShellProbe(listener)
    ask, probes, (width, height) = lambda **r: hc.told_to(ctl, r), [], hc.SIZE  # noqa: E731
    windows = lambda: ask(cmd="windows")["windows"]  # noqa: E731
    stats = lambda: ask(cmd="leaving")["leaving"]["window_stats"]  # noqa: E731

    def held(at):
        """A window on a screen, 0 or 1, held by the pointer, and seen there in a frame."""
        p = hc.Probe(target, cenv)
        probes.append(p)
        p("toplevel 300 200 3355aa app=org.example.App")
        p("frame 500")
        time.sleep(0.4)
        w = windows()[-1]
        x, y = w["x"] + 20, w["y"] + 20
        ask(cmd="test_motion", x=x, y=y)
        ask(cmd="test_button", x=x, y=y, state="press")
        p("move")
        # (In steps, as a hand does it.)
        x += (at - w["x"] // width) * width
        for _ in range(3):
            x += 10
            ask(cmd="test_motion", x=x, y=y)
            time.sleep(0.15)
        w = windows()[-1]
        assert w["x"] // width == at, f"it is not on screen {at}: {w['x']}"
        return p, x, y

    try:
        # (No window can be minimized without a dock.)
        dock(f"layer {DOCK} top {width} 60 222222 anchor=blr exclusive=60 keyboard=none")
        ask(cmd="test_screen_add", width=width, height=height)
        time.sleep(0.3)
        # Each way, for the order in which the two draw.
        for at in (0, 1, 0, 1):
            p, x, y = held(at)
            x += width if at == 0 else -width
            ask(cmd="test_motion", x=x, y=y)
            ask(cmd="test_button", x=x, y=y, state="release")
            time.sleep(0.3)
            w, made = windows()[-1], stats()["made"]
            p("minimize")
            small = hc.wait_for(lambda: str(w["id"]) in ask(cmd="window_pictures")["window_pictures"]["sizes"], 1)
            say(w["x"] // width == 1 - at and bool(small) and stats()["made"] == made + 1,
                f"from screen {at} to {1 - at} in one step, and minimized: its picture is in the dock: {w['x']}, {bool(small)}, {stats()['made'] - made} made, {stats()['why']}")
            time.sleep(0.4)
            p("drop-main")

        # Its app draws at the screen's pace all along.
        p, x, y = held(0)
        told = []
        film = threading.Thread(target=lambda: told.extend(json.loads(p("pace 2400 0"))["told"]))
        film.start()
        for n in range(8):
            time.sleep(0.25)
            x += width if n % 2 == 0 else -width
            ask(cmd="test_motion", x=x, y=y)
        film.join()
        ask(cmd="test_button", x=x, y=y, state="release")
        longest = max(b - a for a, b in zip(told, told[1:]))
        say(len(told) > 40 and longest < 400, f"an app that draws all along while it jumps eight times waits {longest:.0f} ms for a frame at most, {len(told)} frames")
    finally:
        for p in probes:
            p.close()
        hc.stop(comp, log)
        listener.close()
