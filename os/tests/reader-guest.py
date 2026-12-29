#!/usr/bin/env python3
"""Integrity G48 (task T2423): the screen reader started by its unit speaks a window through the real
speech service, speaks again after the speech service was killed and after its unit was restarted, and ends
whole when it is killed itself.

Run as root in the TEST image, beside a person's graphical session:

    reader-guest.py USER       prints one line of JSON: the checks, and what was seen
    reader-guest.py app FIFO   the window that is read, run as the person

What the reader says is read from speech-dispatcher's own log, which a drop-in of this test turns on. No
key is pressed: the reader's keys need the compositor's side (T2603).
"""
import contextlib
import json
import os
import pwd
import re
import socket
import subprocess
import sys
import time

READER = "rouge-screen-reader.service"
SPEECH = "speech-dispatcher.service"
UNITS = (READER, "speech-dispatcher.socket", SPEECH)
DROPIN = "/run/systemd/user/speech-dispatcher.service.d/g48-log.conf"
APP = "g48-window"
DECOY = "g48-orca"
# What a program of the person could put into the manager's environment, which the reader must not take.
ELSEWHERE = ("SPEECHD_ADDRESS",)


def window(fifo, fake_focus):
    """A GTK 3 window with a button and a check box, which does what a line of FIFO says."""
    import gi
    gi.require_version("Gtk", "3.0")
    gi.require_version("Gdk", "3.0")
    from gi.repository import Gdk, GLib, Gtk

    w = Gtk.Window(title="Trial window")
    w.set_decorated(False)  # its own title bar would need pictures for its buttons
    box = Gtk.Box(spacing=6)
    first = Gtk.Button(label="Save the letter")
    check = Gtk.CheckButton(label="Keep a copy")
    box.add(first)
    box.add(check)
    w.add(box)
    w.connect("destroy", Gtk.main_quit)
    w.show_all()
    last = []

    def tell(widget, inside):
        ev = Gdk.Event.new(Gdk.EventType.FOCUS_CHANGE)
        ev.focus_change.window = w.get_window()
        ev.focus_change.in_ = int(inside)
        widget.send_focus_change(ev)

    def command(fd, _):
        for word in os.read(fd, 4096).decode().split():
            if word == "toggle":
                check.set_active(not check.get_active())
                continue
            widget = {"first": first, "check": check}[word]
            widget.grab_focus()
            # A compositor with no keyboard gives no focus, so GTK is told itself.
            if fake_focus:
                tell(last.pop() if last else w, False) if last else tell(w, True)
                tell(widget, True)
                last[:] = [widget]
        return True

    GLib.io_add_watch(os.open(fifo, os.O_RDWR | os.O_NONBLOCK), GLib.IO_IN, command)
    Gtk.main()


if sys.argv[1] == "app":
    window(sys.argv[2], "--fake-focus" in sys.argv)
    sys.exit()

me = pwd.getpwnam(sys.argv[1])
FAKE = ["--fake-focus"] if "--fake-focus" in sys.argv else []
RUN = f"/run/user/{me.pw_uid}"
AS = ["setpriv", f"--reuid={me.pw_uid}", f"--regid={me.pw_gid}", "--init-groups", "--", "env", "-i", "PATH=/usr/bin:/bin",
      f"HOME={me.pw_dir}", f"XDG_RUNTIME_DIR={RUN}", f"DBUS_SESSION_BUS_ADDRESS=unix:path={RUN}/bus"]
LOG = f"{RUN}/speech-dispatcher/speech-dispatcher.log"
FIFO = f"{RUN}/g48-orders"
GIVEN = "Command sent to output module: |<speak>"
checks, seen = {}, {}


def own(*cmd, timeout=60):
    p = subprocess.run(AS + list(cmd), stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=timeout)
    return p.returncode, (p.stdout + p.stderr).strip()


def ctl(*args):
    return own("systemctl", "--user", *args)[1]


def shown(unit, name):
    return ctl("show", unit, "-p", name, "--value")


def order(word):
    with contextlib.suppress(OSError):
        fd = os.open(FIFO, os.O_WRONLY | os.O_NONBLOCK)
        os.write(fd, f"{word}\n".encode())
        os.close(fd)


def said():
    """What the server gave its voice to say, oldest first, without SSML tags."""
    try:
        with open(LOG, errors="replace") as f:
            return [re.sub(r"<[^<>]*>", "", line.split(GIVEN, 1)[1]).strip() for line in f if GIVEN in line]
    except OSError:
        return []


def hear(pattern, since=0, orders=(), seconds=20):
    """Whether a line of the log after line SINCE matches PATTERN, giving ORDERS one at a time meanwhile."""
    end = time.monotonic() + seconds
    turn = 0
    while True:
        if any(re.search(pattern, line, re.I) for line in said()[since:]):
            return True
        if time.monotonic() >= end:
            seen.setdefault("not heard", []).append([pattern, said()[since:][-40:]])
            return False
        if orders:
            order(orders[turn % len(orders)])
            turn += 1
        time.sleep(1.5 if orders else 0.2)


def unit_pids(unit):
    """The processes in the unit's control group."""
    found = []
    for pid in filter(str.isdigit, os.listdir("/proc")):
        with contextlib.suppress(OSError):
            with open(f"/proc/{pid}/cgroup") as f:
                if f.read().rstrip().endswith("/" + unit):
                    found.append(pid)
    return found


def running(program):
    """The person's processes that were started with PROGRAM as an argument."""
    found = []
    for pid in filter(str.isdigit, os.listdir("/proc")):
        with contextlib.suppress(OSError):
            with open(f"/proc/{pid}/cmdline", "rb") as f:
                if os.stat(f"/proc/{pid}").st_uid == me.pw_uid and program.encode() in f.read().split(b"\0"):
                    found.append(pid)
    return found


def ask(command):
    """The speech server's answer to one command of a client of its own."""
    with socket.socket(socket.AF_UNIX) as s:
        s.settimeout(30)
        s.connect(f"{RUN}/speech-dispatcher/speechd.sock")
        s.sendall(command.encode() + b"\r\n")
        return s.recv(4096).decode(errors="replace").strip()


def memory():
    return {unit: shown(unit, "MemoryCurrent") for unit in (READER, SPEECH)}


def put_dropin():
    with open("/usr/lib/systemd/user/speech-dispatcher.service") as f:
        line = next(l.strip() for l in f if l.startswith("ExecStart="))
    os.makedirs(os.path.dirname(DROPIN), exist_ok=True)
    with open(DROPIN, "w") as f:
        f.write(f"[Service]\nExecStart=\n{line} -l 5 -L %t/speech-dispatcher\n")
    ctl("daemon-reload")


def main():
    checks["neither the reader nor the speech service runs before"] = all(
        ctl("is-active", u) != "active" for u in (READER, SPEECH))
    state = [f"{me.pw_dir}/config/xdg/state/rouge-screen-reader", f"{me.pw_dir}/.local/state/rouge-screen-reader"]
    new = [d for d in state if not os.path.exists(d)]
    put_dropin()
    try:
        # Another program that calls itself "orca" does not keep the reader from starting.
        own("systemd-run", "--user", "--quiet", "--collect", f"--unit={DECOY}", "--", "python3", "-I", "-c",
            "import ctypes, time; ctypes.CDLL(None).prctl(15, b'orca'); time.sleep(600)")
        ctl("set-environment", "SPEECHD_ADDRESS=unix_socket:/nonexistent")
        t = time.monotonic()
        rc, out = own("systemctl", "--user", "start", READER)
        seen["ready_s"] = round(time.monotonic() - t, 2)
        checks["the reader starts by its unit"] = rc == 0 and ctl("is-active", READER) == "active"
        seen["start"] = out
        ctl("unset-environment", *ELSEWHERE)
        pid = shown(READER, "MainPID")
        with contextlib.suppress(OSError):
            with open(f"/proc/{pid}/cmdline", "rb") as f:
                seen["main process"] = f.read().decode(errors="replace").split("\0")[:-1]
        files = [shown(READER, "FragmentPath")] + shown(READER, "DropInPaths").split()
        # Where the compositor looks for it: in session.slice (desktop/compositor, user_unit.rs).
        seen["control group"] = shown(READER, "ControlGroup")
        checks["its main process is Orca, in session.slice, from a unit and drop-ins under /usr alone"] = (
            "/usr/bin/orca" in seen.get("main process", []) and f"/session.slice/{READER}" in seen["control group"]
            and all(f.startswith("/usr/") for f in files))
        seen["unit files"] = files
        # What the reader says for a key pressed cannot be heard here (no key is pressed): what it is set to is read,
        # by its own code, with its unit's settings folder.
        rc, out = own("env", *shown(READER, "Environment").split(), "python3", "-I", "-c",
                      "from orca import typing_echo_presenter as t; p = t.get_presenter(); "
                      "print(p.get_key_echo_enabled(), p.get_modifier_keys_enabled(), p.get_action_keys_enabled(), "
                      "p.get_alphabetic_keys_enabled())")
        seen["key echo"] = out.splitlines()[-1:]
        checks["by default it echoes letters, and no modifier or action key"] = (
            rc == 0 and seen["key echo"] == ["True False False True"])
        with contextlib.suppress(OSError):
            checks["the reader has a network of its own, with no machine's card in it"] = (
                os.readlink(f"/proc/{pid}/ns/net") != os.readlink("/proc/1/ns/net"))
        os.mkfifo(FIFO)
        os.chown(FIFO, me.pw_uid, me.pw_gid)
        own("systemd-run", "--user", "--quiet", "--collect", f"--unit={APP}", "--setenv=GDK_BACKEND=wayland", "--",
            "python3", "-I", os.path.abspath(__file__), "app", FIFO, *FAKE)
        time.sleep(1)  # the window reads its orders once it is up; `hear` repeats them until it is
        checks["the window's title is spoken"] = hear("Trial window", orders=("first",))
        order("first")
        hear("Save the letter")
        n = len(said())
        checks["a button is spoken"] = hear("Keep a copy", n, ("check",)) and hear("check ?box", n)
        checks["its state is spoken"] = hear(r"not checked", n)
        n = len(said())
        order("toggle")
        checks["a change of its state is spoken"] = hear(r"(?<!not )\bchecked\b", n)
        seen["memory"] = memory()
        old = shown(SPEECH, "MainPID")
        ctl("kill", "--signal=KILL", SPEECH)
        end = time.monotonic() + 10
        while shown(SPEECH, "MainPID") == old and time.monotonic() < end:
            time.sleep(0.2)
        with contextlib.suppress(OSError):
            os.unlink(LOG)  # the next server begins it anew
        checks["it speaks again after the speech service was killed"] = hear(
            "Keep a copy|Save the letter", 0, ("first", "check"), 40)
        checks["by another speech service"] = shown(SPEECH, "MainPID") not in (old, "0")

        # The compositor turns it on with RestartUnit: a stop and a start as one job.
        before = shown(READER, "MainPID")
        n = len(said())
        rc, out = own("systemctl", "--user", "restart", READER)
        heard = hear("Screen reader on|Keep a copy|Save the letter", n, ("first", "check"), 40)
        pid = shown(READER, "MainPID")
        seen["after restart"] = [before, pid, unit_pids(READER), running("/usr/bin/orca")]
        checks["restarted while it runs, there is one reader, and it speaks"] = (
            rc == 0 and heard and pid not in (before, "0") and running("/usr/bin/orca") == [pid])

        # Its main process alone: what else is in the unit must go with it.
        t = time.monotonic()
        ctl("kill", "--kill-whom=main", "--signal=KILL", READER)
        while (ctl("is-active", READER) not in ("failed", "inactive") or unit_pids(READER)) and time.monotonic() - t < 10:
            time.sleep(0.1)
        seen["gone_s"] = round(time.monotonic() - t, 2)
        checks["killed, the reader ends whole within two seconds"] = seen["gone_s"] <= 2 and not unit_pids(READER)
        time.sleep(3)  # longer than a restart of systemd's would wait
        ended = ctl("is-active", READER) in ("failed", "inactive") and shown(READER, "NRestarts") == "0"
        n = len(said())
        rc, out = own("systemctl", "--user", "start", READER)
        checks["nothing but a new start brings it back, and then it speaks again"] = (
            ended and rc == 0 and shown(READER, "MainPID") not in (pid, "0")
            and hear("Screen reader on|Keep a copy|Save the letter", n, ("first", "check"), 40))
        seen["memory after"] = memory()
        # The server as the image has it, without the test's log (with which it has no place for another).
        os.unlink(DROPIN)
        ctl("daemon-reload")
        ctl("stop", SPEECH)
        seen["debug"] = ask("SET self DEBUG ON")
        checks["no client turns on a log of all that is spoken"] = seen["debug"].startswith(("3", "4", "5"))
    finally:
        seen["last said"] = said()[-8:]
        ctl("unset-environment", *ELSEWHERE)
        ctl("stop", APP, DECOY, *UNITS)
        ctl("reset-failed")
        for path in (DROPIN, LOG):
            with contextlib.suppress(OSError):
                os.unlink(path)
        ctl("daemon-reload")
        with contextlib.suppress(OSError):
            os.unlink(FIFO)
        for d in new:
            own("rm", "-rf", d)


try:
    main()
except (OSError, subprocess.SubprocessError, StopIteration) as e:
    seen["error"] = repr(e)
    checks["the test ran to its end"] = False
print(json.dumps({"checks": checks, "seen": seen}))
