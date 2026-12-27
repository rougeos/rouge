#!/usr/bin/env python3
"""The word that a frame is on the screen, `STATUS=shown N` (T1276, T1934), on a virtual card.

Two compositors share the card as two sessions do on a computer: each in a login session of its
own on a virtual terminal, with logind, one started in front and one behind it. The check switches
between the terminals, and each compositor has a socket in the service manager's place.

Run as root (`sudo`): it makes login sessions, switches terminals and reads the kernel's trace,
which says when the card showed a frame. It needs the vkms card, as scanout-check.py does.

Ends 0 with PASS lines, 1 with a FAIL line, and 0 with one UNJUDGED line where there is no virtual
card, no terminal or no trace. The last line says which.
"""

import argparse
import fcntl
import glob
import os
import re
import shutil
import socket
import struct
import subprocess
import sys
import tempfile
import threading
import time

TRACE = "/sys/kernel/tracing/instances/rouge-shown"
# Terminals that nothing on a test machine uses.
VTS = (9, 10)
# libseat before 0.9 (Ubuntu 24.04's) asks logind to bring its session to the front as it opens the
# seat, which ours on the base does not do. The second is started with this in front of that call.
STAYS_BEHIND = r"""
#include <stdarg.h>
#include <stddef.h>
#include <string.h>
int sd_bus_call_methodv(void *, const char *, const char *, const char *, const char *, void *, void **, const char *, va_list);
int sd_bus_call_method(void *bus, const char *to, const char *path, const char *interface, const char *member,
                       void *error, void **reply, const char *types, ...) {
    if (!strcmp(member, "Activate")) {
        if (reply) *reply = NULL;
        return 0;
    }
    va_list ap;
    va_start(ap, types);
    int r = sd_bus_call_methodv(bus, to, path, interface, member, error, reply, types, ap);
    va_end(ap);
    return r;
}
"""

counts = {"PASS": 0, "FAIL": 0}


def check(ok, what):
    counts["PASS" if ok else "FAIL"] += 1
    print(f"{'PASS' if ok else 'FAIL'} {what}", flush=True)


def wait_for(pred, timeout):
    end = time.monotonic() + timeout
    while time.monotonic() < end and not pred():
        time.sleep(0.05)
    return pred()


def put(path, value):
    with open(path, "w") as f:
        f.write(value)


def read(path):
    with open(path, errors="replace") as f:
        return f.read()


def frames_shown():
    """When the card showed a frame, on the clock of time.monotonic()."""
    return [float(t) for t in re.findall(r" (\d+\.\d+): drm_vblank_event_delivered", read(f"{TRACE}/trace"))]


def terminal(request, argument):
    fd = os.open("/dev/tty0", os.O_RDWR | os.O_NOCTTY)
    try:
        return fcntl.ioctl(fd, request, argument)
    finally:
        os.close(fd)


def in_front():
    return struct.unpack("HHH", terminal(0x5603, bytes(6)))[0]  # VT_GETSTATE


def switch(vt):
    """Asks for terminal `vt`; the moment before it."""
    ordered = time.monotonic()
    terminal(0x5606, vt)  # VT_ACTIVATE
    return ordered


class Session:
    """One compositor, and what it told the service manager's socket, with the time."""

    def __init__(self, card, rt, name, vt, tools, env=()):
        self.name, self.vt, self.unit, self.said = name, vt, f"rouge-shown-{name}", []
        self.log = os.path.join(rt, name + ".log")
        note = socket.socket(socket.AF_UNIX, socket.SOCK_DGRAM)
        note.bind(os.path.join(rt, name + ".notify"))

        def listen():
            while True:
                lines = note.recv(4096).decode().splitlines()
                at = time.monotonic()
                self.said.extend((at, line) for line in lines)

        threading.Thread(target=listen, daemon=True).start()
        subprocess.run(["systemctl", "reset-failed", self.unit], capture_output=True)
        # A login session on its terminal, root with none of root's rights, so that the card is
        # refused to it as to a person's. Not `Type=notify`: the socket is the check's.
        props = ["User=root", "PAMName=login", f"TTYPath=/dev/tty{vt}", "StandardInput=tty-force", f"StandardOutput=append:{self.log}",
                 f"StandardError=append:{self.log}", "CapabilityBoundingSet=", "RuntimeMaxSec=120", "TimeoutStopSec=5", "SendSIGHUP=yes"]
        env = ["XDG_SESSION_TYPE=wayland", "XDG_SESSION_CLASS=user", "LIBSEAT_BACKEND=logind", "NO_COLOR=1",
               f"NOTIFY_SOCKET={note.getsockname()}", f"STATE_DIRECTORY={rt}", *env]
        # The piece never draws, so READY=1 waits to its bound, past the first frame.
        command = (f"PATH={tools}:$PATH; export PATH; exec {tools}/rouge-compositor --renderer gles --drm-device {card} "
                   f"--socket wayland-{name} --start open --control --no-shell-folders --shell 'sleep 600'")
        subprocess.run(["systemd-run", "--quiet", "--no-block", f"--unit={self.unit}", *(f"-p{p}" for p in props),
                        *(f"--setenv={e}" for e in env), "/bin/sh", "-c", command], check=True)

    def statuses(self):
        return [line.removeprefix("STATUS=") for _, line in self.said if line.startswith("STATUS=")]

    def at(self, line):
        return next((at for at, said in self.said if said == line), None)

    def has(self, line, timeout=10):
        return bool(wait_for(lambda: self.at(line) is not None, timeout))

    def runs(self):
        return subprocess.run(["systemctl", "is-active", "--quiet", self.unit]).returncode == 0

    def end(self):
        subprocess.run(["systemctl", "stop", self.unit], capture_output=True)


def run(card, target, rt):
    tools = os.path.join(rt, "bin")
    os.mkdir(tools, 0o700)
    put(os.path.join(tools, "systemctl"), "#!/bin/sh\nexit 0\n")
    os.chmod(os.path.join(tools, "systemctl"), 0o755)
    # A copy of the program: root without its rights cannot reach into another person's folders.
    shutil.copy(os.path.join(target, "rouge-compositor"), tools)
    shim = os.path.join(tools, "stays-behind.so")
    subprocess.run(["cc", "-shared", "-fPIC", "-o", shim, "-x", "c", "-", "-x", "none", "-l:libsystemd.so.0"], input=STAYS_BEHIND, text=True, check=True)
    sessions = []

    def start(name, vt, env=()):
        sessions.append(Session(card, rt, name, vt, tools, env))
        return sessions[-1]

    try:
        switch(VTS[0])
        assert wait_for(lambda: in_front() == VTS[0], 5), "no terminal of our own comes to the front"
        # One start that is not looked at: the first of all takes seconds, past READY=1's bound.
        warm = start("warm", VTS[0])
        assert warm.has("STATUS=shown 1", 60), f"no first frame at all: {warm.statuses()}"
        warm.end()
        switch(VTS[0])
        first = start("first", VTS[0])
        check(first.has("STATUS=shown 1", 30), f"a session that starts in front says shown 1: {first.statuses()}")
        check(first.has("READY=1"), "and it is ready")
        time.sleep(0.5)
        shown, ready = first.at("STATUS=shown 1"), first.at("READY=1")
        check(bool(shown and ready and shown < ready) and first.statuses() == ["shown 1"],
              f"READY=1, which came after it, leaves the word as it is: {first.statuses()}")
        check(any(t <= (shown or 0) for t in frames_shown()), "the card had shown a frame when it was said")

        second = start("second", VTS[1], [f"LD_PRELOAD={shim}"])
        assert second.has("READY=1", 30), "the second compositor is not ready"
        time.sleep(1)
        assert "another session is in front" in read(second.log), "the second did not start behind"
        check(not any(s.startswith("shown") for s in second.statuses()), f"a session started behind says no word: {second.statuses()}")

        def is_only(session, words):
            got = [s for s in session.statuses() if s.startswith("shown")]
            return got == [f"shown {n}" for n in words], got

        def turn(to, behind, its_words, n, is_flip):
            ordered = switch(to.vt)
            is_said = to.has(f"STATUS=shown {n}")
            check(is_said, f"brought to the front, the {to.name} says shown {n}: {to.statuses()}")
            if is_flip and is_said:
                after = to.at(f"STATUS=shown {n}") - ordered
                got = [t - ordered for t in frames_shown() if t >= ordered]
                check(any(t <= after for t in got),
                      f"a frame was on the screen first: the word {after:.4f} s after the order, the card's frames {[round(t, 4) for t in got[:4]]}")
            # Time for a word that should not come, and for the new session's input.
            time.sleep(1.5)
            ok, got = is_only(behind, its_words)
            check(ok, f"and the {behind.name}, behind, says nothing: {got}")

        # No session asked for a control socket: none is in the runtime folder they share, where
        # their Wayland sockets are (the plain build has none to give, plain-check.py).
        found = os.listdir("/run/user/0")
        check("wayland-first" in found and not [n for n in found if n.endswith(".control")],
              f"no control socket is made: {sorted(n for n in found if n.startswith('wayland'))}")

        turn(second, first, [1], 1, False)
        turn(first, second, [1], 2, True)
        turn(second, first, [1, 2], 2, True)
        turn(first, second, [1, 2], 3, True)
        assert first.runs() and second.runs(), "a compositor has ended"
    finally:
        for session in sessions:
            session.end()
        if counts["FAIL"] or not counts["PASS"]:
            for session in sessions:
                said = subprocess.run(["journalctl", "-u", session.unit, "-n", "8", "--no-pager", "-o", "cat"], capture_output=True, text=True).stdout
                for line in said.splitlines() + (read(session.log).splitlines()[:25] if os.path.exists(session.log) else []):
                    print(f"   {session.name}:", line[:300])


def main():
    args = argparse.ArgumentParser()
    args.add_argument("--target", default="target/checked")
    a = args.parse_args()
    card = next((c for c in sorted(glob.glob("/dev/dri/card*"))
                 if "vkms" in os.path.realpath(f"/sys/class/drm/{os.path.basename(c)}/device")), None)
    why = "no virtual card" if card is None else "not root" if os.geteuid() else None
    if why is None:
        try:
            os.makedirs(TRACE, exist_ok=True)
            put(f"{TRACE}/trace_clock", "mono")
            put(f"{TRACE}/events/drm/drm_vblank_event_delivered/enable", "1")
            back = in_front()
        except OSError as e:
            why = f"no terminal or no kernel trace ({e})"
    if why is None:
        with tempfile.TemporaryDirectory() as rt:
            try:
                run(card, os.path.abspath(a.target), rt)
            except Exception as e:
                check(False, f"{type(e).__name__}: {e}")
            finally:
                switch(back)
                os.rmdir(TRACE)
    if why:
        print(f"UNJUDGED shown: {why}, nothing was checked")
        return 0
    ok = counts["FAIL"] == 0 and counts["PASS"] > 0
    print(f"{'PASS' if ok else 'FAIL'} shown: {counts['PASS']} PASS, {counts['FAIL']} FAIL")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
