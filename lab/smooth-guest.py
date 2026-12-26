#!/usr/bin/env python3
"""The guest part of lab/smooth.sh (task T274): how evenly the compositor
draws, and how late its drawing thread runs, under load, with and without one
lever of the base system at a time. Runs as root on the TEST image.

    smooth-guest.py run [options]   measure (see lab/smooth.sh)
    smooth-guest.py restore         undo whatever a run left changed
    smooth-guest.py load KIND ...   one load, as the test account

Every change a run makes is first written to the undo journal (UNDO), so
that `restore` puts it back after any end of the run.
"""
import argparse, bisect, contextlib, ctypes, glob, fcntl, json, math, mmap, os, pwd, random, re, resource, shutil, signal, socket, struct
import subprocess, sys, threading, time

HERE = "/run/smooth"
UNDO = HERE + "/undo.jsonl"
CG = "/sys/fs/cgroup"
TRACE = "/sys/kernel/tracing/instances/smooth"
PREEMPT = "/sys/kernel/debug/sched/preempt"
ME = os.path.abspath(__file__)

# The bound agreed with the desktop (T274): wake to running, in 99 of 100.
WAIT_BOUND_MS = 0.5
COMM = "rouge-composito"  # the compositor's name as the kernel keeps it
LOADS = ["none", "cpu", "build", "bigwrite", "smallwrite", "memory", "cpu+bigwrite"]
# The levers of a run that names none. The others gave no gain on the test PC
# (bfq, iocost) or are refused at run time (preempt), and run when named.
DEFAULT_LEVERS = ["slice", "rt", "memlow"]
# Which lever is worth taking under which load (any part of a joined load).
MATTERS = {
    "slice": {"cpu", "build", "memory"},
    "rt": {"cpu", "build", "memory"},
    "preempt": {"build", "bigwrite", "smallwrite"},
    "memlow": {"memory"},
    "bfq": {"bigwrite", "smallwrite"},
    "iocost": {"bigwrite", "smallwrite"},
}


class Failed(Exception):
    pass


class Stopped(BaseException):
    """A signal: not caught by any row, only undone after."""


class Unavailable(Exception):
    """A lever this kernel does not offer."""


def say(text):
    print(text, flush=True)


def read(path):
    with open(path) as f:
        return f.read().strip()


def write(path, value):
    with open(path, "w") as f:
        f.write(value)


def sh(*cmd, timeout=60, check=True):
    r = subprocess.run(cmd, capture_output=True, text=True, timeout=timeout)
    if check and r.returncode:
        raise Failed(f"{' '.join(cmd)}: {r.stderr.strip() or r.stdout.strip()}")
    return r.stdout.strip()


def as_user(user, *cmd, **kw):
    u = pwd.getpwnam(user)
    return sh("setpriv", f"--reuid={u.pw_uid}", f"--regid={u.pw_gid}", "--init-groups", "--",
              "env", f"XDG_RUNTIME_DIR=/run/user/{u.pw_uid}", *cmd, **kw)


# --- the undo journal ------------------------------------------------------------

def journal(**entry):
    with open(UNDO, "a") as f:
        f.write(json.dumps(entry) + "\n")
        f.flush()
        os.fsync(f.fileno())


def undo_one(e):
    kind = e["kind"]
    if kind == "file":
        if os.path.exists(e["path"]):
            write(e["path"], e["value"])
    elif kind == "sched":
        if os.path.exists(f"/proc/{e['tid']}"):
            sched_set(e["tid"], **e["attr"])
    elif kind == "rlimit":
        if os.path.exists(f"/proc/{e['pid']}"):
            resource.prlimit(e["pid"], resource.RLIMIT_RTTIME, tuple(e["value"]))
    elif kind == "unit":
        as_user(e["user"], "systemctl", "--user", "stop", e["unit"], check=False)
        as_user(e["user"], "systemctl", "--user", "reset-failed", e["unit"], check=False)
    elif kind == "dir":
        shutil.rmtree(e["path"], ignore_errors=True)
    elif kind == "tracing":
        if os.path.isdir(TRACE):
            write(TRACE + "/tracing_on", "0")
            os.rmdir(TRACE)
    elif kind == "session":
        sh("rouge-session", "stop", e["user"], check=False)
    elif kind == "aside":
        # Only where the copy that was moved aside is there is anything removed. With
        # the session down, so that nothing writes into the folder that goes away.
        if os.path.lexists(e["to"]):
            unit = f"rouge-session@{e['user']}.service"
            running = sh("systemctl", "is-active", unit, check=False) == "active"
            if running:
                sh("rouge-session", "stop", e["user"], timeout=90)
            as_user(e["user"], "rm", "-rf", "--", e["path"])
            as_user(e["user"], "mv", "-T", "--", e["to"], e["path"])
            if running:
                sh("rouge-session", "start", e["user"], timeout=90)
    elif kind == "session-again":
        if sh("systemctl", "is-active", f"rouge-session@{e['user']}.service", check=False) != "active":
            sh("rouge-session", "start", e["user"], timeout=90)
    elif kind == "scale":
        Desk(e["user"]).ask("set_scale", scale=e["scale"], way=e["way"])
    elif kind == "vt":
        sh("chvt", e["vt"])


def undo_to(mark=0):
    """Undoes the journal's entries from `mark` on, last first."""
    if not os.path.exists(UNDO):
        return []
    lines = open(UNDO).read().splitlines()
    bad = []
    for line in reversed(lines[mark:]):
        try:
            undo_one(json.loads(line))
        except Exception as err:  # the rest must still be undone
            bad.append(f"{line}: {err}")
    with open(UNDO, "w") as f:
        f.write("".join(l + "\n" for l in lines[:mark]))
    for b in bad:
        say(f"NOT PUT BACK: {b}")
    return bad


def mark():
    return len(open(UNDO).read().splitlines()) if os.path.exists(UNDO) else 0


def set_file(path, value, old=None):
    journal(kind="file", path=path, value=read(path) if old is None else old)
    write(path, value)


# --- sched_setattr -----------------------------------------------------------------

SYS_SETATTR, SYS_GETATTR = {"x86_64": (314, 315), "aarch64": (274, 275)}[os.uname().machine]
libc = ctypes.CDLL(None, use_errno=True)
ATTR = "IIQiIQQQII"  # size, policy, flags, nice, priority, runtime, deadline, period, util_min, util_max
KEEP_POLICY = 0x08


def sched_get(tid):
    buf = ctypes.create_string_buffer(struct.calcsize(ATTR))
    if libc.syscall(SYS_GETATTR, tid, buf, len(buf), 0):
        raise OSError(ctypes.get_errno(), "sched_getattr")
    v = struct.unpack(ATTR, buf.raw)
    return {"policy": v[1], "flags": v[2] & 1, "nice": v[3], "priority": v[4], "runtime": v[5]}


def sched_set(tid, policy, flags, nice, priority, runtime):
    # util_min and util_max are left alone: no flag names them.
    buf = ctypes.create_string_buffer(struct.pack(ATTR, 48, policy, flags, nice, priority, runtime, 0, 0, 0, 0))
    if libc.syscall(SYS_SETATTR, tid, buf, 0):
        raise OSError(ctypes.get_errno(), "sched_setattr")


# --- loads (run as the test account, in a transient unit of app.slice) -----------------

def load(args):
    kind = args.kind
    signal.signal(signal.SIGTERM, lambda *_: os._exit(0))
    cpus = len(os.sched_getaffinity(0))

    def forked(n, work):
        for i in range(n):
            if os.fork() == 0:
                signal.signal(signal.SIGTERM, signal.SIG_DFL)
                work(i)
                os._exit(0)
        while True:
            os.wait()

    def spin(_):
        while True:
            pass

    def chain(_):
        # Many short processes, each with a little work and a little reading: a build's shape.
        while True:
            subprocess.run(["/bin/sh", "-c", "i=0; while [ $i -lt 3000 ]; do i=$((i+1)); done; "
                            "cat /usr/lib/os-release >/dev/null"], stdout=subprocess.DEVNULL)

    def big(_):
        block = os.urandom(1 << 20)
        fd = os.open(f"{args.scratch}/big", os.O_WRONLY | os.O_CREAT, 0o600)
        while True:
            os.lseek(fd, 0, 0)
            for i in range(args.size >> 20):
                os.write(fd, block)
                if i % 64 == 63:
                    os.fdatasync(fd)
            os.fdatasync(fd)

    def small(n):
        block = os.urandom(4096)
        fd = os.open(f"{args.scratch}/small{n}", os.O_WRONLY | os.O_CREAT, 0o600)
        while True:
            os.pwrite(fd, block, random.randrange(4096) * 4096)
            os.fdatasync(fd)

    def memory(_):
        # Anonymous memory held just under the unit's limit, swept all the time, and a file read
        # through what is left, so that the kernel has to reclaim without end.
        m = mmap.mmap(-1, args.size, flags=mmap.MAP_PRIVATE | mmap.MAP_ANONYMOUS)
        half = os.urandom(2048) + bytes(2048)  # compresses about two to one, as real memory may
        for at in range(0, args.size, 4096):
            m[at:at + 4096] = half
        fd = os.open(f"{args.scratch}/read", os.O_RDONLY)
        at = 0
        while True:
            for _ in range(4096):
                m[at] = 1
                at = (at + 4096) % args.size
            if not os.read(fd, 16 << 20):
                os.lseek(fd, 0, 0)

    if kind == "cpu":
        forked(3 * cpus, spin)
    elif kind == "build":
        forked(2 * cpus, chain)
    elif kind == "bigwrite":
        forked(1, big)
    elif kind == "smallwrite":
        forked(4, small)
    elif kind == "memory":
        memory(0)


# --- the compositor ---------------------------------------------------------------------

class Desk:
    def __init__(self, user):
        self.user = user
        self.uid = pwd.getpwnam(user).pw_uid
        self.unit = f"rouge-session@{user}.service"

    def ask(self, cmd, **fields):
        s = socket.socket(socket.AF_UNIX)
        s.settimeout(10)
        with s:
            s.connect(f"/run/user/{self.uid}/wayland-1.control")
            s.sendall(json.dumps({"cmd": cmd, **fields}).encode() + b"\n")
            b = b""
            while not b.endswith(b"\n"):
                got = s.recv(65536)
                if not got:
                    raise Failed(f"the control socket closed on {cmd}")
                b += got
        r = json.loads(b)
        if not r.get("ok"):
            raise Failed(f"{cmd}: {r.get('error')}")
        return r

    def pid(self):
        return int(sh("systemctl", "show", "-P", "MainPID", self.unit))

    def cgroup(self):
        return CG + read(f"/proc/{self.pid()}/cgroup").split("::", 1)[1]


# --- input: a pointer and a keyboard of our own ----------------------------------------------

EV_SYN, EV_KEY, EV_ABS = 0, 1, 3


def ui(nr, size=4, d=1):
    return (d << 30) | (size << 16) | (ord("U") << 8) | nr


class Input:
    def __init__(self, width, height):
        self.w, self.h = width, height
        self.mouse = self.device(b"lab pointer", [0x110], True)
        self.keys = self.device(b"lab keyboard", list(range(1, 128)), False)
        time.sleep(1.5)

    def device(self, name, keys, absolute):
        fd = os.open("/dev/uinput", os.O_WRONLY | os.O_NONBLOCK)
        fcntl.ioctl(fd, ui(100), EV_KEY)
        for k in keys:
            fcntl.ioctl(fd, ui(101), k)
        if absolute:
            fcntl.ioctl(fd, ui(100), EV_ABS)
            for axis, most in ((0, self.w - 1), (1, self.h - 1)):
                fcntl.ioctl(fd, ui(103), axis)
                fcntl.ioctl(fd, ui(4, 28), struct.pack("HHiiiiii", axis, 0, 0, 0, most, 0, 0, 10))
        fcntl.ioctl(fd, ui(3, 92), struct.pack("HHHH80sI", 3, 0x1209, 0x2740 + absolute, 1, name, 0))
        fcntl.ioctl(fd, 0x5501)
        return fd

    def event(self, fd, *events):
        for t, c, v in events + ((EV_SYN, 0, 0),):
            os.write(fd, struct.pack("llHHi", 0, 0, t, c, v))

    def to(self, x, y):
        self.event(self.mouse, (EV_ABS, 0, int(max(0, min(self.w - 1, x)))), (EV_ABS, 1, int(max(0, min(self.h - 1, y)))))

    def button(self, v):
        self.event(self.mouse, (EV_KEY, 0x110, v))

    def press(self, *keys):
        for k in keys:
            self.event(self.keys, (EV_KEY, k, 1))
            time.sleep(0.01)
        for k in reversed(keys):
            self.event(self.keys, (EV_KEY, k, 0))
            time.sleep(0.01)

    def close(self):
        self.button(0)
        for fd in (self.mouse, self.keys):
            fcntl.ioctl(fd, 0x5502)
            os.close(fd)


# --- one window of measurement --------------------------------------------------------------

def front_window(desk, app=None):
    """The window that has the keyboard, or `app`'s newest one."""
    ws = [w for w in desk.ask("windows")["windows"] if w["mapped"] and not w.get("minimized")]
    if not ws:
        raise Failed("no window on the desktop to move")
    if app:
        named = [w for w in ws if w["app_id"] == app]
        if not named:
            raise Failed(f"no window of {app}")
        return max(named, key=lambda w: w["id"])
    return ([w for w in ws if w["focused"]] or ws)[0]


def grip(w):
    """Where a window is held to be moved: its frame's title, or else a point of what it
    says of itself can be dragged (its title bar is its own, with controls in it)."""
    g = w["frame"] or w
    if w["frame"]:
        return g["x"] + g["width"] * 0.45, g["y"] + 14
    areas = (w.get("shape") or {}).get("drag") or []

    def drags(x, y):
        held = False
        for how, ax, ay, aw, ah in areas:
            if ax <= x < ax + aw and ay <= y < ay + ah:
                held = how == "add"
        return held

    for part in (0.45, 0.3, 0.6, 0.2, 0.7, 0.1, 0.8, 0.9):
        x = w["width"] * part
        for y in (6, 22):
            if drags(x, y):
                return g["x"] + x, g["y"] + y
    return g["x"] + g["width"] * 0.45, g["y"] + 4


def bring_up(desk, pointer, app):
    """Gives `app`'s newest window the keyboard, and with it the top: a window that a script
    opens comes under the one in use. Clicks near its edges until one of them shows."""
    for part in (None, 0.5, 0.9, 0.1, 0.7, 0.3):
        w = front_window(desk, app)
        if w["focused"]:
            return
        if part is None:
            continue
        g = w["frame"] or w
        for x, y in ((g["x"] + g["width"] - 8, g["y"] + g["height"] * part),
                     (g["x"] + g["width"] * part, g["y"] + g["height"] - 8),
                     (g["x"] + 8, g["y"] + g["height"] * part)):
            if 0 <= x < pointer.w and 0 <= y < pointer.h:
                pointer.to(x, y)
                time.sleep(0.1)
                pointer.button(1)
                time.sleep(0.05)
                pointer.button(0)
                time.sleep(0.4)
                if front_window(desk, app)["focused"]:
                    return
    raise Failed(f"{app}'s window could not be brought to the front")


def percentile(values, q):
    v = sorted(values)
    return v[min(len(v) - 1, int(q * len(v)))] if v else 0


def drag(desk, pointer, seconds, period=2.5, reach=150, app=None):
    """Moves the front window round a circle by its title and reads the compositor's frame log
    meanwhile."""
    w = front_window(desk, app)
    g = w["frame"] or w
    x0, y0 = grip(w)
    radius = max(20, min(reach, (pointer.h - y0) / 3, (pointer.w - x0) / 2, x0 / 2))
    recent, whole, stop, moved = {}, {}, threading.Event(), [0.0]

    def reader():
        while not stop.is_set():
            f = desk.ask("frames")["frames"]
            recent.update((at, us) for at, us in f["recent"])
            whole.update((at, us) for at, us in f["whole"])
            now = front_window(desk, app)
            n = now["frame"] or now
            moved[0] = max(moved[0], math.hypot(n["x"] - g["x"], n["y"] - g["y"]))
            stop.wait(0.2)

    pointer.to(x0, y0)
    time.sleep(0.2)
    pointer.button(1)
    time.sleep(0.1)
    before = desk.ask("frames")
    thread = threading.Thread(target=reader, daemon=True)
    thread.start()
    late_ticks = []
    t0 = last = time.monotonic()
    while (now := time.monotonic()) - t0 < seconds:
        a = 2 * math.pi * (now - t0) / period
        pointer.to(x0 + radius * math.sin(a), y0 + radius * (1 - math.cos(a)))
        late_ticks.append((now - last) * 1000 - 4)
        last = now
        time.sleep(0.004)
    after = desk.ask("frames")
    stop.set()
    thread.join(15)
    pointer.to(x0, y0)
    time.sleep(0.05)
    pointer.button(0)

    start, end = before["uptime_ms"], after["uptime_ms"]
    refresh = desk.ask("info")["output"]["refresh_mhz"]
    frame = 1e6 / refresh
    at = sorted(a for a in recent if start + 200 < a <= end)
    gaps = [b - a for a, b in zip(at, at[1:])]
    drawn = after["frames"]["drawn"] - before["frames"]["drawn"]
    cost = [us for a, us in (whole or recent).items() if start < a <= end]
    return {
        "drawn": drawn,
        "seen": len([a for a in recent if start < a <= end]),
        "per_s": round(drawn / ((end - start) / 1000), 1),
        "refresh_hz": round(refresh / 1000, 1),
        "late_gaps": sum(x > 1.5 * frame for x in gaps),
        "missed": sum(max(0, round(x / frame) - 1) for x in gaps),
        "longest_gap_ms": round(max(gaps, default=0), 1),
        "draw_ms_p50": round(percentile(cost, 0.5) / 1000, 2),
        "draw_ms_p99": round(percentile(cost, 0.99) / 1000, 2),
        "pace_late": after["frames"]["late"] - before["frames"]["late"],
        "moved_pt": round(moved[0]),
        "input_late_ms_max": round(max(late_ticks), 1),
    }


def launcher(desk, pointer, openings):
    """Command-Space, then Escape, and what the compositor says each opening took."""
    before = desk.ask("launcher")["launcher"]["openings"]
    for _ in range(openings):
        pointer.press(125, 57)
        time.sleep(0.8)
        pointer.press(1)
        time.sleep(0.4)
    r = desk.ask("launcher")["launcher"]
    if r["open"]:
        pointer.press(1)
    n = r["openings"] - before
    took = [us / 1000 for us in r["shown_us"][-n:]] if n else []
    return {"openings": n, "shown": len(took), "ms_p50": round(percentile(took, 0.5), 1),
            "ms_max": round(max(took, default=0), 1)}


class Trace:
    """The kernel's own record of the drawing thread's wakes and switches."""

    def __init__(self, tid):
        self.tid = tid
        journal(kind="tracing")
        if not os.path.isdir(TRACE):
            os.mkdir(TRACE)
        write(TRACE + "/tracing_on", "0")
        write(TRACE + "/trace_clock", "mono")
        write(TRACE + "/buffer_size_kb", "8192")
        write(TRACE + "/events/sched/sched_waking/filter", f"pid == {tid}")
        write(TRACE + "/events/sched/sched_switch/filter", f"prev_pid == {tid} || next_pid == {tid}")
        write(TRACE + "/events/sched/sched_waking/enable", "1")
        write(TRACE + "/events/sched/sched_switch/enable", "1")

    def start(self):
        write(TRACE + "/trace", "")
        write(TRACE + "/tracing_on", "1")

    def stop(self):
        write(TRACE + "/tracing_on", "0")
        lost = 0
        for c in os.listdir(TRACE + "/per_cpu"):
            lost += int(re.search(r"overrun: (\d+)", read(f"{TRACE}/per_cpu/{c}/stats")).group(1))
        waits = {"wake": [], "preempted": []}
        running, since, began, busy = False, None, None, 0.0
        line_re = re.compile(r" (\d+\.\d+): (sched_waking|sched_switch): (.*)")
        with open(TRACE + "/trace") as f:
            for line in f:
                m = line_re.search(line)
                if not m:
                    continue
                t, event, rest = float(m.group(1)), m.group(2), m.group(3)
                if event == "sched_waking":
                    if not running and since is None:
                        since = (t, "wake")
                    continue
                prev = re.search(r"prev_pid=(\d+) prev_prio=\d+ prev_state=(\S+)", rest)
                if int(re.search(r"next_pid=(\d+)", rest).group(1)) == self.tid:
                    if since:
                        waits[since[1]].append((t - since[0]) * 1000)
                    running, since, began = True, None, t
                elif int(prev.group(1)) == self.tid:
                    running = False
                    if began:
                        busy += t - began
                    since = (t, "preempted") if prev.group(2).startswith("R") else None
        wake, again = waits["wake"], waits["preempted"]
        return {
            "wakes": len(wake),
            "wait_ms_p50": round(percentile(wake, 0.5), 3),
            "wait_ms_p99": round(percentile(wake, 0.99), 3),
            "wait_ms_max": round(max(wake, default=0), 3),
            "preempted": len(again),
            "preempted_ms_p99": round(percentile(again, 0.99), 3),
            "preempted_ms_max": round(max(again, default=0), 3),
            "busy_s": round(busy, 3),
            "lost": lost,
        }


# --- the longest stretch without a sleep ----------------------------------------------------

class Switches:
    """Every switch to and from a thread: all of them are recorded, since the thread of a
    session that is only starting has no number yet."""

    def __init__(self):
        journal(kind="tracing")
        if not os.path.isdir(TRACE):
            os.mkdir(TRACE)
        write(TRACE + "/tracing_on", "0")
        write(TRACE + "/trace_clock", "mono")
        write(TRACE + "/buffer_size_kb", "16384")
        write(TRACE + "/events/sched/sched_switch/enable", "1")

    def only(self, tid):
        write(TRACE + "/events/sched/sched_switch/filter", f"prev_pid == {tid} || next_pid == {tid}" if tid else "0")

    def start(self):
        write(TRACE + "/trace", "")
        write(TRACE + "/tracing_on", "1")

    def stop(self, tid):
        """The thread's runs: (from, to, whether it then slept), in seconds. Only while it
        was the compositor: at a session's start the same process is a script first."""
        write(TRACE + "/tracing_on", "0")
        lost = 0
        for c in os.listdir(TRACE + "/per_cpu"):
            lost += int(re.search(r"overrun: (\d+)", read(f"{TRACE}/per_cpu/{c}/stats")).group(1))
        runs, began = [], None
        line_re = re.compile(r" (\d+\.\d+): sched_switch: .*?prev_comm=(.+?) prev_pid=(\d+) prev_prio=\d+ prev_state=(\S+) ==> .*next_pid=(\d+)")
        mine = f"_pid={tid} "
        with open(TRACE + "/trace") as f:
            for line in f:
                if mine not in line:
                    continue
                m = line_re.search(line)
                if not m:
                    continue
                t = float(m.group(1))
                if int(m.group(5)) == tid:
                    began = t
                elif int(m.group(3)) == tid and began is not None:
                    if m.group(2) == COMM:
                        runs.append((began, t, not m.group(4).startswith("R")))
                    began = None
        return runs, lost


def longest_stretch(runs):
    """The most processor time the thread had between two sleeps: what RLIMIT_RTTIME counts."""
    most = now = 0.0
    for a, b, slept in runs:
        now += b - a
        most = max(most, now)
        if slept:
            now = 0.0
    return most


def highest_share(runs, span=1.0):
    """The largest part of any `span` seconds that the thread was running."""
    starts, before = [a for a, _, _ in runs], [0.0]
    for a, b, _ in runs:
        before.append(before[-1] + b - a)

    def busy_until(t):
        i = bisect.bisect_right(starts, t)
        if not i:
            return 0.0
        a, b, _ = runs[i - 1]
        return before[i - 1] + min(t, b) - a

    places = starts + [b - span for _, b, _ in runs]
    return max((busy_until(t + span) - busy_until(t) for t in places), default=0.0) / span


def audio(user):
    """Whether the audio services' data threads are real time while a silent stream plays."""
    unit = "smooth-silence.service"
    journal(kind="unit", user=user, unit=unit)
    # Zeros, at no volume; and nothing of it is remembered for the next stream.
    as_user(user, "systemd-run", "--user", "--quiet", "--collect", f"--unit={unit}", "-p", "RuntimeMaxSec=30",
            "/usr/bin/pw-cat", "--playback", "--raw", "--rate", "48000", "--channels", "2", "--format", "s16",
            "--volume", "0", "-P", "{ state.restore-props = false state.restore-target = false }", "/dev/zero")
    time.sleep(4)
    nodes = json.loads(as_user(user, "pw-dump"))
    playing = any((n.get("info") or {}).get("props", {}).get("application.name") == "pw-cat"
                  and n["info"].get("state") == "running" for n in nodes if n.get("type") == "PipeWire:Interface:Node")
    uid = pwd.getpwnam(user).pw_uid
    found = []
    for pid in filter(str.isdigit, os.listdir("/proc")):
        with contextlib.suppress(OSError):
            name = read(f"/proc/{pid}/comm")
            if name not in ("pipewire", "wireplumber", "pipewire-pulse", "pw-cat") or os.stat(f"/proc/{pid}").st_uid != uid:
                continue
            for tid in map(int, os.listdir(f"/proc/{pid}/task")):
                thread = read(f"/proc/{pid}/task/{tid}/comm")
                if thread.startswith("data-loop"):
                    a = sched_get(tid)
                    found.append({"process": name, "thread": thread, "priority": a["priority"],
                                  "policy": {0: "OTHER", 1: "FIFO", 2: "RR"}.get(a["policy"], str(a["policy"]))})
    as_user(user, "systemctl", "--user", "stop", unit, check=False)
    for f in found:
        say("audio-thread " + " ".join(f"{k}={v}" for k, v in f.items()))
    services = [f for f in found if f["process"] != "pw-cat"]
    realtime = bool(services) and all(f["policy"] in ("FIFO", "RR") for f in services)
    say(f"audio stream_running={'yes' if playing else 'no'} services_data_threads={len(services)} "
        f"all_realtime={'yes' if realtime else 'no'}")
    return {"playing": playing, "threads": found, "all_realtime": realtime}


def picture(desk):
    s = socket.socket(socket.AF_UNIX)
    s.settimeout(30)
    with s:
        s.connect(f"/run/user/{desk.uid}/wayland-1.control")
        s.sendall(b'{"cmd":"picture"}\n')
        f = s.makefile("rb")
        head = json.loads(f.readline())
        if not head.get("ok") or len(f.read(head["bytes"])) != head["bytes"]:
            raise Failed(f"no picture: {head}")


def app_units(user):
    out = as_user(user, "systemctl", "--user", "list-units", "--no-legend", "--plain", "app-*.service")
    return {line.split()[0] for line in out.splitlines() if line}


def run_longest(args):
    """The drawing thread alone through what the desktop does, one thing at a time."""
    active = sh("systemctl", "list-units", "--no-legend", "--plain", "--state=active", "rouge-session@*.service")
    running = active.split()[0].split("@")[1].removesuffix(".service") if active else None
    user = args.user or running or "dev"
    desk = Desk(user)
    had = sh("systemctl", "is-active", desk.unit, check=False) == "active"
    trace = Switches()
    results, state = [], {}

    def wait_ready():
        for _ in range(90):
            with contextlib.suppress(Failed, OSError):
                if desk.ask("launcher")["launcher"]["ready"]:
                    return
            time.sleep(1)
        raise Failed("the desktop is not ready after 90 s")

    def step(name, act, rest=3):
        try:
            tid = state.get("tid")
            trace.only(tid)
            trace.start()
            t0 = time.monotonic()
            note = act() or ""
            time.sleep(rest)
            took = time.monotonic() - t0
            runs, lost = trace.stop(tid or desk.pid())
            if lost:
                raise Failed(f"the trace lost {lost} events")
            if not runs:
                raise Failed("the drawing thread was never seen")
            if tid and desk.pid() != tid:
                raise Failed("the compositor was restarted")
            r = {"step": name, "stretch_ms": round(longest_stretch(runs) * 1000, 2),
                 "share_1s_pct": round(100 * highest_share(runs), 1),
                 "busy_ms": round(1000 * sum(b - a for a, b, _ in runs)), "seconds": round(took, 1),
                 "realtime": real_time(desk)}
            results.append(r)
            say("longest " + " ".join(f"{k}={v}" for k, v in r.items()) + note)
        except (Failed, OSError, subprocess.TimeoutExpired) as err:
            results.append({"step": name, "invalid": str(err)})
            say(f'longest step={name} valid=no why="{err}"')
        finally:
            write(TRACE + "/tracing_on", "0")

    def skip(name, why):
        say(f'skipped step={name} why="{why}"')

    pointer = None
    bad = []
    try:
        # A session's start: only the test account's running session is ended for it.
        if had and user != "dev" and not args.restart_session:
            skip("session-start", f"{user}'s session is running; --restart-session ends and starts it")
            if args.cold:
                raise Failed("--cold needs the session ended")
        else:
            journal(kind="session-again" if had else "session", user=user)
            if had:
                sh("rouge-session", "stop", user, timeout=90)
                time.sleep(3)
            if args.cold:
                say(f"cold: moved aside: {', '.join(card_caches(user)) or 'nothing was there'}")

            def start():
                sh("rouge-session", "start", user, timeout=90)
                wait_ready()
            step("session-start", start, rest=8)
        if sh("systemctl", "is-active", desk.unit, check=False) != "active":
            journal(kind="session", user=user)
            sh("rouge-session", "start", user, timeout=90)
        wait_ready()
        if desk.ask("lock_state")["lock"]["stage"] != "open":
            raise Failed("the screen is locked")
        time.sleep(5)
        state["tid"] = desk.pid()
        out = desk.ask("info")["output"]
        say(json.dumps({"image": sh("sh", "-c", ". /usr/lib/os-release; echo $PRETTY_NAME $IMAGE_VERSION"),
                        "cpus": len(os.sched_getaffinity(0)), "backend": desk.ask("info")["backend"], "output": out}))
        step("idle", lambda: None)
        skip("wallpaper-change", "this desktop has no way to change its wallpaper yet; it is drawn anew at a scale change")

        was = desk.ask("scale")["outputs"][0]
        journal(kind="scale", user=user, scale=was["scale"], way=was["way"])

        def rescale():
            for scale in (1.5 if was["scale"] != 1.5 else 1.25, 2, was["scale"]):
                desk.ask("set_scale", scale=scale)
                time.sleep(2)
        step("scale-change", rescale)

        vt = read("/sys/class/tty/tty0/active").removeprefix("tty")
        journal(kind="vt", vt=vt)

        def away():
            sh("chvt", "1")
            time.sleep(3)
            sh("chvt", vt)
        step("vt-away-and-back", away, rest=5)

        if args.sleep:
            def sleep():
                # The system's own way to sleep: its unit runs what prepares the graphics
                # driver, which rtcwake goes past. The clock is set first, so that a
                # machine that cannot be woken by it is not put to sleep.
                write("/sys/class/rtc/rtc0/wakealarm", "0")
                write("/sys/class/rtc/rtc0/wakealarm", "+12")
                sh("systemctl", "start", "systemd-suspend.service", timeout=90)
            step("sleep-and-wake", sleep, rest=8)
        else:
            skip("sleep-and-wake", "only with --sleep")

        def pictures():
            for _ in range(3):
                picture(desk)
                time.sleep(1)
        step("picture-of-screen", pictures)

        opened = []

        def open_app(name):
            before = app_units(user)
            as_user(user, "/usr/libexec/rouge-dev/rouge-dev-app", name, timeout=60)
            time.sleep(3)
            for unit in app_units(user) - before:
                journal(kind="unit", user=user, unit=unit)
                opened.append(unit)

        def apps():
            names = [l.split("\t")[0] for l in read("/usr/lib/rouge/dev/apps.list").splitlines() if l and l[0] != "#"][:5]
            for name in names:
                open_app(name)
            return f" apps={','.join(names)}"
        step("five-apps", apps, rest=5)

        pointer = Input(round(out["size"][0] / out["scale"]), round(out["size"][1] / out["scale"]))

        def fast_drag(app, needs_blur):
            def act():
                before = desk.ask("material")["stats"]["blurs"]
                f = drag(desk, pointer, 8, period=0.7, reach=300, app=app)
                blurs = desk.ask("material")["stats"]["blurs"] - before
                if f["moved_pt"] < 10:
                    raise Failed(f"{app}'s window did not move: it is covered where it is held")
                if needs_blur and not blurs:
                    raise Failed("nothing was blurred again")
                return f" window={app} blurs={blurs} frames={f['drawn']}"
            return act

        # Messages is the app with a blur behind a part of its window. The windows this run
        # opened are ended first; then it is dragged itself, and then an opaque window over it.
        for unit in opened:
            as_user(user, "systemctl", "--user", "stop", unit, check=False)
        for name, top, app, needs_blur in (
                ("drag-blurred-window", "messages", "com.rougeos.prototypes.Messages", True),
                ("drag-over-blurred-window", "demo", "com.rougeos.Demo", False)):
            open_app(top)
            time.sleep(3)
            try:
                bring_up(desk, pointer, app)
            except Failed as err:
                say(f'note step={name} why="{err}"')
            step(name, fast_drag(app, needs_blur))

        sound = audio(user)
    finally:
        if pointer:
            pointer.close()
        bad = undo_to(0)
        say("put back: " + ("everything" if not bad else f"NOT ALL: {bad}"))
    valid = [r for r in results if "stretch_ms" in r]
    if valid:
        say(f"longest of-all stretch_ms={max(r['stretch_ms'] for r in valid)} share_1s_pct={max(r['share_1s_pct'] for r in valid)}")
    json.dump({"results": results, "audio": sound}, open(HERE + "/results.json", "w"), indent=1)
    return 1 if bad or len(valid) != len(results) or not results else 0


def card_caches(user):
    """Moves the folders of the graphics card's compiled programs aside, to be put back."""
    cache = pwd.getpwnam(user).pw_dir + "/config/cache"
    found = [p for n in ("nvidia", "mesa_shader_cache*") for p in sorted(glob.glob(f"{cache}/{n}"))
             if not p.endswith(".smooth-aside")]
    for path in found:
        to = path + ".smooth-aside"
        if os.path.lexists(to):
            raise Failed(f"{to} is there from before: look at it first")
        journal(kind="aside", user=user, path=path, to=to)
        as_user(user, "mv", "-T", "--", path, to)
    return [os.path.basename(p) for p in found]


def real_time(desk):
    """What the compositor says of its drawing thread; "unknown" until it says anything."""
    with contextlib.suppress(Failed, OSError, ValueError):
        return str(desk.ask("info").get("realtime", "unknown")).replace(" ", "_")
    return "unknown"


def stalls(cgroup):
    """Microseconds that something in the compositor's scope was stalled, by resource."""
    return {r: int(re.search(r"some .*total=(\d+)", read(f"{cgroup}/{r}.pressure")).group(1)) for r in ("cpu", "memory", "io")}


# --- the loads, from root's side -----------------------------------------------------------------

class Loads:
    def __init__(self, desk, disk, scratch, margin):
        self.desk, self.disk, self.scratch, self.margin = desk, disk, scratch, margin
        self.units = {}

    def meminfo(self, key):
        return int(re.search(rf"^{key}:\s+(\d+)", read("/proc/meminfo"), re.M).group(1)) * 1024

    def room(self):
        return min(shutil.disk_usage(self.scratch).free, shutil.disk_usage("/sysroot").free)

    def file(self, name, size):
        if size > self.room() // 3:
            raise Failed(f"not enough free disk for a {size >> 20} MiB scratch file")
        path = f"{self.scratch}/{name}"
        if not os.path.exists(path):
            as_user(self.desk.user, "dd", "if=/dev/urandom", f"of={path}", "bs=1M", f"count={size >> 20}",
                    "conv=fsync", "status=none", timeout=180)

    def start(self, names, seconds):
        for kind in names:
            unit = f"smooth-load-{kind}.service"
            limit, size, extra = (2 if kind == "build" else 1) << 30, 0, []
            if kind == "bigwrite":
                size = min(2 << 30, self.room() // 4) >> 20 << 20
                if size < 256 << 20:
                    raise Failed("less than 1 GiB free: no large writes")
            elif kind == "memory":
                self.file("read", min(1 << 30, self.room() // 4) >> 20 << 20)
                sh("sync")
                limit = (self.meminfo("MemAvailable") - self.margin) >> 20 << 20
                if limit < 1 << 30:
                    raise Failed("less than 1 GiB of memory free above the margin")
                # Less headroom than the file is long, on any size of machine.
                size = limit - (384 << 20)
                extra = ["-p", "MemorySwapMax=2G"]
            journal(kind="unit", user=self.desk.user, unit=unit)
            as_user(self.desk.user, "systemd-run", "--user", "--quiet", "--collect", f"--unit={unit}",
                    "--slice=app.slice", "-p", f"MemoryMax={limit}", "-p", f"RuntimeMaxSec={seconds}",
                    "-p", "OOMScoreAdjust=900", *extra,
                    "/usr/bin/python3", "-I", ME, "load", kind, "--scratch", self.scratch, "--size", str(size))
            cg = CG + as_user(self.desk.user, "systemctl", "--user", "show", "-P", "ControlGroup", unit)
            self.units[kind] = {"unit": unit, "cgroup": cg, "limit": limit, "size": size}
            if kind == "memory":
                for _ in range(120):
                    if int(read(cg + "/memory.current")) > size * 0.95:
                        break
                    time.sleep(0.5)
                else:
                    raise Failed("the memory load did not reach its size in 60 s")

    def counters(self):
        c = {"written": int(read(f"/sys/class/block/{self.disk}/stat").split()[6]) * 512}
        for kind, u in self.units.items():
            try:
                c[kind] = {
                    "cpu_us": int(re.search(r"usage_usec (\d+)", read(u["cgroup"] + "/cpu.stat")).group(1)),
                    "memory": int(read(u["cgroup"] + "/memory.current")),
                    "scanned": int(re.search(r"^pgscan (\d+)", read(u["cgroup"] + "/memory.stat"), re.M).group(1)),
                }
            except FileNotFoundError:
                c[kind] = None
        return c

    def check(self, before, after, seconds):
        """What each load did during the window, and why it cannot be counted if it did not."""
        did, bad = {}, []
        written = after["written"] - before["written"]
        for kind, u in self.units.items():
            a, b = before[kind], after[kind]
            if not a or not b:
                why = sh("journalctl", "-b", "-o", "cat", "--since=-60s", "--grep",
                         f"oom.*{u['unit']}|{u['unit']}.*oom|Out of memory: Killed", check=False)
                bad.append(f"the {kind} load ended during the window" + (f" ({why.splitlines()[-1][:200]})" if why else ""))
                continue
            busy = (b["cpu_us"] - a["cpu_us"]) / 1e6 / seconds
            did[kind] = {"cores_busy": round(busy, 2)}
            if kind in ("cpu", "build") and busy < 0.25 * len(os.sched_getaffinity(0)):
                bad.append(f"the {kind} load used only {busy:.1f} cores")
            if kind in ("bigwrite", "smallwrite"):
                did[kind]["disk_written_mib"] = written >> 20
                if written < (50 << 20 if kind == "bigwrite" else 1 << 20):
                    bad.append(f"the {kind} load wrote only {written >> 10} KiB to the disk")
            if kind == "memory":
                scanned = b["scanned"] - a["scanned"]
                did[kind].update(held_mib=b["memory"] >> 20, limit_mib=u["limit"] >> 20, pages_scanned=scanned)
                if b["memory"] < 0.8 * u["limit"] or scanned < 1000:
                    bad.append("the memory load was not reclaiming at its limit")
        return did, bad

    def stop(self):
        self.units = {}


# --- the levers ------------------------------------------------------------------------------

def lever_slice(desk, args, disk):
    tid = desk.pid()
    old = sched_get(tid)
    journal(kind="sched", tid=tid, attr={**old, "runtime": 0})
    want = args.slice_us * 1000
    sched_set(tid, old["policy"], old["flags"] | KEEP_POLICY, old["nice"], old["priority"], want)
    got = sched_get(tid)["runtime"]
    if got != want:
        raise Failed(f"slice asked {want} ns, the kernel says {got}")
    return lambda: f"slice {sched_get(tid)['runtime'] / 1e6} ms"


def lever_rt(desk, args, disk):
    pid = desk.pid()
    bound = args.rt_bound_ms * 1000
    old_limit = resource.prlimit(pid, resource.RLIMIT_RTTIME)
    journal(kind="rlimit", pid=pid, value=list(old_limit))
    # The bound: a drawing thread that runs this long without resting is ended by the kernel.
    resource.prlimit(pid, resource.RLIMIT_RTTIME, (bound, bound))
    journal(kind="sched", tid=pid, attr={**sched_get(pid), "runtime": 0})
    sched_set(pid, os.SCHED_RR, 1, 0, 1, 0)

    def proof():
        a, l = sched_get(pid), resource.prlimit(pid, resource.RLIMIT_RTTIME)
        if a["policy"] != os.SCHED_RR or a["priority"] != 1 or l[1] != bound:
            raise Failed(f"real time not in force: {a}, bound {l}")
        return f"SCHED_RR 1, bound {l[1] // 1000} ms"
    return proof


def lever_preempt(desk, args, disk):
    try:
        was = read(PREEMPT)
        set_file(PREEMPT, "full", old=re.search(r"\((\w+)\)", was).group(1))
    except (OSError, AttributeError) as err:
        raise Unavailable(f"the kernel refuses the switch ({err}); only preempt=full on a signed command line")

    def proof():
        if "(full)" not in read(PREEMPT):
            raise Failed(f"preempt is {read(PREEMPT)}")
        return "preempt full"
    return proof


def lever_memlow(desk, args, disk):
    scope = desk.cgroup()
    user = os.path.dirname(scope)
    manager = f"{user}/user@{desk.uid}.service"
    slice_ = f"{manager}/session.slice"
    # What the desktop held at rest, before any load: under load some of it is gone already.
    own = dict(zip((scope, slice_), args.at_rest))
    both = own[scope] + own[slice_]
    # Every ancestor has to promise what its children claim.
    want = {f"{CG}/user.slice": both, user: both, manager: own[slice_], **own}
    for cg in (f"{CG}/user.slice", user, manager, scope, slice_):
        set_file(cg + "/memory.low", str(want[cg]))

    def proof():
        got = {c: int(read(c + "/memory.low")) for c in want}
        if any(abs(got[c] - want[c]) > 4096 * 4 for c in want):
            raise Failed(f"memory.low not in force: {got}")
        return f"memory.low scope {got[scope] >> 20} MiB, session.slice {got[slice_] >> 20} MiB"
    return proof


def scheduler(disk):
    return re.search(r"\[([\w-]+)\]", read(f"/sys/block/{disk}/queue/scheduler")).group(1)


def io_controller(*cgroups):
    for cg in cgroups:
        if "io" not in read(cg + "/cgroup.subtree_control").split():
            journal(kind="file", path=cg + "/cgroup.subtree_control", value="-io")
            write(cg + "/cgroup.subtree_control", "+io")


def lever_bfq(desk, args, disk):
    path = f"/sys/block/{disk}/queue/scheduler"
    if "bfq" not in read(path):
        sh("modprobe", "bfq", check=False)
    if "bfq" not in read(path):
        raise Unavailable("no BFQ in this kernel")
    set_file(path, "bfq", old=scheduler(disk))
    scope = desk.cgroup()
    io_controller(CG, f"{CG}/user.slice", os.path.dirname(scope))
    weight = scope + "/io.bfq.weight"
    set_file(weight, "1000", old=read(weight).split()[-1])

    def proof():
        if scheduler(disk) != "bfq" or read(weight).split()[-1] != "1000":
            raise Failed("BFQ or the session's weight is not in force")
        return "scheduler bfq, session's io weight 1000 against 100"
    return proof


def lever_iocost(desk, args, disk):
    qos = f"{CG}/io.cost.qos"
    if not os.path.exists(qos):
        raise Unavailable("no io.cost in this kernel")
    dev = read(f"/sys/class/block/{disk}/dev")
    scope = desk.cgroup()
    io_controller(CG, f"{CG}/user.slice", os.path.dirname(scope))
    journal(kind="file", path=qos, value=f"{dev} enable=0")
    write(qos, f"{dev} enable=1 ctrl=auto")
    weight = scope + "/io.weight"
    set_file(weight, "default 1000", old="default " + read(weight).split()[-1])

    def proof():
        line = [l for l in read(qos).splitlines() if l.startswith(dev + " ")]
        if not line or "enable=1" not in line[0] or read(weight).split()[-1] != "1000":
            raise Failed("io.cost or the session's weight is not in force")
        return "io.cost on, session's io weight 1000 against 100"
    return proof


LEVERS = {"slice": lever_slice, "rt": lever_rt, "preempt": lever_preempt, "memlow": lever_memlow,
          "bfq": lever_bfq, "iocost": lever_iocost}


# --- fewer processors ------------------------------------------------------------------------

CPUS = "/sys/devices/system/cpu"


def keep_cpus(keep):
    """Takes every processor but `keep` offline, through the undo journal."""
    have = sorted(int(d[3:]) for d in os.listdir(CPUS) if re.fullmatch(r"cpu\d+", d))
    if len(keep) < 1 or any(c not in have for c in keep):
        raise Failed(f"--keep-cpus names processors this machine does not have: {keep}")
    for c in have:
        online = f"{CPUS}/cpu{c}/online"
        if c not in keep and os.path.exists(online) and read(online) == "1":
            set_file(online, "0")
    if read(f"{CPUS}/online") != read_list(keep):
        raise Failed(f"processors online are {read(CPUS + '/online')}, asked for {keep}")


def read_list(cpus):
    """The kernel's way of writing a set of processors: 0-1,4."""
    runs = []
    for c in sorted(set(cpus)):
        if runs and c == runs[-1][1] + 1:
            runs[-1][1] = c
        else:
            runs.append([c, c])
    return ",".join(str(a) if a == b else f"{a}-{b}" for a, b in runs)


# --- the run --------------------------------------------------------------------------------

def snapshot(desk, disk):
    """Everything a lever may change, to be compared before and after."""
    pid = desk.pid()
    scope = desk.cgroup()
    user = os.path.dirname(scope)
    s = {
        "compositor pid": pid,
        "drawing thread": sched_get(pid),
        "rttime limit": list(resource.prlimit(pid, resource.RLIMIT_RTTIME)),
        "disk scheduler": scheduler(disk),
        "processors online": read(CPUS + "/online"),
    }
    for c in os.listdir(CPUS):
        for name in ("scaling_governor", "energy_performance_preference"):
            path = f"{CPUS}/{c}/cpufreq/{name}"
            if re.fullmatch(r"cpu\d+", c) and os.path.exists(path):
                with contextlib.suppress(OSError):  # an offline processor has no answer
                    s[f"{c} {name}"] = read(path)
    for cg in (CG, f"{CG}/user.slice", user, scope, f"{user}/user@{desk.uid}.service",
               f"{user}/user@{desk.uid}.service/session.slice"):
        for name in ("cgroup.subtree_control", "memory.low", "io.weight", "io.bfq.weight", "io.cost.qos"):
            if os.path.exists(f"{cg}/{name}"):
                value = read(f"{cg}/{name}")
                if name == "io.cost.qos":
                    # The kernel keeps a device's line once it was set: switched off is as before.
                    value = "\n".join(l for l in value.splitlines() if " enable=0" not in l)
                s[f"{cg[len(CG):] or '/'} {name}"] = value
    return s


def measure(desk, pointer, trace, loads, args, proof):
    time.sleep(args.settle)
    scope = desk.cgroup()
    pid = desk.pid()
    in_force = proof() if proof else "as shipped"
    before, pressure = loads.counters(), stalls(scope)
    t0 = time.monotonic()
    trace.start()
    frames = drag(desk, pointer, args.seconds)
    opened = launcher(desk, pointer, args.openings)
    waits = trace.stop()
    took = time.monotonic() - t0
    waits["busy_pct"] = round(100 * waits["busy_s"] / took)
    after = loads.counters()
    did, bad = loads.check(before, after, took)
    if proof:
        proof()
    if desk.pid() != pid:
        bad.append("the compositor was restarted during the window")
    if frames["drawn"] < 5 * args.seconds:
        bad.append(f"only {frames['drawn']} frames drawn while a window was dragged")
    if frames["moved_pt"] < 10:
        bad.append("the dragged window did not move")
    if frames["seen"] < 0.9 * frames["drawn"]:
        bad.append(f"the frame log was read too late: {frames['seen']} of {frames['drawn']} frames seen")
    if waits["wakes"] < 50:
        bad.append(f"only {waits['wakes']} wakes of the drawing thread traced")
    if waits["lost"]:
        bad.append(f"the trace lost {waits['lost']} events")
    if opened["openings"] != args.openings or opened["shown"] != args.openings:
        bad.append(f"the launcher opened {opened['shown']} of {args.openings} times")
    after_p = stalls(scope)
    return {"in_force": in_force, "realtime": real_time(desk), "frames": frames, "launcher": opened, "thread": waits,
            "scope_stalled_ms": {k: round((after_p[k] - pressure[k]) / 1000) for k in pressure},
            "load_did": did, "invalid": bad}


def row(r):
    """One line a load and lever, for a person and a program: `row` then key=value, no spaces in a
    value but in the quoted `why`, which comes last."""
    f, t, l = r.get("frames"), r.get("thread"), r.get("launcher")
    v = {"load": r["load"], "lever": r["lever"], "valid": "no" if r["invalid"] else "yes",
         "realtime": r.get("realtime", "unknown")}
    if f:
        v.update(fps=f["per_s"], frames=f["drawn"], missed=f["missed"], gap_max_ms=f["longest_gap_ms"],
                 draw_p99_ms=f["draw_ms_p99"],
                 wait_p50_ms=t["wait_ms_p50"], wait_p99_ms=t["wait_ms_p99"], wait_max_ms=t["wait_ms_max"],
                 wait_ok="unknown" if r["invalid"] else "yes" if t["wait_ms_p99"] <= WAIT_BOUND_MS else "no",
                 preempted=t["preempted"], preempted_max_ms=t["preempted_ms_max"], thread_busy_pct=t["busy_pct"],
                 launch_p50_ms=l["ms_p50"], launch_max_ms=l["ms_max"],
                 load_cores=round(sum(d["cores_busy"] for d in r["load_did"].values()), 2))
    line = "row " + " ".join(f"{k}={x}" for k, x in v.items())
    return line + (' why="' + "; ".join(r["invalid"]).replace('"', "'").replace("\n", " ") + '"' if r["invalid"] else "")


def run(args):
    signals = (signal.SIGTERM, signal.SIGINT, signal.SIGHUP, signal.SIGPIPE)

    def stop(*_):
        for s in signals:  # once: the undoing is not interrupted
            signal.signal(s, signal.SIG_IGN)
        raise Stopped
    for s in signals:
        signal.signal(s, stop)
    loads_wanted = args.loads.split(",") if args.loads else LOADS
    levers_wanted = [] if args.levers == "none" else (args.levers.split(",") if args.levers else DEFAULT_LEVERS)
    for l in loads_wanted:
        if any(p not in ("none", "cpu", "build", "bigwrite", "smallwrite", "memory") for p in l.split("+")):
            raise Failed(f"no such load: {l}")
    for l in levers_wanted:
        if l not in LEVERS:
            raise Failed(f"no such lever: {l}")
    # The measuring program must not be what is late: real time above anything a lever gives.
    os.sched_setscheduler(0, os.SCHED_RR | os.SCHED_RESET_ON_FORK, os.sched_param(2))
    if not os.path.isdir("/sys/kernel/tracing/events"):
        raise Failed("no tracefs")
    if args.cold and not args.longest:
        raise Failed("--cold goes with --longest")
    if args.longest:
        return run_longest(args)

    active = sh("systemctl", "list-units", "--no-legend", "--plain", "--state=active", "rouge-session@*.service")
    user = args.user or (active.split()[0].split("@")[1].removesuffix(".service") if active else "dev")
    desk = Desk(user)
    if sh("systemctl", "is-active", desk.unit, check=False) != "active":
        say(f"no session: starting {user}'s, and ending it after the run")
        journal(kind="session", user=user)
        sh("rouge-session", "start", user, timeout=90)
        time.sleep(15)
    if desk.ask("lock_state")["lock"]["stage"] != "open":
        raise Failed("the screen is locked")
    for _ in range(60):  # a session just started is not all there yet
        if desk.ask("launcher")["launcher"]["ready"]:
            break
        time.sleep(1)
    else:
        raise Failed("the launcher is not ready")
    source = sh("findmnt", "-no", "SOURCE", "/sysroot").split("[")[0]
    disk = sh("lsblk", "-no", "PKNAME", source).split()[0]
    env = dict(e.split("=", 1) for e in open(f"/proc/{desk.pid()}/environ").read().split("\0") if "=" in e)
    # The home folder itself is read-only on the image; the cache folder is on the disk.
    scratch = f"{env.get('XDG_CACHE_HOME', env['HOME'])}/smooth-scratch"
    journal(kind="dir", path=scratch)
    as_user(user, "rm", "-rf", scratch)
    as_user(user, "mkdir", "-m", "700", scratch)
    as_user(user, "chattr", "+C", scratch, check=False)  # overwritten in place: the disk does not fill

    base = mark()  # what is undone before the machine is compared with how it was
    everything = snapshot(desk, disk)
    if args.keep_cpus:
        keep_cpus([int(c) for c in args.keep_cpus.split(",")])
        time.sleep(3)
    info = desk.ask("info")
    out = info["output"]
    preempt_boot = sh("journalctl", "-k", "-b", "-o", "cat", "--grep", "Dynamic Preempt", check=False)
    head = {
        "image": sh("sh", "-c", ". /usr/lib/os-release; echo $PRETTY_NAME $IMAGE_VERSION"),
        "kernel": os.uname().release, "cpus": len(os.sched_getaffinity(0)), "online": read(CPUS + "/online"), "preempt": preempt_boot,
        "backend": info["backend"], "output": out, "disk": disk, "scheduler": scheduler(disk),
        "slice_ns": sched_get(desk.pid())["runtime"],
    }
    say(json.dumps(head))
    pointer = Input(round(out["size"][0] / out["scale"]), round(out["size"][1] / out["scale"]))
    scope = desk.cgroup()
    args.at_rest = [int(read(c + "/memory.current")) for c in
                    (scope, f"{os.path.dirname(scope)}/user@{desk.uid}.service/session.slice")]
    head["at_rest_mib"] = [b >> 20 for b in args.at_rest]
    say(f"at rest: the session's scope holds {head['at_rest_mib'][0]} MiB, session.slice {head['at_rest_mib'][1]} MiB")
    trace = Trace(desk.pid())
    loads = Loads(desk, disk, scratch, args.margin_mib << 20)

    plan = [(l, [x for x in levers_wanted if args.all_pairs or MATTERS[x] & set(l.split("+"))]) for l in loads_wanted]
    windows = sum(1 + len(x) for _, x in plan)
    each = args.settle + args.seconds + args.openings * 1.3 + 2
    say(f"{windows} windows, about {windows * each / 60:.0f} min")
    say(f"wait_ok: the drawing thread ran within {WAIT_BOUND_MS} ms of its wake in 99 of 100 wakes")
    results, refused = [], {}
    try:
        for name, levers in plan:
            group = mark()
            try:
                parts = [p for p in name.split("+") if p != "none"]
                # Memory held at a limit is thrashing, and ended for it after a while: one of
                # its own for every row, started with the lever already on.
                fresh = "memory" in parts
                if not fresh:
                    loads.start(parts, int((1 + len(levers)) * (each + 20) + 30))
                    if parts:
                        time.sleep(3)
                for lever in [None, *levers]:
                    if lever in refused:
                        continue
                    here = mark()
                    try:
                        proof = LEVERS[lever](desk, args, disk) if lever else None
                        if fresh:
                            loads.start(parts, int(each + 120))
                            time.sleep(3)
                        r = measure(desk, pointer, trace, loads, args, proof)
                        r.update(load=name, lever=lever or "-")
                        results.append(r)
                        say(row(r))
                    except Unavailable as err:
                        refused[lever] = str(err)
                        say(f'skipped lever={lever} why="{err}"')
                    except (Failed, OSError, subprocess.TimeoutExpired) as err:
                        results.append({"load": name, "lever": lever or "-", "invalid": [str(err)]})
                        say(row(results[-1]))
                    finally:
                        pointer.button(0)
                        undo_to(here)
                        if fresh:
                            loads.stop()
            except (Failed, subprocess.TimeoutExpired) as err:
                results.append({"load": name, "lever": "-", "invalid": [str(err)]})
                say(row(results[-1]))
            finally:
                undo_to(group)
                loads.stop()
    finally:
        pointer.close()
        left = undo_to(base)
        after = snapshot(desk, disk)
        if args.keep_cpus:
            # The default slice goes by the number of processors, and a thread that has not run
            # since still shows the old one; a slice a lever set is undone by the journal.
            for x in (everything, after):
                x["drawing thread"].pop("runtime")
        changed = {k: [everything.get(k), after.get(k)] for k in {*everything, *after} if everything.get(k) != after.get(k)}
        left += undo_to(0)
        if os.path.isdir(TRACE) or os.path.exists(scratch):
            left.append("the trace instance or the scratch folder is still there")
        say("put back: " + ("everything" if not changed and not left else f"NOT ALL: {changed} {left}"))
        json.dump({"head": head, "results": results, "refused": refused, "changed": changed},
                  open(HERE + "/results.json", "w"), indent=1)
    bad = sum(bool(r["invalid"]) for r in results)
    say(f"{len(results) - bad} windows measured, {bad} invalid, levers not run: {', '.join(refused) or 'none'}")
    return 1 if bad or changed or not results else 0


def main():
    p = argparse.ArgumentParser()
    p.add_argument("command", choices=["run", "restore", "load"])
    p.add_argument("kind", nargs="?")
    p.add_argument("--loads")
    p.add_argument("--levers")
    p.add_argument("--all-pairs", action="store_true")
    p.add_argument("--user")
    p.add_argument("--keep-cpus")
    p.add_argument("--longest", action="store_true")
    p.add_argument("--sleep", action="store_true")
    p.add_argument("--cold", action="store_true")
    p.add_argument("--restart-session", action="store_true")
    p.add_argument("--seconds", type=float, default=8)
    p.add_argument("--settle", type=float, default=2)
    p.add_argument("--openings", type=int, default=4)
    p.add_argument("--slice-us", type=int, default=300)
    p.add_argument("--rt-bound-ms", type=int, default=500)
    p.add_argument("--margin-mib", type=int, default=256)
    p.add_argument("--scratch")
    p.add_argument("--size", type=int, default=0)
    args = p.parse_args()
    if args.command == "load":
        load(args)
    elif args.command == "restore":
        sys.exit(1 if undo_to(0) else 0)
    else:
        try:
            sys.exit(run(args))
        except Failed as err:
            say(f"FAILED: {err}")
            undo_to(0)
            sys.exit(1)


if __name__ == "__main__":
    main()
