"""The shell's dot for a microphone in use is drawn only over a full-screen window (T110, render.rs)."""
import json
import os
import re
import socket

SECONDS = (4, 4)  # pixman and gles on a hosted runner, as the check prints them
ORANGE, APP, SIDE = (0xFF, 0x88, 0x00), (0x88, 0x55, 0x88), 20


def shells_name():
    """The namespace of the dot as the shell's program really has it: its app's id, from its package, and
    the surface's name, from the component that draws it."""
    kit = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "..", "desktop", "apps")
    with open(os.path.join(kit, "shell", "package.json")) as f:
        app = json.load(f)["kit"]["id"]
    with open(os.path.join(kit, "shell-menubar", "src", "recordingDot.tsx")) as f:
        name = re.search('<ShellSurface name="([^"]+)"', f.read())[1]
    return f"{app}.{name}"


def step(hc, renderer, target, work):
    say = lambda ok, what: hc.check(ok, f"{renderer}: recording_dot: {what} (T110)")
    rt = os.path.join(work, f"{renderer}-recording-dot")
    folder = os.path.join(rt, "shell")
    os.makedirs(folder, 0o700)
    path = os.path.join(rt, "bar.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(path)
    listener.listen(1)
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    with open(os.path.join(folder, "bar.shell"), "w") as f:
        f.write(f"command = {probe} --connect {path}\n")
    comp, ctl, cenv, log = hc.start(renderer, target, rt, f"wayland-recording-dot-{renderer}", {}, ("--shell-folders", folder))
    W, _ = hc.SIZE
    probes = []

    def corner():
        rows = hc.png_rgba(hc.told_to(ctl, {"cmd": "picture"})["png"])[2]
        return hc.pixel(rows, W - SIDE // 2, SIDE // 2)

    def shows(what, is_dot):
        hc.wait_for(lambda: hc.close(corner(), ORANGE) == is_dot, 3)
        got = corner()
        say(hc.close(got, ORANGE) == is_dot, f"{what}: the dot is {'drawn' if is_dot else 'not drawn'}: {got}")

    try:
        bar = hc.ShellProbe(listener)
        probes.append(bar)
        bar(f"layer {shells_name()} overlay {SIDE} {SIDE} ff8800 anchor=tr exclusive=-1 keyboard=none")
        app = hc.Probe(target, cenv)
        probes.append(app)
        app("toplevel 300 200 885588")
        app("frame 500")
        shows("with a window that does not fill the screen", False)
        app("fullscreen on")
        app("frame 500")
        # The window is over the screen, so that the dot is seen over it and not over the background.
        hc.wait_for(lambda: hc.close(hc.pixel(hc.png_rgba(hc.told_to(ctl, {"cmd": "picture"})["png"])[2], W // 2, 5), APP), 3)
        shows("over a full-screen window", True)
        app("fullscreen off")
        app("frame 500")
        shows("after the full screen", False)
    finally:
        for p in probes:
            p.close()
        hc.stop(comp, log)
        listener.close()
