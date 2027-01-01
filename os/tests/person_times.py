#!/usr/bin/env python3
"""How long a person waits for the machine itself, judged (task T1136): the
start, the sign-in to the desktop, the sign-out, the restart and the
shut-down.

`install(vmtest)` has every test machine of the image tests time itself, so
no test starts a machine for this. All the times are the host's, read where
a person would see them: the serial console, and for the desktop the screen.

A shut-down that hangs fails: a machine that is stopped while a shut-down or
a restart is still on its way, and one that reached a shell and is stopped
with no shut-down ordered, unless the test says why (`cut`).

Beside a start over its limit the result says where it stood still (task
T2089): each stretch of a second or more in which the console said nothing,
with the line before it and the line after it, and, where the test runs the
disk's probe (`disk`), what the disk under the machines did meanwhile. It
changes no limit and no verdict.

Judged and printed by request_times.py, with the limits below. Tests without
a machine: test_person_times.py.
"""
import json
import os
import re
import socket
import sys
import tempfile
import threading
import time
import zlib

import request_times

# (kind, condition): the limit in seconds, and what was measured: 4 runs of
# 2026-12-24 on GitHub's x86_64 runners, before this file. None is above 10 s
# without its reason.
START = "start"
OUR_START = "start, from the kernel's first line"
# The start that makes the test account: work a person has once, or never. It is
# a disk's first start, or the next one where the first was cut short. The
# machine says it is one (MADE below), no test does.
FIRST_START = "first start, from the kernel's first line"
RESTART = "restart"
SHUTDOWN = "shut-down"
SIGNIN = "sign-in to the desktop"
SIGNOUT = "sign-out of the desktop"
LIMITS = {
    (START, ""): (30, "power on to the login, 18.5 s in 8 boots; 6 to 9 s of it is the test machine's firmware"),
    (OUR_START, ""): (18, "10.6 s in the middle of 280 and 15.0 s at the slowest; above 10 s because a first start makes the machine area, on a slow runner; twice the middle still fails"),
    (FIRST_START, ""): (28, "15.8 s in the middle and 18.4 s at the slowest of 9; one and a half times that, as the others"),
    (RESTART, ""): (35, "26 s with a program that ignores the order; above 10 s as a shut-down and a start"),
    (SHUTDOWN, ""): (10, "6.6 s in 96; 3 took more than 3 s"),
    (SIGNIN, ""): (10, "not measured before this file"),
    (SIGNOUT, ""): (5, "0.5 s, by the account service's own time"),
}

# A start's console that says nothing for this many seconds stood still.
STILL = 1
# What the console sends besides words: colours, and systemd's own marks.
ESCAPES = re.compile(r"\x1b(?:\[[0-9;?=]*[A-Za-z]|[P\]].*?(?:\x1b\\|\x07))")

# Seconds between two readings of the screen.
SCREEN_EVERY = 0.2
# A screen that has not changed after this long never will.
SCREEN_WAIT = 180

FIRMWARE = re.compile(r"BdsDxe: loading Boot")
KERNEL = re.compile(r"Linux version \d")
PROMPT = re.compile(r"\S login: ")
# Or its middle, where two lines of the kernel's stand in it (run 53006127401).
SHELL = re.compile(r"\(automatic login\)|login: root|\broot \([a-z]*\[ *\d+\.\d+\]")
# What a first start says before its login prompt, by the kernel's log: that it
# made the test account. One that made the machine area alone is judged as any other.
MADE = re.compile(r"rouge-dev: test account \S+ made")
DOWN = re.compile(r"reboot: (Power down|Restarting system)")
CPU = re.compile(r"smpboot: CPU0: (.+?) \(family")
# An order given to the shell by a test, on a line of its own; or, for one
# given by a script inside the guest, the line the script prints just before.
ORDER = re.compile(r"^\s*systemctl (poweroff|reboot)\s*$", re.M)
SAID = re.compile(r"person-times: order (off|restart)")

# What has not been judged yet, and every time of the job so far.
RECORDS, FAULTS, TIMES = [], [], []
SEEN = {"machines": 0}
# The probe of the disk under the machines, where the test runs one.
DISK = None


# Seconds after an order at which a machine that is still on its way is asked
# what its tasks wait for (VM.what_waits). The first is before the service
# manager's 90 s limit on a stop, which ends what hangs; the second after it.
ASK_AT = {"off": (30, 100), "restart": (60, 130)}


class Machine:
    """One QEMU, from its start to its end, over the boots it makes."""

    def __init__(self, name, now):
        self.name, self.cpu, self.boots = name, "", 0
        self.line = ""
        self.ending = self.gone = False
        self.asked = []
        self.begin(power_on=now)

    def begin(self, power_on=None):
        """A new boot. Only the first one has a moment of power on."""
        self.boots += 1
        self.power_on, self.kernel = power_on, None
        self.made = False       # the test account, in this boot
        self.prompt = self.shell = False
        # (from, to, the line before, the line after) of every stretch in
        # which the console stood still, up to the login; the last line.
        self.still, self.last = [], None if power_on is None else (power_on, "power on")
        self.cut, self.why_slow = None, None
        if power_on is not None:
            self.order = None

    def heard(self, line, now):
        """A line of a start's console, at `now`."""
        words = ESCAPES.sub("", line).strip()[:120]
        if self.prompt or not words:
            return
        if self.last and now - self.last[0] >= STILL:
            self.still.append((self.last[0], now, self.last[1], words))
        self.last = (now, words)

    def stood(self, since):
        """Where the start stood still from `since` on, in words."""
        found = [f"{b - a:.1f} s between \"{before}\" and \"{after}\""
                 for a, b, before, after in self.still if a >= since]
        return "the console said nothing for " + (", ".join(found) if found else f"no {STILL} s together")

    def add(self, kind, seconds, out=None, beside=None):
        RECORDS.append({"part": self.cpu or "processor not seen", "boot": self.boots, "t": 0, "op": kind,
                        "user": self.name, "ok": True, "seconds": round(seconds, 2), "error": "",
                        # The host's clock when the wait began, for the disk's probe.
                        "at": time.time() - seconds, **({"beside": beside} if beside else {}),
                        **({"out": out} if out else {})})

    def ordered(self, kind, now):
        """`kind`: "off" or "restart"."""
        if not self.cut:
            self.order = {"kind": kind, "t": now, "down": False, "asked": 0}
            self.asked = []

    def overdue(self, now):
        """The seconds a stop has been on its way, when it is time to ask the
        machine what it waits for; None otherwise. Not once it went down: what
        is typed then would reach the firmware or the boot menu."""
        o = self.order
        if not o or o["down"]:
            return None
        at = ASK_AT[o["kind"]]
        if o["asked"] >= len(at) or now - o["t"] < at[o["asked"]]:
            return None
        o["asked"] += 1
        self.asked.append(round(now - o["t"]))
        return now - o["t"]

    def feed(self, data, now):
        """What the console said, at `now`; nothing, when QEMU has ended."""
        if not data:
            self.gone = True
            if not self.ending and self.order and self.order["kind"] == "off":
                self.went_down(now)
            return
        lines = (self.line + data.decode("utf-8", "replace")).split("\n")
        # The last piece is not a whole line yet; a login prompt never is.
        self.line = lines.pop()
        for line in lines:
            self.read(line, now)
        if PROMPT.search(self.line):
            self.read(self.line, now)

    def read(self, line, now):
        if not self.cpu and (m := CPU.search(line)):
            self.cpu = m.group(1).strip()
        if FIRMWARE.search(line) and self.kernel is not None:
            self.begin()  # a reset, with no word of it before
        self.heard(line, now)
        if self.kernel is None and not self.prompt and KERNEL.search(line):
            self.kernel = now
        if not self.prompt:
            self.made = self.made or bool(MADE.search(line))
        # A line of the kernel's can stand in the middle of the prompt's words
        # (run 52200953157); the login that follows at once says it as well.
        if not self.prompt and (PROMPT.search(line) or SHELL.search(line)):
            self.prompt = True
            self.logged_in(now)
        if SHELL.search(line):
            self.shell = True
        if m := SAID.search(line):
            self.ordered(m.group(1), now)
        if DOWN.search(line):
            self.went_down(now)

    def logged_in(self, now):
        if self.power_on is not None:
            self.add(START, now - self.power_on, self.why_slow, self.stood(self.power_on))
        if self.kernel is not None:
            self.add(FIRST_START if self.made else OUR_START, now - self.kernel, self.why_slow,
                     self.stood(self.kernel))
        if self.order and self.order["kind"] == "restart":
            self.add(RESTART, now - self.order["t"])
            self.order = None

    def went_down(self, now):
        o = self.order
        if o and not o["down"]:
            o["down"] = True
            self.add(SHUTDOWN, now - o["t"])
            if o["kind"] == "off":
                self.order = None
        # The same QEMU starts again (nothing follows a power off).
        self.begin()

    def stopped(self, alive, console, now):
        """The test stops the machine. `alive`: QEMU is still running."""
        if self.ending:
            return
        self.ending = True
        fault = None
        if self.order and not self.order["down"] and self.order["kind"] == "off" and not alive:
            self.went_down(now)  # it ended and its console has not said so
        elif self.order and alive:
            what = "shut-down" if self.order["kind"] == "off" else "restart"
            fault = (f"a {what} was ordered {now - self.order['t']:.0f} s ago and the machine "
                     + ("did not stop" if what == "shut-down" else "did not come back to a login"))
        elif self.shell and alive and not self.cut:
            fault = "stopped with no shut-down ordered, and no reason given (person_times.cut)"
        elif not self.prompt and "(automatic login)" in console and self.power_on is not None:
            fault = "its console shows a login that was not timed"
        if fault:
            if self.asked:
                fault += (f" (what its tasks waited for was asked at {' and '.join(map(str, self.asked))} s: "
                          "\"sysrq: Show\" in its serial log)")
            tail = "\n".join([l for l in console.replace("\r", "").splitlines() if l.strip()][-15:])
            FAULTS.append(f"{self.name}, boot {self.boots}: {fault}; the console ends:\n{tail}")


def watch(v, machine, every=1.0):
    """Until QEMU ends, ask a machine that is overdue what it waits for."""
    while v.alive():
        time.sleep(every)
        if machine.overdue(time.monotonic()) is not None:
            try:
                v.what_waits()
            except Exception as e:
                print(f"{machine.name}: could not ask what it waits for: {e!r}", flush=True)


# -- what a test says -----------------------------------------------------------

def cut(v, why):
    """The test ends this boot without a shut-down, or with one that is not to
    be judged, on purpose."""
    m = v.person
    m.cut, m.order = why, None


def slow(v, why):
    """This start is made slow by the test on purpose: shown, not judged."""
    m = v.person
    m.why_slow = why
    for r in RECORDS:
        if r["user"] == m.name and r["boot"] == m.boots and r["op"] in (START, OUR_START, FIRST_START):
            r["out"] = why


def order(v, kind):
    """An order given some other way than through the shell, over SSH."""
    v.person.ordered(kind, time.monotonic())


# -- the screen -----------------------------------------------------------------

def screen(qsock, folder):
    """(width, height, RGB bytes) of the machine's screen, through QEMU."""
    ppm = os.path.join(folder, f"person-screen-{os.getpid()}.ppm")
    with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as s:
        s.settimeout(30)
        s.connect(qsock)
        f = s.makefile("rw")
        f.readline()
        for cmd in ({"execute": "qmp_capabilities"}, {"execute": "screendump", "arguments": {"filename": ppm}}):
            f.write(json.dumps(cmd) + "\n")
            f.flush()
            while True:
                r = json.loads(f.readline())
                if "error" in r:
                    raise RuntimeError(f"QMP {cmd['execute']}: {r['error']}")
                if "return" in r:
                    break
    with open(ppm, "rb") as f:
        data = f.read()
    os.unlink(ppm)
    head = re.match(rb"P6\s+(\d+)\s+(\d+)\s+255\s", data)
    return int(head.group(1)), int(head.group(2)), data[head.end():]


def changed(before, after):
    """Both a band under the top edge and the middle of the screen are another
    picture than before: more than half of the points looked at in each."""
    def points(picture, x0, x1, y0, y1):
        w, h, px = picture
        for j in range(16):
            y = int(h * (y0 + (y1 - y0) * (j + 0.5) / 16))
            for i in range(64):
                x = int(w * (x0 + (x1 - x0) * (i + 0.5) / 64))
                yield px[(y * w + x) * 3:(y * w + x) * 3 + 3]

    def differs(area):
        n = sum(max(abs(a - b) for a, b in zip(p, q)) > 16 for p, q in zip(points(before, *area), points(after, *area)))
        return n > 64 * 16 / 2

    # The band is under the menu bar (28 rows of 800), which is black as the
    # console is: a band inside it never changed at a sign-out.
    return differs((0, 1, 0.06, 0.14)) and differs((0.35, 0.65, 0.35, 0.65))


def keep(picture, folder, name):
    """PICTURE as FOLDER/NAME.png, or NAME-2.png and on where there is one."""
    w, h, px = picture
    path, n = os.path.join(folder, name + ".png"), 1
    while os.path.exists(path):
        n += 1
        path = os.path.join(folder, f"{name}-{n}.png")

    def chunk(t, b):
        return len(b).to_bytes(4, "big") + t + b + zlib.crc32(t + b).to_bytes(4, "big")
    rows = b"".join(b"\0" + px[y * w * 3:(y + 1) * w * 3] for y in range(h))
    with open(path, "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", w.to_bytes(4, "big") + h.to_bytes(4, "big") + bytes((8, 2, 0, 0, 0)))
                + chunk(b"IDAT", zlib.compress(rows, 6)) + chunk(b"IEND", b""))


def until_screen_changes(v, qsock, line, kind, clock=time.monotonic, grab=screen, pause=time.sleep):
    """Send `line` to the machine's shell and time it until it has ended and
    the screen is another picture, in two readings one after the other.
    Returns the line's exit status, None if it did not end.

    A wait over its limit, or one the screen never ends, leaves pictures
    beside the machine's console log, named after the test and the wait: the
    screen before, at the first reading past the limit, and when given up."""
    folder = tempfile.gettempdir()
    report_folder = os.path.dirname(os.path.abspath(v.log_path))
    name = f"{v.person.name}-{kind}".replace(" ", "-")
    limit = LIMITS[(kind, "")][0]
    over = False
    before = grab(qsock, folder)
    mark = v.mark()
    t0 = clock()
    v.send(f"\n{line}\nprintf 'person-times: ended %s\\n' $?\n")
    first = ended = rc = None
    while True:
        t = clock()
        now = grab(qsock, folder)
        if not over and t - t0 > limit:
            over = True
            keep(before, report_folder, f"{name}-before")
            keep(now, report_folder, f"{name}-over-limit")
        seen = changed(before, now)
        if ended is None:
            _, m = v.wait(r"person-times: ended (\d+)\s", 0.01, since=mark)
            if m:
                ended, rc = clock(), int(m.group(1))
        if not seen:
            first = None
        elif first is None:
            first = t
        elif ended is not None:
            seconds = max(first, ended) - t0
            v.person.add(kind, seconds)
            if seconds > limit and not over:
                keep(before, report_folder, f"{name}-before")
                keep(now, report_folder, f"{name}-over-limit")
            return rc
        if t - t0 > SCREEN_WAIT:
            v.person.add(kind, t - t0)
            keep(now, report_folder, f"{name}-given-up")
            FAULTS.append(f"{v.person.name}: {kind}: " + ("the command did not end" if ended is None else
                          "the screen did not change") + f" in {SCREEN_WAIT} s")
            return rc
        pause(max(0, SCREEN_EVERY - (clock() - t)))


# -- the machines ----------------------------------------------------------------

class Tap:
    """The console's socket, telling the machine what passes."""

    def __init__(self, sock, machine):
        self.sock, self.machine, self.broken = sock, machine, False

    def recv(self, n):
        try:
            data = self.sock.recv(n)
        except OSError:
            data = b""
        # This is the thread that reads the console: an error of ours must
        # not end it, or every later wait of the test fails with no reason.
        try:
            self.machine.feed(data, time.monotonic())
        except Exception as e:
            if not self.broken:
                self.broken = True
                FAULTS.append(f"{self.machine.name}: the console could not be timed: {e!r}")
        return data

    def __getattr__(self, name):
        return getattr(self.sock, name)


def install(vmtest):
    """Every machine of `vmtest` from here on is timed."""
    request_times.host_begin()  # the job's first part begins (T1679)
    VM = vmtest.VM
    if getattr(VM, "person_timed", False):
        return
    VM.person_timed = True
    start, reader, send = VM.start, VM._reader, VM.send
    stop, power_cut, exit_ = VM.stop, VM.power_cut, VM.__exit__

    def timed_reader(self):
        name = re.sub(r"^serial-|\.log$", "", os.path.basename(self.log_path))
        self.person = Machine(name, time.monotonic())
        SEEN["machines"] += 1
        self.sock = Tap(self.sock, self.person)
        threading.Thread(target=watch, args=(self, self.person), daemon=True).start()
        reader(self)

    def timed_send(self, s):
        for m in ORDER.finditer(s):
            self.person.ordered("off" if m.group(1) == "poweroff" else "restart", time.monotonic())
        send(self, s)

    def timed_stop(self):
        # A test that is already failing with an error stops its machine as
        # it can: nothing is judged there a second time.
        if hasattr(self, "person"):
            if sys.exc_info()[0] is None:
                self.person.stopped(self.alive(), self.text(), time.monotonic())
            self.person.ending = True
        stop(self)

    def timed_power_cut(self):
        if hasattr(self, "person"):
            cut(self, "power cut")
        power_cut(self)

    def timed_exit(self, *exc):
        if exc[0] is not None and hasattr(self, "person"):
            self.person.ending = True
        exit_(self, *exc)

    def timed_start(self):
        # `person` is there before start() returns: a test may speak of it.
        self.__dict__.pop("person", None)
        out = start(self)
        for _ in range(500):
            if hasattr(self, "person"):
                break
            time.sleep(0.01)
        return out

    VM.start, VM._reader, VM.send = timed_start, timed_reader, timed_send
    VM.stop, VM.power_cut, VM.__exit__ = timed_stop, timed_power_cut, timed_exit


def disk(folder):
    """The disk of the machines, which lies in `folder`, is probed from here to
    the job's report (request_times.Disk)."""
    global DISK
    DISK = request_times.Disk(folder).start()


# -- the judgement ---------------------------------------------------------------

def judge(host=None, disk=None):
    """(what is wrong, the table's lines, the times), of the machines since
    the last call. `host`: how fast the machine was (request_times.host_end).
    `disk`: the probe of the machines' disk."""
    records, faults = list(RECORDS), list(FAULTS)
    RECORDS.clear()
    FAULTS.clear()
    machines, SEEN["machines"] = SEEN["machines"], 0
    bad, lines = request_times.judge(records, faults, limits=LIMITS, host=host, disk=disk)
    if host:
        for r in records:
            r["host"] = host
    # A job whose machines must all be refused a start times nothing.
    bad = [b for b in bad if b != "no request's time was collected"]
    if not machines:
        bad.append("no machine was seen: nothing was timed")
    lines[0] = lines[0].replace("request", "wait   ", 1)
    lines.append(f"the screen is read every {SCREEN_EVERY} s; processors: "
                 + (", ".join(sorted({r["part"] for r in records})) or "none"))
    return bad, lines, records


CRITERION = ("the slowest of each wait is within its limit (os/tests/person_times.py, LIMITS), by the host's clock at "
             "the serial console and the screen; no shut-down or restart was left on its way, and no machine that "
             "reached a shell was stopped without one and without a reason")


def report(folder, host=None, disk=None):
    """Judge, and write every time so far to FOLDER/person-times.json.
    `host`: the caller's reading of the machine; without one, the reading
    since `install`. `disk`: the caller's probe, or the one that `disk` began.
    Returns (passed, evidence)."""
    disk = disk or DISK
    bad, lines, records = judge(host or request_times.host_end(), disk)
    if disk:
        disk.stop()
    TIMES.extend(records)
    with open(os.path.join(folder, "person-times.json"), "w") as f:
        json.dump(TIMES, f)
    return not bad, "\n".join(bad + lines)
