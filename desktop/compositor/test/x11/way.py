#!/usr/bin/env python3
"""The way back to the desktop from an X11 app that is in full screen and has grabbed the keyboard (T107,
way_back.rs), with the real bridge: the grab is the X server's own, and Command-Escape is the compositor's
before any of it.

    way.py --compositor BINARY --satellite BINARY
"""
import argparse
import os
import struct
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from apart import Desk  # noqa: E402
from client import App  # noqa: E402

ESC, META, A, B = 1, 125, 30, 48


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--compositor", required=True)
    parser.add_argument("--satellite", required=True)
    args = parser.parse_args()
    desk = Desk(os.path.abspath(args.compositor), os.path.abspath(args.satellite), 1)
    failed = []

    def line(text, ok):
        print("PASS" if ok else "FAIL", text, flush=True)
        if not ok:
            failed.append(text)

    try:
        app = App(desk.server(1), "game", "game", 0xAA3355)

        def window():
            return desk.window(app)

        def pumps(seconds, done=lambda: False):
            end = time.monotonic() + seconds
            while True:
                app.pump()
                if done() or time.monotonic() >= end:
                    return done()
                time.sleep(0.01)

        def key(code, state=None):
            desk.ask(cmd="test_key", code=code, **({"state": state} if state else {}))

        def shown():
            return desk.ask(cmd="way_back")["way_back"]

        desk.wait("its window", window)
        desk.ask(cmd="test_focus", id=window()["id"])
        state = struct.pack("<BBHII5I", 33, 32, 0, app.window, app.atom("_NET_WM_STATE"), 1, app.atom("_NET_WM_STATE_FULLSCREEN"), 0, 1, 0)
        app.send(25, 0, struct.pack("<II", app.root, 0x180000) + state)
        app.sync()
        desk.wait("full screen", lambda: window()["width"] == 1280 and window()["focused"])
        grabbed = app.grab()
        key(A)
        line(f"in full screen with the keyboard grabbed, the app is typed to: {grabbed}, {app.keys}", grabbed and pumps(5, lambda: A in app.keys))
        key(META, "press")
        key(ESC)
        key(META, "release")
        desk.wait("the desktop", lambda: shown()["shown"] and not shown()["sliding"])
        w = window()
        line(f"Command-Escape shows the desktop: {w['in_sight']} {w['focused']}", not w["in_sight"] and not w["focused"])
        key(B)
        pumps(0.5)
        line(f"the app is sent no Escape, and nothing that is typed then: {app.keys}", ESC not in app.keys and B not in app.keys)
        key(META, "press")
        key(ESC)
        key(META, "release")
        desk.wait("the window back", lambda: window()["in_sight"])
        line(f"the same again brings it back, in full screen: {window()['width']}", window()["width"] == 1280)
    finally:
        desk.stop()
    if failed:
        print("FAIL way:", "; ".join(failed))
        return 1
    print("PASS way: the way back works from an X11 app in full screen with the keyboard grabbed")
    return 0


if __name__ == "__main__":
    sys.exit(main())
