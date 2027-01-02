#!/usr/bin/env python3
"""Every input device the input library's udev backend takes is taken by the compositor, which
follows udev itself and hands the library one device at a time (T3195), on a virtual card (vkms)
with devices made in software (uinput).

The reference is the udev backend itself (`input-oracle list`, a program beside the compositor's).
What the compositor has open is read from /proc. Compared: at the start, a device that cannot be
opened, a device plugged in and out, udev telling of one again, a pause (another client of the seat
takes it), a return, and a return that had to be tried again. That the keyboard still reaches the
compositor after each return is shown by its next switch of session; the mouse by the pointer.

It needs what lights-check.py needs, a seatd that has just started, and `sudo -n` (the reference opens the devices itself).
Ends 0 with PASS lines, 1 with a FAIL line, and 0 with one UNJUDGED line where there is no virtual
card, no uinput or no sudo. The last line says which.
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
EV_SYN, EV_KEY, EV_REL, EV_ABS, EV_SW = 0, 1, 2, 3, 5
REL_X, REL_Y, SW_LID = 0, 1, 0
KEY_LEFTCTRL, KEY_LEFTALT, KEY_F1 = 29, 56, 59
BTN_LEFT, BTN_RIGHT = 0x110, 0x111
UI_DEV_CREATE, UI_DEV_DESTROY, UI_DEV_SETUP = 0x5501, 0x5502, 0x405C5503
UI_SET_EVBIT, UI_SET_KEYBIT, UI_SET_RELBIT, UI_SET_SWBIT = 0x40045564, 0x40045565, 0x40045566, 0x4004556D
EVENT = "llHHi"

counts = {"PASS": 0, "FAIL": 0}


def check(ok, what):
    counts["PASS" if ok else "FAIL"] += 1
    print(f"{'PASS' if ok else 'FAIL'} {what} (T3195)", flush=True)


def settle():
    subprocess.run(["udevadm", "settle", "--timeout=10"], check=False)


def node_of(fd, name):
    """The event node of the uinput device on `fd`, once udev is done with it."""
    # UI_GET_SYSNAME(64): the input device's name, whose folder holds the event node's.
    said = bytearray(64)
    fcntl.ioctl(fd, 0x8040552C, said)
    parent = f"/sys/devices/virtual/input/{said.split(bytes(1))[0].decode()}"
    assert hc.wait_for(lambda: glob.glob(f"{parent}/event*"), 10), f"{name} gets no event node"
    settle()
    return os.path.basename(glob.glob(f"{parent}/event*")[0])


class Device:
    """A device made in software. `bits` is {the ioctl that declares: the codes}."""

    def __init__(self, name, bits):
        self.fd = os.open("/dev/uinput", os.O_WRONLY | os.O_CLOEXEC)
        kinds = {UI_SET_KEYBIT: EV_KEY, UI_SET_RELBIT: EV_REL, UI_SET_SWBIT: EV_SW}
        for what, codes in bits.items():
            fcntl.ioctl(self.fd, UI_SET_EVBIT, kinds[what])
            for code in codes:
                fcntl.ioctl(self.fd, what, code)
        fcntl.ioctl(self.fd, UI_DEV_SETUP, struct.pack("4H80sI", 0x18, 1, 1, 1, name.encode(), 0))
        fcntl.ioctl(self.fd, UI_DEV_CREATE)
        self.node = node_of(self.fd, name)

    def send(self, *events):
        os.write(self.fd, b"".join(struct.pack(EVENT, 0, 0, *e) for e in [*events, (EV_SYN, 0, 0)]))

    def keys(self, *codes):
        """All down, one after another, and up again."""
        for code in codes:
            self.send((EV_KEY, code, 1))
            time.sleep(0.02)
        for code in reversed(codes):
            self.send((EV_KEY, code, 0))
            time.sleep(0.02)

    def switch_session(self, n):
        self.keys(KEY_LEFTCTRL, KEY_LEFTALT, KEY_F1 + n - 1)

    def destroy(self):
        fcntl.ioctl(self.fd, UI_DEV_DESTROY)
        os.close(self.fd)
        settle()


def keyboard(name):
    return Device(name, {UI_SET_KEYBIT: range(1, 128)})


def mouse(name):
    return Device(name, {UI_SET_KEYBIT: (BTN_LEFT, BTN_RIGHT), UI_SET_RELBIT: (REL_X, REL_Y)})


def held(pid):
    """The event nodes the process has open (a copy of a device is the same one). Root reads them:
    the compositor lets nobody else (PR_SET_DUMPABLE)."""
    said = subprocess.run(["sudo", "-n", "find", f"/proc/{pid}/fd", "-lname", "/dev/input/event*", "-printf", "%l\\n"],
                          capture_output=True, text=True, timeout=30, check=True)
    return sorted({os.path.basename(line.split()[0]) for line in said.stdout.splitlines()})


def reference(target):
    said = subprocess.run(["sudo", "-n", f"{target}/examples/input-oracle", "list"], capture_output=True, text=True, timeout=60)
    assert said.returncode == 0, f"the reference: {said.stderr.strip()}"
    return sorted(said.stdout.split())


class Seat:
    """The other client of the seat, to which the session is switched away. It is the seat's
    session until it ends, which gives the seat back to the compositor."""

    def __init__(self, target, env):
        self.p = subprocess.Popen([f"{target}/examples/input-oracle", "seat"], env=env, stdin=subprocess.PIPE,
                                  stdout=subprocess.PIPE, text=True)
        self.said = []
        threading.Thread(target=lambda: [self.said.append(line.strip()) for line in self.p.stdout], daemon=True).start()
        assert hc.wait_for(lambda: self.said, 10), "the other client does not start"

    def takes(self, keys):
        """The keyboard asks for it. Its number is not known (seatd counts every client it ever
        had, from 0), so each is pressed in turn: the reason the check wants a seatd of its own."""
        for n in range(1, 11):
            keys.switch_session(n)
            if hc.wait_for(lambda: "active" in self.said, 0.5):
                return True
        return False

    def end(self):
        # A moment first, as a person takes: the compositor closes its devices after it is told it
        # lost the session, and is to have finished before it is given back.
        time.sleep(2)
        self.p.kill()
        self.p.wait()


def start(card, target, rt, env):
    path = os.path.join(rt, f"log-{time.monotonic_ns()}")
    log = open(path, "w")
    comp = subprocess.Popen(
        [f"{target}/rouge-compositor", "--renderer", "gles", "--drm-device", card, "--socket", "wayland-t",
         "--control", "--start", "open", "--no-shell-folders", "--wallpaper", "none"],
        env=env, stdout=log, stderr=log)
    ctl = os.path.join(rt, "wayland-t.control")
    assert hc.wait_for(lambda: os.path.exists(ctl), 30), "the compositor does not start"
    assert hc.ask(ctl, {"cmd": "info"}, 30)["ok"]
    return comp, ctl, path


def stop(comp):
    comp.send_signal(signal.SIGTERM)
    try:
        comp.wait(15)
    except subprocess.TimeoutExpired:
        comp.kill()
        comp.wait()


def logged(path, words):
    return open(path, errors="replace").read().count(words)


def same(comp, target, when):
    """It has open, once each, exactly what the reference takes."""
    want = reference(target)
    ok = hc.wait_for(lambda: held(comp.pid) == want, 10)
    ended = "" if comp.poll() is None else f" (the compositor has ended: {comp.returncode})"
    check(ok, f"{when}: it has open what the udev backend takes: {len(want)} devices, {held(comp.pid)} against {want}{ended}")
    return want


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

    keys = keyboard("rouge-check-keyboard")
    rat = mouse("rouge-check-mouse")
    lid = Device("rouge-check-lid", {UI_SET_SWBIT: (SW_LID,)})
    gone = keyboard("rouge-check-gone")
    # Its node goes, udev still tells of it: gone by the time it is opened.
    subprocess.run(["sudo", "-n", "rm", f"/dev/input/{gone.node}"], check=True)
    comp = seat = None
    logs = []
    try:
        comp, ctl, path = start(card, target, rt, env)
        logs.append(path)
        want = same(comp, target, "at the start")
        check(all(d.node in want for d in (keys, rat, lid)) and gone.node not in want,
              f"the keyboard, the mouse and the lid are among them, the one whose node is gone is not: {want}")
        check(logged(path, f"/dev/input/{gone.node}") == 1,
              "the one that cannot be opened is named in one line")

        def at():
            return hc.ask(ctl, {"cmd": "input"})["at"]

        def moves(what):
            before = at()
            rat.send((EV_REL, REL_X, 40), (EV_REL, REL_Y, 20))
            check(hc.wait_for(lambda: at() != before, 5), f"{what}: the mouse moves the pointer")

        moves("at the start")

        late = keyboard("rouge-check-late")
        want = same(comp, target, "a keyboard plugged in")
        check(late.node in want, "it is among them")
        subprocess.run(["sudo", "-n", "udevadm", "trigger", "--action=add", f"/sys/class/input/{late.node}"], check=True)
        settle()
        time.sleep(0.5)
        same(comp, target, "udev telling of it again")
        late.destroy()
        want = same(comp, target, "and unplugged")
        check(late.node not in want, "it is gone")

        def leaves(what):
            nonlocal seat
            seat = Seat(target, env)
            # (The keys reach the compositor, which asks for the other session.)
            check(seat.said[0] == "ready paused" and seat.takes(keys), f"{what}: the keyboard switches to the other session: {seat.said}")
            check(hc.wait_for(lambda: held(comp.pid) == [], 10), f"{what}: paused, it has no input device open: {held(comp.pid)}")

        def returns():
            seat.end()

        leaves("a pause")
        away = keyboard("rouge-check-away")
        time.sleep(0.5)
        check(held(comp.pid) == [], f"one plugged in meanwhile is not opened: {held(comp.pid)}")
        returns()
        want = same(comp, target, "after the return")
        check(away.node in want, "with the one plugged in meanwhile")
        moves("after the return")
        away.destroy()
        same(comp, target, "unplugged after the return")

        # The keyboard after a return: it switches away again.
        leaves("a second pause")
        returns()
        same(comp, target, "after the second return")

        stop(comp)
        time.sleep(0.5)
        if os.path.exists(ctl):
            os.unlink(ctl)

        comp, ctl, path = start(card, target, rt, dict(env, ROUGE_COMPOSITOR_TEST_INPUT_REFUSE="2"))
        logs.append(path)
        same(comp, target, "a start with a refusal planted for the return")
        leaves("before the return that fails")
        returns()
        same(comp, target, "after a return tried three times")
        check(logged(path, "taking the session back failed (input failed") == 2, "the two failures are in the log")
        moves("after the return tried again")
        leaves("a pause after it")
        returns()
        same(comp, target, "after that one")
    finally:
        if seat:
            seat.end()
        if comp:
            stop(comp)
        gone.destroy()
        if counts["FAIL"] or not counts["PASS"]:
            for path in logs:
                for line in open(path, errors="replace").read().splitlines()[-40:]:
                    print("   log:", line[:300])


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
        print(f"UNJUDGED input devices: {why}, nothing was checked")
        return 0
    ok = counts["FAIL"] == 0 and counts["PASS"] > 0
    print(f"{'PASS' if ok else 'FAIL'} input devices: {counts['PASS']} PASS, {counts['FAIL']} FAIL")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
