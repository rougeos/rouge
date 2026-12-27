#!/usr/bin/env python3
"""The word that a frame is on the screen, `STATUS=shown N` (T1276, T1934), on a virtual card.

Two compositors share the card, as two sessions do: one starts in front, one behind it. A keyboard
made in software switches between them with Ctrl+Alt+F1 and F2, and each has a socket in the
service manager's place. It needs what lights-check.py needs, and `sudo -n` for the kernel's trace,
which says when the card showed a frame.

Ends 0 with PASS lines, 1 with a FAIL line, and 0 with one UNJUDGED line where there is no virtual
card, no uinput or no trace. The last line says which.
"""

import argparse
import glob
import importlib.util
import os
import re
import signal
import socket
import struct
import subprocess
import sys
import tempfile
import threading
import time

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("lights", os.path.join(HERE, "lights-check.py"))
lights = importlib.util.module_from_spec(spec)
spec.loader.exec_module(lights)
hc = lights.hc

KEY_LEFTCTRL, KEY_LEFTALT, KEY_F1 = 29, 56, 59
TRACE = "/sys/kernel/tracing/instances/rouge-shown"

counts = {"PASS": 0, "FAIL": 0}


def check(ok, what):
    counts["PASS" if ok else "FAIL"] += 1
    print(f"{'PASS' if ok else 'FAIL'} {what}", flush=True)


def root(script):
    return subprocess.run(["sudo", "-n", "sh", "-c", script], capture_output=True, text=True, timeout=20)


def frames_shown():
    """When the card showed a frame, on the clock of time.monotonic()."""
    return [float(t) for t in re.findall(r" (\d+\.\d+): drm_vblank_event_delivered", root(f"cat {TRACE}/trace").stdout)]


class Session:
    """One compositor, and what it told the service manager's socket, with the time."""

    def __init__(self, card, target, rt, name, tools):
        self.path = os.path.join(rt, name)
        os.mkdir(self.path, 0o700)
        self.said = []
        note = socket.socket(socket.AF_UNIX, socket.SOCK_DGRAM)
        note.bind(os.path.join(self.path, "notify"))

        def listen():
            while True:
                lines = note.recv(4096).decode().splitlines()
                at = time.monotonic()
                self.said.extend((at, line) for line in lines)

        threading.Thread(target=listen, daemon=True).start()
        env = dict(os.environ, XDG_RUNTIME_DIR=self.path, LIBSEAT_BACKEND="seatd", XDG_SESSION_ID="1", NOTIFY_SOCKET=note.getsockname(),
                   STATE_DIRECTORY=self.path, DBUS_SYSTEM_BUS_ADDRESS=f"unix:path={rt}/no-bus", PATH=tools + ":" + os.environ.get("PATH", ""))
        env.pop("WAYLAND_DISPLAY", None)
        self.log = os.path.join(self.path, "log")
        # The piece never draws, so READY=1 waits to its bound, past the first frame.
        with open(self.log, "w") as log:
            self.process = subprocess.Popen(
                [f"{target}/rouge-compositor", "--renderer", "gles", "--drm-device", card, "--socket", "wayland-s", "--start", "open",
                 "--no-shell-folders", "--shell", "sleep 600"],
                env=env, stdout=log, stderr=log)

    def statuses(self):
        return [line.removeprefix("STATUS=") for _, line in self.said if line.startswith("STATUS=")]

    def at(self, line):
        return next((at for at, said in self.said if said == line), None)

    def has(self, line, timeout=10):
        return bool(hc.wait_for(lambda: self.at(line) is not None, timeout))

    def end(self):
        self.process.send_signal(signal.SIGTERM)
        try:
            self.process.wait(15)
        except subprocess.TimeoutExpired:
            self.process.kill()
            self.process.wait()


def switch(keyboard, n):
    """Ctrl+Alt+Fn; the moment before the first of them."""
    ordered = time.monotonic()
    for code, value in ((KEY_LEFTCTRL, 1), (KEY_LEFTALT, 1), (KEY_F1 + n - 1, 1), (KEY_F1 + n - 1, 0), (KEY_LEFTALT, 0), (KEY_LEFTCTRL, 0)):
        for kind, c, v in ((lights.EV_KEY, code, value), (lights.EV_SYN, 0, 0)):
            os.write(keyboard.fd, struct.pack(lights.EVENT, 0, 0, kind, c, v))
        time.sleep(0.02)
    return ordered


def run(card, target, rt):
    tools = os.path.join(rt, "bin")
    os.mkdir(tools, 0o700)
    with open(os.path.join(tools, "systemctl"), "w") as f:
        f.write("#!/bin/sh\nexit 0\n")
    os.chmod(os.path.join(tools, "systemctl"), 0o755)
    keyboard = lights.Keyboard()
    time.sleep(1)
    sessions = []
    try:
        first = Session(card, target, rt, "first", tools)
        sessions.append(first)
        check(first.has("STATUS=shown 1", 30), f"a session that starts in front says shown 1: {first.statuses()}")
        check(first.has("READY=1"), "and it is ready")
        time.sleep(0.5)
        shown, ready = first.at("STATUS=shown 1"), first.at("READY=1")
        check(bool(shown and ready and shown < ready) and first.statuses() == ["shown 1"],
              f"READY=1, which came after it, leaves the word as it is: {first.statuses()}")
        check(any(t <= (shown or 0) for t in frames_shown()), "the card had shown a frame when it was said")

        second = Session(card, target, rt, "second", tools)
        sessions.append(second)
        assert second.has("READY=1", 30), "the second compositor is not ready"
        time.sleep(1)
        assert "another session is in front" in open(second.log, errors="replace").read(), "the second did not start behind"
        check(not any(s.startswith("shown") for s in second.statuses()), f"a session started behind says no word: {second.statuses()}")

        def is_only(session, words):
            got = [s for s in session.statuses() if s.startswith("shown")]
            return got == [f"shown {n}" for n in words], got

        def turn(to, number, behind, its_words, n, is_flip):
            ordered = switch(keyboard, number)
            is_said = to.has(f"STATUS=shown {n}")
            check(is_said, f"brought to the front, session {number} says shown {n}: {to.statuses()}")
            if is_flip and is_said:
                at = to.at(f"STATUS=shown {n}")
                got = [round(t - ordered, 3) for t in frames_shown() if t >= ordered]
                check(any(t <= at - ordered for t in got), f"a frame was on the screen first: the word {at - ordered:.3f} s after the keys, the card's frames {got[:4]}")
            # Time for a word that should not come, and for the new session's input.
            time.sleep(1.5)
            ok, got = is_only(behind, its_words)
            check(ok, f"and the session behind says nothing: {got}")

        turn(second, 2, first, [1], 1, False)
        turn(first, 1, second, [1], 2, True)
        turn(second, 2, first, [1, 2], 2, True)
        turn(first, 1, second, [1, 2], 3, True)
        for session in sessions:
            assert session.process.poll() is None, "a compositor has ended"
    finally:
        for session in sessions:
            session.end()
            if counts["FAIL"] or not counts["PASS"]:
                for line in open(session.log, errors="replace").read().splitlines()[-20:]:
                    print(f"   {os.path.basename(session.path)}:", line[:300])


def main():
    args = argparse.ArgumentParser()
    args.add_argument("--target", default="target/checked")
    a = args.parse_args()
    card = next((c for c in sorted(glob.glob("/dev/dri/card*"))
                 if "vkms" in os.path.realpath(f"/sys/class/drm/{os.path.basename(c)}/device")), None)
    why = "no virtual card" if card is None else None if os.access("/dev/uinput", os.W_OK) else "no uinput"
    if why is None and root(f"mkdir -p {TRACE} && echo mono > {TRACE}/trace_clock && echo 1 > {TRACE}/events/drm/drm_vblank_event_delivered/enable").returncode:
        why = "no kernel trace"
    if why is None:
        with tempfile.TemporaryDirectory() as rt:
            try:
                run(card, os.path.abspath(a.target), rt)
            except Exception as e:
                check(False, f"{type(e).__name__}: {e}")
            finally:
                root(f"rmdir {TRACE}")
    if why:
        print(f"UNJUDGED shown: {why}, nothing was checked")
        return 0
    ok = counts["FAIL"] == 0 and counts["PASS"] > 0
    print(f"{'PASS' if ok else 'FAIL'} shown: {counts['PASS']} PASS, {counts['FAIL']} FAIL")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
