#!/usr/bin/env python3
"""Keeps frames coming in a covered window, for unattended self-tests.

When a Rune window is fully covered, macOS stops its display link and Rune draws nothing, so a
tab switch or any state change made by a test waits for the window to be uncovered. Rune's own
`snap` (inspect socket) renders one frame offscreen in that state. This asks for one every
PERIOD seconds, deletes the image, and exits when the socket goes away.

    dev/pump.py SOCKET RUN_DIR [PERIOD=0.15]
"""
import os, sys, time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from rune_inspect import call  # noqa: E402

sock, run = sys.argv[1], sys.argv[2]
period = float(sys.argv[3]) if len(sys.argv) > 3 else 0.15
end = time.monotonic() + 30
while not os.path.exists(sock) and time.monotonic() < end:
    time.sleep(0.05)
n = 0
while os.path.exists(sock):
    n += 1
    name = f"pump-{os.getpid()}-{n % 4}.png"
    path = os.path.join(run, name)
    if os.path.exists(path):
        os.remove(path)
    try:
        call(sock, "snap", {"path": name}, timeout=3)
    except Exception:
        pass
    if os.path.exists(path):
        os.remove(path)
    time.sleep(period)
