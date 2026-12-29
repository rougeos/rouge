"""A window that jumps from one screen to another belongs to that one at once, whichever of the two draws first
(T2504, render.rs `update_primary_outputs`)."""
import os
import socket
import time

SECONDS = (10, 10)  # pixman and gles on a hosted runner, as the check prints them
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

    def jump(x, y, at):
        """In one step to the other screen, which is idle and draws at once. This one has just drawn, and draws
        last. The button stays pressed: a release would have both draw once more."""
        ask(cmd="test_motion", x=x + 10, y=y)
        ask(cmd="test_motion", x=x + (width if at == 0 else -width), y=y)
        time.sleep(0.3)

    def gone(p):
        p.close()
        ask(cmd="test_button", x=1, y=1, state="release")
        time.sleep(0.4)

    try:
        # (No window can be minimized without a dock.)
        dock(f"layer {DOCK} top {width} 60 222222 anchor=blr exclusive=60 keyboard=none")
        ask(cmd="test_screen_add", width=width, height=height)
        time.sleep(0.3)
        for at in (0, 1):
            p, x, y = held(at)
            made = stats()["made"]
            jump(x, y, at)
            w = windows()[-1]
            p("minimize")
            small = hc.wait_for(lambda: str(w["id"]) in ask(cmd="window_pictures")["window_pictures"]["sizes"], 1)
            say(w["x"] // width == 1 - at and bool(small) and stats()["made"] == made + 1,
                f"from screen {at} to {1 - at}, and minimized: its picture is in the dock: {w['x']}, {bool(small)}, {stats()['made'] - made} made, {stats()['why']}")
            gone(p)

            p, x, y = held(at)
            jump(x, y, at)
            took = float(p("paced 10 4000").split()[-1])
            say(took < 600, f"from screen {at} to {1 - at}: its app has ten frames in {took:.0f} ms")
            gone(p)
    finally:
        for p in probes:
            p.close()
        hc.stop(comp, log)
        listener.close()
