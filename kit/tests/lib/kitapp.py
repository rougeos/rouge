"""Shared helpers for the conformance checks and the benchmarks: start an app, talk to it through
our inspect interface (docs/backend.md, "The inspect interface") and the demo's probe socket,
read per-thread CPU and memory from /proc, and drive the headless session's pointer.

Linux only, like the session they run in (tests/lib/session.sh). Nothing here talks to the
renderer's own sockets.
"""
import atexit, functools, json, os, re, shutil, socket, statistics, subprocess, sys, time

LIB = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(LIB))  # kit/
# A Unix socket's path is limited to 107 bytes, 103 on macOS (sun_path); the checks put their apps' sockets
# in RUN (an inspect socket, the renderer's beside it with ".renderer" added, a canvas's control
# socket), up to about 40 bytes below it. A workspace on a long path (a git worktree's) leaves too
# little: binding then failed far from the cause. So RUN is tests/run when that leaves the room, and
# otherwise a short folder of this workspace's own under the temporary directory (printed once).
#
# RUN and RESULTS (tests/results: what is kept to look at) are made when a name of theirs is first
# asked for, `from kitapp import RUN` or `kitapp.RUN`, and when an app starts; not by importing this
# file, which plain tests do on any machine (T1171). In this file: run_folder(), results_folder().
SOCKET_PATH_MAX = 103 if sys.platform == "darwin" else 107
_RUN_ROOM = 48


@functools.cache
def run_folder():
    run = os.path.join(ROOT, "tests", "run")
    if len(run) + _RUN_ROOM > SOCKET_PATH_MAX:
        import zlib
        run = os.path.join("/tmp", f"kit-run-{zlib.crc32(ROOT.encode()):08x}")
        if len(run) + _RUN_ROOM > SOCKET_PATH_MAX:
            raise SystemExit(f"kitapp: no short folder for the apps' sockets ({run})")
        if not os.environ.get("KIT_RUN_NOTED"):
            os.environ["KIT_RUN_NOTED"] = "1"
            print(f"kitapp: run folder {run} (the workspace's path is too long for sockets under tests/run)",
                  file=sys.stderr, flush=True)
    os.makedirs(run, exist_ok=True)
    return run


@functools.cache
def results_folder():
    results = os.path.join(ROOT, "tests", "results")
    os.makedirs(results, exist_ok=True)
    return results


def __getattr__(name):
    """RUN and RESULTS, asked of this module by another."""
    folder = {"RUN": run_folder, "RESULTS": results_folder}.get(name)
    if folder is None:
        raise AttributeError(f"module {__name__!r} has no attribute {name!r}")
    return folder()


def socket_path(path):
    """`path`, if a Unix socket can be bound there; otherwise a clear error, not one from bind()."""
    if len(path) > SOCKET_PATH_MAX:
        raise SystemExit(f"socket path is {len(path)} bytes, over the {SOCKET_PATH_MAX} a Unix socket allows: {path}")
    return path


def inspect_path(path):
    """`path` for KIT_INSPECT, if the renderer's own socket beside it can be reached too. The
    renderer binds a longer one through an alias and says nothing, and every request then waits
    for it (hosted macOS run 51274582400)."""
    socket_path(path + ".renderer")
    return path


NODE = os.environ.get("KIT_NODE") or shutil.which("node") or "node"
CLI = os.path.join(ROOT, "packages", "cli", "node", "cli.mjs")
DEMO = os.path.join(ROOT, "apps", "demo")
BUNDLE = os.path.join(DEMO, "dist", "app.mjs")
SESSION = os.environ.get("SESS_STATE", os.path.expanduser("~/kit/sess"))
CLK = os.sysconf("SC_CLK_TCK")

# Painters. "cpu" is the software painter the proof measured with; it is chosen with a variable
# of the Rune backend's, the one place the tests name a backend detail (docs/backend.md).
PAINTER_ENV = {"cpu": {"RUNE_CPU_FIRST": "only"}, "gpu": {"RUNE_CPU_FIRST": "off"}, "shipped": {}}


def check_seat():
    """Fails loudly when the session's held keyboard (wtype) or virtual pointer (vinput) has
    exited: without the keyboard every window is blurred, and what a check sees after that is the
    dead seat, not the app (T071). Run as each app starts and stops."""
    for name in ("wtype", "vinput"):
        if name == "wtype" and os.path.exists(os.path.join(SESSION, "blurred")):
            continue  # away on purpose (`blurred`)
        try:
            pid = int(open(os.path.join(SESSION, f"{name}.pid")).read().strip())
        except (OSError, ValueError):
            continue
        if not os.path.exists(f"/proc/{pid}"):
            msg = f"the session's {name} ({'the held keyboard' if name == 'wtype' else 'the virtual pointer'}) has exited; checks from here are not to be trusted"
            print(f"FAIL session.seat: {msg}", flush=True)
            raise RuntimeError(msg)


class blurred:
    """`with blurred():` every window of the session loses focus, the pointer staying where it
    is, and gets it back at the end (tests/lib/session.sh blur, focus)."""

    def __enter__(self):
        subprocess.run([os.path.join(LIB, "session.sh"), "blur"], check=True, timeout=10)
        return self

    def __exit__(self, *exc):
        subprocess.run([os.path.join(LIB, "session.sh"), "focus"], check=True, timeout=10)
        return False


def answers(path):
    """Whether somebody listens at a Unix socket. Its file is there a moment before that, and a
    connection made in between is refused."""
    with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as s:
        try:
            s.connect(path)
        except OSError:
            return False
    return True


def line_call(path, req, timeout=30):
    """One JSON line out, one JSON line back, on a Unix socket."""
    s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    s.settimeout(timeout)
    s.connect(path)
    s.sendall((json.dumps(req) + "\n").encode())
    buf = b""
    while b"\n" not in buf:
        c = s.recv(1 << 20)
        if not c:
            break
        buf += c
    s.close()
    return json.loads(buf.split(b"\n", 1)[0])


class InspectError(RuntimeError):
    pass


def on(surface):
    """A request's `surface` field, when a surface is named."""
    return {} if surface is None else {"surface": surface}


class Inspect:
    """Our inspect interface: tree, act, snapshot, idle, frames."""

    def __init__(self, path):
        self.path = path

    def call(self, op, wait=30, **kw):
        r = line_call(self.path, dict(op=op, **kw), wait)
        if "error" in r:
            raise InspectError(f"{op}: {r['error']}")
        return r["ok"]

    def tree(self):
        """The app's tree. A shell surface that closes while it is read is told as an error: it is read again without it."""
        for _ in range(3):
            try:
                return self.call("tree")
            except InspectError as e:
                if " not found (open: " not in str(e):
                    raise
        return self.call("tree")

    # `surface`: in an app of shell surfaces, the surface's name; without one, the one shown
    # (docs/backend.md, "The inspect interface"; T543).
    def act(self, id, action="press", surface=None):
        return self.call("act", id=id, action=action, **on(surface))

    def snapshot(self, path, surface=None):
        return self.call("snapshot", path=path, **on(surface))

    def idle(self, timeout=5, surface=None):
        return self.call("idle", wait=timeout + 5, timeout=timeout, **on(surface))

    def drawn(self, id, surface=None):
        return self.call("drawn", id=id, **on(surface))

    def frames(self):
        return self.call("frames", wait=3)

    def present(self, timeout=10):
        """One more frame, drawn even with nothing changed, and the answer once it is on screen:
        `frame`, `batch` (the last batch applied before it), `shown` ("display": the display
        system confirmed it; "sent": the platform only took it). docs/backend.md, `present`."""
        return self.call("present", wait=timeout + 5, timeout=timeout)


class App:
    """The demo (or another bundle) started in its own process, with the inspect interface and
    the demo's probe socket. `dev=True` starts it in dev mode with hot reload. `cwd`: the folder it
    starts in, whose package.json's `kit` section is the app's declaration (the demo's by default).
    `pass_fds`: descriptors the app inherits (a shell piece's feed, as the compositor hands it)."""

    def __init__(self, tab="basics", size="1000x760", n=0, painter="cpu", bundle=BUNDLE, dev=False,
                 single=False, env=None, db=None, cwd=None, args=(), pass_fds=()):
        check_seat()
        run = run_folder()
        results_folder()  # the checks write their pictures there by its path
        self.insp_path = inspect_path(os.path.join(run, f"inspect-{n}.sock"))
        self.prob = socket_path(os.path.join(run, f"probe-{n}.sock"))
        for p in (self.insp_path, self.prob, self.insp_path + ".renderer"):
            if os.path.exists(p):
                os.remove(p)
        self.inspect = Inspect(self.insp_path)
        # Only the demo opens the probe socket (apps/demo/src/probe.ts); waiting for it from any
        # other app sat out wait_sockets' whole timeout at every start.
        self.has_probe = dev or os.path.realpath(bundle).startswith(os.path.realpath(DEMO) + os.sep)
        e = dict(os.environ, DEMO_TAB=tab, DEMO_DB=db or os.path.join(run, "bench.db"), DEMO_PROBE=self.prob,
                 KIT_INSPECT=self.insp_path, DO_NOT_TRACK="1")
        # As the scripts that start an installed app set it (docs/environment.md).
        e.setdefault("MALLOC_ARENA_MAX", "2")
        for vs in PAINTER_ENV.values():
            for k in vs:
                e.pop(k, None)
        e.update(PAINTER_ENV[painter])
        # A variable given as None is removed from the app's environment.
        for k, v in (env or {}).items():
            if v is None:
                e.pop(k, None)
            else:
                e[k] = v
        self.err_path = os.path.join(run, f"app-{n}.err")
        self.err = open(self.err_path, "w")
        # size None: no --size, the app's own (kit.size in its package.json) or kit's default.
        sized = ["--size", size] if size is not None else []
        if dev:
            cmd = [NODE, CLI, "dev", "--entry", "src/main.tsx", "--css", "src/app.css", *sized]
        else:
            cmd = [NODE, CLI, "start", "--bundle", bundle, *sized] + (["--single"] if single else []) + list(args)
        self.spawn_ms = time.time() * 1000
        self.p = subprocess.Popen(cmd, cwd=cwd or DEMO, env=e, stdout=subprocess.DEVNULL, stderr=self.err,
                                  pass_fds=tuple(pass_fds))
        self.first = None

    def wait_first_frame(self, timeout=20):
        end = time.time() + timeout
        while time.time() < end:
            for line in open(self.err_path):
                # Other output on the same stream may share the line.
                m = re.search(r'\{"event":"first-frame"[^{}]*\}', line)
                if m:
                    self.first = json.loads(m.group(0))
                    return self.first
            if self.p.poll() is not None:
                raise RuntimeError("app exited: " + open(self.err_path).read()[-2000:])
            time.sleep(0.002)
        raise RuntimeError("no first frame: " + open(self.err_path).read()[-2000:])

    def wait_sockets(self, timeout=10):
        """Waits for the inspect socket, and for the probe socket when the app is the demo. One that
        is not there in time is an error: nothing could be asked of the app (T419)."""
        wanted = [self.insp_path] + ([self.prob] if self.has_probe else [])
        end = time.time() + timeout
        while missing := [os.path.basename(p) for p in wanted if not answers(p)]:
            if self.p.poll() is not None:
                raise RuntimeError(f"the app exited ({self.p.returncode}): " + open(self.err_path).read()[-2000:])
            if time.time() >= end:
                raise RuntimeError(f"the app opened no {' and no '.join(missing)} in {timeout} s: " + open(self.err_path).read()[-2000:])
            time.sleep(0.01)

    def tree(self):
        return self.inspect.tree()

    def action(self, id, action="press"):
        return self.inspect.act(id, action)

    def frame(self):
        return self.inspect.frames()

    def probe(self, req, timeout=30):
        return line_call(self.prob, req, timeout)

    def stop(self):
        self.p.terminate()
        try:
            self.p.wait(5)
        except subprocess.TimeoutExpired:
            self.p.kill()
            self.p.wait()
        # What the core refused in a paragraph's runs, and what it could not place in one
        # (crates/core/src/paragraph.rs): printed with the checks, so that it cannot hide in the log.
        try:
            for line in open(self.err_path, errors="replace"):
                if line.startswith("kit: a ") and ("inside a text" in line or "names a slot" in line):
                    print(f"WARN {line.strip()}", flush=True)
        except OSError:
            pass
        check_seat()


# ---------------------------------------------------------------------------------------------
# The inspect tree

def bar_grab(tree, id, avoid=()):
    """Where to press to drag the window `id` by its title bar: a point of the bar (the window's
    first child, its top band) that no control, title or text of the bar covers, in the middle of
    the widest such stretch along the bar's middle line, in window points; `avoid`: rects
    ([x, y, w, h], window points) also to stay off, such as a window in front. None when the bar
    has no free stretch 8 pt wide. Found from the tree, so that a toolbar that changes its
    controls does not leave a test pressing one of them (T126 put the view control in the middle
    of the Files window's bar, and a fixed offset pressed it)."""
    win = find(tree, id)
    if not win or not win.get("children"):
        return None
    bar = win["children"][0]
    bx, by, bw, bh = bar["bounds"]
    y = by + bh / 2
    taken = []

    def walk(n):
        for c in n.get("children", []):
            if c.get("role") not in (None, "group", "toolbar"):
                r = c.get("bounds") or [0, 0, 0, 0]
                if r[1] <= y <= r[1] + r[3]:
                    taken.append((r[0], r[0] + r[2]))
                continue
            walk(c)
    walk(bar)
    for r in avoid:
        if r[1] <= y <= r[1] + r[3]:
            taken.append((r[0], r[0] + r[2]))
    taken.sort()
    best, at = (0, None), bx + 4
    for lo, hi in taken + [(bx + bw - 4, bx + bw)]:
        if lo - at > best[0]:
            best = (lo - at, (at + lo) / 2)
        at = max(at, hi)
    return (best[1], y) if best[0] >= 8 else None


def find(node, id):
    if isinstance(node, dict):
        if node.get("id") == id:
            return node
        for c in node.get("children", []):
            r = find(c, id)
            if r:
                return r
    return None


def ids(node, prefix, out=None):
    out = [] if out is None else out
    if (node.get("id") or "").startswith(prefix):
        out.append(node["id"])
    for c in node.get("children", []):
        ids(c, prefix, out)
    return out


def summary(xs):
    xs = sorted(xs)
    return {"n": len(xs), "min": xs[0], "median": statistics.median(xs), "max": xs[-1]}


# ---------------------------------------------------------------------------------------------
# /proc

def threads(pid):
    out = {}
    for tid in os.listdir(f"/proc/{pid}/task"):
        try:
            st = open(f"/proc/{pid}/task/{tid}/stat").read()
            name = st[st.index("(") + 1:st.rindex(")")]
            cpu_ns = int(open(f"/proc/{pid}/task/{tid}/schedstat").read().split()[0])
            cs = 0
            for line in open(f"/proc/{pid}/task/{tid}/status"):
                if "ctxt_switches" in line:
                    cs += int(line.split()[1])
            out[int(tid)] = (name, cpu_ns / 1e6, cs)
        except (FileNotFoundError, ProcessLookupError, ValueError):
            pass
    return out


def thread_delta(pid, a, b):
    """CPU ms by thread group: 'main' (the drawing loop's thread), the others by name."""
    groups = {}
    for tid, (name, cpu, _) in b.items():
        d = cpu - a.get(tid, (name, 0, 0))[1]
        key = "main" if tid == pid else name
        groups[key] = round(groups.get(key, 0) + d, 2)
    return groups


def pss_kb(pid):
    for line in open(f"/proc/{pid}/smaps_rollup"):
        if line.startswith("Pss:"):
            return int(line.split()[1])


def loadavg():
    if not os.path.exists("/proc/loadavg"):  # macOS
        return [f"{x:.2f}" for x in os.getloadavg()]
    return open("/proc/loadavg").read().split()[:3]


class Others:
    """How many cores everything else on the machine used while a measurement ran: the machine's
    busy CPU time (/proc/stat: user, nice, system, irq, softirq and steal; steal is the host
    taking the core away) over the window, less our own (the process groups named, from
    /proc/<pid>/stat, and this process with its waited-for children), divided by the window's
    wall time. Unlike the load average, it counts what ran, not what waited: in the OrbStack
    machines the load average read 4.19 while the CPUs were idle (T075). The OrbStack machines
    share one kernel, so another machine's build is counted, as it should be: it takes the same
    cores.

        o = Others(app_pgid); ...timed work...; o.stop()   # o.cores, o.cpus, o.own_cores, o.waited_ms

    `waited_ms` is beside it, for comparison: how long the threads of the groups named waited
    for a core while ready to run (/proc/<pid>/task/<tid>/schedstat), in all over the window.
    Busy cores count work of a lower priority than ours, which takes little from us, and miss
    the Mac taking cores from an OrbStack machine (no steal time is reported there); the wait is
    what contention cost us, whatever its source (T075).
    """

    def __init__(self, *pgids):
        self.pgids = pgids
        self.cpus = os.cpu_count() or 1
        self.a = self._sample()
        self.cores = self.own_cores = self.waited_ms = None

    def _sample(self):
        f = [int(x) for x in open("/proc/stat").readline().split()[1:9]]
        busy, total = sum(f) - f[3] - f[4], sum(f)
        own = waited = 0
        for pid in os.listdir("/proc"):
            if not pid.isdigit():
                continue
            try:
                st = open(f"/proc/{pid}/stat").read().rsplit(")", 1)[1].split()
                if int(st[2]) in self.pgids:
                    own += int(st[11]) + int(st[12])  # utime, stime: every thread of the process
                    for tid in os.listdir(f"/proc/{pid}/task"):
                        try:
                            waited += int(open(f"/proc/{pid}/task/{tid}/schedstat").read().split()[1])
                        except (OSError, ValueError, IndexError):
                            pass
            except (OSError, ValueError, IndexError):
                continue
        me = os.times()  # this process and its children waited for (a bench script it ran)
        own += round((me.user + me.system + me.children_user + me.children_system) * CLK)
        return busy, total, own, waited

    def stop(self):
        b = self._sample()
        wall = (b[1] - self.a[1]) / self.cpus  # jiffies of one CPU over the window
        if wall <= 0:
            return self
        self.own_cores = round((b[2] - self.a[2]) / wall, 2)
        self.cores = round(max(0, (b[0] - self.a[0]) - (b[2] - self.a[2])) / wall, 2)
        self.waited_ms = round((b[3] - self.a[3]) / 1e6, 1)
        return self


# ---------------------------------------------------------------------------------------------
# The headless session (tests/lib/session.sh): the window's place, the pointer, screenshots

def window_rect(pid):
    tree = json.loads(subprocess.run(["swaymsg", "-t", "get_tree", "-r"], capture_output=True, text=True, timeout=5).stdout)
    stack = [tree]
    while stack:
        n = stack.pop()
        if n.get("pid") == pid:
            return n["rect"]
        stack += n.get("nodes", []) + n.get("floating_nodes", [])
    return None


def centre(app, id):
    b = find(app.tree(), id)["bounds"]
    o = window_rect(app.p.pid)
    return o["x"] + b[0] + b[2] / 2, o["y"] + b[1] + b[3] / 2


_unsent = []


def send_input(text):
    """Lines of test input to the session's virtual pointer and keyboard (vinput, through its
    FIFO), as the scripts send them: one open of the FIFO a send. The one place a script writes
    there (T596). A send that fails (the tool gone) prints a FAIL line and the script goes on, so
    the checks after it still say what they see; the script then ends with a failing status
    whatever it would have returned (`_unsent_exit`). True if sent.
    The FIFO is opened without waiting for a reader: with the tool gone, the open fails at once
    (ENXIO) instead of waiting forever; the write itself waits as usual."""
    try:
        fd = os.open(os.path.join(SESSION, "vinput"), os.O_WRONLY | os.O_NONBLOCK)
        os.set_blocking(fd, True)
        with open(fd, "w") as f:
            f.write(text)
        return True
    except OSError as e:
        first = text.strip().splitlines()[0][:80] if text.strip() else ""
        print(f"FAIL session.input: a line of test input not sent ({first!r}): {e!r}", flush=True)
        _unsent.append(text)
        return False


@atexit.register
def _unsent_exit():
    """At the script's end, after a send that failed: its status fails, whatever the script
    returned (a stage is judged by its status). Registered as kitapp is imported, so that it runs
    after the exit hooks registered later."""
    if _unsent:
        sys.stdout.flush()
        sys.stderr.flush()
        os._exit(1)


def pointer(*cmd):
    send_input(" ".join(str(c) for c in cmd) + "\n")
    time.sleep(0.03)


# After a frame the platform only took ("sent"), how long the compositor may take to show it: two
# refreshes at 60 Hz and some. A frame the display confirmed needs none.
SENT_GRACE_S = 0.05


def surface_picture(app, surface, rect, path):
    """What the display shows where the shell surface `surface` of `app` is (grim), at `rect`
    (`[x, y, width, height]` on the display, which the caller knows from where it placed the
    surface: no request tells a surface's place on the display), checked against the surface's
    size in the inspect tree. Not the app's own render of the surface: the renderer draws no
    picture of one (docs/backend.md, "The inspect interface"; T543). Waits for the surface to be idle first."""
    app.inspect.idle(5, surface=surface)
    node = find(app.tree(), surface)
    if node is None or node.get("role") != "shellSurface":
        raise InspectError(f"surface_picture: no shell surface {surface}")
    w, h = node["bounds"][2:]
    if (round(w), round(h)) != (round(rect[2]), round(rect[3])):
        raise InspectError(f"surface_picture: {surface} is {w}x{h}, not the {rect[2]}x{rect[3]} asked for")
    time.sleep(SENT_GRACE_S)
    subprocess.run(["grim", "-g", f"{rect[0]},{rect[1]} {rect[2]}x{rect[3]}", path], check=True, timeout=10)


def screenshot(app, path):
    """The window as the compositor shows it (grim), at least as new as everything applied before
    the call: the window draws one more frame first and the capture waits until it is on screen
    (the inspect interface's `present`). Returns that answer (`frame`, `batch`, `shown`), so a
    check can say which frame it compared. Without it, a capture on a slow machine showed a frame
    from before the state the tree reported (T135, T173). The inspect interface's `snapshot` is
    the backend's own rendering of its next frame; this one includes the compositor's work."""
    shown = app.inspect.present()
    if shown.get("shown") != "display":
        time.sleep(SENT_GRACE_S)
    o = window_rect(app.p.pid)
    subprocess.run(["grim", "-g", f"{o['x']},{o['y']} {o['width']}x{o['height']}", path], timeout=10)
    return shown
