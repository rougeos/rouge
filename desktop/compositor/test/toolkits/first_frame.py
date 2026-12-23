#!/usr/bin/env python3
"""What other toolkits' windows hold in the first frame they are shown in (T620;
docs/proposals/first-frame.md): real apps under our compositor's headless
backend, each frame it draws judged from its pixels.

The compositor's count of drawn frames is read over and over, and a picture is
taken at each new one. A picture is made on the compositor's own loop, so the
next frame waits for it: `missed` says how many frames went by without one
before the window's first.

Each start is one JSON line:

    first_ms    from the start (or the ask for a second window) to the first frame with the window
    flat        the share of the window in one color in that frame; `body_flat`, of
                the window without its top 100 points (title bar, toolbar)
    end_flat, end_body_flat   the same once the window has settled
    off         the share of the window that differs then from the settled one
    content_ms, content_frames   from the first frame to the first that looks as
                the settled one does (2% of the window or less differs, and stays so)
    flat_ms     how long the window was 98% one color from its first frame on (null:
                it still is when settled), which is how long a compositor that
                held back such a window would hold it, if the app went on drawing
    others      the pixels of that frame not in its one color, 12 points of edge left out;
    whole_ms    how long there were none (null: there still are none when settled)
    made_ms     from the start or the ask to when the compositor first had the window, shown or not
    marks       an Electron app's own steps, in ms from the start or the ask
    blank       the body is 98% one color and not what the window settles to

    dbus-run-session -- python3 first_frame.py --root build/toolkits/root \\
        --target target/release --electron build/toolkits/electron/electron [--repeat 3] [--only ...]
"""
import argparse
import ctypes
import http.server
import json
import os
import shutil
import subprocess
import sys
import tempfile
import threading
import time
import zlib

import toolkits

HERE = os.path.dirname(os.path.abspath(__file__))
TOP = 100
FLAT = 0.98
ALIKE = 0.02
CHANGED = 0.003
EDGE = 12
X_DISPLAY = ":77"
CHROMIUM_FLAGS = ["--no-sandbox", "--no-first-run", "--no-default-browser-check", "--disable-background-networking",
                  "--disable-component-update", "--password-store=basic", "--window-size=600,500"]
CASES = ["gtk4", "gtk3", "qt-widgets", "qt-quick", "text-editor", "text-editor-empty", "featherpad",
         "firefox", "firefox-blank-window", "chromium", "chromium-app",
         "electron", "electron-ready", "electron-late", "electron-ready-late",
         "electron-slow", "electron-ready-slow", "electron-sign", "electron-sign-late", "electron-sign-slow",
         "electron-copied-late", "electron-frameless-ready-slow", "electron-frameless-sign-late",
         "mpv", "mpv-black", "mpv-idle", "foot", "foot-empty", "x11-gtk3", "x11-electron", "x11-electron-ready"]

PAGE = """<!DOCTYPE html><html><head><meta charset="utf-8"><title>first-frame</title>
<style>body{margin:0;font:16px sans-serif} i{display:block;height:20px;width:50%;background:#e69933} i:nth-child(2n){background:#3366b2}</style>
</head><body><script>
const fill = () => { document.body.innerHTML = "<i></i>".repeat(60) + "<p>The quick brown fox jumps over the lazy dog</p>"; };
LATE ? setTimeout(fill, 300) : fill();
// The page's own sign: its content is there and two frames have been asked for since.
const drawn = new Promise(done => {
  const look = () => document.querySelector("p") ? requestAnimationFrame(() => requestAnimationFrame(done)) : requestAnimationFrame(look);
  look();
});
</script></body></html>"""

# Shown at once; or hidden (HIDDEN) until ready-to-show, until the page's own
# sign, or until a copy of the drawn page was taken after that sign. A line on stdin opens another. Each step is told with its time.
ELECTRON = """const { app, BrowserWindow } = require("electron");
const mark = name => console.log("mark", name, Date.now());
const open = () => {
  const hidden = process.env.HIDDEN;
  const win = new BrowserWindow({ width: 600, height: 500, show: !hidden, frame: !process.env.FRAMELESS });
  const show = () => { mark("show"); win.show(); };
  win.once("ready-to-show", () => { mark("ready-to-show"); if (hidden === "ready") show(); });
  win.webContents.once("did-finish-load", () => mark("did-finish-load"));
  win.loadURL(process.env.PAGE).then(() => win.webContents.executeJavaScript("drawn.then(() => 1)"))
    .then(() => { mark("page-drawn"); if (hidden === "copied") return win.webContents.capturePage(); if (hidden === "sign") show(); })
    .then(copy => { if (copy) { mark("copied"); show(); } });
};
app.whenReady().then(open);
process.stdin.on("data", open);
"""


class SlowPage(http.server.BaseHTTPRequestHandler):
    """The page, a second after it is asked for."""

    def log_message(self, *args):
        pass

    def do_GET(self):
        time.sleep(1)
        body = PAGE.replace("LATE", "false").encode()
        self.send_response(200)
        self.send_header("Content-Type", "text/html")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)


class Pixels:
    """Pictures decoded and compared (pixels.c)."""

    def __init__(self, work):
        so = os.path.join(work, "pixels.so")
        subprocess.run(["cc", "-O2", "-shared", "-fPIC", "-o", so, os.path.join(HERE, "pixels.c")], check=True)
        self.lib = ctypes.CDLL(so)
        self.lib.flat.restype = self.lib.differ.restype = ctypes.c_double

    def decode(self, png):
        pos, idat, w, h = 8, b"", 0, 0
        while pos < len(png):
            n, kind = int.from_bytes(png[pos:pos + 4], "big"), png[pos + 4:pos + 8]
            body = png[pos + 8:pos + 8 + n]
            if kind == b"IHDR":
                w, h = int.from_bytes(body[:4], "big"), int.from_bytes(body[4:8], "big")
            elif kind == b"IDAT":
                idat += body
            pos += 12 + n
        out = ctypes.create_string_buffer(w * h * 4)
        if self.lib.unfilter(zlib.decompress(idat), out, w, h):
            raise RuntimeError("a picture that could not be read")
        return w, h, out

    def flat(self, pic, rect, digits=4):
        color = ctypes.create_string_buffer(4)
        share = self.lib.flat(pic[2], pic[0], *rect, color)
        return round(share, digits), "#" + color.raw[:3].hex()

    def differ(self, a, b, rect):
        return round(self.lib.differ(a[2], b[2], a[0], *rect), 4)


def windows(ctl):
    return {w["id"]: w for w in ctl.ask({"cmd": "windows"})["windows"] if w["mapped"] and w.get("x") is not None}


def corners(w, size):
    """A window's rectangle on the output, as x0, y0, x1, y1."""
    x, y = round(w["x"]), round(w["y"])
    return max(x, 0), max(y, 0), min(x + round(w["width"]), size[0]), min(y + round(w["height"]), size[1])


def watch(ctl, before, settle, longest):
    """Every frame drawn until `settle` seconds after a new window is there:
    (frame's number, its ms, its picture, the new window or None); and when the
    compositor first had a new window at all, shown or not, in its ms."""
    seen, last, end = [], None, time.monotonic() + longest
    found, made = False, None
    while time.monotonic() < end:
        a = ctl.ask({"cmd": "frames"})
        f = a["frames"]
        if made is None and any(w["id"] not in before for w in ctl.ask({"cmd": "windows"})["windows"]):
            made = a["uptime_ms"]
        if f["drawn"] == last:
            time.sleep(0.001)
            continue
        last = f["drawn"]
        png = toolkits.picture(ctl.path, (0, 0, *toolkits.SIZE))
        new = next((w for i, w in windows(ctl).items() if i not in before), None)
        at = f["recent"][-1][0] if f["recent"] else 0
        seen.append((last, at, png, new))
        if new and not found:
            found, end = True, time.monotonic() + settle
    return seen, made


def judge(px, seen, bare, asked_ms):
    """The frames of one start, judged; None if no window came."""
    shown = [s for s in seen if s[3]]
    if not shown:
        return None
    size, kept = toolkits.SIZE, {}

    def decoded(png):
        if png not in kept:
            kept[png] = px.decode(png)
        return kept[png]

    end_pic, end_rect = decoded(shown[-1][2]), corners(shown[-1][3], size)
    bare = decoded(bare)
    # The first frame the window is in: its place no longer looks as before
    # (the list of windows may be one step ahead of the picture). A little is
    # enough: an editor's second window is white over a white one.
    at = next((i for i, s in enumerate(seen) if s[3] and px.differ(decoded(s[2]), bare, corners(s[3], size)) > CHANGED), None)
    if at is None:
        return None
    frames = seen[at:]

    def body(r):
        return r[0], min(r[1] + TOP, r[3] - 1), r[2], r[3]

    first, rect = decoded(frames[0][2]), corners(frames[0][3], size)
    flats = [px.flat(decoded(s[2]), corners(s[3], size))[0] for s in frames if s[3]]
    offs = [px.differ(decoded(s[2]), end_pic, end_rect) for s in frames]
    there = len(offs)
    while there and offs[there - 1] <= ALIKE:
        there -= 1
    whole, color = px.flat(first, rect)
    body_flat, body_color = px.flat(first, body(rect))
    held = next((i for i, v in enumerate(flats) if v < FLAT), None)

    def others(s):
        """The pixels not in the window's one color, its edges (rounded by our frame) left out."""
        x0, y0, x1, y1 = corners(s[3], size)
        inner = x0 + EDGE, y0 + EDGE, x1 - EDGE, y1 - EDGE
        return round((1 - px.flat(decoded(s[2]), inner, 7)[0]) * (inner[2] - inner[0]) * (inner[3] - inner[1]))

    left = [others(s) for s in frames if s[3]]
    whole_ends = next((i for i, v in enumerate(left) if v), None)
    ms = [s[1] for s in frames]
    return {
        "first_ms": round(ms[0] - asked_ms), "flat": whole, "color": color, "body_flat": body_flat, "body_color": body_color,
        "end_flat": px.flat(end_pic, end_rect)[0], "end_body_flat": px.flat(end_pic, body(end_rect))[0],
        "off": offs[0], "content_ms": round(ms[there] - ms[0]) if there < len(ms) else None,
        "content_frames": frames[there][0] - frames[0][0] if there < len(ms) else None,
        "flat_ms": None if held is None else round(ms[held] - ms[0]),
        "others": left[0], "whole_ms": None if whole_ends is None else round(ms[whole_ends] - ms[0]),
        "blank": body_flat >= FLAT and offs[0] > ALIKE,
        "missed": frames[0][0] - (seen[at - 1][0] if at else frames[0][0] - 1) - 1,
        "png": frames[0][2],
        "size": [rect[2] - rect[0], rect[3] - rect[1]], "end_size": [end_rect[2] - end_rect[0], end_rect[3] - end_rect[1]],
    }


def command(name, args, root, work, profile):
    """How a case is started: argv, its extra variables, and the command that
    asks for a second window (None: a line on stdin does)."""
    page, late = os.path.join(work, "page.html"), os.path.join(work, "late.html")
    text, empty = os.path.join(work, "text.txt"), os.path.join(work, "empty.txt")
    if name in ("gtk4", "gtk3", "qt-widgets", "qt-quick"):
        return [sys.executable, os.path.join(HERE, "first_frame_app.py"), name], {}, None
    if name == "x11-gtk3":
        return [sys.executable, os.path.join(HERE, "first_frame_app.py"), "gtk3"], {"GDK_BACKEND": "x11", "DISPLAY": X_DISPLAY}, None
    if name.startswith("text-editor"):
        argv = [os.path.join(root, "usr/bin/gnome-text-editor"), "--new-window", empty if name.endswith("empty") else text]
        return argv, {}, argv
    if name == "featherpad":
        argv = [os.path.join(root, "usr/bin/featherpad"), "--win", text]
        return argv, {}, argv
    if name.startswith("mpv"):
        video = {"mpv": "testsrc=size=640x360:rate=30", "mpv-black": "testsrc=size=640x360:rate=30,fade=in:0:30"}.get(name)
        return [os.path.join(root, "usr/bin/mpv"), "--no-config", "--ao=null", "--vo=gpu,wlshm", "--force-window=immediate",
                *([f"av://lavfi:{video}"] if video else ["--idle"])], {}, None
    if name.startswith("foot"):
        shell = ["cat"] if name.endswith("empty") else ["sh", "-c", "ls -l /usr; exec cat"]
        return [os.path.join(root, "usr/bin/foot"), "--config=/dev/null", *shell], {"LANG": "C.UTF-8", "LC_ALL": "C.UTF-8"}, None
    if name.startswith("firefox"):
        prefs = dict(toolkits.FIREFOX_PREFS, **({"browser.startup.blankWindow": True} if name != "firefox" else {}))
        with open(os.path.join(profile, "user.js"), "w") as f:
            f.writelines(f'user_pref("{k}", {toolkits.pref_value(v)});\n' for k, v in prefs.items())
        argv = [os.path.join(root, "usr/lib64/firefox/firefox"), "--profile", profile, "--new-window", "file://" + page]
        return argv, {}, argv
    if name.startswith("chromium"):
        argv = [os.path.join(root, "usr/lib64/chromium-browser/chromium-browser"), "--ozone-platform=wayland", *CHROMIUM_FLAGS,
                f"--user-data-dir={profile}"]
        argv += [f"--app=file://{page}"] if name.endswith("app") else ["--new-window", "file://" + page]
        return argv, {}, argv
    platform = "x11" if name.startswith("x11") else "wayland"
    env = {"PAGE": args.slow_url if name.endswith("slow") else "file://" + (late if name.endswith("late") else page)}
    if "frameless" in name:
        env["FRAMELESS"] = "1"
    for sign in ("ready", "sign", "copied"):
        if f"-{sign}" in name:
            env["HIDDEN"] = sign
    if platform == "x11":
        env["DISPLAY"] = X_DISPLAY
    return [args.electron, f"--ozone-platform={platform}", "--no-sandbox", f"--user-data-dir={profile}", os.path.join(work, "app")], env, None


def start_x11(root, env, log, longest=20):
    """Xwayland through xwayland-satellite, a Wayland client of the compositor;
    None when it does not come up."""
    path = os.path.join(root, "usr/bin/xwayland-satellite")
    if not os.path.exists(path):
        return None
    p = subprocess.Popen([path, X_DISPLAY], env=env, stdout=log, stderr=subprocess.STDOUT, start_new_session=True)
    end = time.monotonic() + longest
    while time.monotonic() < end and p.poll() is None:
        log.flush()
        if "Connected to Xwayland" in open(log.name, errors="replace").read():
            return p
        time.sleep(0.05)
    toolkits.stop_window(p)
    return None


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", default="build/toolkits/root")
    ap.add_argument("--target", default="target/release", help="where the compositor was built")
    ap.add_argument("--electron", default="build/toolkits/electron/electron")
    ap.add_argument("--only", default=",".join(CASES))
    ap.add_argument("--repeat", type=int, default=3)
    ap.add_argument("--settle", type=float, default=3.0, help="how long a window is watched after it came")
    ap.add_argument("--x11-path", default="", help="a folder put first in PATH for Xwayland's start")
    ap.add_argument("--keep", help="a folder for each start's first and settled picture")
    args = ap.parse_args()
    root, args.electron = os.path.abspath(args.root), os.path.abspath(args.electron)
    binary = os.path.join(os.path.abspath(args.target), "rouge-compositor")
    work = tempfile.mkdtemp(prefix="first-frame-")
    px = Pixels(work)
    os.mkdir(os.path.join(work, "app"))
    texts = {"page.html": PAGE.replace("LATE", "false"), "late.html": PAGE.replace("LATE", "true"), "empty.txt": "",
             "text.txt": "The quick brown fox jumps over the lazy dog\n" * 60,
             "app/main.js": ELECTRON, "app/package.json": '{"name":"first-frame","version":"1.0.0","main":"main.js"}'}
    for name, text in texts.items():
        with open(os.path.join(work, name), "w") as f:
            f.write(text)
    slow = http.server.ThreadingHTTPServer(("127.0.0.1", 0), SlowPage)
    threading.Thread(target=slow.serve_forever, daemon=True).start()
    args.slow_url = f"http://127.0.0.1:{slow.server_address[1]}/"
    comp, rt, ctl = toolkits.start_compositor(binary, work, 1)
    satellite, bad = None, 0
    try:
        # The pointer out of the pictures' way.
        ctl.ask({"cmd": "test_motion", "x": toolkits.SIZE[0] - 1, "y": toolkits.SIZE[1] - 1})
        base = toolkits.client_env(root, rt, [])
        base["PATH"] = os.path.join(root, "usr/bin") + ":" + base["PATH"]
        for run in range(args.repeat):
            for name in args.only.split(","):
                if name.startswith("x11") and not satellite:
                    log = open(os.path.join(work, "satellite.log"), "w")
                    env = dict(base, PATH=(args.x11_path + ":" if args.x11_path else "") + base["PATH"], RUST_LOG="info")
                    satellite = start_x11(root, env, log)
                    if not satellite:
                        print(json.dumps({"app": name, "error": "Xwayland did not start", "log": open(log.name, errors="replace").read()[-1500:]}), flush=True)
                        bad += 1
                        continue
                profile = os.path.join(work, f"{name}-{run}")
                os.makedirs(profile)
                argv, extra, again = command(name, args, root, work, profile)
                # A home of its own, so that no app finds what an earlier start left.
                env = dict(base, HOME=profile, **extra)
                log = open(os.path.join(work, f"{name}-{run}.log"), "w")
                procs = []
                for which in ("start",) if name.startswith(("mpv", "foot")) else ("start", "second"):
                    before, bare = set(windows(ctl)), toolkits.picture(ctl.path, (0, 0, *toolkits.SIZE))
                    asked, epoch, said = ctl.ask({"cmd": "frames"})["uptime_ms"], time.time() * 1000, os.path.getsize(log.name)
                    if which == "start" or again:
                        procs.append(subprocess.Popen(argv if which == "start" else again, env=env, stdin=subprocess.PIPE, stdout=log,
                                                      stderr=subprocess.STDOUT, start_new_session=True, cwd=work))
                    else:
                        procs[0].stdin.write(b"\n")
                        procs[0].stdin.flush()
                    seen, made = watch(ctl, before, args.settle, 40)
                    r = judge(px, seen, bare, asked)
                    if not r:
                        bad += 1
                        r = {"error": "no window", "log": open(log.name, errors="replace").read()[-1200:]}
                    marks = [m.split() for m in open(log.name, errors="replace").read()[said:].splitlines() if m.startswith("mark ")]
                    r["made_ms"] = made and round(made - asked)
                    if marks:
                        r["marks"] = {m[1]: round(int(m[2]) - epoch) for m in marks}
                    first = r.pop("png", None)
                    if first and args.keep and run == 0:
                        os.makedirs(args.keep, exist_ok=True)
                        for part, png in (("first", first), ("settled", seen[-1][2])):
                            with open(os.path.join(args.keep, f"{name}-{which}-{part}.png"), "wb") as f:
                                f.write(png)
                    print(json.dumps({"app": name, "which": which, "run": run, **r}), flush=True)
                    if "error" in r:
                        break
                for p in reversed(procs):
                    toolkits.stop_window(p)
                end = time.monotonic() + 10
                while time.monotonic() < end and windows(ctl):
                    time.sleep(0.05)
                shutil.rmtree(profile, ignore_errors=True)
    finally:
        if satellite:
            toolkits.stop_window(satellite)
        comp.terminate()
        try:
            comp.wait(10)
        except subprocess.TimeoutExpired:
            comp.kill()
        shutil.rmtree(work, ignore_errors=True)
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
