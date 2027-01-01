#!/usr/bin/env python3
"""The toolkit check (T479): real GTK 4, Qt 6 (Widgets and Quick), Firefox and
Chromium windows under our compositor's headless backend, fed scrolls through
its test input, their scroll positions read from the windows themselves.

What it asks of each toolkit (desktop/compositor/docs/proposals/touchpad.md,
7.4): how far its content moves for the same finger movement, whether it
glides on its own after the stop, and whether a glide sent as more finger
frames with the stop held back (both axes' stops in one frame, after three
frames of value 0 and a quiet gap) is followed without a glide of its own.

    toolkits.py --root build/toolkits [--only gtk4,qt-quick] [--cases distance,lift]
                [--out results.json] [--chromium-flag F]... [--firefox-pref K=V]...
                [--env K=V]...

The toolkits come from fetch.sh (Fedora's prebuilt packages, unpacked without
root). Each case's result is one JSON line on stdout, and all of them, with
each window's positions, in --out.
"""
import argparse
import glob
import http.server
import json
import math
import os
import shutil
import signal
import socket
import struct
import subprocess
import sys
import tempfile
import threading
import time
import zlib

HERE = os.path.dirname(os.path.abspath(__file__))
COMPOSITOR_DIR = os.path.dirname(os.path.dirname(HERE))
SIZE = (1280, 800)
TALL = 200000
FRAME = 1 / 60


# The compositor, and one connection to its control socket.

class Control:
    def __init__(self, path):
        self.path = path
        self.connect()

    def connect(self):
        self.sock = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        self.sock.settimeout(10)
        self.sock.connect(self.path)
        self.file = self.sock.makefile("rb")

    def ask(self, req):
        for attempt in (0, 1):
            try:
                self.sock.sendall((json.dumps(req) + "\n").encode())
                line = self.file.readline()
                if line:
                    return json.loads(line)
            except OSError:
                pass
            if attempt == 0:
                self.connect()
        raise RuntimeError(f"the control socket did not answer {req}")


def picture(path, rect):
    """The output's last frame inside rect (x, y, w, h in pixels), as
    (w, h, rows of RGBA bytes), on a connection of its own."""
    with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as s:
        s.settimeout(10)
        s.connect(path)
        s.sendall((json.dumps({"cmd": "picture", "rect": [int(v) for v in rect]}) + "\n").encode())
        buf = b""
        while not buf.endswith(b"\n"):
            c = s.recv(1)
            if not c:
                raise RuntimeError("picture: no answer")
            buf += c
        head = json.loads(buf)
        if not head.get("ok"):
            raise RuntimeError(f"picture: {head}")
        data = b""
        while len(data) < head["bytes"]:
            c = s.recv(head["bytes"] - len(data))
            if not c:
                raise RuntimeError("picture: short")
            data += c
    return data


def png_rows(data):
    """The compositor's PNG (8-bit RGBA) as (w, h, rows)."""
    pos, idat, w, h = 8, b"", 0, 0
    while pos < len(data):
        n, kind = struct.unpack(">I4s", data[pos:pos + 8])
        body = data[pos + 8:pos + 8 + n]
        if kind == b"IHDR":
            w, h = struct.unpack(">II", body[:8])
        elif kind == b"IDAT":
            idat += body
        pos += 12 + n
    raw, stride, rows, prev, i = zlib.decompress(idat), w * 4, [], bytes(w * 4), 0
    for _ in range(h):
        f, line = raw[i], bytearray(raw[i + 1:i + 1 + stride])
        i += 1 + stride
        for x in range(stride):
            a = line[x - 4] if x >= 4 else 0
            b = prev[x]
            c = prev[x - 4] if x >= 4 else 0
            if f == 1:
                line[x] = (line[x] + a) & 255
            elif f == 2:
                line[x] = (line[x] + b) & 255
            elif f == 3:
                line[x] = (line[x] + ((a + b) >> 1)) & 255
            elif f == 4:
                pa, pb, pc = abs(b - c), abs(a - c), abs(a + b - 2 * c)
                line[x] = (line[x] + (a if pa <= pb and pa <= pc else b if pb <= pc else c)) & 255
        rows.append(bytes(line))
        prev = line
    return w, h, rows


def differ(p, q, x0=0, x1=None):
    """The share of pixels in columns x0..x1 that differ by more than 24 in
    a channel between two pictures of the same size."""
    w, h, a = png_rows(p)
    _, _, b = png_rows(q)
    x1 = w if x1 is None else x1
    n = d = 0
    for ra, rb in zip(a, b):
        for x in range(max(0, x0), min(w, x1)):
            n += 1
            if max(abs(ra[4 * x + k] - rb[4 * x + k]) for k in range(3)) > 24:
                d += 1
    return round(d / max(n, 1), 4)


def start_compositor(binary, work, scale):
    rt = os.path.join(work, "rt")
    os.mkdir(rt, 0o700)
    env = dict(os.environ, XDG_RUNTIME_DIR=rt, ROUGE_COMPOSITOR_TEST_INPUT="1")
    for k in ("WAYLAND_DISPLAY", "NOTIFY_SOCKET", "DISPLAY"):
        env.pop(k, None)
    log = open(os.path.join(work, "compositor.log"), "w")
    comp = subprocess.Popen(
        [binary, "--headless", "--size", f"{SIZE[0] * scale}x{SIZE[1] * scale}", "--scale", str(scale),
         "--renderer", "pixman", "--socket", "toolkits", "--control", "--no-shell-folders"],
        env=env, stdout=log, stderr=subprocess.STDOUT, cwd=work)
    ctl = os.path.join(rt, "toolkits.control")
    for _ in range(150):
        if os.path.exists(ctl):
            break
        time.sleep(0.1)
    else:
        raise RuntimeError("the compositor did not start: " + open(log.name, errors="replace").read()[-2000:])
    return comp, rt, Control(ctl)


# The windows.

class Positions:
    """A window's scroll positions: (monotonic seconds, points)."""

    def __init__(self):
        self.rows = []
        self.lock = threading.Lock()
        self.ready = None

    def add(self, t, y):
        with self.lock:
            self.rows.append((t, y))

    def snapshot(self):
        with self.lock:
            return list(self.rows)


def read_stdout(proc, positions, log):
    for raw in proc.stdout:
        line = raw.decode(errors="replace").strip()
        log.write(line + "\n")
        log.flush()
        parts = line.split()
        if len(parts) == 3 and parts[0] == "pos":
            positions.add(float(parts[1]), float(parts[2]))
        elif parts and parts[0] == "ready":
            positions.ready = " ".join(parts[1:])


class PageServer(http.server.ThreadingHTTPServer):
    positions = None
    page = None
    offset = 0.0  # epoch minus monotonic


class PageHandler(http.server.BaseHTTPRequestHandler):
    def log_message(self, *args):
        pass

    def do_GET(self):
        body = self.server.page
        self.send_response(200)
        self.send_header("Content-Type", "text/html")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def do_POST(self):
        n = int(self.headers.get("Content-Length", 0))
        data = json.loads(self.rfile.read(n) or b"null")
        if self.path == "/log":
            for ms, y in data:
                self.server.positions.add(ms / 1000 - self.server.offset, float(y))
        elif self.path == "/ready":
            self.server.positions.ready = json.dumps(data)
        self.send_response(204)
        self.end_headers()


def site_packages(root):
    return [p for p in glob.glob(os.path.join(root, "usr/lib*/python3*/site-packages"))]


def libdirs(root):
    """The folders under usr/lib64 that hold libraries (fetch.sh lists them),
    but the browsers' own, which each finds by itself."""
    try:
        dirs = open(os.path.join(root, "libdirs")).read().split()
    except OSError:
        return []
    return [d for d in dirs if not d.endswith(("/firefox", "/chromium-browser"))]


def client_env(root, rt, extra):
    lib = os.path.join(root, "usr/lib64")
    env = dict(os.environ)
    for k in ("DISPLAY", "NOTIFY_SOCKET"):
        env.pop(k, None)
    env.update({
        "XDG_RUNTIME_DIR": rt,
        "WAYLAND_DISPLAY": "toolkits",
        "GDK_BACKEND": "wayland",
        "QT_QPA_PLATFORM": "wayland",
        "MOZ_ENABLE_WAYLAND": "1",
        "GTK_A11Y": "none",
        "NO_AT_BRIDGE": "1",
        "LD_LIBRARY_PATH": ":".join([lib] + libdirs(root) + [os.environ.get("LD_LIBRARY_PATH", "")]).rstrip(":"),
        "PYTHONPATH": ":".join(site_packages(root)),
        "GI_TYPELIB_PATH": os.path.join(lib, "girepository-1.0"),
        "QT_PLUGIN_PATH": os.path.join(lib, "qt6/plugins"),
        "QML_IMPORT_PATH": os.path.join(lib, "qt6/qml"),
        "QML2_IMPORT_PATH": os.path.join(lib, "qt6/qml"),
        "XDG_DATA_DIRS": os.path.join(root, "usr/share") + ":/usr/share",
        "GSETTINGS_SCHEMA_DIR": os.path.join(root, "usr/share/glib-2.0/schemas"),
        "HOME": os.path.join(rt, "home"),
    })
    os.makedirs(env["HOME"], exist_ok=True)
    for kv in extra:
        k, _, v = kv.partition("=")
        env[k] = v
    return env


FIREFOX_PREFS = {
    "browser.aboutwelcome.enabled": False,
    "browser.startup.homepage_override.mstone": "ignore",
    "browser.shell.checkDefaultBrowser": False,
    "datareporting.policy.dataSubmissionEnabled": False,
    "toolkit.telemetry.reportingpolicy.firstRun": False,
    "trailhead.firstrun.didSeeAboutWelcome": True,
    "browser.startup.firstrunSkipsHomepage": True,
    "app.update.disabledForTesting": True,
    "browser.sessionstore.resume_from_crash": False,
}


def pref_value(v):
    if isinstance(v, bool):
        return "true" if v else "false"
    if isinstance(v, (int, float)):
        return str(v)
    if v in ("true", "false") or v.lstrip("-").replace(".", "", 1).isdigit():
        return v
    return json.dumps(v)


def start_window(name, args, root, rt, work, url):
    """Starts one toolkit's window; returns its process, its positions and
    the title its window is known by."""
    before = []
    if args.sandbox:
        # As Flatpak does: user and process ids of its own, and the toolkit's
        # files where nobody outside has them.
        before = ["bwrap", "--unshare-user", "--unshare-pid", "--unshare-ipc", "--die-with-parent", "--dev-bind", "/", "/",
                  "--proc", "/proc", "--tmpfs", "/mnt", "--ro-bind", root, "/mnt/app"]
        if name == "electron":
            before += ["--ro-bind", os.path.dirname(os.path.abspath(args.electron)), "/mnt/electron"]
            args = argparse.Namespace(**dict(vars(args), electron="/mnt/electron/" + os.path.basename(args.electron)))
        inside = "/mnt/app"
        env = client_env(root, rt, args.env)
        env = {k: v.replace(root, inside) for k, v in env.items()}
        root = inside
    else:
        env = client_env(root, rt, args.env)
    positions = Positions()
    log = open(os.path.join(work, f"{name}.log"), "w")
    py = sys.executable
    if name in ("gpui", "gpui-zed"):
        program = args.gpui if name == "gpui" else args.gpui_zed
        proc = subprocess.Popen(before + [os.path.abspath(program)], env=env, stdout=subprocess.PIPE,
                                stderr=log, start_new_session=True)
        threading.Thread(target=read_stdout, args=(proc, positions, log), daemon=True).start()
        return proc, positions, "toolkit-gpui"
    if name in ("gtk4", "gtk3", "qt-widgets", "qt-quick"):
        script = {"gtk4": "gtk_list.py", "gtk3": "gtk3_list.py", "qt-widgets": "qt_widgets.py", "qt-quick": "qt_quick.py"}[name]
        proc = subprocess.Popen(before + [py, os.path.join(HERE, script)], env=env, stdout=subprocess.PIPE,
                                stderr=log, start_new_session=True)
        threading.Thread(target=read_stdout, args=(proc, positions, log), daemon=True).start()
        return proc, positions, "toolkit-"
    server = PageServer(("127.0.0.1", 0), PageHandler)
    server.page = open(os.path.join(HERE, "page.html"), "rb").read().replace(b"40000px", f"{TALL}px".encode()).replace(b"10000)", f"{TALL // 2})".encode())
    server.positions = positions
    server.offset = time.time() - time.monotonic()
    threading.Thread(target=server.serve_forever, daemon=True).start()
    url = f"http://127.0.0.1:{server.server_address[1]}/"
    profile = os.path.join(work, f"{name}-profile")
    os.makedirs(profile, exist_ok=True)
    if name == "firefox":
        prefs = dict(FIREFOX_PREFS)
        for kv in args.firefox_pref:
            k, _, v = kv.partition("=")
            prefs[k] = v
        with open(os.path.join(profile, "user.js"), "w") as f:
            for k, v in prefs.items():
                f.write(f'user_pref("{k}", {pref_value(v)});\n')
        binary = os.path.join(root, "usr/lib64/firefox/firefox")
        argv = [binary, "--no-remote", "--new-instance", "--profile", profile, "--width", "600", "--height", "500", url]
    elif name == "electron":
        # The project's own release, unpacked beside the packages (--electron), with an app of one window.
        app = os.path.join(work, "electron-app")
        os.makedirs(app, exist_ok=True)
        with open(os.path.join(app, "package.json"), "w") as f:
            json.dump({"name": "toolkit-page", "version": "1.0.0", "main": "main.js"}, f)
        with open(os.path.join(app, "main.js"), "w") as f:
            f.write('const { app, BrowserWindow } = require("electron");\n'
                    'app.whenReady().then(() => new BrowserWindow({ width: 600, height: 500, title: "toolkit-page" })'
                    f'.loadURL({json.dumps(url)}));\n')
        argv = [args.electron, "--ozone-platform=wayland", "--no-sandbox", f"--user-data-dir={profile}"] + list(args.chromium_flag) + [app]
    else:
        binary = os.path.join(root, "usr/lib64/chromium-browser/chromium-browser")
        if args.chromium_wrapper:
            binary = args.chromium_wrapper
        if args.chromium_local_state:
            with open(os.path.join(profile, "Local State"), "w") as f:
                f.write(args.chromium_local_state)
        argv = [binary, "--ozone-platform=wayland", "--no-sandbox", "--no-first-run", "--no-default-browser-check",
                "--disable-background-networking", "--disable-component-update", "--password-store=basic",
                f"--user-data-dir={profile}", "--window-size=600,500", f"--app={url}"] + list(args.chromium_flag)
    proc = subprocess.Popen(before + argv, env=env, stdout=log, stderr=subprocess.STDOUT, start_new_session=True)
    proc.server = server
    return proc, positions, "toolkit-page"


def toolkit_of(pid):
    """The toolkit a client's processes have loaded, from the libraries mapped
    in them (/proc/PID/maps of it and its children): how a compositor could
    tell, from the client's pid alone, with no list of apps."""
    marks = {"libgtk-4.so": "gtk4", "libgtk-3.so": "gtk3", "libQt6Quick.so": "qt-quick", "libQt6Widgets.so": "qt-widgets",
             "libQt6Gui.so": "qt", "libxul.so": "firefox", "chromium-browser": "chromium",
             "v8_context_snapshot": "chromium-engine", "icudtl.dat": "chromium-engine",
             "libwebkitgtk": "webkitgtk"}
    found = set()
    pids = [pid]
    try:
        pids += [int(p) for p in open(f"/proc/{pid}/task/{pid}/children").read().split()]
    except OSError:
        pass
    for p in pids:
        try:
            text = open(f"/proc/{p}/maps").read()
        except OSError:
            continue
        for mark, kit in marks.items():
            if mark in text:
                found.add(kit)
    return sorted(found)


def mapped_files(pid):
    """What a process has mapped that names a file: how much there is to
    read, how long that takes, the files that are no library, and the program
    itself. A browser engine linked into its program has no library to go by."""
    t = time.monotonic()
    try:
        text = open(f"/proc/{pid}/maps").read()
    except OSError as e:
        return {"error": str(e)}
    took = time.monotonic() - t
    names = {" ".join(row.split()[5:]) for row in text.splitlines()}
    files = {n for n in names if n.startswith("/") and ".so" not in os.path.basename(n)}
    return {"kb": len(text) // 1024, "ms": round(took * 1000, 2), "program": os.path.basename(os.readlink(f"/proc/{pid}/exe")),
            "files": sorted({os.path.basename(n) for n in files if not n.startswith(("/dev/", "/memfd:", "/usr/share/", "/tmp/"))})}


def stop_window(proc):
    try:
        os.killpg(proc.pid, signal.SIGTERM)
        proc.wait(5)
    except (ProcessLookupError, subprocess.TimeoutExpired):
        try:
            os.killpg(proc.pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
    if getattr(proc, "server", None):
        proc.server.shutdown()


def find_window(ctl, title, timeout=40):
    end = time.monotonic() + timeout
    while time.monotonic() < end:
        for w in ctl.ask({"cmd": "windows"}).get("windows", []):
            if w.get("mapped") and title in (w.get("title") or "") and w.get("x") is not None:
                return w
        time.sleep(0.2)
    return None


# The strokes.

def flick(sign, speed=3000.0, n=12, dt=0.010):
    return [(i * dt, {"dy": sign * speed * dt}) for i in range(n)]


def glide(sign, v0=3000.0, tau=0.325, dt=FRAME, until=10.0, cut=None, t0=0.0):
    """Our glide as finger frames, from v0 down to `until`, or cut short
    at `cut` seconds by a touch, at speed."""
    frames, t = [], 0.0
    while v0 * math.exp(-t / tau) > until and (cut is None or t < cut):
        v = v0 * math.exp(-t / tau)
        t += dt
        frames.append((t0 + t, {"dy": sign * v * dt}))
    return frames


def with_source(frames, source, v120=False):
    out = []
    for t, f in frames:
        f = dict(f, source=source)
        if v120 and "dy" in f:
            f["v120_y"] = f["dy"] * 8.0
        out.append((t, f))
    return out


def slow(sign):
    """100 points in 25 movements over a quarter second."""
    return [((i + 1) * 0.010, {"dy": sign * 4.0}) for i in range(25)]


def zeros(n=3, dt=FRAME):
    return [((i + 1) * dt, {"dy": 0.0}) for i in range(n)]


def wiggle(n, dt=FRAME):
    """The pointer moving a point to and fro, a frame apart."""
    return [((i + 1) * dt, {"motion": 1.0 if i % 2 else -1.0}) for i in range(n)]


def stops(mode):
    if mode == "together":
        return [(0.0, {"stop_x": True, "stop_y": True})]
    if mode == "vertical":
        return [(0.0, {"stop_y": True})]
    if mode == "apart":
        return [(0.0, {"stop_y": True}), (0.002, {"stop_x": True})]
    raise ValueError(mode)


def chain(*pieces):
    """Pieces of (offset, frame) after each other; a number is a quiet gap in
    seconds. Returns frames at absolute offsets and where the stop starts."""
    out, t, stop_at = [], 0.0, None
    for i, piece in enumerate(pieces):
        if isinstance(piece, (int, float)):
            t += piece
            continue
        if piece and all(("stop_x" in f or "stop_y" in f) for _, f in piece):
            stop_at = t
        last = 0.0
        for dt, frame in piece:
            out.append((t + dt, frame))
            last = dt
        t += last
    return out, stop_at


def ended(sign, *pieces):
    """With --fingers: a flick and its lift, and 0.25 s into the glide that the
    compositor makes of it, `pieces`; `after` counts from there."""
    frames, lift = chain(flick(sign), 0.010, stops("together"), 0.25, *pieces)
    return frames, lift + 0.25


def cases(sign):
    """Each case: its frames and what it tries."""
    s = sign
    return {
        # How far the content moves for 100 points, slowly, with no glide
        # wanted: a quiet gap longer than every toolkit's window, then the stop.
        "distance": chain([(i * 0.010, {"dy": s * 4.0}) for i in range(25)], 0.4, stops("together")),
        # The stop at the lift, as every Linux desktop sends it: the toolkit's own glide.
        "lift": chain(flick(s), 0.010, stops("vertical")),
        # A mouse's wheel: three clicks, 15 points and 120 of angle each.
        "clicks": chain([(i * 0.1, {"dy": s * 15.0, "v120_y": s * 120.0, "source": "wheel"}) for i in range(3)], 0.4),
        # With --fingers, a slower flick (600 points a second).
        "own-gentle": chain(flick(s, speed=600.0), 0.010, stops("together")),
        # With --fingers, the compositor's own glide: it runs out, and each way it is ended.
        "own": chain(flick(s), 0.010, stops("together")),
        "own-slow": chain([(i * 0.010, {"dy": s * 0.8}) for i in range(40)], 0.010, stops("together")),  # (does not glide)
        "own-touch": ended(s, [(0.0, {"hold": "begin"})], 0.3, [(0.0, {"hold": "end"})]),
        "own-key": ended(s, [(0.0, {"key": 29})]),
        # (Not ended by these: it glides on.)
        "own-one": ended(s, [(0.0, {"hold": "begin", "fingers": 1})], 0.3, [(0.0, {"hold": "end"})]),
        "own-pointed": ended(s, [(0.0, {"hold": "begin", "fingers": 1})], 0.1, [(0.0, {"hold": "end", "cancelled": True})], wiggle(18)),
        "own-mouse": ended(s, [(0.0, {"motion": 1.0})], wiggle(18)),
        "own-mouse-away": ended(s, [(0.0, {"away": True})]),
        # Section 7.4 as written: the glide as finger frames, three zeros, 200 ms, both stops in one frame.
        "held": chain(flick(s), glide(s), zeros(), 0.2, stops("together")),
        # Each rule taken away in turn.
        "held-no-zeros": chain(flick(s), glide(s), 0.2, stops("together")),
        "held-no-gap": chain(flick(s), glide(s), zeros(), stops("together")),
        "held-gap-100": chain(flick(s), glide(s), zeros(), 0.1, stops("together")),
        "held-gap-300": chain(flick(s), glide(s), zeros(), 0.3, stops("together")),
        "held-stop-vertical": chain(flick(s), glide(s), zeros(), 0.2, stops("vertical")),
        "held-stops-apart": chain(flick(s), glide(s), zeros(), 0.2, stops("apart")),
        "held-bare": chain(flick(s), glide(s), FRAME, stops("vertical")),
        # A touch stops our glide at speed (about 1,400 pt/s): the frames stop.
        "caught": chain(flick(s), glide(s, cut=0.25), zeros(), 0.2, stops("together")),
        "caught-no-zeros": chain(flick(s), glide(s, cut=0.25), 0.2, stops("together")),
        "caught-no-gap": chain(flick(s), glide(s, cut=0.25), zeros(), stops("together")),
        "caught-gap-100": chain(flick(s), glide(s, cut=0.25), zeros(), 0.1, stops("together")),
        "caught-gap-300": chain(flick(s), glide(s, cut=0.25), zeros(), 0.3, stops("together")),
        "caught-gap-400": chain(flick(s), glide(s, cut=0.25), zeros(), 0.4, stops("together")),
        "caught-no-zeros-gap-300": chain(flick(s), glide(s, cut=0.25), 0.3, stops("together")),
        "caught-zeros-only": chain(flick(s), glide(s, cut=0.25), zeros(), FRAME, stops("vertical")),
        "caught-bare": chain(flick(s), glide(s, cut=0.25), FRAME, stops("vertical")),
        # The client late: the last frames at speed and the zeros arrive at once.
        "caught-bunched": chain(flick(s), glide(s, cut=0.2), [(0.001 * (i + 1), {"dy": s * 1500 * FRAME}) for i in range(4)]
                                + [(0.006 + 0.001 * i, {"dy": 0.0}) for i in range(3)], 0.2, stops("together")),
        "caught-bunched-no-gap": chain(flick(s), glide(s, cut=0.2), [(0.001 * (i + 1), {"dy": s * 1500 * FRAME}) for i in range(4)]
                                       + [(0.006 + 0.001 * i, {"dy": 0.0}) for i in range(3)], 0.003, stops("together")),
        # T479's second round (the owner, 2026-12-23): ways to end a glide that a touch
        # catches at speed with no wait, each on its own.
        # Another source than the finger's: for the glide only, or the whole gesture; with
        # its stop at once, or no stop at all.
        "cont-glide-stop": chain(flick(s), with_source(glide(s, cut=0.25), "continuous"), FRAME,
                                 [(0.0, {"stop_x": True, "stop_y": True, "source": "continuous"})]),
        "cont-glide-nostop": chain(flick(s), with_source(glide(s, cut=0.25), "continuous")),
        "cont-all-stop": chain(with_source(flick(s) + glide(s, cut=0.25, t0=0.12), "continuous"), FRAME,
                               [(0.0, {"stop_x": True, "stop_y": True, "source": "continuous"})]),
        "cont-all-nostop": chain(with_source(flick(s) + glide(s, cut=0.25, t0=0.12), "continuous")),
        # A wheel's frames (a wheel has no stop), 8 120ths a point.
        "wheel-all": chain(with_source(flick(s) + glide(s, cut=0.25, t0=0.12), "wheel", v120=True)),
        # Movements of zero or near zero, then the stop at once: how many, how far apart.
        "zeros-1-at-once": chain(flick(s), glide(s, cut=0.25), [(0.001, {"dy": 0.0})], 0.001, stops("together")),
        "zeros-3-at-once": chain(flick(s), glide(s, cut=0.25), [(0.001 * (i + 1), {"dy": 0.0}) for i in range(3)], 0.001, stops("together")),
        "zeros-8-at-once": chain(flick(s), glide(s, cut=0.25), [(0.001 * (i + 1), {"dy": 0.0}) for i in range(8)], 0.001, stops("together")),
        "zeros-8-frames": chain(flick(s), glide(s, cut=0.25), zeros(8), 0.001, stops("together")),
        "tiny-8-frames": chain(flick(s), glide(s, cut=0.25), [((i + 1) * FRAME, {"dy": s * 0.01}) for i in range(8)], 0.001, stops("together")),
        "zeros-18-frames": chain(flick(s), glide(s, cut=0.25), zeros(18), 0.001, stops("together")),
        # The same zeros, their events' times 100 ms apart though sent at once (the
        # protocol's time is the compositor's to give), then the stop at once.
        "zeros-3-timed": chain(flick(s), glide(s, cut=0.25),
                               [(0.001 * (i + 1), {"dy": 0.0, "t_shift": 0.1 * (i + 1)}) for i in range(3)],
                               0.001, [(0.0, {"stop_x": True, "stop_y": True, "t_shift": 0.301})]),
        "stop-timed": chain(flick(s), glide(s, cut=0.25), 0.001, [(0.0, {"stop_x": True, "stop_y": True, "t_shift": 0.3})]),
        # Fingers resting on the pad (pointer-gestures' hold), as a touch that catches
        # the glide gives: the hold's start with the stop, its end 300 ms later.
        "hold-then-stop": chain(flick(s), glide(s, cut=0.25), [(0.001, {"hold": "begin"})], 0.001, stops("together"),
                                0.3, [(0.0, {"hold": "end"})]),
        "stop-then-hold": chain(flick(s), glide(s, cut=0.25), 0.001, stops("together"), 0.002, [(0.0, {"hold": "begin"})],
                                0.3, [(0.0, {"hold": "end"})]),
        # The stop at once and the hold right behind it, as a design would send them: with
        # nothing between them; a touch that lifts again after 30 ms; one finger; and the
        # fingers moving on 50 ms later (the hold ends, cancelled, and 100 points follow at a
        # slow speed), which must go as far as they would have without the catch.
        "stop-hold-0": chain(flick(s), glide(s, cut=0.25), 0.001, stops("together"), [(0.0, {"hold": "begin"})],
                             0.3, [(0.0, {"hold": "end"})]),
        "stop-hold-tap": chain(flick(s), glide(s, cut=0.25), 0.001, stops("together"), [(0.0, {"hold": "begin"})],
                               0.03, [(0.0, {"hold": "end"})]),
        "stop-hold-1-finger": chain(flick(s), glide(s, cut=0.25), 0.001, stops("together"), [(0.0, {"hold": "begin", "fingers": 1})],
                                    0.3, [(0.0, {"hold": "end"})]),
        "stop-hold-scroll": chain(flick(s), glide(s, cut=0.25), 0.001, stops("together"), [(0.0, {"hold": "begin"})],
                                  0.05, [(0.0, {"hold": "end", "cancelled": True})], slow(s), 0.4, stops("together")),
        # The stop time-stamped ahead, and the fingers moving on 50 ms later at the real time:
        # to the app, a scroll from before the stop.
        "stop-timed-scroll": chain(flick(s), glide(s, cut=0.25), 0.001, [(0.0, {"stop_x": True, "stop_y": True, "t_shift": 0.3})],
                                   0.05, slow(s), 0.4, stops("together")),
        # Both: the stop time-stamped ahead and the hold.
        "stop-timed-hold": chain(flick(s), glide(s, cut=0.25), 0.001, [(0.0, {"stop_x": True, "stop_y": True, "t_shift": 0.3})],
                                 [(0.0, {"hold": "begin"})], 0.3, [(0.0, {"hold": "end"})]),
        # Our glide ended at speed by something other than a touch: a key (left Control) or
        # the pointer moving, with the stop at once and after the wait.
        "key-stop": chain(flick(s), glide(s, cut=0.25), [(0.001, {"key": 29})], stops("together")),
        "key-gap-300": chain(flick(s), glide(s, cut=0.25), [(0.001, {"key": 29})], 0.3, stops("together")),
        "motion-stop": chain(flick(s), glide(s, cut=0.25), [(0.001, {"motion": 1.0})], stops("together"), wiggle(12)),
        "motion-gap-300": chain(flick(s), glide(s, cut=0.25), wiggle(18), 0.001, stops("together"), wiggle(6)),
        # The wait as designed, with the fingers moving on inside it: one scroll that goes on.
        "gap-scroll": chain(flick(s), glide(s, cut=0.25), 0.05, slow(s), 0.4, stops("together")),
        # How far 100 points go from a wheel, with its high-resolution value.
        "distance-wheel": chain([(i * 0.010, {"dy": s * 4.0, "v120_y": s * 32.0, "source": "wheel"}) for i in range(25)], 0.4),
        # The same 100 points with a wheel's high-resolution value on each frame (8 120ths a point,
        # a wheel's 15 points a click), which the protocol gives wheels only.
        "distance-v120": chain([(i * 0.010, {"dy": s * 4.0, "v120_y": s * 32.0}) for i in range(25)], 0.4, stops("together")),
        # The same 100 points from another source.
        "distance-continuous": chain([(i * 0.010, {"dy": s * 4.0, "source": "continuous"}) for i in range(25)], 0.4,
                                     [(0.0, {"stop_x": True, "stop_y": True, "source": "continuous"})]),
    }


args_scale = 1.0
args_fingers = False


def run_case(ctl, positions, frames, stop_at, settle=2.5):
    t0 = time.monotonic() + 0.05
    before = positions.snapshot()
    p0 = before[-1][1] if before else None
    sent = 0.0
    sent_rows = []
    for off, frame in frames:
        while True:
            now = time.monotonic()
            if now >= t0 + off:
                break
            time.sleep(min(0.002, t0 + off - now))
        if "hold" in frame:
            req = {"cmd": "test_hold", "phase": frame["hold"]}
            if frame["hold"] == "begin":
                req["fingers"] = frame.get("fingers", 2)
            else:
                req["cancelled"] = bool(frame.get("cancelled"))
        elif "key" in frame:
            req = {"cmd": "test_key", "code": frame["key"]}
        elif "motion" in frame:
            req = {"cmd": "test_motion", "dx": frame["motion"], "dy": 0.0}
        elif "away" in frame:
            req = {"cmd": "test_motion", "x": 0.0, "y": 0.0}
        elif args_fingers and frame.get("source") != "wheel":
            # (A stop is the lift.)
            req = {"cmd": "test_scroll", "source": "finger", "dy": frame.get("dy", 0.0), "time_us": int((t0 + off) * 1e6)}  # (as planned, so that a loaded machine changes no speed)
        else:
            req = {"cmd": "test_axis", "source": "finger"}
            req.update({k: v for k, v in frame.items() if k != "t_shift"})
            if "t_shift" in frame:  # the event's time this far ahead of now
                req["time_us"] = int((time.monotonic() + frame["t_shift"]) * 1e6)
            if args_scale != 1.0 and "dy" in req:
                req["dy"] = req["dy"] * args_scale
        answer = ctl.ask(req)
        if not answer.get("ok"):
            raise RuntimeError(f"{req['cmd']} refused: {answer}")
        if "dy" in frame and "hold" not in frame:
            sent += req["dy"]
            sent_rows.append((time.monotonic(), sent))
    t_stop = t0 + (stop_at if stop_at is not None else frames[-1][0])
    time.sleep(max(0.0, t_stop + settle - time.monotonic()))
    rows = [r for r in positions.snapshot() if r[0] >= t0 - 0.001]
    if p0 is None:
        p0 = rows[0][1] if rows else 0.0

    def at(t):
        v = p0
        for tr, y in rows:
            if tr <= t:
                v = y
            else:
                break
        return v

    # How the content followed what was sent: its ratio, and the delay that
    # fits best (0 to 100 ms), with the rms left over in points.
    follow = None
    if sent_rows and abs(sent) > 0:
        k = (at(t_stop + 0.005) - p0) / sent
        best = None
        for lag_ms in range(0, 101, 4):
            errs = [at(ts + lag_ms / 1000) - p0 - k * v for ts, v in sent_rows]
            rms = math.sqrt(sum(e * e for e in errs) / len(errs))
            if best is None or rms < best[1]:
                best = (lag_ms, rms)
        follow = {"ratio": round(k, 3), "lag_ms": best[0], "rms": round(best[1], 1)}
    # With --fingers: against our own apps' glide, up to what ends it. How far
    # the content went past that, the delay that fits best (0 to 200 ms), and
    # how far off it then is at most; and when it last moved.
    ours = None
    if args_fingers and any("hold" not in f and f.get("dy") for _, f in frames) and any("stop_y" in f for _, f in frames):
        moves = [(off, f["dy"]) for off, f in frames if f.get("dy")]
        lift = next(off for off, f in frames if "stop_y" in f)
        speeds = [d / (b - a) for (a, _), (b, d) in zip(moves, moves[1:])]
        v0 = speeds[0]
        for v in speeds[1:]:
            v0 = 0.2 * v + 0.8 * v0
        ends = stop_at if stop_at > lift + 0.001 and not any("motion" in f or f.get("fingers") == 1 for _, f in frames) else 1e9
        length = 0.063 * abs(v0) ** (1 / 3)
        glides = abs(v0) >= 100 and lift - moves[-1][0] < 0.1

        def path(t):
            y = sum(d for off, d in moves if off <= t)
            if glides and t > lift:
                y += v0 * length / 4 * (1 - max(0.0, 1 - (min(t, ends) - lift) / length) ** 4)
            return y
        fits = []
        for lag_ms in range(0, 201, 4):
            errs = [abs(y - p0 - path(tr - t0 - lag_ms / 1000)) for tr, y in rows]
            fits.append((max(errs, default=0.0), lag_ms))
        off_by, lag = min(fits)
        far = path(settle + 10)
        moved = [tr for (tr, y), (_, z) in zip(rows[1:], rows) if abs(y - z) > 0.4]
        ours = {"far": round(far, 1), "past": round((at(t_stop + settle) - p0 - far) * (1 if far > 0 else -1), 1), "lag_ms": lag, "off": round(off_by, 1),
                "still_ms": round((moved[-1] - t0 - min(ends, lift + length)) * 1000) if moved else None}
    p_stop = at(t_stop + 0.005)
    p_end = at(t_stop + settle)
    moved_after = [tr for tr, y in rows if tr > t_stop + 0.005 and abs(y - p_stop) > 0.5]
    return {
        "sent": round(sent, 2),
        "during": round(p_stop - p0, 2),
        "after": round(p_end - p_stop, 2),
        "follow": follow,
        "ours": ours,
        "after_first_ms": round((moved_after[0] - t_stop) * 1000) if moved_after else None,
        "after_last_ms": round((moved_after[-1] - t_stop) * 1000) if moved_after else None,
        "rows": [(round(tr - t0, 4), y) for tr, y in rows],
        "sent_rows": [(round(tr - t0, 4), round(v, 2)) for tr, v in sent_rows],
        "stop_s": round(t_stop - t0, 4),
    }


# Roughly each toolkit's points per protocol point, to move it far enough.
FACTORS = {"gtk4": 2.5, "gtk3": 3.0, "qt-widgets": 6.0, "qt-quick": 1.0, "firefox": 4.0, "chromium": 12.0, "electron": 12.0}


def look(ctl, positions, win, name, source):
    """What a person sees with a scroll from `source`: whether the scroll bar
    shows while it moves and while it rests under the fingers (the window's
    right 24 pixels against a picture at rest), and whether pushing past the
    top end shows an edge effect (the rest of the window against a picture
    at rest there) or moves the content."""
    rect = [win["x"], win["y"], win["width"], win["height"]]
    w = int(win["width"])
    strip = (w - 24, w)

    def send(dy, src=source, **extra):
        req = {"cmd": "test_axis", "source": src}
        if dy is not None:
            req["dy"] = dy
        req.update(extra)
        if src == "wheel" and dy:
            req["v120_y"] = dy * 8.0
        ctl.ask(req)

    def stop(src=source):
        if src != "wheel":
            send(None, src, stop_x=True, stop_y=True)

    def pos():
        rows = positions.snapshot()
        return rows[-1][1] if rows else None

    out = {}
    time.sleep(2.5)
    rest = picture(ctl.path, rect)
    for _ in range(12):
        send(8.0)
        time.sleep(0.010)
    time.sleep(0.05)
    during = picture(ctl.path, rect)
    time.sleep(0.4)
    held = picture(ctl.path, rect)
    stop()
    time.sleep(2.5)
    rest_after = picture(ctl.path, rect)
    out["bar"] = {"while_moving": differ(rest, during, *strip), "fingers_resting_0.4s": differ(rest, held, *strip),
                  "rest_before_vs_after": differ(rest, rest_after, *strip)}
    # The top end.
    send(-1e6, "finger")
    time.sleep(0.4)
    stop("finger")
    time.sleep(1.5)
    top = pos()
    rest = picture(ctl.path, rect)
    for _ in range(15):
        send(-8.0)
        time.sleep(0.010)
    time.sleep(0.05)
    during = picture(ctl.path, rect)
    p_during = pos()
    stop()
    time.sleep(1.5)
    after = picture(ctl.path, rect)
    out["edge"] = {"top": top, "pushed_past_moved": None if top is None or p_during is None else round(p_during - top, 1),
                   "while_pushing": differ(rest, during, 0, strip[0]), "after": differ(rest, after, 0, strip[0])}
    # Back to the middle.
    send(10000.0 / FACTORS.get(name, 1.0), "finger")
    time.sleep(0.4)
    stop("finger")
    time.sleep(1.0)
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", default="build/toolkits/root")
    ap.add_argument("--compositor", default=os.path.join(COMPOSITOR_DIR, "target/release/rouge-compositor"))
    ap.add_argument("--only", default="gtk4,gtk3,qt-widgets,qt-quick,firefox,chromium")
    ap.add_argument("--cases", default="distance,lift,held,held-no-zeros,held-no-gap,held-gap-100,held-gap-300,held-stop-vertical,held-stops-apart,held-bare")
    ap.add_argument("--scale", type=int, default=1)
    ap.add_argument("--repeat", type=int, default=1)
    ap.add_argument("--out", default=None)
    ap.add_argument("--chromium-flag", action="append", default=[])
    ap.add_argument("--mapped", action="store_true", help="say which files that are no library each window's process has mapped")
    ap.add_argument("--firefox-pref", action="append", default=[])
    ap.add_argument("--env", action="append", default=[])
    ap.add_argument("--electron", default="build/toolkits/electron/electron", help="the electron program")
    ap.add_argument("--chromium-wrapper", default=None, help="start Chromium through this script (a distribution's launcher)")
    ap.add_argument("--chromium-local-state", default=None, help="the profile's Local State file's text (chrome://flags)")
    ap.add_argument("--fingers", action="store_true",
                    help="send each stroke as the touchpad's own, through the compositor's scrolling (one distance in every app), not its frames as given")
    ap.add_argument("--sandbox", action="store_true", help="start each window in a sandbox as Flatpak's (bwrap), the toolkit's files under another path")
    ap.add_argument("--keep", action="store_true")
    ap.add_argument("--settle", type=float, default=2.5, help="seconds a case is watched after its stop")
    ap.add_argument("--gpui", default="build/toolkits/gpui-list", help="the GPUI window (test/toolkits/gpui)")
    ap.add_argument("--gpui-zed", default="build/toolkits/gpui-zed-list", help="the same with Zed's GPUI")
    ap.add_argument("--correct", action="append", default=[],
                    help="toolkit=factor: what is sent to that toolkit is divided by it (a correction by toolkit)")
    args = ap.parse_args()
    root = os.path.abspath(args.root)
    work = tempfile.mkdtemp(prefix="toolkits-")
    comp, rt, ctl = start_compositor(args.compositor, work, args.scale)
    results = []
    try:
        for name in args.only.split(","):
            t_start = time.monotonic()
            proc, positions, title = start_window(name, args, root, rt, work, None)
            try:
                win = find_window(ctl, title)
                if not win:
                    print(json.dumps({"toolkit": name, "error": "no window", "log": open(os.path.join(work, f"{name}.log"), errors="replace").read()[-3000:]}), flush=True)
                    continue
                cx, cy = win["x"] + win["width"] / 2, win["y"] + win["height"] * 0.6
                for _ in range(100):
                    if positions.ready and positions.rows:
                        break
                    ctl.ask({"cmd": "test_motion", "x": cx, "y": cy})
                    time.sleep(0.2)
                motion = ctl.ask({"cmd": "test_motion", "x": cx, "y": cy})
                time.sleep(1.0)
                print(json.dumps({"toolkit": name, "version": positions.ready, "start_s": round(time.monotonic() - t_start, 2),
                                  "window": {k: win[k] for k in ("x", "y", "width", "height", "app_id")}, "motion": motion}), flush=True)
                global args_scale, args_fingers
                args_fingers = args.fingers
                if args.fingers:  # a point of a finger is a point sent
                    ctl.ask({"cmd": "set_scrolling", "gain": 1, "v_half": 0, "top": 1})
                corrections = dict(kv.split("=") for kv in args.correct)
                args_scale = 1.0 / float(corrections.get(name, 1.0))
                if name.startswith("gpui"):  # (told by its program, a moment after its window)
                    for _ in range(50):
                        win = find_window(ctl, title)
                        if win.get("toolkit") != "unknown":
                            break
                        time.sleep(0.1)
                maps = toolkit_of(proc.pid)
                print(json.dumps({"toolkit": name, "known_by_its_libraries": maps, "the_compositor_says": win.get("toolkit")}), flush=True)
                if args.mapped:
                    print(json.dumps({"toolkit": name, "mapped": mapped_files(proc.pid)}), flush=True)
                sign = 1
                for case in filter(None, args.cases.split(",")):
                    for rep in range(args.repeat):
                        if case.startswith("look-"):
                            r = look(ctl, positions, win, name, case[len("look-"):])
                            r.update({"toolkit": name, "case": case, "rep": rep})
                            results.append(r)
                            print(json.dumps(r), flush=True)
                            continue
                        ctl.ask({"cmd": "test_motion", "x": cx, "y": cy})  # (one may have left it elsewhere)
                        frames, stop_at = cases(sign)[case]
                        r = run_case(ctl, positions, frames, stop_at, args.settle)
                        r.update({"toolkit": name, "case": case, "sign": sign, "rep": rep})
                        results.append(r)
                        print(json.dumps({k: v for k, v in r.items() if k not in ("rows", "sent_rows")}), flush=True)
                        sign = -sign
            finally:
                stop_window(proc)
                for _ in range(50):  # (one in a sandbox goes a little later)
                    if not ctl.ask({"cmd": "windows"}).get("windows"):
                        break
                    time.sleep(0.1)
    finally:
        comp.terminate()
        try:
            comp.wait(10)
        except subprocess.TimeoutExpired:
            comp.kill()
        if args.out:
            with open(args.out, "w") as f:
                json.dump(results, f)
        if args.keep:
            print(f"kept: {work}", flush=True)
        else:
            shutil.rmtree(work, ignore_errors=True)


if __name__ == "__main__":
    main()
