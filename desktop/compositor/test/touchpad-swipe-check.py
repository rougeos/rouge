#!/usr/bin/env python3
"""Three fingers on a touchpad, through the real input library, to a new desktop (T2925), on a
virtual card (vkms).

The headless check gives the compositor a swipe in millimeters, so what it makes of the input
library's units is in none of its steps: they were read as 3.9 times less than they are, and no
desktop could be swiped to on a laptop. Here the compositor runs on a card, with a touchpad made in
software (uinput) of a real one's size, 100 by 65 mm at 40 units a millimeter. The kernel, udev and
the input library take it as any other. It needs what lights-check.py needs.

Ends 0 with PASS lines, 1 with a FAIL line, and 0 with one UNJUDGED line where there is no virtual
card or no uinput. The last line says which.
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

# The kernel's words (linux/input-event-codes.h, linux/uinput.h).
EV_SYN, EV_KEY, EV_ABS = 0, 1, 3
BTN_LEFT, BTN_TOOL_FINGER, BTN_TOUCH = 0x110, 0x145, 0x14A
BTN_TOOL_DOUBLETAP, BTN_TOOL_TRIPLETAP = 0x14D, 0x14E
ABS_X, ABS_Y, ABS_MT_SLOT, ABS_MT_POSITION_X, ABS_MT_POSITION_Y, ABS_MT_TRACKING_ID = 0, 1, 0x2F, 0x35, 0x36, 0x39
INPUT_PROP_POINTER, INPUT_PROP_BUTTONPAD = 0, 2
UI_DEV_CREATE, UI_DEV_SETUP, UI_ABS_SETUP = 0x5501, 0x405C5503, 0x401C5504
UI_SET_EVBIT, UI_SET_KEYBIT, UI_SET_ABSBIT, UI_SET_PROPBIT = 0x40045564, 0x40045565, 0x40045567, 0x4004556E
EVENT = "llHHi"

WIDE, HIGH, A_MM = 100, 65, 40  # millimeters, and units a millimeter
DESKTOP = 60  # swipe.rs: the fingers' way that is one desktop, in millimeters
EVERY = 0.008  # a report

counts = {"PASS": 0, "FAIL": 0}


def check(ok, what):
    counts["PASS" if ok else "FAIL"] += 1
    print(f"{'PASS' if ok else 'FAIL'} {what} (T2925)", flush=True)


class Touchpad:
    """Three fingers, side by side and 15 mm apart, moved sideways together."""

    def __init__(self):
        self.fd = os.open("/dev/uinput", os.O_WRONLY | os.O_CLOEXEC)
        for what, bits in ((UI_SET_EVBIT, (EV_KEY, EV_ABS)),
                           (UI_SET_KEYBIT, (BTN_LEFT, BTN_TOOL_FINGER, BTN_TOUCH, BTN_TOOL_DOUBLETAP, BTN_TOOL_TRIPLETAP)),
                           (UI_SET_ABSBIT, (ABS_X, ABS_Y, ABS_MT_SLOT, ABS_MT_POSITION_X, ABS_MT_POSITION_Y, ABS_MT_TRACKING_ID)),
                           (UI_SET_PROPBIT, (INPUT_PROP_POINTER, INPUT_PROP_BUTTONPAD))):
            for bit in bits:
                fcntl.ioctl(self.fd, what, bit)
        across, down = (WIDE * A_MM - 1, A_MM), (HIGH * A_MM - 1, A_MM)
        for code, (most, resolution) in ((ABS_X, across), (ABS_Y, down), (ABS_MT_POSITION_X, across), (ABS_MT_POSITION_Y, down),
                                         (ABS_MT_SLOT, (4, 0)), (ABS_MT_TRACKING_ID, (65535, 0))):
            # struct uinput_abs_setup: the code, then value, minimum, maximum, fuzz, flat, resolution.
            fcntl.ioctl(self.fd, UI_ABS_SETUP, struct.pack("H2x6i", code, 0, 0, most, 0, 0, resolution))
        fcntl.ioctl(self.fd, UI_DEV_SETUP, struct.pack("4H80sI", 0x18, 1, 1, 1, b"rouge-swipe-check", 0))
        fcntl.ioctl(self.fd, UI_DEV_CREATE)
        self.touches = 0
        self.at = None  # the leftmost finger, in millimeters

    def send(self, events):
        os.write(self.fd, b"".join(struct.pack(EVENT, 0, 0, *e) for e in [*events, (EV_SYN, 0, 0)]))

    def fingers(self, is_new=False):
        events = []
        for slot in range(3):
            events.append((EV_ABS, ABS_MT_SLOT, slot))
            if is_new:
                self.touches += 1
                events.append((EV_ABS, ABS_MT_TRACKING_ID, self.touches))
            events += [(EV_ABS, ABS_MT_POSITION_X, round((self.at + 15 * slot) * A_MM)), (EV_ABS, ABS_MT_POSITION_Y, 28 * A_MM)]
        if is_new:
            events += [(EV_KEY, BTN_TOUCH, 1), (EV_KEY, BTN_TOOL_TRIPLETAP, 1)]
        return events + [(EV_ABS, ABS_X, round(self.at * A_MM)), (EV_ABS, ABS_Y, 28 * A_MM)]

    def down(self, at):
        """They come down and are still for a moment, their leftmost `at` millimeters from the left."""
        self.at = at
        self.send(self.fingers(is_new=True))
        for _ in range(10):
            time.sleep(EVERY)
            self.send(self.fingers())

    def move(self, mm, ms):
        """To the right (below 0: to the left), at one speed."""
        start, began, steps = self.at, time.monotonic(), round(ms / 1000 / EVERY)
        for n in range(1, steps + 1):
            time.sleep(max(0.0, began + n * EVERY - time.monotonic()))
            self.at = start + mm * n / steps
            self.send(self.fingers())

    def rest(self, ms):
        for _ in range(round(ms / 1000 / EVERY)):
            time.sleep(EVERY)
            self.send(self.fingers())

    def lift(self):
        events = []
        for slot in range(3):
            events += [(EV_ABS, ABS_MT_SLOT, slot), (EV_ABS, ABS_MT_TRACKING_ID, -1)]
        self.send(events + [(EV_KEY, BTN_TOUCH, 0), (EV_KEY, BTN_TOOL_TRIPLETAP, 0)])

    def swipe(self, mm, ms, rest=0):
        # (In the middle of the pad: the library takes what begins at an edge for a palm.)
        self.down(35 - mm / 2)
        self.move(mm, ms)
        if rest:
            self.rest(rest)
        self.lift()


def run(card, target, rt, ours):
    pad = Touchpad()
    subprocess.run(["udevadm", "settle", "--timeout=10"], check=False)
    tools, state = os.path.join(rt, "bin"), os.path.join(rt, "state")
    for d in (tools, state):
        os.mkdir(d, 0o700)
    with open(os.path.join(tools, "systemctl"), "w") as f:
        f.write("#!/bin/sh\nexit 0\n")
    os.chmod(os.path.join(tools, "systemctl"), 0o755)
    note = socket.socket(socket.AF_UNIX, socket.SOCK_DGRAM)
    note.bind(os.path.join(rt, "notify"))
    threading.Thread(target=lambda: [None for _ in iter(lambda: note.recv(4096), b"")], daemon=True).start()
    env = dict(os.environ, XDG_RUNTIME_DIR=rt, LIBSEAT_BACKEND="seatd", XDG_SESSION_ID="1", NOTIFY_SOCKET=note.getsockname(),
               STATE_DIRECTORY=state, ROUGE_COMPOSITOR_TEST_INPUT="1", DBUS_SYSTEM_BUS_ADDRESS=f"unix:path={rt}/no-bus",
               PATH=tools + ":" + os.environ.get("PATH", ""))
    env.pop("WAYLAND_DISPLAY", None)
    path = os.path.join(rt, "log")
    with open(path, "w") as log:
        comp = subprocess.Popen(
            [f"{target}/rouge-compositor", "--renderer", "gles", "--drm-device", card, "--socket", "wayland-t",
             "--control", "--start", "open", "--no-shell-folders", "--wallpaper", "none"],
            env=env, stdout=log, stderr=log)
    probes = []
    try:
        ctl = os.path.join(rt, "wayland-t.control")
        assert hc.wait_for(lambda: os.path.exists(ctl), 30), "the compositor does not start"
        assert hc.ask(ctl, {"cmd": "info"}, 30)["ok"]
        cenv = dict(env, WAYLAND_DISPLAY="wayland-t", PROBE_CONTROL=ctl)
        time.sleep(1)

        def desktops():
            r = hc.ask(ctl, {"cmd": "desktops"})
            row = r["rows"][0]
            return row["desktops"], row["in_sight"], r["at"][0]

        def settled():
            time.sleep(0.3)  # the lift reaches the compositor
            assert hc.wait_for(lambda: not hc.ask(ctl, {"cmd": "desktops"})["moving"], 5), "the row still moves"
            time.sleep(0.7)  # an empty desktop that was to be taken away is gone by now
            return desktops()[:2]

        def window(title):
            probes.append(hc.Probe(target, cenv))
            probes[-1]("toplevel 240 160 3355aa")
            probes[-1](f"title {title}")

        window("a")
        row, one, _ = desktops()
        devices = hc.ask(ctl, {"cmd": "touchpad"})["touchpad"]["devices"]
        check([d["name"] for d in devices] == ["rouge-swipe-check"] and row == [one],
              f"the input library takes it for a touchpad, and there is one desktop: {devices}, {row}")
        if ours:
            said = hc.ask(ctl, {"cmd": "set_pad_reader", "on": True})
            assert said["ok"] and [p["reader"] for p in said["pads"]] == ["ours"], said

        pad.swipe(-40, 200)
        row, sight = settled()
        two = row[-1]
        check(row == [one, two] and sight == two, f"40 mm in 200 ms go to a new empty desktop past the last, which stays: {row}, {sight}")

        pad.swipe(-40, 200)
        got = settled()
        check(got == (row, two), f"from an empty last desktop there is no further one: {got}")

        pad.swipe(40, 200)
        got = settled()
        check(got[1] == one, f"and 40 mm the other way go back: {got}")

        added = hc.ask(ctl, {"cmd": "test_desktop_add"})["desktop"]
        hc.ask(ctl, {"cmd": "test_desktop_go", "desktop": added})
        window("b")
        row = settled()[0]
        one, two = row[0], row[1]
        hc.ask(ctl, {"cmd": "test_desktop_go", "desktop": one})
        settled()
        pad.swipe(-40, 200)
        got = settled()
        check(len(row) == 2 and got == (row, two), f"40 mm in 200 ms go to the next of two that are there: {got}")
        pad.swipe(40, 200)
        got = settled()
        check(got == (row, one), f"and back: {got}")

        pad.down(50)
        pad.move(-10, 600)
        pad.rest(100)
        under = desktops()[2]
        pad.rest(200)
        pad.lift()
        got = settled()
        check(under > 0.05 and got == (row, one), f"10 mm slowly take the row along, {under:.3f} of a desktop, and it comes back: {got}")

        # What a millimeter counts for. The first of them go by before the library knows a swipe.
        pad.down(50)
        pad.move(-8, 200)
        pad.rest(150)
        before = desktops()[2]
        pad.move(-20, 400)
        pad.rest(150)
        counted = (desktops()[2] - before) * DESKTOP
        pad.lift()
        check(19 <= counted <= 21, f"20 mm of the fingers count as 20 mm, within a twentieth: {counted:.2f} mm")
        settled()
    finally:
        for p in probes:
            p.p.kill()
            p.close()
        comp.send_signal(signal.SIGTERM)
        try:
            comp.wait(15)
        except subprocess.TimeoutExpired:
            comp.kill()
            comp.wait()
        if counts["FAIL"] or not counts["PASS"]:
            for line in open(path, errors="replace").read().splitlines()[-30:]:
                print("   log:", line[:300])


def main():
    args = argparse.ArgumentParser()
    args.add_argument("--target", default="target/checked")
    args.add_argument("--ours", action="store_true", help="with our own reader of the touchpad (T3198)")
    a = args.parse_args()
    card = next((c for c in sorted(glob.glob("/dev/dri/card*"))
                 if "vkms" in os.path.realpath(f"/sys/class/drm/{os.path.basename(c)}/device")), None)
    why = "no virtual card" if card is None else None if os.access("/dev/uinput", os.W_OK) else "no uinput"
    if why is None:
        with tempfile.TemporaryDirectory() as rt:
            try:
                run(card, os.path.abspath(a.target), rt, a.ours)
            except Exception as e:
                check(False, f"{type(e).__name__}: {e}")
    if why:
        print(f"UNJUDGED touchpad swipe: {why}, nothing was checked")
        return 0
    ok = counts["FAIL"] == 0 and counts["PASS"] > 0
    print(f"{'PASS' if ok else 'FAIL'} touchpad swipe: {counts['PASS']} PASS, {counts['FAIL']} FAIL")
    return 0 if ok else 1


sys.exit(main())
