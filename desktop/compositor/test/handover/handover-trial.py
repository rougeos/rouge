#!/usr/bin/python3 -I
"""A trial, run by hand and never in CI (T1276, step 0 of docs/proposals/lock-and-sign-in.md; the
check of T1324).

Can our compositor get ready while another session is in front, and what is on the screen while
the two change places?

    python3 handover-trial.py --look     only says what this machine can show; touches nothing
    python3 handover-trial.py            the trial, as root, over the network; about a minute
    --unplug FILE                        on a virtual card: its connector's `status` in configfs; the
                                         screen is taken away while the second waits behind
    --gone DIR --card CARD               another trial (T1511): a virtual card's configfs folder and its
                                         /dev/dri/cardN. The card itself is taken away under one compositor,
                                         in front, behind another session, and started behind; each must end,
                                         and one started on the card that is back must show a picture. Then
                                         three starts with no card at all: one is brought 3 s later, none
                                         comes, and the compositor is ordered to end as it waits. The last
                                         line counts the failures.

WHAT IT DOES. It starts a second compositor of ours on a free virtual terminal, in a login session
of its own, behind the one in front. If it does not get ready there, that is said, and it is started
in front instead. It switches there and back, ten times more in a row, and kills the second one
(never the first) at the moment of a switch. It ends the second one as a session's end does, with
SIGTERM and SIGHUP together. If no compositor of ours is running, it starts a first
one too. A keyboard made in software presses Ctrl+Alt+F-keys and nothing else.

IF THE NETWORK DROPS. The trial goes on without it: it runs in a unit of its own. Until it ends the
screen shows the session that was in front, one plain color with a pointer (the second compositor)
or a text console (before the second starts in front, and after a kill). Then the terminal that was
in front comes back by itself. That is done three times over: by the trial's unit when it ends in
any way, by that unit's own limit (240 s), and by a timer started before anything else (270 s). The
report stays in /run/rouge-handover/report.txt.

IF THE SCREEN DOES NOT COME BACK in five minutes, the card's driver hangs. Then only a restart
helps, by the network or by the power. Nothing is written outside /run and no unit, setting or
account is changed, so the machine starts as it did before.

WHAT IT READS. The kernel's own words, on one clock: who takes and gives up the card (the ioctl
trace), when a frame was shown (drm_vblank_event_delivered), and what the card is set to show, about
every 2 ms (debugfs, dri/N/state). "Neither" in the report is time in which that is the picture of
neither compositor. "Sets the mode" means that a real screen may go black though the state shows a
picture: only a capture of the screen tells how long. Where the card's pictures can be read (a
virtual one's can), a wholly black one counts as "neither" too.
"""
import argparse, fcntl, glob, mmap, os, re, shutil, signal, struct, subprocess, sys, threading, time

RUN = "/run/rouge-handover"
REPORT, BACK, LOOP = f"{RUN}/report.txt", f"{RUN}/back.sh", f"{RUN}/handover-trial.py"
TRIAL, TIMER, FIRST, SECOND = (f"rouge-handover-{n}" for n in ("trial", "back", "first", "second"))
TRACE = "/sys/kernel/tracing"
OURS = f"{TRACE}/instances/rouge-handover"
COMPOSITOR = "/usr/libexec/rouge-compositor"
UNIT_LIMIT, TIMER_LIMIT = 240, 270
SET, DROP, COMMITS = 0x641E, 0x641F, (0xC03864BC, 0xC01864B0, 0xC06864A2)  # atomic, page flip, set crtc


def text(path, default=""):
    try:
        with open(path, errors="replace") as f:
            return f.read()
    except OSError:
        return default


def put(path, value):
    with open(path, "w") as f:
        f.write(value)


def out(*cmd, timeout=20):
    p = subprocess.run(cmd, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, timeout=timeout)
    return p.returncode, p.stdout.strip()


def say(line=""):
    with open(REPORT, "a") as f:
        f.write(line + "\n")


def active_vt():
    return int(re.sub(r"\D", "", text("/sys/class/tty/tty0/active")) or 0)


def order_vt(n):
    """Asks for terminal n and does not wait (VT_ACTIVATE); the moment of the order."""
    fd = os.open("/dev/tty0", os.O_RDWR | os.O_NOCTTY | os.O_CLOEXEC)
    try:
        t = time.monotonic()
        fcntl.ioctl(fd, 0x5606, n)
        return t
    finally:
        os.close(fd)


def free_vt(but=()):
    fd = os.open("/dev/tty0", os.O_RDWR | os.O_NOCTTY | os.O_CLOEXEC)
    try:
        used = struct.unpack("HHH", fcntl.ioctl(fd, 0x5603, bytes(6)))[2]  # VT_GETSTATE
    finally:
        os.close(fd)
    return next(n for n in range(9, 13) if not used >> n & 1 and n not in but)


def until(what, limit, step=0.005):
    end = time.monotonic() + limit
    while time.monotonic() < end:
        got = what()
        if got:
            return got
        time.sleep(step)
    return None


# What the card shows.

def picture(state, crtc=None):
    """(crtc, active, sets the mode, fb, made by, refresh) of the largest plane of one CRTC."""
    blocks, now = {}, {}
    for line in state.splitlines():
        m = re.match(r"(plane|crtc)\[\d+\]: (.*)", line)
        if m:
            now = blocks.setdefault((m[1], m[2]), {})
        elif line[:1] not in ("\t", " "):
            now = {}
        elif m := re.match(r"\s+(allocated by|[a-z_-]+) ?[=:] ?(.*)", line):
            now.setdefault(m[1], m[2].strip())
    crtcs = {n: b for (k, n), b in blocks.items() if k == "crtc"}
    crtc = crtc or next((n for n, b in crtcs.items() if b.get("active") == "1"), None)
    if crtc not in crtcs:
        return None
    c, best, size = crtcs[crtc], {}, -1
    for (kind, _), b in blocks.items():
        if kind == "plane" and b.get("crtc") == crtc and b.get("fb", "0") != "0":
            w, h = map(int, re.match(r"(\d+)x(\d+)", b.get("crtc-pos", "0x0")).groups())
            if w * h > size:
                best, size = b, w * h
    mode = re.match(r'"[^"]*": (\d+)', c.get("mode", ""))
    sets = c.get("mode_changed") == "1" or c.get("active_changed") == "1"
    return crtc, c.get("active") == "1", sets, best.get("fb", "0"), best.get("allocated by", "nobody"), int(mode[1]) if mode else 0


class Pictures:
    """Reads what a framebuffer holds, as root may."""

    def __init__(self, card):
        # While a compositor has the card: whoever opens one that nobody has would get it.
        self.fd = os.open(card, os.O_RDWR | os.O_CLOEXEC)

    def black(self, fb):
        """Whether 256 points of it are all black; None if they cannot be read."""
        about = bytearray(struct.pack("26I", fb, *[0] * 25))
        try:
            fcntl.ioctl(self.fd, 0xC06864CE, about)  # GETFB2
            _, w, h, _, _, handle, _, _, _, pitch, *_ = struct.unpack("26I", about)
            tiled = any(struct.unpack_from("Q", about, 72))
            got = bytearray(struct.pack("IIi", handle, os.O_CLOEXEC, -1))
            fcntl.ioctl(self.fd, 0xC00C642D, got)  # PRIME_HANDLE_TO_FD
            fcntl.ioctl(self.fd, 0x40086409, struct.pack("II", handle, 0))  # GEM_CLOSE
            shared = struct.unpack("IIi", got)[2]
            try:
                if tiled:
                    return None
                with mmap.mmap(shared, pitch * h, mmap.MAP_SHARED, mmap.PROT_READ) as m:
                    return not any(max(m[at:at + 3]) for y in range(16) for x in range(16)
                                   for at in [(y * h // 16 + h // 32) * pitch + (x * w // 16 + w // 32) * 4])
            finally:
                os.close(shared)
        except (OSError, ValueError):
            return None


class Watch(threading.Thread):
    """Reads the card's state about every 2 ms and keeps each change of it, and the longest gap."""

    def __init__(self, path, card):
        super().__init__(daemon=True)
        self.path, self.crtc, self.seen, self.gaps, self.last = path, None, [], [], ("",)
        try:
            self.pictures = Pictures(card)
        except OSError:
            self.pictures = None
        first = picture(text(path))
        self.crtc, self.refresh = (first[0], first[5]) if first else (None, 0)

    def run(self):
        before, same = time.monotonic(), None
        while True:
            state = text(self.path)
            now = time.monotonic()
            self.gaps.append((now, now - before))
            before = now
            if state != same:
                same, shown = state, picture(state, self.crtc)
                if shown:
                    old = len(self.last) == 7 and self.last[3] == shown[3]
                    shown += (self.last[6] if old else self.black(shown),)
                if shown and shown != self.last:
                    self.last = shown
                    self.seen.append((now, shown))
            time.sleep(0.002)

    def black(self, shown):
        return self.pictures and shown[3] != "0" and self.pictures.black(int(shown[3]))

    def by(self, name):
        s = self.last
        return len(s) > 1 and s[1] and s[4] == name


# The two compositors.

class Compositor:
    def __init__(self, name, unit, vt, pid=0):
        self.name, self.unit, self.vt, self.pid, self.log = name, unit, vt, pid, f"{RUN}/{unit}.log"

    def start(self, card, wallpaper):
        """A login session on its terminal, without going there. As root but with no right of root's, so
        that the card is refused to it as it is to a person's. `systemctl` is a stub for it: it would
        put its display in the environment of root's own manager."""
        out("systemctl", "stop", self.unit)
        out("systemctl", "reset-failed", self.unit)
        put(self.log, "")
        args = f"--no-shell-folders --wallpaper {wallpaper} --socket {self.unit}" + (f" --drm-device {card}" if card else "")
        # One that knows the lock (T1360) starts locked, all covers alike: here each has its own color.
        args += " --start open" if "--start " in out(f"{RUN}/bin/{self.name}", "--help")[1] else ""
        props = ["Type=notify", "TimeoutStartSec=20", f"RuntimeMaxSec={UNIT_LIMIT}", "User=root", "PAMName=login", f"TTYPath=/dev/tty{self.vt}",
                 "StandardInput=tty-force", f"StandardOutput=append:{self.log}", f"StandardError=append:{self.log}", "TTYReset=yes",
                 "TTYVHangup=yes", "TTYVTDisallocate=yes", "CapabilityBoundingSet=", "TimeoutStopSec=5", "SendSIGHUP=yes"]
        put(f"{RUN}/systemctl.txt", "")
        env = ["XDG_SESSION_TYPE=wayland", "XDG_SESSION_CLASS=user", "LIBSEAT_BACKEND=logind", "NO_COLOR=1", "ROUGE_COMPOSITOR_LOG=info"]
        code, said = out("systemd-run", "--quiet", "--no-block", f"--unit={self.unit}", *(f"-p{p}" for p in props), *(f"--setenv={e}" for e in env),
                         "/bin/sh", "-c", f"PATH={RUN}/bin:$PATH; export PATH; exec {RUN}/bin/{self.name} {args}")
        if code:
            return f"not started: {said}"
        # Whether its terminal comes to the front though nobody asked: libseat before 0.9 did that at the start.
        began, before, self.came = time.monotonic(), active_vt(), None
        while time.monotonic() < began + 22 and self.show("ActiveState") in ("activating", "inactive"):
            if self.came is None and active_vt() == self.vt != before:
                self.came = (time.monotonic() - began) * 1000
        self.pid = int(self.show("MainPID") or 0)
        if self.show("ActiveState") != "active":
            return f"NOT READY: {self.show('Result')}"
        took = (int(self.show("ActiveEnterTimestampMonotonic")) - int(self.show("ExecMainStartTimestampMonotonic"))) / 1000
        return f"READY {took:.0f} ms after its start"

    def show(self, what):
        return out("systemctl", "show", "--value", "-p", what, self.unit)[1]

    def session(self):
        """The id of its login session, as the kernel has it from PAM."""
        found = re.search(r"/session-([^/]+)\.scope", text(f"/proc/{self.pid}/cgroup"))
        return found[1] if found else "in no scope"

    def alive(self):
        return bool(self.pid) and os.path.exists(f"/proc/{self.pid}/exe")

    def holds(self):
        found = {}
        for fd in glob.glob(f"/proc/{self.pid}/fd/*"):
            try:
                to = os.readlink(fd)
            except OSError:
                continue
            if to.startswith(("/dev/dri/", "/dev/nvidia", "/dev/input/")):
                kind = "input devices" if "/input/" in to else to
                found[kind] = found.get(kind, 0) + 1
        return ", ".join(f"{k} x{n}" for k, n in sorted(found.items())) or "no device"

    def lines(self):
        keep, drop = re.compile(r"session|screen|flip|DRM|seat|WARN|ERROR|ready on"), re.compile(r"add_keyboard|surface\{|syncobj")
        return [x[:330] for x in text(self.log).splitlines() if keep.search(x) and not drop.search(x)]


def terminal_of(pid):
    """The virtual terminal of a compositor's login session, found as it finds its session itself."""
    env = dict(e.split("=", 1) for e in text(f"/proc/{pid}/environ").split("\0") if "=" in e)
    session = env.get("XDG_SESSION_ID") or re.search(r"^DISPLAY=(.*)|$", text(f"/run/systemd/users/{os.stat(f'/proc/{pid}').st_uid}"), re.M)[1]
    vt = re.search(r"^VTNR=(\d+)", text(f"/run/systemd/sessions/{session}"), re.M)
    return int(vt[1]) if vt else 0


def running():
    """The compositor of ours that already runs, on a card and a terminal, if one does."""
    for exe in glob.glob("/proc/[0-9]*/exe"):
        try:
            if os.path.basename(os.readlink(exe)) != "rouge-compositor":
                continue
            pid = int(exe.split("/")[2])
            c = Compositor(text(f"/proc/{pid}/comm").strip(), "", terminal_of(pid), pid)
            if c.vt and "/dev/dri/card" in c.holds():
                return c
        except OSError:
            continue
    return None


class Keyboard:
    """Made in software. Its keys go to the session in front, as a real one's do."""

    def __init__(self):
        self.fd = os.open("/dev/uinput", os.O_WRONLY | os.O_NONBLOCK | os.O_CLOEXEC)
        fcntl.ioctl(self.fd, 0x40045564, 1)
        for key in range(1, 128):
            fcntl.ioctl(self.fd, 0x40045565, key)
        os.write(self.fd, struct.pack("80sHHHHI64i64i64i64i", b"rouge-handover-trial", 6, 1, 1, 1, 0, *[0] * 256))
        fcntl.ioctl(self.fd, 0x5501)

    def key(self, code, value):
        for kind, c, v in ((1, code, value), (0, 0, 0)):
            os.write(self.fd, struct.pack("llHHi", 0, 0, kind, c, v))
        time.sleep(0.01)

    def go_to(self, vt):
        """Ctrl+Alt+F<vt>, held for 10 ms; whether the terminal came."""
        f = 58 + vt if vt <= 10 else 76 + vt
        for code, value in ((29, 1), (56, 1), (f, 1), (f, 0), (56, 0), (29, 0)):
            self.key(code, value)
        return bool(until(lambda: active_vt() == vt, 1.5))


# The kernel's events.

def trace_on():
    os.makedirs(OURS, exist_ok=True)
    put(f"{OURS}/trace_clock", "mono")
    cmds = [SET, DROP, *COMMITS, *(c | 0xFFFFFFFF00000000 for c in COMMITS)]
    put(f"{OURS}/events/syscalls/sys_enter_ioctl/filter", " || ".join(f"cmd == {c:#x}" for c in cmds))
    for event in ("syscalls/sys_enter_ioctl", "drm/drm_vblank_event_delivered"):
        put(f"{OURS}/events/{event}/enable", "1")


def trace_read():
    """(time, who, pid, kind, detail) since the last call that emptied it."""
    found = []
    for line in text(f"{OURS}/trace").splitlines():
        m = re.match(r"\s*(.+)-(\d+)\s+\[\d+\]\s+\S+\s+([\d.]+): (.*)", line)
        if not m:
            continue
        who, pid, at, what = m[1].strip(), int(m[2]), float(m[3]), m[4]
        if c := re.search(r"cmd: (?:0x)?([0-9a-f]+)", what):
            n = int(c[1], 16) & 0xFFFFFFFF
            found.append((at, who, pid, {SET: "takes", DROP: "gives up"}.get(n, "commits"), ""))
        elif c := re.search(r"file=(\S+), crtc=(\d+), seq=(\d+)", what):
            found.append((at, who, pid, "shown", c[1]))
    return found


# The runs.

class Trial:
    def __init__(self, first, second, watch):
        self.first, self.second, self.watch = first, second, watch

    def owner(self, shown):
        if not shown[1]:
            return "off"
        if len(shown) == 7 and shown[6]:
            return f"black, by {shown[4]}"
        return {self.first.name: "first", self.second.name: "second"}.get(shown[4], f"neither ({shown[4]})")

    def switch(self, to, act=None, limit=3.0, settle=0.3):
        """One switch: what happened, each time in ms from the order. `act` runs right after the order."""
        put(f"{OURS}/trace", "")
        start = len(self.watch.seen)
        before = self.watch.last
        t0 = order_vt(to.vt)
        if act:
            act()
        came = until(lambda: self.watch.by(to.name), limit, 0.001)
        time.sleep(settle)
        end, events = time.monotonic(), trace_read()
        ms = lambda t: None if t is None else (t - t0) * 1000
        first = lambda kind, ok=lambda e: True: next((e for e in events if e[3] == kind and e[0] >= t0 and ok(e)), None)
        commit = first("commits", lambda e: e[1] == to.name)
        shown = [e for e in events if e[3] == "shown" and commit and e[0] >= commit[0]]
        flip = next((e for e in shown if e[4] == shown[-1][4]), None)
        spans, at, now = [], t0, before
        for t, s in self.watch.seen[start:] + [(end, None)]:
            if self.owner(now) not in ("first", "second"):
                spans.append((self.owner(now), (t - at) * 1000))
            at, now = t, s
        gave, took = first("gives up"), first("takes")
        return {
            "came": bool(came), "gave": gave and (ms(gave[0]), gave[1]), "took": took and (ms(took[0]), took[1]), "commit": commit and ms(commit[0]),
            "shown": flip and ms(flip[0]), "neither": spans, "sets": any(s[2] for _, s in self.watch.seen[start:]),
            "gap": max([g for t, g in self.watch.gaps if t0 <= t <= end], default=0) * 1000,
            "raw": [f"{ms(t):8.1f}  {who}-{pid} {kind} {more}" for t, who, pid, kind, more in events if t >= t0 - 0.05]
                 + [f"{ms(t):8.1f}  state: {self.owner(s)}, fb {s[3]}{', sets the mode' if s[2] else ''}" for t, s in self.watch.seen[start:]],
        }

    def row(self, label, r):
        at = lambda v: "      -" if v is None else f"{v:7.1f}"
        who = lambda v: at(v and v[0])
        neither = sum(ms for _, ms in r["neither"])
        what = "; ".join(f"{o} {ms:.0f} ms" for o, ms in r["neither"])
        say(f"{label:<26}{who(r['gave'])}{who(r['took'])}{at(r['commit'])}{at(r['shown'])}{neither:9.0f}  {'yes' if r['sets'] else 'no':<4}{r['gap']:6.1f}"
            f"  {'' if r['came'] else 'its picture never came. '}{what}")

    def head(self):
        say(f"{'ms from the order':<26}{'let go':>7}{'taken':>7}{'commit':>7}{'shown':>7}{'neither':>9}  {'sets the mode'[:4]}{'gap':>6}")


def shows(c, card):
    """Whether the card shows a picture of this compositor's, and not a black one."""
    # Opened while the compositor has the card, and closed again: an open card keeps its number.
    pictures = Pictures(card)
    try:
        def there():
            now = picture(text(f"/sys/kernel/debug/dri/{re.sub(r'[^0-9]', '', card)}/state"))
            return now and now[1] and now[4] == c.name and pictures.black(int(now[3])) is False
        return bool(until(there, 5, 0.05))
    finally:
        os.close(pictures.fd)


def gone(opts):
    """The card taken away under the compositor, and one started on the card that comes back."""
    card, failed = opts.card, 0
    for state in ("in front", "behind another session", "started behind, before its first frame"):
        say(f"\nThe card goes, the compositor {state}")
        c = Compositor("trial-first", FIRST, free_vt())
        other = free_vt((c.vt,))
        order_vt(other if state.startswith("started") else c.vt)
        until(lambda: active_vt() != opts.back, 3)
        said = c.start(card, "gradient")
        ready = c.alive() and c.show("ActiveState") == "active"
        seen = ready and (state.startswith("started") or shows(c, card))
        say(f"   {card}: {said}; {'its picture is on it' if seen and not state.startswith('started') else 'ready' if seen else 'NOT AS IT SHOULD BE'}")
        if state.startswith("behind"):
            order_vt(other)
            paused = until(lambda: "session paused" in text(c.log), 3)
            say(f"   {'it is paused' if paused else 'IT WAS NOT PAUSED'}")
            seen = seen and paused
        t0 = time.monotonic()
        put(f"{opts.gone}/enabled", "0")
        ended = until(lambda: c.show("ActiveState") in ("failed", "inactive"), 6, 0.005)
        took = time.monotonic() - t0
        result, status = c.show("Result"), c.show("ExecMainStatus")
        said_why = "is gone: ending" in text(c.log)
        say(f"   {f'it ended {took:.2f} s after' if ended else 'IT DID NOT END in 6 s;'} ({result}, {status}); the card {'is still there' if os.path.exists(card) else 'is gone'}")
        for line in c.lines()[-8:]:
            say(f"      {line}")
        out("systemctl", "stop", c.unit)
        before = set(glob.glob("/dev/dri/card*"))
        put(f"{opts.gone}/enabled", "1")
        back = until(lambda: set(glob.glob("/dev/dri/card*")) - before, 5)
        out("udevadm", "settle")
        card = min(back) if back else card
        order_vt(c.vt)
        until(lambda: active_vt() == c.vt, 3)
        said = c.start(card, "gradient")
        again = bool(back) and shows(c, card)
        say(f"   started again on {card}: {said}; {'its picture is on it' if again else 'NO PICTURE'}")
        if not again:
            say(f"      terminal {active_vt()} in front, its own {c.vt}; the card shows {picture(text(f'/sys/kernel/debug/dri/{re.sub(r'[^0-9]', '', card)}/state'))}")
            for line in c.lines()[-8:]:
                say(f"      {line}")
        out("systemctl", "stop", c.unit)
        if not (seen and ended and took < 1 and (result, status) == ("exit-code", "1") and said_why and again):
            failed += 1
            say("   FAILED")
    failed += absent(opts)
    say(f"\nthe card gone: {failed} of 6 rounds failed")


def absent(opts):
    """Starts with no card there, the compositor choosing for itself; the failures."""
    failed, enabled = 0, f"{opts.gone}/enabled"
    for then in ("comes 3 s later", "never comes", "never comes, and the compositor is ordered to end"):
        say(f"\nA start with no card, which {then}")
        put(enabled, "0")
        out("udevadm", "settle")
        others = glob.glob("/dev/dri/card*")
        if others:
            say(f"   NOT TRIED: there is another card, {', '.join(others)}")
            put(enabled, "1")
            failed += 1
            continue
        c = Compositor("trial-first", FIRST, free_vt())
        order_vt(c.vt)
        until(lambda: active_vt() == c.vt, 3)
        stopping = []

        def stop():
            t = time.monotonic()
            out("systemctl", "stop", c.unit)
            stopping.append(time.monotonic() - t)

        later = None
        if then.startswith("comes"):
            later = threading.Timer(3, put, (enabled, "1"))
        elif then.endswith("end"):
            later = threading.Timer(3, stop)
        if later:
            later.start()
        t0 = time.monotonic()
        said = c.start(None, "gradient")
        took = time.monotonic() - t0
        if later:
            later.join()
        log = text(c.log)
        waited = "no graphics card yet: waiting" in log
        if then.startswith("comes"):
            cards = glob.glob("/dev/dri/card*")
            seen = said.startswith("READY") and bool(cards) and shows(c, cards[0])
            good = waited and seen
            say(f"   {said}; {'it waited' if waited else 'IT DID NOT WAIT'}; {'its picture is on the card' if seen else 'NO PICTURE'}")
        elif then == "never comes":
            status = c.show("ExecMainStatus")
            good = waited and said == "NOT READY: exit-code" and status == "1" and "no DRM card found by udev" in log and 9 < took < 13
            say(f"   {said}, exit {status}, after {took:.1f} s; {'it waited' if waited else 'IT DID NOT WAIT'}")
        else:
            good = waited and stopping[0] < 1 and "ordered to end while waiting" in log
            say(f"   the order to end was done in {stopping[0]:.2f} s; {'it waited' if waited else 'IT DID NOT WAIT'}; "
                f"{'it says it left' if 'ordered to end while waiting' in log else 'IT DOES NOT SAY THAT IT LEFT'}")
        for line in [x for x in log.splitlines() if re.search(r"card|ERROR|ready on|leaving", x)][-5:]:
            say(f"      {line[:300]}")
        out("systemctl", "stop", c.unit)
        put(enabled, "1")
        out("udevadm", "settle")
        if not good:
            failed += 1
            say("   FAILED")
    return failed


def look(card):
    """What this machine lacks for the trial."""
    kernel = [f"{TRACE}/events/syscalls/sys_enter_ioctl", f"{TRACE}/events/drm/drm_vblank_event_delivered", f"/sys/kernel/debug/dri/{re.sub(r'[^0-9]', '', card)}/state"]
    tools = [shutil.which(p) or p for p in ("systemd-run", "loginctl", "chvt")]
    return [p for p in ["/dev/tty0", *kernel, *tools] if not os.path.exists(p)]


def card_of(first):
    """The card in front, else the first with a screen."""
    for part in first.holds().split(", ") if first else []:
        if part.startswith("/dev/dri/card"):
            return part.split(" ")[0]
    for status in sorted(glob.glob("/sys/class/drm/card*-*/status")):
        if text(status).strip() == "connected":
            return "/dev/dri/" + status.split("/")[4].split("-")[0]
    return "/dev/dri/card0"


def inside(opts):
    """The trial itself, in its unit."""
    if opts.gone:
        return gone(opts)
    first, back = running(), opts.back
    card = opts.card or card_of(first)
    n = re.sub(r"\D", "", card)
    path = f"/sys/kernel/debug/dri/{n}/state"
    os.nice(-5)
    trace_on()
    driver = os.path.basename(os.path.realpath(f"/sys/class/drm/card{n}/device/driver"))
    say(f"kernel {os.uname().release} {os.uname().machine}; {card}, driver {driver}; terminal {back} was in front")
    keyboard = None
    try:
        keyboard = Keyboard()
    except OSError as e:
        say(f"no keyboard could be made in software ({e.strerror}): the keys are not tried")
    if not first:
        say("no compositor of ours was running: the trial starts both")
        first = Compositor("trial-first", FIRST, free_vt())
        order_vt(first.vt)
        until(lambda: active_vt() == first.vt, 3)
        put(f"{OURS}/trace", "")
        said = first.start(card, "gradient")
        time.sleep(1)
        events, born = trace_read(), int(first.show("ExecMainStartTimestampMonotonic") or 0) / 1e6
        commit = next((e[0] for e in events if e[3] == "commits" and e[1] == first.name), None)
        shown = next((e[0] for e in events if commit and e[3] == "shown" and e[0] >= commit), None)
        say(f"the first, started in front: {said}; its first frame shown {f'{(shown - born) * 1000:.0f} ms after its start' if shown else 'NEVER'}")
    if active_vt() != first.vt:
        order_vt(first.vt)
    front_pid = first.pid
    watch = Watch(path, card)
    watch.start()
    if not until(lambda: watch.by(first.name), 3):
        say(f"the first's picture is not on the card: {watch.last}. Stopped here.")
        for line in first.lines():
            say(f"    {line}")
        return
    second = Compositor("trial-second", SECOND, free_vt((first.vt,)))
    trial = Trial(first, second, watch)
    seen = watch.last[6] if len(watch.last) == 7 else None
    say(f"refresh {watch.refresh} Hz; {'the pictures cannot be read: a black one is not told from others' if seen is None else 'the pictures can be read'}; the first on terminal {first.vt}, the second on {second.vt}")

    say("\n1. The second starts while the first is in front")
    said = second.start(card if opts.card else None, "none")
    here = "it stayed behind" if second.came is None else f"BUT ITS TERMINAL CAME TO THE FRONT BY ITSELF, about {second.came:.0f} ms after the order to start"
    say(f"   {said}; {here}")
    say(f"   the second holds: {second.holds()}")
    say(f"   the first holds:  {first.holds()}")
    say("   who has the card open (m: may set it):")
    for line in text(f"/sys/kernel/debug/dri/{n}/clients").splitlines():
        say(f"      {line}")
    say(f"   it told the person's manager: {text(f'{RUN}/systemctl.txt').strip()}; its session is {second.session()}")
    ready = second.alive() and second.show("ActiveState") == "active"
    say("   what the second says:")
    # What it got done before it failed (its renderer on the card, above all), then its last words.
    raw = text(second.log).splitlines()
    for line in second.lines() if ready else [x for x in raw[:-6] if " rouge_compositor" in x] + raw[-6:]:
        say(f"      {line[:700]}")
    front = not ready
    if front:
        say(f"   it waits in: {text(f'/proc/{second.pid}/wchan') or 'nothing, it has ended'}")
        order_vt(second.vt)
        until(lambda: active_vt() == second.vt, 3)
        say(f"   So from here on it is started in front: {second.start(card if opts.card else None, 'none')}; it holds {second.holds()}")
        if not second.alive() or not until(lambda: watch.by(second.name), 3):
            say("   Not in front either: the switches are not tried.")
            return
        time.sleep(0.5)
    if active_vt() != first.vt:
        order_vt(first.vt)
        until(lambda: watch.by(first.name), 3)
        time.sleep(0.5)

    say("\n2. There and back")
    trial.head()
    there = trial.switch(second)
    trial.row("to the second", there)
    held = second.holds()
    keys = keyboard and keyboard.go_to(first.vt)
    if keyboard:
        time.sleep(0.5)
        if not keys:
            order_vt(first.vt)
            until(lambda: watch.by(first.name), 3)
        again = keyboard.go_to(second.vt)
        time.sleep(0.5)
    if active_vt() != second.vt:
        order_vt(second.vt)
        until(lambda: watch.by(second.name), 3)
    home = trial.switch(first)
    trial.row("to the first", home)
    say(f"   the card is let go by {there['gave'] and there['gave'][1]}, and taken by {there['took'] and there['took'][1]}")
    say(f"   the second holds, once in front: {held}")
    if keyboard:
        say(f"   the keyboard: Ctrl+Alt+F{first.vt} in the second {'works' if keys else 'DOES NOTHING'}; Ctrl+Alt+F{second.vt} in the first {'works' if again else 'DOES NOTHING'}")

    say("\n3. Ten switches in a row")
    trial.head()
    for i in range(10):
        to = first if i % 2 else second
        trial.row(f"{i + 1}, to the {'first' if i % 2 else 'second'}", trial.switch(to, settle=0.15))
    words = second.lines()

    say("\n4. The second is killed at the moment of a switch")
    trial.head()
    for label, to, wait in (("to it, at the order", second, 0), ("to it, 4 ms after", second, 0.004), ("to it, 12 ms after", second, 0.012), *[("away from it, at the order", first, 0)] * 4):
        if not second.alive():
            if front:
                order_vt(second.vt)
                until(lambda: active_vt() == second.vt, 3)
            said = second.start(card if opts.card else None, "none")
            if front:
                until(lambda: watch.by(second.name), 3)
                time.sleep(0.3)
            if not second.alive():
                say(f"   the second did not start again: {said}")
                break
            if active_vt() != first.vt:
                order_vt(first.vt)
                until(lambda: watch.by(first.name), 3)
                time.sleep(0.3)
        if to is first:
            order_vt(second.vt)
            until(lambda: watch.by(second.name), 3)
            time.sleep(0.3)

        def kill():
            time.sleep(wait)
            os.kill(second.pid, signal.SIGKILL)

        r = trial.switch(to, act=kill, limit=0.5, settle=1.5)
        trial.row(label, r)
        if to is second:
            say(f"{'':<10}at the end of it terminal {active_vt()} is in front{' still: nobody switched back' if active_vt() == second.vt else ''}, and the card shows {trial.owner(watch.last)}")
            trial.row("  then ordered back", trial.switch(first))
        until(lambda: second.show("ActiveState") in ("failed", "inactive"), 6, 0.05)

    def first_says():
        return first.lines() if first.unit else out("journalctl", "-q", "--no-pager", "-o", "cat", f"_PID={first.pid}", "--since=-5min")[1].splitlines()

    say("\n5. After it")
    same = first.alive() and first.pid == front_pid
    say(f"   the first is {'the same process as before' if same else 'NOT THE SAME PROCESS ANY MORE'}, and its picture is {'on the card' if watch.by(first.name) else 'NOT ON THE CARD'}")
    refused = [x for x in first_says() + second.lines() if re.search(r"frame not drawn|taking the session back failed", x)]
    say(f"   the card refused {len(refused)} frames or returns{'' if not refused else ': ' + refused[0][:300]}")
    if not second.alive():
        if front:
            order_vt(second.vt)
            until(lambda: active_vt() == second.vt, 3)
        second.start(card if opts.card else None, "none")
    if second.alive():
        out("systemctl", "stop", second.unit)
        # A unit that ended well is forgotten by then, and answers as one that never ran.
        ended, status, hangup = second.show("Result"), second.show("ExecMainStatus"), "hangup" in text(second.log)
        say(f"   the second, ended by SIGTERM and SIGHUP together: {'exit 0' if (ended, status) == ('success', '0') else 'NOT AN EXIT 0'} ({ended}, {status}); "
            f"its log {'names' if hangup else 'does not name'} the hangup")
    if active_vt() != first.vt:
        order_vt(first.vt)
        until(lambda: watch.by(first.name), 3)
    if opts.unplug and ready:
        def plug(status):
            """Tells the virtual card, then has the kernel look again, as a real card's driver does by itself."""
            put(opts.unplug, status)
            for file in glob.glob(f"/sys/class/drm/card{n}-*/status"):
                put(file, "detect")
                say(f"   {file.split('/')[-2]} is {text(file).strip()}")

        say("\n6. The screen goes while the second waits behind")
        said = second.start(card if opts.card else None, "none")
        plug("2")
        order_vt(second.vt)
        t0 = time.monotonic()
        ended = until(lambda: second.show("ActiveState") in ("failed", "inactive"), 6, 0.02)
        say(f"   {said}; {f'it ended {time.monotonic() - t0:.1f} s after it came to the front' if ended else 'IT DID NOT END in 6 s'} ({second.show('Result')}, {second.show('ExecMainStatus')})")
        for line in text(second.log).splitlines()[-6:]:
            say(f"      {line[:400]}")
        plug("1")
        order_vt(first.vt)
        until(lambda: watch.by(first.name), 3)
    say("\nThe first switch, event by event")
    for line in there["raw"]:
        say(line)
    say("\nThe first way back")
    for line in home["raw"]:
        say(line)
    say("\nWhat the second said up to the end of 3, its last lines")
    for line in words[-30:]:
        say(f"   {line}")
    say("\nWhat the first said, its last lines")
    for line in [x for x in first_says() if re.search(r"session|page flip|first frame", x)][-30:]:
        say(f"   {line[:330]}")


def begin(opts):
    """Sets up the way back, then the trial's unit, and follows its report."""
    back = active_vt()
    if out("systemctl", "is-active", f"{TIMER}.timer")[0] == 0:
        sys.exit("a trial is still running (its timer is)")
    shutil.rmtree(RUN, ignore_errors=True)
    os.makedirs(f"{RUN}/bin", mode=0o700)
    put(REPORT, "")
    loaded = os.path.exists("/sys/module/uinput")
    put(BACK, f"""# Ends the trial and brings back what was in front. Run by the trial's unit and by the timer.
[ "$1" != timer ] || systemctl kill -s KILL {TRIAL}.service 2>/dev/null
timeout 10 chvt {back}
systemctl kill -s KILL {FIRST}.service {SECOND}.service 2>/dev/null
timeout 10 chvt {back} && echo "terminal {back} is in front again ($1)" >> {REPORT}
sleep 0.5
systemctl reset-failed {FIRST}.service {SECOND}.service 2>/dev/null
[ ! -d {OURS} ] || {{ echo 0 > {OURS}/events/enable; rmdir {OURS}; }}
{'' if loaded else 'modprobe -r uinput 2>/dev/null'}
[ "$1" = timer ] || systemctl stop {TIMER}.timer
""")
    code, said = out("systemd-run", "--quiet", "--collect", f"--unit={TIMER}", f"--on-active={TIMER_LIMIT}", "--timer-property=AccuracySec=1s", "/bin/sh", BACK, "timer")
    if code or out("systemctl", "is-active", f"{TIMER}.timer")[0]:
        sys.exit(f"the timer that brings the screen back did not start, so nothing else does: {said}")
    shutil.copy(os.path.realpath(__file__), LOOP)
    for name in ("trial-first", "trial-second"):
        os.symlink(opts.compositor, f"{RUN}/bin/{name}")
    put(f"{RUN}/bin/systemctl", f'#!/bin/sh\necho "$*" >> {RUN}/systemctl.txt\n')
    os.chmod(f"{RUN}/bin/systemctl", 0o700)
    code, said = out("systemd-run", "--quiet", "--collect", f"--unit={TRIAL}", f"-pRuntimeMaxSec={UNIT_LIMIT}", f"-pExecStopPost=/bin/sh {BACK} trial",
                     f"-pStandardOutput=append:{REPORT}", f"-pStandardError=append:{REPORT}", sys.executable, "-I", LOOP, "--inside", "--back", str(back), *(["--card", opts.card] if opts.card else []), *(["--unplug", opts.unplug] if opts.unplug else []),
                     *(["--gone", opts.gone] if opts.gone else []))
    if code:
        out("/bin/sh", BACK, "trial")
        sys.exit(f"the trial did not start: {said}")
    print(f"The trial runs by itself now; its report: {REPORT}", flush=True)
    done = 0
    while True:
        ended = out("systemctl", "is-active", TRIAL)[1] not in ("active", "activating", "deactivating")
        new = text(REPORT)[done:]
        done += len(new)
        print(new, end="", flush=True)
        if ended:
            break
        time.sleep(0.5)


def main():
    p = argparse.ArgumentParser(description="See the head of this file.")
    p.add_argument("--look", action="store_true", help="only say what this machine lacks for the trial")
    p.add_argument("--card", help="the card, where the compositor's own choice is not the one meant")
    p.add_argument("--compositor", default=COMPOSITOR)
    p.add_argument("--unplug", metavar="FILE", help="a virtual card's connector's status file (see the head)")
    p.add_argument("--gone", metavar="DIR", help="a virtual card's configfs folder, with --card (see the head)")
    p.add_argument("--inside", action="store_true", help=argparse.SUPPRESS)
    p.add_argument("--back", type=int, help=argparse.SUPPRESS)
    opts = p.parse_args()
    if os.geteuid():
        sys.exit("as root, please")
    if opts.inside:
        return inside(opts)
    if opts.gone and (not opts.card or running()):
        sys.exit("--gone wants --card, the virtual card, and no compositor of ours running")
    first = running()
    card = opts.card or card_of(first)
    lacks = look(card) + ([] if os.path.exists(opts.compositor) else [opts.compositor])
    print(f"{card}; terminal {active_vt()} in front, {f'our compositor on {first.vt}' if first else 'no compositor of ours running'}; lacking: {', '.join(lacks) or 'nothing'}")
    if opts.look or lacks:
        sys.exit(1 if lacks else 0)
    begin(opts)


if __name__ == "__main__":
    main()
