#!/usr/bin/env python3
"""The app that a link goes to comes to the front, with the real X11 bridge (T2879): the app with the press
and the browser are each an X11 program with a bridge of its own, reached through that app's security
context, as on the image. The portal's part is played by a probe that is taken to be its service.

    link.py --compositor BINARY --satellite BINARY     the person's press leads to the browser
    ... --without      the portal does not say where the link goes: the lines of that must fail, and the run
                       passes only if each one does. The browser still has the portal's token in its
                       environment, which the bridge of the image cannot read.

The bridge runs in PID numbers of its own (the unit's PrivatePIDs=) where the machine lets it (`unshare`);
where it does not, the browser forbids that its environment be read, which comes to the same for the bridge.
"""
import argparse
import ctypes
import importlib.util
import os
import select
import struct
import subprocess
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from apart import Desk  # noqa: E402
from client import App  # noqa: E402

APP, BROWSER, FILM = "org.example.Mail", "org.example.Browser", "org.example.Film"
MANAGER = "/user.slice/user-1000.slice/user@1000.service"
NAMESPACE = ["unshare", "--user", "--map-current-user", "--pid", "--fork", "--mount-proc", "--kill-child"]


def browser(path, word):
    """The stand-in browser: an X11 program. `activate` on its input: it asks to be the active window, as a
    running browser does when a second start hands it an address."""
    if os.environ.get("LINK_UNREADABLE"):
        ctypes.CDLL(None).prctl(4, 0, 0, 0, 0)  # PR_SET_DUMPABLE
    app = App(path, "browser", word, 0x3355AA)
    if token := os.environ.get("DESKTOP_STARTUP_ID"):
        app.set_property(app.window, "_NET_STARTUP_ID", "UTF8_STRING", token.encode())
    print("ready", flush=True)
    while True:
        if select.select([sys.stdin], [], [], 0.02)[0]:
            line = sys.stdin.readline().strip()
            if line != "activate":
                return
            event = struct.pack("<BBHII5I", 33, 32, 0, app.window, app.atom("_NET_ACTIVE_WINDOW"), 1, 0, 0, 0, 0)
            app.send(25, 0, struct.pack("<II", app.root, 0x180000) + event)
            app.sync()
            print("ok", flush=True)
        app.pump()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--compositor", required=True)
    parser.add_argument("--satellite", required=True)
    parser.add_argument("--without", action="store_true")
    args = parser.parse_args()

    spec = importlib.util.spec_from_file_location("headless", Path(__file__).parents[1] / "headless-check.py")
    hc = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(hc)

    desk = Desk(os.path.abspath(args.compositor), os.path.abspath(args.satellite), 1)
    is_apart = subprocess.run([*NAMESPACE, "true"], capture_output=True).returncode == 0
    print("the bridge in PID numbers of its own" if is_apart else "the browser's environment cannot be read (no namespaces here)", flush=True)
    ctl = f"{desk.folder}/w0.control"
    target = os.path.dirname(os.path.abspath(args.compositor))
    boxes, probes, browsers, failed = [], [], [], []

    def line(text, ok, is_the_repairs=False):
        red = args.without and is_the_repairs
        print("PASS" if ok and not red else "RED" if red and not ok else "FAIL", text, flush=True)
        if ok == red:
            failed.append(text)

    def server(app):
        """A bridge of the app's own, which reaches the compositor through its security context."""
        box = hc.Sandbox(desk.folder, f"box-{len(boxes)}", f"{desk.folder}/w0", engine="org.flatpak", app=app, instance=str(len(boxes) + 1))
        boxes.append(box)
        number = len(boxes)
        path = f"{desk.folder}/X{number}"
        import socket
        with socket.socket(socket.AF_UNIX) as listening:
            listening.bind(path)
            listening.listen(16)
            argv = [desk.satellite, f":{number}", "-listenfd", str(listening.fileno())]
            desk.start([*(NAMESPACE if is_apart else []), *argv], fds=[listening.fileno()], WAYLAND_DISPLAY=box.path)
        return path

    def window(word):
        return next((w for w in desk.ask(cmd="windows")["windows"] if w["mapped"] and word in (w["title"] or "")), None)

    def focused():
        return next((w["title"] for w in desk.ask(cmd="windows")["windows"] if w["focused"]), None)

    def comes(word, seconds=8):
        end = time.monotonic() + seconds
        while time.monotonic() < end:
            w = window(word)
            if w and w["focused"]:
                return True
            time.sleep(0.02)
        return False

    def stays(word):
        time.sleep(0.8)
        return window(word)["focused"]

    def click(word):
        """The person clicks in the window: a press of theirs, in that app."""
        w = window(word)
        desk.ask(cmd="test_focus", id=w["id"])
        desk.wait(f"{word} in front", lambda: window(word)["focused"])
        # At a point where no other window is over it: the windows are listed back to front.
        ws = [w for w in desk.ask(cmd="windows")["windows"] if w["mapped"]]
        at = next(n for n, w in enumerate(ws) if word in (w["title"] or ""))
        w, over = ws[at], ws[at + 1:]
        inside = lambda o, x, y: o["x"] <= x < o["x"] + o["width"] and o["y"] <= y < o["y"] + o["height"]
        points = ((w["x"] + dx, w["y"] + dy) for dx in range(5, w["width"], 10) for dy in range(5, w["height"], 10))
        x, y = next(point for point in points if not any(inside(o, *point) for o in over))
        desk.ask(cmd="test_click", x=x, y=y)
        time.sleep(0.2)

    def open_browser(path, word, token):
        env = dict(desk.env, XDG_ACTIVATION_TOKEN=token, DESKTOP_STARTUP_ID=token)
        if not is_apart:
            env["LINK_UNREADABLE"] = "1"
        p = subprocess.Popen([sys.executable, "-B", __file__, "--browser", path, word], env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
        browsers.append(p)
        assert select.select([p.stdout], [], [], 20)[0] and p.stdout.readline().strip() == "ready", "the browser did not start"
        desk.wait(f"the window of {word}", lambda: window(word))
        return p

    def activate(p):
        p.stdin.write("activate\n")
        p.stdin.flush()
        assert p.stdout.readline().strip() == "ok"

    try:
        apps = {}
        for word, id, color in (("mail", APP, 0xAA3355), ("film", FILM, 0x55AA33)):
            apps[word] = App(server(id), word, word, color)
            desk.wait(f"the window of {word}", lambda: window(word))

        def unit(group):
            desk.ask(cmd="test_units", entries=desk.folder, group=group)

        unit(f"{MANAGER}/session.slice/rouge-portal.service")
        service = hc.Probe(target, dict(desk.env))
        probes.append(service)
        service("globals")
        unit(None)

        def pressed():
            """A press in the asking app, and the portal's token for it."""
            click("mail")
            r = service(f"press-ask {APP}")
            assert r.startswith("pressed "), r
            return r.split()[-1]

        def goes(token):
            if not args.without:
                assert service(f"press-goes-to {token} {BROWSER}") == "ok"

        # Closed before.
        token = pressed()
        goes(token)
        first = open_browser(server(BROWSER), "page", token)
        line("closed before: the browser's window comes to the front with the keyboard", comes("page"), True)
        # Already open: the person works in the app, presses a link, and the address is handed to the browser.
        token = pressed()
        goes(token)
        activate(first)
        line("already open: the browser's window comes to the front with the keyboard", comes("page", 4), True)
        # Nothing without a press.
        click("mail")
        activate(first)
        line(f"a browser that asks with no press for it stays behind: {focused()}", stays("mail"))
        token = pressed()
        click("film")
        goes(token)
        activate(first)
        line(f"the person has pressed elsewhere since: {focused()}", stays("film"))
        token = pressed()
        goes(token)
        comes("page", 2)
        click("mail")
        goes(token)
        activate(first)
        line(f"one press brings it once: {focused()}", stays("mail"))
    finally:
        for p in browsers:
            p.kill()
            p.wait()
        for p in probes:
            p.close()
        for box in boxes:
            box.close()
        desk.stop()
    if failed:
        print("FAIL link:", "; ".join(failed))
        return 1
    print("PASS link:", "without the portal's word the browser stays behind" if args.without else "the browser comes to the front, and only then")
    return 0


if __name__ == "__main__":
    if sys.argv[1:2] == ["--browser"]:
        sys.exit(browser(*sys.argv[2:4]))
    sys.exit(main())
