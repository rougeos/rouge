#!/usr/bin/env python3
"""Our own reading of a touchpad (T3195), on a virtual card (vkms) with pads made in software
(uinput): off unless switched on; every pad of the class is handed over and back, each on its own;
what is in progress on a pad ends as it changes hands; a fault hands one pad back; pads come and
go, and a pause ends and begins it again.

It needs what input-devices-check.py needs (a seatd that has just started too), and shares its helpers. Ends 0 with PASS lines, 1 with
a FAIL line, and 0 with one UNJUDGED line where there is no virtual card or no uinput.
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
spec = importlib.util.spec_from_file_location("idc", os.path.join(HERE, "input-devices-check.py"))
idc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(idc)
hc = idc.hc

EV_SYN, EV_KEY, EV_ABS = 0, 1, 3
BTN_LEFT, BTN_TOOL_FINGER, BTN_TOUCH, BTN_TOOL_DOUBLETAP = 0x110, 0x145, 0x14A, 0x14D
ABS_X, ABS_Y, ABS_MT_SLOT, ABS_MT_POSITION_X, ABS_MT_POSITION_Y, ABS_MT_TRACKING_ID = 0, 1, 0x2F, 0x35, 0x36, 0x39
INPUT_PROP_POINTER, INPUT_PROP_BUTTONPAD = 0, 2
UI_ABS_SETUP, UI_SET_ABSBIT, UI_SET_PROPBIT = 0x401C5504, 0x40045567, 0x4004556E

# A pad made up for the check: 100 by 65 mm at 40 units a millimeter.
WIDE, HIGH, A_MM = 100, 65, 40
EVERY = 0.008

counts = idc.counts


def check(ok, what):
    idc.check(ok, what)


class Pad(idc.Device):
    """A button pad, type B, of three slots. With `resolution` 0 it is not of our class."""

    def __init__(self, name, resolution=A_MM):
        self.fd = os.open("/dev/uinput", os.O_WRONLY | os.O_CLOEXEC)
        for what, bits in ((idc.UI_SET_EVBIT, (EV_KEY, EV_ABS)),
                           (idc.UI_SET_KEYBIT, (BTN_LEFT, BTN_TOOL_FINGER, BTN_TOUCH, BTN_TOOL_DOUBLETAP)),
                           (UI_SET_ABSBIT, (ABS_X, ABS_Y, ABS_MT_SLOT, ABS_MT_POSITION_X, ABS_MT_POSITION_Y, ABS_MT_TRACKING_ID)),
                           (UI_SET_PROPBIT, (INPUT_PROP_POINTER, INPUT_PROP_BUTTONPAD))):
            for bit in bits:
                fcntl.ioctl(self.fd, what, bit)
        across, down = (WIDE * A_MM - 1, resolution), (HIGH * A_MM - 1, resolution)
        for code, (most, res) in ((ABS_X, across), (ABS_Y, down), (ABS_MT_POSITION_X, across), (ABS_MT_POSITION_Y, down),
                                  (ABS_MT_SLOT, (2, 0)), (ABS_MT_TRACKING_ID, (65535, 0))):
            fcntl.ioctl(self.fd, UI_ABS_SETUP, struct.pack("H2x6i", code, 0, 0, most, 0, 0, res))
        fcntl.ioctl(self.fd, idc.UI_DEV_SETUP, struct.pack("4H80sI", 0x18, 1, 1, 1, name.encode(), 0))
        fcntl.ioctl(self.fd, idc.UI_DEV_CREATE)
        self.node = idc.node_of(self.fd, name)
        self.touches = 0
        self.fingers = []

    def report(self, extra=()):
        events = list(extra)
        for slot, (x, y) in enumerate(self.fingers):
            events += [(EV_ABS, ABS_MT_SLOT, slot), (EV_ABS, ABS_MT_POSITION_X, round(x * A_MM)),
                       (EV_ABS, ABS_MT_POSITION_Y, round(y * A_MM))]
        if self.fingers:
            events += [(EV_ABS, ABS_X, round(self.fingers[0][0] * A_MM)), (EV_ABS, ABS_Y, round(self.fingers[0][1] * A_MM))]
        self.send(*events)

    def down(self, *at):
        self.fingers = list(at)
        events = [(EV_KEY, BTN_TOUCH, 1), (EV_KEY, BTN_TOOL_FINGER if len(at) == 1 else BTN_TOOL_DOUBLETAP, 1)]
        for slot in range(len(at)):
            self.touches += 1
            events += [(EV_ABS, ABS_MT_SLOT, slot), (EV_ABS, ABS_MT_TRACKING_ID, self.touches)]
        self.report(events)
        self.rest(80)

    def move(self, dx, dy, ms):
        start, steps = self.fingers, round(ms / 1000 / EVERY)
        for n in range(1, steps + 1):
            time.sleep(EVERY)
            self.fingers = [(x + dx * n / steps, y + dy * n / steps) for x, y in start]
            self.report()

    def rest(self, ms):
        for n in range(round(ms / 1000 / EVERY)):
            time.sleep(EVERY)
            # (A report with nothing new is none: the kernel drops what does not change.)
            self.report([(EV_KEY, BTN_TOUCH, 1)])

    def lift(self):
        events = []
        for slot in range(len(self.fingers)):
            events += [(EV_ABS, ABS_MT_SLOT, slot), (EV_ABS, ABS_MT_TRACKING_ID, -1)]
        count = BTN_TOOL_FINGER if len(self.fingers) == 1 else BTN_TOOL_DOUBLETAP
        self.fingers = []
        self.send(*events, (EV_KEY, BTN_TOUCH, 0), (EV_KEY, count, 0))

    def click(self, down):
        self.send((EV_KEY, BTN_LEFT, int(down)))


def run(card, target, rt):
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

    keys = idc.keyboard("rouge-check-keyboard")
    mouse = idc.mouse("rouge-check-mouse")
    one, two = Pad("rouge-check-pad-one"), Pad("rouge-check-pad-two")
    other = Pad("rouge-check-pad-other", resolution=0)
    made = [one, two, other]
    comp = seat = probe = None
    path = ""
    try:
        comp, ctl, path = idc.start(card, target, rt, env)

        def readers():
            said = hc.ask(ctl, {"cmd": "pad_reader"})
            return {p["device"]: p["reader"] for p in said["pads"]}

        def pad(device):
            return next((p for p in hc.ask(ctl, {"cmd": "pad_reader"})["pads"] if p["device"] == device.node), None)

        def library():
            return len(hc.ask(ctl, {"cmd": "touchpad"})["touchpad"]["devices"])

        def switch(on, device=None):
            asked = {"cmd": "set_pad_reader", "on": on}
            if device:
                asked["device"] = device.node
            said = hc.ask(ctl, asked)
            assert said["ok"], said

        def becomes(want, what):
            ok = hc.wait_for(lambda: readers() == {d.node: r for d, r in want.items()}, 10)
            check(ok, f"{what}: {readers()}")

        def at():
            return hc.ask(ctl, {"cmd": "input"})["at"]

        def over(want=(400, 350)):
            """The mouse brings the pointer over the window again."""
            for _ in range(200):
                off = [w - a for w, a in zip(want, at())]
                if max(map(abs, off)) < 40:
                    return
                mouse.send((idc.EV_REL, idc.REL_X, round(max(-15, min(15, off[0] / 4)))),
                           (idc.EV_REL, idc.REL_Y, round(max(-15, min(15, off[1] / 4)))))
                time.sleep(0.02)
            check(False, f"the pointer does not come back: {at()}")

        def moves(device, what, should):
            over()
            before = at()
            device.down((30, 30))
            device.move(25, 8, 200)
            device.lift()
            time.sleep(0.2)
            check((at() != before) == should, f"{what}: the pointer {'moves' if should else 'stays'} ({before} to {at()})")

        def reads(device, what):
            before = pad(device)["frames"]
            device.down((30, 30))
            device.move(10, 0, 80)
            device.lift()
            ok = hc.wait_for(lambda: pad(device)["frames"] >= before + 12, 5)
            check(ok, f"{what}: our reader has its frames ({before} to {pad(device)['frames']})")

        becomes({one: "library", two: "library", other: "library"}, "with no switch every pad is the input library's")
        check(hc.ask(ctl, {"cmd": "pad_reader"})["all"] is False and library() == 3, f"off, and the library has all three: {library()}")
        check(all(d.node in idc.held(comp.pid) for d in made), f"all are open: {idc.held(comp.pid)}")
        moves(one, "with no switch", True)

        cenv = dict(env, WAYLAND_DISPLAY="wayland-t", PROBE_CONTROL=ctl)
        probe = hc.Probe(target, cenv)
        probe("toplevel 900 700 3355aa")
        time.sleep(0.5)
        mouse.send((idc.EV_REL, idc.REL_X, 1))
        words = lambda: probe("pointer").split()  # noqa: E731
        check(hc.wait_for(lambda: int(words()[1]) > 0, 5), f"the pointer is over a window: {words()}")

        # What the library itself does as a pad with a button down is unplugged.
        held_down = Pad("rouge-check-pad-held")
        time.sleep(0.5)
        held_down.down((50, 30))
        before = int(words()[3])
        held_down.click(True)
        hc.wait_for(lambda: int(words()[3]) == before + 1, 5)
        held_down.destroy()
        check(hc.wait_for(lambda: int(words()[3]) == before + 2, 5), f"unplugged with its button down, it is released: {before} then {words()}")

        # A held button ends as the pad changes hands.
        over()
        one.down((50, 30))
        before = int(words()[3])
        one.click(True)
        check(hc.wait_for(lambda: int(words()[3]) == before + 1, 5), "a press on the library's pad reaches the window")
        switch(True, one)
        check(hc.wait_for(lambda: int(words()[3]) == before + 2, 5), f"and is released as the pad is handed over: {words()}")
        one.click(False)
        one.lift()
        becomes({one: "ours", two: "library", other: "library"}, "one pad is switched alone")
        check(library() == 2, f"the library has the two others: {library()}")
        moves(one, "ours", True)
        moves(two, "beside it the library's", True)
        reads(one, "ours")
        switch(False, one)
        becomes({one: "library", two: "library", other: "library"}, "and back")
        moves(one, "handed back", True)

        # A scroll in progress ends too.
        over()
        probe("scrolled-reset")
        one.down((45, 30), (60, 30))
        one.move(0, 12, 200)
        one.rest(60)
        stops = int(words_of(probe("scrolled"))[4])
        amount = float(words_of(probe("scrolled"))[2])
        check(amount != 0 and stops == 0, f"two fingers scroll the window: {probe('scrolled')}")
        switch(True)
        check(hc.wait_for(lambda: int(words_of(probe("scrolled"))[4]) > 0, 5), f"the scroll is stopped as the pad is handed over: {probe('scrolled')}")
        one.lift()
        becomes({one: "ours", two: "ours", other: "library"}, "all are switched, but the one without a resolution")
        check("resolution" in (pad(other)["why_not"] or ""), f"and why is said: {pad(other)}")
        check(pad(one)["built_in"] is True, f"what udev says of where a pad is: {pad(one)}")
        moves(other, "the one that is not ours", True)
        reads(one, "ours")
        reads(two, "the second too")
        # Fingers and a button down as it is handed to us and back.
        over()
        one.down((50, 30))
        before = int(words()[3])
        one.click(True)
        check(hc.wait_for(lambda: int(words()[3]) == before + 1, 5), f"a press on our pad reaches the window: {words()}")
        switch(False)
        one.click(False)
        one.lift()
        time.sleep(0.3)
        becomes({one: "library", two: "library", other: "library"}, "switched off, all are the library's")
        check(int(words()[3]) == before + 2, f"a button held at the hand-over is released once and presses nothing: {words()}")
        one.down((50, 30))
        one.click(True)
        one.click(False)
        one.lift()
        check(hc.wait_for(lambda: int(words()[3]) == before + 4, 5), f"and the next click of the handed-back pad is one press and one release: {words()}")
        moves(one, "and it works", True)
        switch(True)

        # A fault is one pad's.
        one.down((30, 30))
        one.fingers = [(WIDE + 20, 30)]
        one.report()
        one.lift()
        becomes({one: "library", two: "ours", other: "library"}, "a position outside the range hands that pad back")
        check(pad(one)["fault"] == "a position outside its range", f"with its fault: {pad(one)}")
        moves(one, "the library has it", True)
        reads(two, "the other stays ours")
        check(idc.logged(path, "a touchpad goes back to the input library") == 1, "one line in the log")
        switch(True, one)
        becomes({one: "ours", two: "ours", other: "library"}, "switched on again, it is ours")

        two.down((30, 30))
        two.touches += 1
        two.send((EV_ABS, ABS_MT_SLOT, 1), (EV_ABS, ABS_MT_TRACKING_ID, two.touches - 1),
                 (EV_ABS, ABS_MT_POSITION_X, 50 * A_MM), (EV_ABS, ABS_MT_POSITION_Y, 30 * A_MM))
        becomes({one: "ours", two: "library", other: "library"}, "one tracking id on two contacts hands that pad back")
        two.send((EV_ABS, ABS_MT_SLOT, 1), (EV_ABS, ABS_MT_TRACKING_ID, -1))
        two.lift()
        switch(True, two)

        # Events lost again and again.
        one.down((10, 10))
        for n in range(4):
            comp.send_signal(signal.SIGSTOP)
            for step in range(600):
                one.fingers = [(10 + step % 50, 10 + n)]
                one.report()
            comp.send_signal(signal.SIGCONT)
            time.sleep(0.3)
            if n == 2:
                check(readers()[one.node] == "ours", f"three losses are read back: {pad(one)}")
        one.lift()
        becomes({one: "library", two: "ours", other: "library"}, "the fourth loss in ten seconds hands the pad back")
        check(pad(one)["fault"] == "events lost again and again", f"with its fault: {pad(one)}")
        switch(True, one)

        # Pads come and go.
        late = Pad("rouge-check-pad-late")
        made.append(late)
        becomes({one: "ours", two: "ours", other: "library", late: "ours"}, "one plugged in while switched on is ours")
        late.down((30, 30))
        late.click(True)
        late.move(10, 0, 80)
        late.destroy()
        made.remove(late)
        becomes({one: "ours", two: "ours", other: "library"}, "unplugged in the middle of a stroke it is gone")
        check(late.node not in idc.held(comp.pid), f"and closed: {idc.held(comp.pid)}")
        again = Pad("rouge-check-pad-late")
        made.append(again)
        becomes({one: "ours", two: "ours", other: "library", again: "ours"}, "plugged in again")
        reads(again, "and read")
        again.destroy()
        made.remove(again)
        gone = Pad("rouge-check-pad-gone")
        gone.destroy()
        check(hc.wait_for(lambda: gone.node not in readers(), 5) and comp.poll() is None, "one gone as soon as it came leaves nothing")

        # A pause ends it, and a return begins it again.
        one.down((30, 30))
        one.click(True)
        seat = idc.Seat(target, env)
        check(seat.takes(keys), "the session pauses")
        check(hc.wait_for(lambda: idc.held(comp.pid) == [], 10), f"paused, nothing is open, ours neither: {idc.held(comp.pid)}")
        one.click(False)
        one.lift()
        seat.end()
        becomes({one: "ours", two: "ours", other: "library"}, "the switch holds over a pause")
        reads(one, "after the return")
        reads(two, "after the return, the second")
        want = hc.wait_for(lambda: idc.held(comp.pid) == idc.reference(target), 10)
        check(want, f"every device is open again: {idc.held(comp.pid)}")
        switch(False)
        becomes({one: "library", two: "library", other: "library"}, "switched off at the end")
        moves(two, "and it works", True)
    finally:
        if probe:
            probe.p.kill()
            probe.close()
        if seat:
            seat.end()
        if comp:
            comp.send_signal(signal.SIGCONT)
            idc.stop(comp)
        if path and (counts["FAIL"] or not counts["PASS"]):
            for line in open(path, errors="replace").read().splitlines()[-40:]:
                print("   log:", line[:300])


def words_of(line):
    # "axis H V stops S discrete DH DV sources A,B"
    return line.split()


def main():
    args = argparse.ArgumentParser()
    args.add_argument("--target", default="target/checked")
    a = args.parse_args()
    card = next((c for c in sorted(glob.glob("/dev/dri/card*"))
                 if "vkms" in os.path.realpath(f"/sys/class/drm/{os.path.basename(c)}/device")), None)
    why = "no virtual card" if card is None else None if os.access("/dev/uinput", os.W_OK) else "no uinput"
    if why is None and subprocess.run(["sudo", "-n", "true"], capture_output=True).returncode != 0:
        why = "no sudo"
    if why is None:
        with tempfile.TemporaryDirectory() as rt:
            try:
                run(card, os.path.abspath(a.target), rt)
            except Exception as e:
                check(False, f"{type(e).__name__}: {e}")
    if why:
        print(f"UNJUDGED pad reader: {why}, nothing was checked")
        return 0
    ok = counts["FAIL"] == 0 and counts["PASS"] > 0
    print(f"{'PASS' if ok else 'FAIL'} pad reader: {counts['PASS']} PASS, {counts['FAIL']} FAIL")
    return 0 if ok else 1


# (pad-join-check.py takes the pads from here.)
if __name__ == "__main__":
    sys.exit(main())
