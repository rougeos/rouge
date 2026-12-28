#!/usr/bin/env python3
"""The word that a frame is on the screen, `STATUS=shown N` (T1276, T1934), on a virtual card.

Two compositors share the card as two sessions do on a computer: each in a login session of its
own on a virtual terminal, with logind, one started in front and one behind it. The check switches
between the terminals, and each compositor has a socket in the service manager's place.

Run as root (`sudo`): it makes login sessions, switches terminals and reads the kernel's trace,
which says when the card showed a frame. It needs the vkms card, as scanout-check.py does.

Then what a session costs that has another one in front (T2314; unseen.rs): ten apps in the first, six
of them drawing at every word that they may, and the second in front for a while.

Ends 0 with PASS lines, 1 with a FAIL line, and 0 with one UNJUDGED line where there is no virtual
card, no terminal or no trace. The last line says which.
"""

import argparse
import fcntl
import glob
import os
import re
import shutil
import signal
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


class Accounts:
    """In the account service's place, which this machine has not: it answers, and nothing more. (With none a
    compositor looks for it every five seconds.)"""

    def __init__(self):
        self.path, self.kept = "/run/rouge/accounts-check", []
        os.makedirs(os.path.dirname(self.path), exist_ok=True)
        self.listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        self.listener.bind(self.path)
        self.listener.listen(8)
        threading.Thread(target=self.serves, daemon=True).start()

    def serves(self):
        while True:
            try:
                self.kept.append(self.listener.accept()[0])
                self.kept[-1].sendall(b'{"answer":"ready"}\n')
            except OSError:
                return

    def end(self):
        self.listener.close()
        os.unlink(self.path)


class App:
    """examples/test-client: a window, which draws at each word that it may if it `draws`."""

    def __init__(self, clients, rt, session, i, draws):
        self.file = os.path.join(rt, f"app-{i}")
        env = dict(os.environ, XDG_RUNTIME_DIR="/run/user/0", WAYLAND_DISPLAY=f"wayland-{session.name}")
        with open(self.file, "w") as f:
            self.p = subprocess.Popen([os.path.join(clients, "test-client"), "300", "200", f"3355{i:x}0", f"app {i}", *(["animate"] if draws else [])], env=env, stdout=f)

    def words(self):
        return read(self.file).count("frame ")

    def end(self):
        self.p.kill()
        self.p.wait()


class Session:
    """One compositor, and what it told the service manager's socket, with the time."""

    # The piece never draws, so READY=1 waits to its bound, past the first frame.
    OPTIONS = "--start open --no-shell-folders --shell 'sleep 600'"

    def __init__(self, card, rt, name, vt, tools, env=(), program="rouge-compositor", options=OPTIONS):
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
                 f"StandardError=append:{self.log}", "CapabilityBoundingSet=", "RuntimeMaxSec=240", "TimeoutStopSec=5", "SendSIGHUP=yes"]
        env = ["XDG_SESSION_TYPE=wayland", "XDG_SESSION_CLASS=user", "LIBSEAT_BACKEND=logind", "NO_COLOR=1",
               f"NOTIFY_SOCKET={note.getsockname()}", f"STATE_DIRECTORY={rt}", *env]
        command = (f"PATH={tools}:$PATH; export PATH; exec {tools}/{program} --renderer gles --drm-device {card} "
                   f"--socket wayland-{name} {options}")
        subprocess.run(["systemd-run", "--quiet", "--no-block", f"--unit={self.unit}", *(f"-p{p}" for p in props),
                        *(f"--setenv={e}" for e in env), "/bin/sh", "-c", command], check=True)

    def statuses(self):
        return [line.removeprefix("STATUS=") for _, line in self.said if line.startswith("STATUS=")]

    def at(self, line):
        return next((at for at, said in self.said if said == line), None)

    def has(self, line, timeout=10):
        return bool(wait_for(lambda: self.at(line) is not None, timeout))

    def property(self, name):
        """What the login service has of its session, found by its terminal."""
        show = lambda what, *of: subprocess.run(["loginctl", "show-session", *of, "--value", "-p", what], capture_output=True, text=True).stdout.strip()
        ids = subprocess.run(["loginctl", "list-sessions", "--no-legend"], capture_output=True, text=True).stdout
        return next((show(name, line.split()[0]) for line in ids.splitlines() if show("VTNr", line.split()[0]) == str(self.vt)), None)

    def cost(self):
        """How often the kernel woke it, all its threads, and the processor time it took, in ms."""
        pid = subprocess.run(["systemctl", "show", "--value", "-p", "MainPID", self.unit], capture_output=True, text=True).stdout.strip()
        woken = sum(int(re.search(r"^voluntary_ctxt_switches:\s+(\d+)", read(f), re.M).group(1)) for f in glob.glob(f"/proc/{pid}/task/*/status"))
        ticks = sum(int(n) for n in read(f"/proc/{pid}/stat").rsplit(") ", 1)[1].split()[11:13])
        return woken, ticks * 1000 // os.sysconf("SC_CLK_TCK")

    def runs(self):
        return subprocess.run(["systemctl", "is-active", "--quiet", self.unit]).returncode == 0

    def end(self):
        subprocess.run(["systemctl", "stop", self.unit], capture_output=True)


def behind(first, second, clients, rt, seconds):
    """What the first costs behind the second, with ten apps, and its way back."""
    apps = []

    def over(seconds):
        """In that time: the words to each app that draws, and the session's cost."""
        was = [a.words() for a in apps[4:]], first.cost()
        time.sleep(seconds)
        now = [a.words() for a in apps[4:]], first.cost()
        return [b - a for a, b in zip(was[0], now[0])], *(b - a for a, b in zip(was[1], now[1]))

    try:
        for i in range(10):
            apps.append(App(clients, rt, first, i, i >= 4))
        assert wait_for(lambda: all("drew" in read(a.file) for a in apps), 10), "the apps do not come"
        time.sleep(1)
        words, woken, ms = over(3)
        check(max(words) > 60, f"in front, in 3 s: the apps that draw had {words} words, the kernel woke the first {woken} times, {ms} ms of the processor (set-up)")
        check(first.property("IdleHint") == "no", f"in front the login service has not been told that nobody is there: {first.property('IdleHint')}")
        n = len(second.statuses())
        switch(second.vt)
        assert wait_for(lambda: len(second.statuses()) > n, 10), "the second does not come"
        check(wait_for(lambda: first.property("IdleHint") == "yes", 2) and second.property("IdleHint") == "no",
              f"behind it is told at once, and in front it is taken back: {first.property('IdleHint')}, {second.property('IdleHint')}")
        time.sleep(1.5)
        words, woken, ms = over(seconds)
        check(all(seconds - 1 <= n <= seconds + 1 for n in words), f"behind, in {seconds} s: each app that draws goes on, one word a second: {words}")
        # (Each of the six answers its word, and what an answer wakes is not our own waking.)
        check(woken <= seconds * 4, f"and the kernel woke the first {woken} times, {ms} ms of the processor")
        for a in apps:
            a.p.send_signal(signal.SIGSTOP)
        time.sleep(1.5)
        _, woken, ms = over(10)
        check(woken <= 2, f"once no app asks any more, in 10 s: woken {woken} times, {ms} ms of the processor")
        for a in apps:
            a.p.send_signal(signal.SIGCONT)
        n = len(first.statuses())
        ordered = switch(first.vt)
        is_back = wait_for(lambda: len(first.statuses()) > n, 10)
        check(is_back, f"back in front, its first picture is on the screen {(first.at('STATUS=' + first.statuses()[-1]) - ordered) * 1000:.0f} ms after the order, with ten apps")
        time.sleep(0.5)
        words, *_ = over(2)
        check(max(words) > 40, f"and its apps draw at the screen's pace again: {words} in 2 s")
        check(first.property("IdleHint") == "no", f"and the login service is told that somebody may be there: {first.property('IdleHint')}")
    finally:
        for a in apps:
            a.end()


def sign_in_screens(card, checked, rt, tools, shim, start):
    """READY=1 of a sign-in screen waits for its first finished frame (T1631), and not where none can come."""
    greeter = ["XDG_SESSION_CLASS=greeter"]
    behind = start("greeter-behind", VTS[1], [*greeter, f"LD_PRELOAD={shim}"], options="--start locked --no-shell-folders")
    ready = behind.has("READY=1", 30)
    time.sleep(0.5)
    check(ready and "another session is in front" in read(behind.log) and not any(s.startswith("shown") for s in behind.statuses()),
          f"a sign-in screen that starts behind another session is ready with no frame: {[line for _, line in behind.said]}")
    behind.end()

    # A program that never draws holds the first finished frame back for a second. In that second
    # another terminal comes to the front.
    shutil.copy(os.path.join(checked, "rouge-compositor"), os.path.join(tools, "with-hooks"))
    pieces, picture = os.path.join(rt, "shell.d"), os.path.join(rt, "splash.bmp")
    os.mkdir(pieces, 0o755)
    put(os.path.join(pieces, "draws.shell"), "command = /usr/bin/sleep 600\nlock = yes\n")
    subprocess.run([sys.executable, "-I", os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../os/files/splash/make-splash"), picture], check=True)
    front = start("greeter-front", VTS[0], [*greeter, f"ROUGE_COMPOSITOR_TEST_EARLY_PICTURE={picture}"], program="with-hooks",
                  options=f"--start locked --shell-folders {pieces}")
    is_there = wait_for(lambda: os.path.exists(front.log) and "the first commit is on the screen" in read(front.log), 30)
    early, ordered = front.at("READY=1"), switch(VTS[1])
    ready = front.has("READY=1", 5)
    check(is_there and early is None and ready and "(another session is in front)" in read(front.log),
          f"one that goes behind before its first finished frame is ready then: {(front.at('READY=1') or 0) - ordered:.3f} s after the order")
    front.end()


def run(card, target, checked, rt, clients, seconds):
    tools = os.path.join(rt, "bin")
    os.mkdir(tools, 0o700)
    put(os.path.join(tools, "systemctl"), "#!/bin/sh\nexit 0\n")
    os.chmod(os.path.join(tools, "systemctl"), 0o755)
    # A copy of the program: root without its rights cannot reach into another person's folders.
    shutil.copy(os.path.join(target, "rouge-compositor"), tools)
    shim = os.path.join(tools, "stays-behind.so")
    subprocess.run(["cc", "-shared", "-fPIC", "-o", shim, "-x", "c", "-", "-x", "none", "-l:libsystemd.so.0"], input=STAYS_BEHIND, text=True, check=True)
    sessions, accounts = [], Accounts()

    def start(name, vt, env=(), **more):
        sessions.append(Session(card, rt, name, vt, tools, env, **more))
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
        check(second.property("IdleHint") == "yes", f"but that nobody is there, to the login service: {second.property('IdleHint')}")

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
        if os.path.exists(os.path.join(clients, "test-client")):
            behind(first, second, clients, rt, seconds)
        else:
            print(f"UNJUDGED behind: no test-client in {clients}")
        assert first.runs() and second.runs(), "a compositor has ended"
        second.end()
        first.end()
        switch(VTS[0])
        sign_in_screens(card, checked, rt, tools, shim, start)
    finally:
        for session in sessions:
            session.end()
        accounts.end()
        if counts["FAIL"] or not counts["PASS"]:
            for session in sessions:
                said = subprocess.run(["journalctl", "-u", session.unit, "-n", "8", "--no-pager", "-o", "cat"], capture_output=True, text=True).stdout
                for line in said.splitlines() + (read(session.log).splitlines()[:25] if os.path.exists(session.log) else []):
                    print(f"   {session.name}:", line[:300])


def main():
    args = argparse.ArgumentParser()
    args.add_argument("--target", default="target/checked")
    args.add_argument("--clients", default="target/checked/examples", help="the folder of test-client")
    args.add_argument("--seconds", type=int, default=10, help="how long the first is watched behind the second")
    args.add_argument("--checked", default="target/checked", help="where the build with the checks' hooks is")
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
                run(card, os.path.abspath(a.target), os.path.abspath(a.checked), rt, os.path.abspath(a.clients), a.seconds)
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
