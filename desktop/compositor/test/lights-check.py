#!/usr/bin/env python3
"""The lights of Caps Lock and Num Lock on the keyboards (T1795), on a virtual card (vkms).

The headless check has no input devices. This one runs the compositor on a card, with keyboards
made in software (uinput), which hear back what is written to their lights. It needs what
scanout-check.py needs (vkms, a running seatd; the workflow `desktop`'s job sets them up), a
`/dev/uinput` that can be written, and the kernel's console keyboard switched off, which would
light them itself. That last is looked at first.

Ends 0 with PASS lines, 1 with a FAIL line, and 0 with one UNJUDGED line where there is no virtual
card or no uinput, or the console lights the keys. The last line says which.
"""

import argparse
import fcntl
import glob
import importlib.util
import os
import signal
import socket
import struct
import subprocess
import sys
import tempfile
import threading
import time

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("hc", os.path.join(HERE, "headless-check.py"))
hc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(hc)

# The kernel's words (linux/input-event-codes.h).
EV_SYN, EV_KEY, EV_LED = 0, 1, 17
NUM, CAPS = 0, 1
KEY_CAPSLOCK, KEY_NUMLOCK = 58, 69
EVENT = "llHHi"

counts = {"PASS": 0, "FAIL": 0}


def check(ok, what):
    counts["PASS" if ok else "FAIL"] += 1
    print(f"{'PASS' if ok else 'FAIL'} {what}", flush=True)


class Keyboard:
    """Made in software, with two lights, or with none."""

    def __init__(self, has_lights=True):
        self.fd = os.open("/dev/uinput", os.O_RDWR | os.O_NONBLOCK | os.O_CLOEXEC)
        kinds, leds = ((EV_KEY, EV_LED), (NUM, CAPS)) if has_lights else ((EV_KEY,), ())
        for what, bits in ((0x40045564, kinds), (0x40045565, range(1, 128)), (0x40045569, leds)):
            for bit in bits:
                fcntl.ioctl(self.fd, what, bit)
        os.write(self.fd, struct.pack("80sHHHHI64i64i64i64i", b"rouge-lights-check", 6, 1, 1, 1, 0, *[0] * 256))
        fcntl.ioctl(self.fd, 0x5501)
        self.lit = [0, 0]

    def lights(self):
        """(Num Lock, Caps Lock), as last written to it."""
        size = struct.calcsize(EVENT)
        while True:
            try:
                data = os.read(self.fd, size)
            except BlockingIOError:
                return tuple(self.lit)
            _, _, kind, code, value = struct.unpack(EVENT, data)
            if kind == EV_LED and code < len(self.lit):
                self.lit[code] = value

    def tap(self, code):
        for value in (1, 0):
            for kind, c, v in ((EV_KEY, code, value), (EV_SYN, 0, 0)):
                os.write(self.fd, struct.pack(EVENT, 0, 0, kind, c, v))
            time.sleep(0.02)


def shows(keyboards, want, timeout=5):
    """What each shows, once all show `want`, or what they show at the end."""
    hc.wait_for(lambda: all(k.lights() == want for k in keyboards), timeout)
    return [k.lights() for k in keyboards]


def run(card, target, rt):
    first = Keyboard()
    time.sleep(1)
    first.tap(KEY_CAPSLOCK)
    time.sleep(0.5)
    if first.lights() != (0, 0):
        return "the console's keyboard lights the keys itself"

    tools, own = os.path.join(rt, "bin"), os.path.join(rt, "keyboard")
    for d in (tools, own, os.path.join(rt, "state")):
        os.mkdir(d, 0o700)
    with open(os.path.join(tools, "systemctl"), "w") as f:
        f.write("#!/bin/sh\nexit 0\n")
    os.chmod(os.path.join(tools, "systemctl"), 0o755)
    note = socket.socket(socket.AF_UNIX, socket.SOCK_DGRAM)
    note.bind(os.path.join(rt, "notify"))
    threading.Thread(target=lambda: [None for _ in iter(lambda: note.recv(4096), b"")], daemon=True).start()
    # A session's start, which alone reads a layout: the person's file changes the keymap.
    env = dict(os.environ, XDG_RUNTIME_DIR=rt, LIBSEAT_BACKEND="seatd", XDG_SESSION_ID="1", NOTIFY_SOCKET=note.getsockname(),
               STATE_DIRECTORY=os.path.join(rt, "state"), CACHE_DIRECTORY=os.path.join(rt, "cache"), ROUGE_KEYBOARD_FOLDER=own, DBUS_SYSTEM_BUS_ADDRESS=f"unix:path={rt}/no-bus",
               PATH=tools + ":" + os.environ.get("PATH", ""))
    path = os.path.join(rt, "log")
    with open(path, "w") as log:
        comp = subprocess.Popen(
            [f"{target}/rouge-compositor", "--renderer", "gles", "--drm-device", card, "--socket", "wayland-l",
             "--control", "--start", "open", "--no-shell-folders"],
            env=env, stdout=log, stderr=log)
    try:
        ctl = os.path.join(rt, "wayland-l.control")
        assert hc.wait_for(lambda: os.path.exists(ctl), 30), "the compositor does not start"
        assert hc.ask(ctl, {"cmd": "info"}, 30)["ok"]
        time.sleep(1)
        got = shows([first], (0, 0))
        check(got == [(0, 0)], f"nothing is lit at the start: {got}")

        def complaints():
            with open(path, errors="replace") as f:
                return sum(" WARN " in ln or " ERROR " in ln for ln in f)

        # A keyboard that has no lights, there for all that follows.
        before = complaints()
        plain = Keyboard(has_lights=False)
        time.sleep(1)
        first.tap(KEY_CAPSLOCK)
        got = shows([first], (0, 1))
        check(got == [(0, 1)], f"Caps Lock lights its key: {got}")
        later = Keyboard()
        got = shows([first, later], (0, 1))
        check(got == [(0, 1)] * 2, f"and that of a keyboard connected later: {got}")
        later.tap(KEY_NUMLOCK)
        got = shows([first, later], (1, 1))
        check(got == [(1, 1)] * 2, f"Num Lock lights its key on both: {got}")

        file = os.path.join(own, f"{os.geteuid()}.json")
        with open(file + ".new", "w") as f:
            f.write('{"layout":"fr","variant":""}')
        os.rename(file + ".new", file)
        changed = bool(hc.wait_for(lambda: "layout has changed" in open(path, errors="replace").read(), 5))
        time.sleep(0.5)
        got = changed, shows([first, later], (1, 1))
        check(got == (True, [(1, 1)] * 2), f"both stay lit across a change of the layout: {got}")

        first.tap(KEY_CAPSLOCK)
        got = shows([first, later], (1, 0))
        check(got == [(1, 0)] * 2, f"Caps Lock goes off on both: {got}")
        later.tap(KEY_NUMLOCK)
        got = shows([first, later], (0, 0))
        check(got == [(0, 0)] * 2, f"and Num Lock: {got}")
        plain.tap(KEY_CAPSLOCK)
        got = shows([first, later], (0, 1)), complaints() - before
        check(got == ([(0, 1)] * 2, 0), f"a keyboard with no lights is taken without a word, and its keys light the others: {got}")
    finally:
        comp.send_signal(signal.SIGTERM)
        try:
            comp.wait(15)
        except subprocess.TimeoutExpired:
            comp.kill()
            comp.wait()
        if counts["FAIL"] or not counts["PASS"]:
            for line in open(path, errors="replace").read().splitlines()[-15:]:
                print("   log:", line[:300])


def main():
    args = argparse.ArgumentParser()
    args.add_argument("--target", default="target/checked")
    a = args.parse_args()
    card = next((c for c in sorted(glob.glob("/dev/dri/card*"))
                 if "vkms" in os.path.realpath(f"/sys/class/drm/{os.path.basename(c)}/device")), None)
    why = "no virtual card" if card is None else None if os.access("/dev/uinput", os.W_OK) else "no uinput"
    if why is None:
        with tempfile.TemporaryDirectory() as rt:
            try:
                why = run(card, os.path.abspath(a.target), rt)
            except Exception as e:
                check(False, f"{type(e).__name__}: {e}")
    if why:
        print(f"UNJUDGED lights: {why}, nothing was checked")
        return 0
    ok = counts["FAIL"] == 0 and counts["PASS"] > 0
    print(f"{'PASS' if ok else 'FAIL'} lights: {counts['PASS']} PASS, {counts['FAIL']} FAIL")
    return 0 if ok else 1


sys.exit(main())
