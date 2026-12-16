#!/usr/bin/env python3
"""The shared-web-engine measurements, with the method of desktop/bench (README there).

Run inside the headless sway session of desktop/bench/session.sh (800x600 floating windows):

    bench/bench.py PHASE [--rounds N] [--out results/PHASE.jsonl] [options]

Phases: startup, memory, idle, interact, motion, nodeside, wpe. Everything is summed over every
process that belongs to what is measured (browser, zygotes, GPU, utility and renderer processes),
found as descendants of the launched process plus any process whose command line names the
engine's own profile folder. Every record carries the 1-minute load average.
"""
import argparse, glob, http.server, json, os, re, resource, shutil, signal, socket, socketserver
import struct, subprocess, sys, threading, time

HOME = os.path.expanduser("~/web-eval")
SRC = os.path.join(HOME, "src")
DIST = os.path.join(SRC, "demo", "dist")
SCRATCH = os.path.join(HOME, "scratch")
ELECTRON = os.path.join(SRC, "electron", "node_modules", "electron", "dist", "electron")
ELECTRON_MAIN = os.path.join(SRC, "electron", "main.cjs")
CHROME = "/usr/lib64/chromium-browser/chromium-browser"
NODE = shutil.which("node")
SERVE_PORT = 8099
CLK = os.sysconf("SC_CLK_TCK")

# Telemetry, update checks, sign-in, first-run UI and the keyring all off. Fedora's own wrapper
# script is bypassed so its extra flags do not apply.
COMMON = [
    "--ozone-platform=wayland", "--no-first-run", "--no-default-browser-check",
    "--disable-background-networking", "--disable-component-update", "--disable-sync",
    "--disable-domain-reliability", "--metrics-recording-only", "--disable-breakpad",
    "--disable-crash-reporter", "--password-store=basic", "--disable-default-apps",
    "--no-pings", "--disable-client-side-phishing-detection",
]

DISABLED_FEATURES = ["Translate", "OptimizationHints", "MediaRouter", "AutofillServerCommunication",
                     "CertificateTransparencyComponentUpdater", "InterestFeedContentSuggestions"]


def merge_features(flags):
    """Chromium keeps only the last --disable-features switch, so presets name extra features as
    'DF:Name' and they are merged into one switch here."""
    extra = [f[3:] for f in flags if f.startswith("DF:")]
    rest = [f for f in flags if not f.startswith("DF:")]
    return rest + ["--disable-features=" + ",".join(DISABLED_FEATURES + extra)]


# ------------------------------------------------------------------------------------- serving


REPORTS = []
REPORTS_LOCK = threading.Condition()


class Handler(http.server.SimpleHTTPRequestHandler):
    def __init__(self, *a, **kw):
        super().__init__(*a, directory=DIST, **kw)

    def log_message(self, *a):
        pass

    def do_POST(self):
        n = int(self.headers.get("Content-Length", 0))
        body = self.rfile.read(n)
        try:
            rec = json.loads(body)
        except ValueError:
            rec = {"raw": body.decode(errors="replace")}
        with REPORTS_LOCK:
            REPORTS.append(rec)
            REPORTS_LOCK.notify_all()
        self.send_response(204)
        self.send_header("Access-Control-Allow-Origin", "*")
        self.end_headers()


class Server(socketserver.ThreadingMixIn, http.server.HTTPServer):
    daemon_threads = True
    allow_reuse_address = True


def serve():
    s = Server(("0.0.0.0", SERVE_PORT), Handler)
    threading.Thread(target=s.serve_forever, daemon=True).start()
    return s


def wait_report(tag, timeout=30):
    end = time.time() + timeout
    with REPORTS_LOCK:
        while time.time() < end:
            for r in REPORTS:
                if r.get("tag") == tag and r.get("kind") == "startup":
                    return r
            REPORTS_LOCK.wait(0.2)
    return None


def app_url(origin_n=1, tab="tasks", tag="", extra=""):
    q = f"tab={tab}&tag={tag}&app=app{origin_n}&report=http://127.0.0.1:{SERVE_PORT}/report{extra}"
    return f"http://127.0.0.{origin_n}:{SERVE_PORT}/index.html?{q}"


# ------------------------------------------------------------------------------------- sway IPC


class Sway:
    def __init__(self):
        self.path = os.environ["SWAYSOCK"]
        self.cmd = self._connect()
        self.ev = self._connect()
        self._send(self.ev, 2, json.dumps(["window"]))
        assert json.loads(self._recv(self.ev)[1])["success"]
        self.ev.setblocking(False)
        self.buf = b""

    def _connect(self):
        s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        s.connect(self.path)
        return s

    @staticmethod
    def _send(s, t, payload=""):
        p = payload.encode()
        s.sendall(b"i3-ipc" + struct.pack("=II", len(p), t) + p)

    @staticmethod
    def _recv(s):
        def exact(n):
            b = b""
            while len(b) < n:
                c = s.recv(n - len(b))
                if not c:
                    raise EOFError
                b += c
            return b
        h = exact(14)
        n, t = struct.unpack("=II", h[6:])
        return t, exact(n).decode()

    def tree(self):
        self._send(self.cmd, 4)
        return json.loads(self._recv(self.cmd)[1])

    def run(self, command):
        self._send(self.cmd, 0, command)
        return json.loads(self._recv(self.cmd)[1])

    def drain(self):
        try:
            while self.ev.recv(65536):
                pass
        except (BlockingIOError, socket.timeout):
            pass
        self.buf = b""

    def wait_new(self, timeout):
        end = time.monotonic() + timeout
        self.ev.settimeout(0.02)
        try:
            while time.monotonic() < end:
                while len(self.buf) >= 14:
                    n, t = struct.unpack("=II", self.buf[6:14])
                    if len(self.buf) < 14 + n:
                        break
                    body, self.buf = self.buf[14:14 + n], self.buf[14 + n:]
                    e = json.loads(body)
                    if e.get("change") == "new":
                        return time.monotonic(), e["container"]
                try:
                    c = self.ev.recv(65536)
                    if c:
                        self.buf += c
                except socket.timeout:
                    pass
        finally:
            self.ev.setblocking(False)
        return None, None

    def windows(self):
        out = []

        def walk(n):
            if n.get("pid"):
                out.append(n)
            for c in n.get("nodes", []) + n.get("floating_nodes", []):
                walk(c)
        walk(self.tree())
        return out


# ------------------------------------------------------------------------------------- /proc


def loadavg():
    return [float(x) for x in open("/proc/loadavg").read().split()[:3]]


def ppid_map():
    m = {}
    for d in os.listdir("/proc"):
        if d.isdigit():
            try:
                f = open(f"/proc/{d}/stat").read().rsplit(")", 1)[1].split()
                m[int(d)] = int(f[1])
            except (FileNotFoundError, ProcessLookupError, IndexError):
                pass
    return m


def cmdline(pid):
    try:
        return open(f"/proc/{pid}/cmdline", "rb").read().replace(b"\0", b" ").decode(errors="replace")
    except (FileNotFoundError, ProcessLookupError):
        return ""


def family(roots, marker=None):
    """Every live process descending from roots, plus any whose command line holds marker."""
    pm = ppid_map()
    kids = {}
    for p, pp in pm.items():
        kids.setdefault(pp, []).append(p)
    out, stack = set(), [r for r in roots if r in pm]
    while stack:
        p = stack.pop()
        if p in out:
            continue
        out.add(p)
        stack.extend(kids.get(p, []))
    # the crash handler is started apart from the tree; its pid is on every child's command line
    for p in list(out):
        m = re.search(r"--crashpad-handler-pid=(\d+)", cmdline(p))
        if m and int(m.group(1)) in pm:
            out.add(int(m.group(1)))
    if marker:
        for p in pm:
            if p not in out and marker in cmdline(p):
                out.add(p)
                stack = [p]
                while stack:
                    q = stack.pop()
                    for k in kids.get(q, []):
                        if k not in out:
                            out.add(k)
                            stack.append(k)
    return sorted(out)


def ptype(pid):
    c = cmdline(pid)
    m = re.search(r"--type=([\w-]+)", c)
    if not m:
        if "server.mjs" in c:
            return "node-side"
        if "crashpad" in c.split(" ")[0]:
            return "crashpad"
        return "browser" if c else "gone"
    t = m.group(1)
    if t == "utility":
        s = re.search(r"--utility-sub-type=([\w.]+)", c)
        t = "utility:" + (s.group(1).split(".")[0] if s else "?")
    if t == "zygote":
        t = "zygote"
    return t


def mem(pid):
    r = {}
    try:
        for line in open(f"/proc/{pid}/smaps_rollup"):
            p = line.split()
            if p[0] in ("Rss:", "Pss:", "Private_Clean:", "Private_Dirty:", "Swap:"):
                r[p[0][:-1]] = int(p[1])
    except (FileNotFoundError, ProcessLookupError):
        return None
    return {"rss": r.get("Rss", 0), "pss": r.get("Pss", 0), "uss": r.get("Private_Clean", 0) + r.get("Private_Dirty", 0), "swap": r.get("Swap", 0)}


def mem_family(pids):
    tot = {"rss": 0, "pss": 0, "uss": 0, "swap": 0}
    by = {}
    n = 0
    for p in pids:
        m = mem(p)
        if not m:
            continue
        n += 1
        for k in tot:
            tot[k] += m[k]
        t = ptype(p)
        b = by.setdefault(t, {"n": 0, "pss": 0})
        b["n"] += 1
        b["pss"] += m["pss"]
    return {"pss_kb": tot["pss"], "rss_kb": tot["rss"], "uss_kb": tot["uss"], "swap_kb": tot["swap"], "procs": n, "by_type": by}


def cpu_ns(pids):
    tot = 0
    for p in pids:
        try:
            for t in os.listdir(f"/proc/{p}/task"):
                try:
                    tot += int(open(f"/proc/{p}/task/{t}/schedstat").read().split()[0])
                except (FileNotFoundError, ProcessLookupError):
                    pass
        except (FileNotFoundError, ProcessLookupError):
            pass
    return tot


def cpu_ticks(pids):
    tot = 0
    for p in pids:
        try:
            f = open(f"/proc/{p}/stat").read().rsplit(")", 1)[1].split()
            tot += int(f[11]) + int(f[12])
        except (FileNotFoundError, ProcessLookupError):
            pass
    return tot


def ctx(pids):
    tot = 0
    for p in pids:
        try:
            for t in os.listdir(f"/proc/{p}/task"):
                try:
                    for line in open(f"/proc/{p}/task/{t}/status"):
                        if "ctxt_switches" in line:
                            tot += int(line.split()[1])
                except (FileNotFoundError, ProcessLookupError):
                    pass
        except (FileNotFoundError, ProcessLookupError):
            pass
    return tot


def threads(pids):
    n = 0
    for p in pids:
        try:
            n += len(os.listdir(f"/proc/{p}/task"))
        except (FileNotFoundError, ProcessLookupError):
            pass
    return n


def evict(paths):
    """Drops these files from the page cache (posix_fadvise DONTNEED), for a cold start of this
    engine only, without dropping the caches of other machines that share the kernel. Pages
    still mapped by a running process stay."""
    n = 0
    for root in paths:
        files = [root] if os.path.isfile(root) else [os.path.join(d, f) for d, _, fs in os.walk(root) for f in fs]
        for f in files:
            try:
                fd = os.open(f, os.O_RDONLY)
                os.posix_fadvise(fd, 0, 0, os.POSIX_FADV_DONTNEED)
                os.close(fd)
                n += 1
            except OSError:
                pass
    return n


def mapped_files(pids):
    s = set()
    for p in pids:
        try:
            for line in open(f"/proc/{p}/maps"):
                parts = line.split()
                if len(parts) >= 6 and parts[5].startswith("/") and not parts[5].startswith("/memfd"):
                    s.add(parts[5])
        except (FileNotFoundError, ProcessLookupError):
            pass
    return sorted(s)


def emit(out, rec):
    rec["load"] = loadavg()
    rec["at"] = time.strftime("%Y-%m-%dT%H:%M:%S")
    line = json.dumps(rec)
    print(line[:400], flush=True)
    os.makedirs(os.path.dirname(out), exist_ok=True)
    with open(out, "a") as f:
        f.write(line + "\n")


# ------------------------------------------------------------------------------------- CDP


class CDP:
    def __init__(self, port):
        self.p = subprocess.Popen([NODE, os.path.join(SRC, "bench", "cdp.mjs"), str(port)], stdin=subprocess.PIPE,
                                  stdout=subprocess.PIPE, text=True, bufsize=1)
        self.n = 0

    def call(self, method, params=None, match="", browser=False):
        self.n += 1
        self.p.stdin.write(json.dumps({"id": self.n, "match": match, "browser": browser, "method": method, "params": params or {}}) + "\n")
        r = json.loads(self.p.stdout.readline())
        if "error" in r:
            raise RuntimeError(r["error"])
        return r["result"]

    def eval(self, expr, match=""):
        r = self.call("Runtime.evaluate", {"expression": expr, "returnByValue": True, "awaitPromise": True}, match)
        return r.get("result", {}).get("value")

    def close(self):
        self.p.terminate()


# ------------------------------------------------------------------------------------- engines


def unique(tag):
    return f"{tag}-{os.getpid()}-{time.monotonic_ns()}"


class Proc:
    """A launched process and the window it maps."""

    def __init__(self, sway, argv, env=None, log=None, wait_window=True, tag=None):
        e = dict(os.environ)
        e.update(env or {})
        os.makedirs(SCRATCH, exist_ok=True)
        self.log = log or os.path.join(SCRATCH, "launch.log")
        sway.drain()
        self.spawn_epoch = time.time() * 1000
        self.t0 = time.monotonic()
        self.p = subprocess.Popen(argv, env=e, stdout=open(self.log, "a"), stderr=subprocess.STDOUT,
                                  stdin=subprocess.DEVNULL, start_new_session=True, cwd=SCRATCH)
        self.con = None
        self.map_ms = None
        if wait_window:
            t1, self.con = sway.wait_new(60)
            if self.con is None:
                raise RuntimeError(f"no window in 60 s: {argv[:3]}")
            self.map_ms = (t1 - self.t0) * 1000

    def kill(self):
        try:
            os.killpg(self.p.pid, signal.SIGTERM)
        except ProcessLookupError:
            pass
        try:
            self.p.wait(5)
        except subprocess.TimeoutExpired:
            os.killpg(self.p.pid, signal.SIGKILL)
            self.p.wait(5)


def startup_fields(proc, report):
    r = {"map_ms": round(proc.map_ms, 1) if proc.map_ms else None}
    if report:
        r["fcp_ms"] = round(report["fcpAbs"] - proc.spawn_epoch, 1) if report.get("fcpAbs") else None
        r["committed_ms"] = round(report["committedAbs"] - proc.spawn_epoch, 1)
        r["frame_ms"] = round(report["frameAbs"] - proc.spawn_epoch, 1)
    return r


class Electron:
    """One Electron app: its own browser, GPU, utility and renderer processes."""
    paths = [os.path.dirname(ELECTRON)]

    def __init__(self, sway, origin_n=1, tab="tasks", debug_port=None, wayland_debug=False, extra_query="", flags=()):
        self.tag = unique("e")
        self.profile = os.path.join(SCRATCH, "electron", f"p{origin_n}-{os.getpid()}")
        os.makedirs(self.profile, exist_ok=True)
        q = f"tab={tab}&tag={self.tag}&app=app{origin_n}&report=http://127.0.0.1:{SERVE_PORT}/report{extra_query}"
        argv = [ELECTRON, "--ozone-platform=wayland", f"--user-data-dir={self.profile}", *flags]
        if debug_port:
            argv.append(f"--remote-debugging-port={debug_port}")
        argv.append(ELECTRON_MAIN)
        env = {"DEMO_DIST": DIST, "DEMO_QUERY": q, "APP_TITLE": self.tag, "ELECTRON_NO_ATTACH_CONSOLE": "1"}
        self.wlog = None
        if wayland_debug:
            env["WAYLAND_DEBUG"] = "1"
            self.wlog = os.path.join(SCRATCH, f"wl-{self.tag}.log")
        self.proc = Proc(sway, argv, env, log=self.wlog)
        self.report = wait_report(self.tag)

    def pids(self):
        return family([self.proc.p.pid], self.profile)

    def kill(self):
        self.proc.kill()
        for p in family([], self.profile):
            try:
                os.kill(p, signal.SIGKILL)
            except ProcessLookupError:
                pass


class Chromium:
    """One shared browser process, started once; each app is an app-mode window (--app=URL)."""
    paths = [os.path.dirname(CHROME)]

    def __init__(self, sway, flags=(), debug_port=None, wayland_debug=False, profile=None):
        self.sway = sway
        self.profile = profile or os.path.join(SCRATCH, "chromium", f"profile-{os.getpid()}-{time.monotonic_ns()}")
        os.makedirs(self.profile, exist_ok=True)
        self.flags = list(flags)
        self.debug_port = debug_port
        self.wayland_debug = wayland_debug
        self.browser = None
        self.windows = []

    def argv(self, extra):
        a = [CHROME, f"--user-data-dir={self.profile}", *COMMON, *merge_features(self.flags)]
        if self.debug_port:
            a.append(f"--remote-debugging-port={self.debug_port}")
        return a + extra

    def env(self):
        e = {}
        if self.wayland_debug:
            e["WAYLAND_DEBUG"] = "1"
        return e

    def start_engine(self):
        """The engine with no app: started by the OS, kept alive with no window."""
        log = os.path.join(SCRATCH, f"wl-chromium-{os.getpid()}.log") if self.wayland_debug else None
        self.wlog = log
        # With no window, Chromium exits unless something holds it: in the as-shipped profile its
        # component extensions do; --keep-alive-for-test does not. An open DevTools endpoint on a
        # free port does, so the lean variants get one when no fixed port is asked for.
        extra = ["--no-startup-window", "--keep-alive-for-test"]
        if not self.debug_port and any(f in self.flags for f in ("--disable-extensions",)):
            extra.append("--remote-debugging-port=0")
        self.browser = Proc(self.sway, self.argv(extra), self.env(), log=log, wait_window=False)
        return self.browser

    def check_alive(self):
        if self.browser.p.poll() is not None:
            raise RuntimeError("the engine exited")

    def start_with_app(self, origin_n=1, tab="tasks", extra=""):
        """Engine not running: the first app starts it."""
        tag = unique("c")
        log = os.path.join(SCRATCH, f"wl-chromium-{os.getpid()}.log") if self.wayland_debug else None
        self.wlog = log
        self.browser = Proc(self.sway, self.argv(["--keep-alive-for-test", f"--app={app_url(origin_n, tab, tag, extra)}"]),
                            self.env(), log=log)
        rep = wait_report(tag)
        self.windows.append(self.browser.con["id"])
        return self.browser, rep

    def open_app(self, origin_n=1, tab="tasks", extra=""):
        """Engine running: launch an app the way a desktop file does (the same binary, which hands
        the request to the running browser through its singleton socket and exits)."""
        tag = unique("c")
        self.check_alive()
        launcher = Proc(self.sway, [CHROME, f"--user-data-dir={self.profile}", "--ozone-platform=wayland",
                                    f"--app={app_url(origin_n, tab, tag, extra)}"])
        rep = wait_report(tag)
        try:
            _, status, ru = os.wait4(launcher.p.pid, 0)
            launcher_cpu_ms = (ru.ru_utime + ru.ru_stime) * 1000
        except ChildProcessError:
            launcher_cpu_ms = None
        self.windows.append(launcher.con["id"])
        return launcher, rep, launcher_cpu_ms

    def close_window(self, con_id):
        self.sway.run(f"[con_id={con_id}] kill")
        if con_id in self.windows:
            self.windows.remove(con_id)

    def pids(self):
        return family([self.browser.p.pid] if self.browser else [], self.profile)

    def kill(self):
        if self.browser:
            self.browser.kill()
        for p in family([], self.profile):
            try:
                os.kill(p, signal.SIGKILL)
            except ProcessLookupError:
                pass
        time.sleep(0.5)


class ElectronHost(Chromium):
    """A minimal shared engine: one Electron process (electron/host.cjs) started once; each app is
    a window with its own storage partition, opened by a request on the host's Unix socket."""
    paths = [os.path.dirname(ELECTRON)]

    def __init__(self, sway, flags=(), debug_port=None, wayland_debug=False, profile=None):
        super().__init__(sway, flags, debug_port, wayland_debug, profile)
        self.sock = os.path.join(self.profile, "host.sock")

    def argv(self, extra):
        a = [ELECTRON, "--ozone-platform=wayland", f"--user-data-dir={self.profile}", *[f for f in self.flags if not f.startswith("DF:")]]
        if self.debug_port:
            a.append(f"--remote-debugging-port={self.debug_port}")
        return a + [os.path.join(SRC, "electron", "host.cjs")] + extra

    def env(self):
        e = super().env()
        e["HOST_SOCKET"] = self.sock
        return e

    def start_engine(self):
        log = os.path.join(SCRATCH, f"wl-ehost-{os.getpid()}.log") if self.wayland_debug else None
        self.wlog = log
        try:
            os.unlink(self.sock)  # a stale socket from an earlier run in the same profile
        except FileNotFoundError:
            pass
        self.browser = Proc(self.sway, self.argv([]), self.env(), log=log, wait_window=False)
        for _ in range(1200):
            if os.path.exists(self.sock):
                break
            time.sleep(0.05)
        return self.browser

    def _request(self, url, app):
        s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        s.connect(self.sock)
        s.sendall((json.dumps({"url": url, "app": app}) + "\n").encode())
        s.recv(16)
        s.close()

    def start_with_app(self, origin_n=1, tab="tasks", extra=""):
        tag = unique("h")
        t0, e0 = time.monotonic(), time.time() * 1000
        self.start_engine()
        self.sway.drain()
        self._request(app_url(origin_n, tab, tag, extra), f"app{origin_n}")
        t1, con = self.sway.wait_new(60)
        self.browser.t0, self.browser.spawn_epoch, self.browser.con = t0, e0, con
        self.browser.map_ms = (t1 - t0) * 1000
        rep = wait_report(tag)
        self.windows.append(con["id"])
        return self.browser, rep

    def open_app(self, origin_n=1, tab="tasks", extra=""):
        tag = unique("h")

        class L:
            pass
        l = L()
        self.sway.drain()
        l.spawn_epoch, l.t0 = time.time() * 1000, time.monotonic()
        self._request(app_url(origin_n, tab, tag, extra), f"app{origin_n}")
        t1, l.con = self.sway.wait_new(60)
        if l.con is None:
            raise RuntimeError("no window from the host")
        l.map_ms = (t1 - l.t0) * 1000
        rep = wait_report(tag)
        self.windows.append(l.con["id"])
        return l, rep, 0.0


class WebKitHost(ElectronHost):
    """A shared WebKitGTK 6 engine (bench/webkit_host.py): one UI process, one network process,
    a web process per view. Needs GTK, so it is a data point, not a candidate under D54."""
    paths = ["/usr/lib64/webkitgtk-6.0", "/usr/libexec/webkitgtk-6.0", "/usr/lib64/libwebkitgtk-6.0.so.4",
             "/usr/lib64/libjavascriptcoregtk-6.0.so.1"]

    def argv(self, extra):
        return ["python3", os.path.join(SRC, "bench", "webkit_host.py"), self.sock] + extra

    def env(self):
        e = super().env()
        e["GSK_RENDERER"] = "cairo"
        e["GDK_DEBUG"] = "no-portals"  # no portal service in the bench session; GDK waits on it
        # bubblewrap cannot create its namespaces in this machine; the web process runs unsandboxed
        e["WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS"] = "1"
        e["WEBKIT_DISABLE_DMABUF_RENDERER"] = "1"
        return e

    def pids(self):
        # WebKit's auxiliary processes are spawned by the UI process; they are its descendants
        return family([self.browser.p.pid] if self.browser else [])


def engine(sway, variant, **kw):
    if variant.startswith("webkit"):
        return WebKitHost(sway, **kw)
    if variant.startswith("ehost"):
        return ElectronHost(sway, flags=PRESETS.get(variant, []), **kw)
    return Chromium(sway, flags=PRESETS.get(variant, []), **kw)


# ------------------------------------------------------------------------------------- phases


def cleanup():
    """Stops every engine process this harness may have left behind."""
    for p in family([], SCRATCH):
        try:
            os.kill(p, signal.SIGKILL)
        except ProcessLookupError:
            pass
    subprocess.run(["pkill", "-9", "-f", "WebKitWebProcess|WebKitNetworkProcess|webkit_host.py"], check=False)
    time.sleep(1)


def settle(secs):
    time.sleep(secs)


def ph_startup(sway, a, out):
    """Cold and warm start to first frame. Electron: one app, one runtime. Each shared-engine
    variant twice: with the engine not running (the app starts it) and with the engine already
    running (the app is a new window of it). Cold: the engine's files and the app's files are
    dropped from the page cache first; pages a running process still maps stay cached."""
    for rnd in range(a.rounds):
        for variant in a.variants.split(","):
            for temp in ("warm", "cold"):
                if variant.startswith("electron"):
                    if temp == "cold":
                        evict(Electron.paths + [DIST])
                    e = Electron(sway, tab=a.tab, flags=PRESETS.get(variant, []))
                    pids = e.pids()
                    rec = {"variant": variant, "mode": "own-runtime", "temp": temp, "round": rnd, **startup_fields(e.proc, e.report),
                           "cpu_ms_at_report": cpu_ticks(pids) * 1000 / CLK, "procs": len(pids)}
                    e.kill()
                    emit(out, rec)
                    settle(1)
                    continue
                prof = os.path.join(SCRATCH, "startup", variant)
                # the engine is not running: the app starts it
                c = engine(sway, variant, profile=prof)
                if temp == "cold":
                    evict(c.paths + [DIST])
                proc, rep = c.start_with_app(1, a.tab)
                pids = c.pids()
                rec = {"variant": variant, "mode": "engine-not-running", "temp": temp, "round": rnd, **startup_fields(proc, rep),
                       "cpu_ms_at_report": cpu_ticks(pids) * 1000 / CLK, "procs": len(pids)}
                c.kill()
                emit(out, rec)
                settle(1)
                # the engine is running: launch the app into it
                c = engine(sway, variant, profile=prof)
                c.start_engine()
                settle(4)
                if temp == "warm":
                    l, rep, _ = c.open_app(1, a.tab)
                    settle(1)
                    c.close_window(l.con["id"])
                    settle(1.5)
                else:
                    evict(c.paths + [DIST])
                for i in range(a.launches if temp == "warm" else 1):
                    pids0 = c.pids()
                    cpu0 = cpu_ticks(pids0)
                    l, rep, lcpu = c.open_app(1, a.tab)
                    pids1 = c.pids()
                    rec = {"variant": variant, "mode": "engine-running", "temp": temp, "round": rnd, "launch": i, **startup_fields(l, rep),
                           "engine_cpu_ms": (cpu_ticks(pids1) - cpu0) * 1000 / CLK, "launcher_cpu_ms": lcpu,
                           "procs": len(pids1)}
                    emit(out, rec)
                    settle(1)
                    c.close_window(l.con["id"])
                    settle(1.5)
                c.kill()
                settle(1)


def snapshot(pids):
    return {**mem_family(pids), "threads": threads(pids)}


def idle(pids, secs=10):
    c0, x0, t0 = cpu_ns(pids), ctx(pids), time.monotonic()
    time.sleep(secs)
    pids2 = [p for p in pids if os.path.exists(f"/proc/{p}")]
    dt = time.monotonic() - t0
    return {"idle_cpu_pct": round((cpu_ns(pids2) - c0) / 1e9 / dt * 100, 2), "idle_ctx_per_s": round((ctx(pids2) - x0) / dt, 1),
            "idle_procs_gone": len(pids) - len(pids2)}


def ph_memory(sway, a, out):
    """Total PSS after 1, 2, ... apps: Electron (one per app) and one shared Chromium."""
    counts = [int(x) for x in a.counts.split(",")]
    for rnd in range(a.rounds):
        for variant in a.variants.split(","):
            try:
                mem_variant(sway, a, out, counts, rnd, variant)
            except Exception as ex:  # one broken variant must not stop the others
                emit(out, {"variant": variant, "round": rnd, "error": repr(ex)})
                cleanup()
            settle(2)


def mem_variant(sway, a, out, counts, rnd, variant):
    if True:
        if True:
            if variant.startswith("electron"):
                apps = []
                for k in range(1, max(counts) + 1):
                    apps.append(Electron(sway, origin_n=k, tab=a.tab, flags=PRESETS.get(variant, [])))
                    settle(3)
                    if k in counts:
                        pids = sorted(set(p for e in apps for p in e.pids()))
                        rec = {"variant": variant, "round": rnd, "apps": k, **snapshot(pids)}
                        if k in (1, max(counts)) and a.idle:
                            rec.update(idle(pids))
                        emit(out, rec)
                for e in apps:
                    e.kill()
            else:
                # chromium-same: every app the same origin; chromium-diff: each app its own origin
                # (127.0.0.k), so its own site; flags from --flags-<variant> presets below.
                flags = PRESETS.get(variant, [])
                c = engine(sway, variant)
                c.start_engine()
                settle(5)
                pids = c.pids()
                rec = {"variant": variant, "round": rnd, "apps": 0, "flags": flags, **snapshot(pids)}
                if a.idle:
                    rec.update(idle(pids))
                emit(out, rec)
                for k in range(1, max(counts) + 1):
                    origin = 1 if "same" in variant else k
                    l, rep, _ = c.open_app(origin, a.tab)
                    settle(3)
                    if k in counts:
                        pids = c.pids()
                        rec = {"variant": variant, "round": rnd, "apps": k, "flags": flags, **snapshot(pids),
                               **startup_fields(l, rep)}
                        if k in (1, max(counts)) and a.idle:
                            rec.update(idle(pids))
                        emit(out, rec)
                c.kill()
            settle(2)


# Software compositing without loading Mesa's llvmpipe in the GPU process. The machine has no GPU;
# as shipped, Chromium loads llvmpipe through ANGLE and still composites in software. (--disable-gpu
# makes Chromium 159 on Wayland exit: "GPU process isn't usable".)
SW = ["--disable-gpu-compositing", "--use-gl=disabled"]
# Chrome's browser features that a shared app engine would not run: component extensions.
LEAN = ["--disable-extensions", "--disable-component-extensions-with-background-pages"] + SW
PRESETS = {
    "chromium-same": [],
    "chromium-diff": [],
    "chromium-same-lean": LEAN,
    "chromium-diff-lean": LEAN,
    "chromium-diff-lean-pps": LEAN + ["--process-per-site"],
    "chromium-same-lean-pps": LEAN + ["--process-per-site"],
    "chromium-diff-lean-limit1": LEAN + ["--renderer-process-limit=1"],
    "chromium-diff-lean-nospare": LEAN + ["DF:SpareRendererForSitePerProcess"],
    "ehost-same": [],
    "ehost-diff": [],
    "ehost-same-sw": SW,
    "ehost-diff-sw": SW,
    "electron-sw": SW,
}


def tree_cpu_ms(pids):
    return cpu_ns(pids) / 1e6


def interact(sway, cdp, pids_fn, match, out, label, a):
    """Clicks, one-row changes and scrolling, through the DevTools protocol."""
    # wait for the page and its probe
    for _ in range(100):
        try:
            if cdp.eval("!!window.__probe && __probe.ready()", match):
                break
        except RuntimeError:
            pass
        time.sleep(0.1)
    settle(2)

    # clicks: the + button on the basics screen
    cdp.eval("document.querySelector('[data-testid=tab-basics]').click()", match)
    settle(1)
    box = cdp.eval("(() => { const r = document.querySelector('[data-testid=inc]').getBoundingClientRect(); return [r.x + r.width/2, r.y + r.height/2]; })()", match)
    cdp.eval("__probe.clicks(); __probe.slowEvents(); 0", match)
    pids = pids_fn()
    c0 = tree_cpu_ms(pids)
    for i in range(30):
        for t in ("mousePressed", "mouseReleased"):
            cdp.call("Input.dispatchMouseEvent", {"type": t, "x": box[0], "y": box[1], "button": "left", "clickCount": 1}, match)
        time.sleep(0.15)
    settle(0.5)
    clicks = cdp.eval("__probe.clicks()", match)
    slow = cdp.eval("__probe.slowEvents()", match)
    count = cdp.eval("document.querySelector('[data-testid=count]').textContent", match)
    tf = sorted(c["toFrame"] for c in clicks)
    emit(out, {"test": "click", "engine": label, "n": len(tf), "count_text": count,
               "to_frame_ms_median": tf[len(tf) // 2] if tf else None, "to_frame_ms_max": tf[-1] if tf else None,
               "to_frame_ms": [round(x, 2) for x in tf], "slow_events": slow,
               "cpu_ms_per_click": round((tree_cpu_ms(pids_fn()) - c0) / 30, 2)})

    # one-row change in the 1,000-row task list, 100 changes at 10 per second; the cost of the
    # protocol call itself is measured with a no-op and subtracted
    cdp.eval("document.querySelector('[data-testid=tab-tasks]').click()", match)
    settle(2)
    res = {}
    for kind, expr in (("noop", "0"), ("rename", "__probe.renameTask({id}, 'Renamed {i}')")):
        pids = pids_fn()
        c0 = tree_cpu_ms(pids)
        for i in range(100):
            cdp.eval(expr.format(id=1 + i % 10, i=i), match)
            time.sleep(0.1)
        settle(0.5)
        res[kind] = (tree_cpu_ms(pids_fn()) - c0) / 100
    ok = cdp.eval("document.querySelector('[data-testid=task-10]').textContent", match)
    emit(out, {"test": "row-change", "engine": label, "cpu_ms_per_change": round(res["rename"] - res["noop"], 2),
               "cpu_ms_raw": round(res["rename"], 2), "cpu_ms_noop": round(res["noop"], 2), "row_text": ok})

    # scrolling the 10,000-row list: wheel events every 16 ms for 4 s
    cdp.eval("document.querySelector('[data-testid=tab-big]').click()", match)
    settle(2)
    box = cdp.eval("(() => { const r = document.querySelector('[data-testid=big-list]').getBoundingClientRect(); return [r.x + r.width/2, r.y + r.height/2]; })()", match)
    cdp.eval("__probe.startFrames()", match)
    pids = pids_fn()
    c0, t0 = tree_cpu_ms(pids), time.monotonic()
    n = 0
    while time.monotonic() - t0 < 4:
        cdp.call("Input.dispatchMouseEvent", {"type": "mouseWheel", "x": box[0], "y": box[1], "deltaX": 0, "deltaY": 40}, match)
        n += 1
        time.sleep(0.016)
    dt = time.monotonic() - t0
    frames = cdp.eval("__probe.stopFrames()", match)
    cpu = tree_cpu_ms(pids_fn()) - c0
    top = cdp.eval("document.querySelector('[data-testid=big-list]').scrollTop", match)
    rows = cdp.eval("document.querySelectorAll('[data-testid=big-list] [role=listitem]').length", match)
    emit(out, {"test": "scroll", "engine": label, "secs": round(dt, 2), "wheel_events": n, "raf_frames": frames,
               "raf_fps": round(frames / dt, 1), "cpu_pct": round(cpu / dt / 10, 1),
               "cpu_ms_per_frame": round(cpu / max(frames, 1), 2), "scroll_top": top, "rows_in_dom": rows})


def ph_interact(sway, a, out):
    for rnd in range(a.rounds):
        for eng in a.engines.split(","):
            port = 9333
            if eng.startswith("electron"):
                e = Electron(sway, tab="basics", debug_port=port, flags=PRESETS.get(eng, []))
                cdp = CDP(port)
                try:
                    interact(sway, cdp, e.pids, "index.html", out, eng, a)
                finally:
                    cdp.close()
                    e.kill()
            else:
                c = engine(sway, eng, debug_port=port)
                c.start_engine()
                settle(3)
                c.open_app(1, "basics")
                cdp = CDP(port)
                try:
                    interact(sway, cdp, c.pids, "127.0.0.1", out, eng, a)
                finally:
                    cdp.close()
                    c.kill()
            settle(2)


def ph_motion(sway, a, out):
    """The motion screen's continuous loops (spinner, three drifting circles under a backdrop
    blur): CPU over 8 s with nothing else running, then 8 s more counting main-thread animation
    frames (requestAnimationFrame callbacks). A frame count from the compositor side was tried
    through WAYLAND_DEBUG and hung the engine; it is not used."""
    port = 9334
    for rnd in range(a.rounds):
        for eng in a.engines.split(","):
            if eng.startswith("electron"):
                e = Electron(sway, tab="motion", debug_port=port, flags=PRESETS.get(eng, []))
                pids_fn, kill, match = e.pids, e.kill, "index.html"
            else:
                c = engine(sway, eng, debug_port=port)
                c.start_engine()
                settle(3)
                c.open_app(1, "motion")
                pids_fn, kill, match = c.pids, c.kill, "127.0.0.1"
            cdp = CDP(port)
            try:
                settle(3)
                c0, t0 = tree_cpu_ms(pids_fn()), time.monotonic()
                time.sleep(8)
                dt = time.monotonic() - t0
                cpu = tree_cpu_ms(pids_fn()) - c0
                cdp.eval("__probe.startFrames()", match)
                f0 = time.monotonic()
                time.sleep(8)
                frames = cdp.eval("__probe.stopFrames()", match)
                fdt = time.monotonic() - f0
                emit(out, {"test": "motion", "engine": eng, "round": rnd, "secs": round(dt, 2),
                           "cpu_pct": round(cpu / dt / 10, 1), "raf_fps": round(frames / fdt, 1),
                           "cpu_ms_per_raf_frame": round(cpu / dt / max(frames / fdt, 1) * 1000 / 1000, 2)})
            finally:
                cdp.close()
                kill()
            settle(2)


def ph_nodeside(sway, a, out):
    """Where the app's non-UI code runs: UI only (data in the page), UI plus one Node process per
    app, UI plus one shared Node service. Shared Chromium, different origins, task list."""
    counts = [int(x) for x in a.counts.split(",")]
    server = os.path.join(SRC, "node-side", "server.mjs")
    for rnd in range(a.rounds):
        for variant in ("ui-only", "node-per-app", "node-shared"):
            c = engine(sway, "chromium-diff-lean")
            c.start_engine()
            settle(4)
            nodes = []
            if variant == "node-shared":
                nodes.append(subprocess.Popen([NODE, server, "8300", os.path.join(SCRATCH, "db-shared")], start_new_session=True))
                settle(1)
            for k in range(1, max(counts) + 1):
                if variant == "node-per-app":
                    port = 8300 + k
                    nodes.append(subprocess.Popen([NODE, server, str(port), os.path.join(SCRATCH, f"db-{k}")], start_new_session=True))
                    settle(0.7)
                    extra = f"&backend=http://127.0.0.1:{port}"
                elif variant == "node-shared":
                    extra = "&backend=http://127.0.0.1:8300"
                else:
                    extra = ""
                c.open_app(k, a.tab, extra)
                settle(3)
                if k in counts:
                    bp = c.pids()
                    npids = family([n.pid for n in nodes])
                    rec = {"variant": variant, "round": rnd, "apps": k, "engine": snapshot(bp), "node": snapshot(npids) if npids else None,
                           "pss_kb": mem_family(bp)["pss_kb"] + (mem_family(npids)["pss_kb"] if npids else 0)}
                    emit(out, rec)
            c.kill()
            for n in nodes:
                try:
                    os.killpg(n.pid, signal.SIGTERM)
                except ProcessLookupError:
                    pass
            settle(2)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("phase")
    ap.add_argument("--rounds", type=int, default=1)
    ap.add_argument("--out")
    ap.add_argument("--tab", default="tasks")
    ap.add_argument("--counts", default="1,2,5,10")
    ap.add_argument("--variants", default="electron,chromium-same,chromium-diff")
    ap.add_argument("--engines", default="electron,chromium-diff")
    ap.add_argument("--launches", type=int, default=5)
    ap.add_argument("--mixed", action="store_true")
    ap.add_argument("--idle", action="store_true")
    a = ap.parse_args()
    out = a.out or os.path.join(HOME, "results", f"{a.phase}.jsonl")
    srv = serve()
    sway = Sway()
    try:
        {"startup": ph_startup, "memory": ph_memory, "interact": ph_interact, "motion": ph_motion,
         "nodeside": ph_nodeside}[a.phase](sway, a, out)
    finally:
        srv.shutdown()


if __name__ == "__main__":
    main()
