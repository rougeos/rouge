#!/usr/bin/env python3
"""The compositor's check without a screen (task T236).

For each renderer (pixman, then OpenGL ES, on llvmpipe where there is no
GPU), start the headless backend in a runtime folder of its own and, through
the control socket only:

  1. an idle compositor draws no frame (its first frame, then nothing for 1 s);
  2. a small client's window is listed (title, app id, geometry) and focused;
  3. the picture holds the window's pixels where the window is listed, and
     the background around it;
  4. with the window open and idle, no frame is drawn for 1 s;
  5. the client gone, its window is no longer listed;
  6. a control client that asks for pictures and reads nothing does not stop
     the desktop: another control client gets `frames` answered promptly, an
     animated window keeps getting its frame callbacks, and the stalled
     client is dropped;
  7. SIGTERM: the compositor exits 0 and removes its sockets.

Usage (from desktop/compositor, after `cargo build --profile checked --bins --examples`):

    python3 -I test/headless-check.py [--renderer pixman|gles|all] [--target DIR]

Exits 0 when every step passes; prints PASS or FAIL lines as it goes.
"""
import argparse
import contextlib
import gc
import io
import itertools
import select
import json
import math
import os
import re
import resource
import shutil
import signal
import socket
import struct
import subprocess
import sys
import tempfile
import time
import zlib

BG = (41, 46, 59)  # render.rs BG, [0.16, 0.18, 0.23] in 8 bits
WIN = (0x33, 0xAA, 0x55)
SIZE = (800, 600)
WIN_SIZE = (300, 200)
# The frame time's bound (p95) with six framed windows at 800x600, drawn in
# full (window_frames()). Measured on the 10-core build machine: pixman 0.5 ms
# without frames, 1.1 ms with; GLES on llvmpipe 2.2 and 5.5 ms. A hosted
# runner has 4 cores: pixman's bound is four times its measure, GLES's is
# a frame at 60 Hz (llvmpipe spreads over every core).
FRAME_P95_BOUND_MS = {"pixman": 5.0, "gles": 16.7}

failures = []
SLEPT = {"fixed": 0.0, "poll": 0.0}  # per step, for its time (main)
DECODED = {"n": 0, "s": 0.0}
LAST_PNG = [None, None]  # png_rgba's last picture and its decoding


def check(ok, what):
    print(("PASS " if ok else "FAIL ") + what, flush=True)
    if not ok:
        failures.append(what)
    return ok


def watch_unseen():
    """A traceback that Python prints without raising, from a finalizer
    (`sys.unraisablehook`) or from a thread (`threading.excepthook`), is
    printed whole and counted as a failure of the step that is running
    (T578): it would otherwise go by with every check passing. A step that
    raises stops the check already."""
    import threading
    import traceback

    def seen(kind, exc_type, exc_value, exc_tb, where):
        text = "".join(traceback.format_exception(exc_type, exc_value, exc_tb))
        print(f"{kind}{where}:\n{text}", end="", flush=True)
        last = (text.strip().splitlines() or ["?"])[-1]
        check(False, f"a traceback the check did not raise ({kind}{where}): {last[:200]} (T578)")

    sys.unraisablehook = lambda u: seen("in a finalizer", u.exc_type, u.exc_value, u.exc_traceback,
                                        f", {u.err_msg or ''} {u.object!r}"[:200] if u.object is not None else "")
    threading.excepthook = lambda e: seen("in a thread", e.exc_type, e.exc_value, e.exc_traceback,
                                          f" {e.thread.name}" if e.thread else "")


def recv_exact(s, n):
    buf = b""
    while len(buf) < n:
        chunk = s.recv(min(1 << 20, n - len(buf)))
        if not chunk:
            raise EOFError("control socket closed")
        buf += chunk
    return buf


def ask(path, req, timeout=10):
    """One request; a picture's PNG comes back as the answer's "png" key."""
    with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as s:
        s.settimeout(timeout)
        s.connect(path)
        s.sendall((json.dumps(req) + "\n").encode())
        buf = b""
        while not buf.endswith(b"\n"):
            chunk = s.recv(1)
            if not chunk:
                break
            buf += chunk
        answer = json.loads(buf)
        if answer.get("ok") and "bytes" in answer:
            answer["png"] = recv_exact(s, answer["bytes"])
    return answer


def png_rgba(data):
    """Decode the compositor's own PNGs: 8-bit RGBA, not interlaced."""
    t0 = time.monotonic()
    assert data[:8] == b"\x89PNG\r\n\x1a\n"
    pos, idat, w, h = 8, b"", 0, 0
    while pos < len(data):
        n, kind = struct.unpack(">I4s", data[pos:pos + 8])
        body = data[pos + 8:pos + 8 + n]
        if kind == b"IHDR":
            w, h, depth, color = struct.unpack(">IIBB", body[:10])
            assert (depth, color) == (8, 6), "RGBA8 expected"
        elif kind == b"IDAT":
            idat += body
        pos += 12 + n
    if data == LAST_PNG[0]:  # the same picture again (a wait for a still screen)
        w, h, rows = LAST_PNG[1]
        return w, h, list(rows)
    raw = zlib.decompress(idat)
    stride, bpp = w * 4, 4
    assert len(raw) >= h * (1 + stride), "short image data"
    # Each row's filter undone a channel (every 4th byte) at a time, with the
    # loops in C where the filter allows it (None, Sub, Up). The same bytes
    # as undoing it a byte at a time (T365: that took most of the check's time).
    from itertools import accumulate
    from operator import add
    low = (255).__and__
    rows, prev, i = [], bytes(stride), 0
    for _ in range(h):
        f, line = raw[i], raw[i + 1:i + 1 + stride]
        i += 1 + stride
        if f == 2:
            line = bytes(map(low, map(add, line, prev)))
        elif f in (1, 3, 4):
            out = bytearray(stride)
            for ch in range(bpp):
                got, a, c = [], 0, 0
                if f == 1:
                    got = map(low, accumulate(line[ch::bpp]))
                elif f == 3:
                    for v, b in zip(line[ch::bpp], prev[ch::bpp]):
                        a = (v + ((a + b) >> 1)) & 255
                        got.append(a)
                else:
                    for v, b in zip(line[ch::bpp], prev[ch::bpp]):
                        pa, pb = b - c, a - c  # p - a and p - b, p = a + b - c
                        pc = abs(pa + pb)
                        pa, pb = abs(pa), abs(pb)
                        a = (v + (a if pa <= pb and pa <= pc else b if pb <= pc else c)) & 255
                        c = b
                        got.append(a)
                out[ch::bpp] = bytes(got)
            line = bytes(out)
        rows.append(line)
        prev = line
    LAST_PNG[:] = [data, (w, h, rows)]
    rows = list(rows)
    DECODED["n"] += 1
    DECODED["s"] += time.monotonic() - t0
    return w, h, rows


def pixel(rows, x, y):
    r = rows[y]
    return tuple(r[x * 4:x * 4 + 3])


def close(a, b, tol=2):
    return all(abs(p - q) <= tol for p, q in zip(a, b))


def wait_for(pred, timeout=10.0, step=0.05):
    end = time.monotonic() + timeout
    while time.monotonic() < end:
        v = pred()
        if v:
            return v
        time.sleep(step)
    return None


def frames(ctl):
    return ask(ctl, {"cmd": "frames"})["frames"]["drawn"]


def told_scale(pr, want, timeout=5, ask="scale-told"):
    """The scale a client was told, once it is `want`, or the last one it
    knew: on a busy machine the news of a change takes longer than one
    look. `scale-heard` asks the compositor nothing, so it can answer while
    the compositor's loop is held."""
    last = [None]

    def there():
        last[0] = pr(ask)
        return last[0].startswith(want)
    wait_for(there, timeout, 0)
    return last[0]


def run(renderer, target, work):
    print(f"--- renderer {renderer}", flush=True)
    rt = os.path.join(work, renderer)
    os.mkdir(rt, 0o700)
    env = dict(os.environ, XDG_RUNTIME_DIR=rt)
    env.pop("WAYLAND_DISPLAY", None)
    env.pop("NOTIFY_SOCKET", None)
    log = open(os.path.join(rt, "compositor.log"), "w")
    comp = subprocess.Popen(
        [os.path.join(target, "rouge-compositor"), "--headless", "--size", f"{SIZE[0]}x{SIZE[1]}",
         "--renderer", renderer, "--socket", "wayland-check", "--control", "--wallpaper", "none"],
        env=env, stdout=log, stderr=subprocess.STDOUT)
    ctl = os.path.join(rt, "wayland-check.control")
    client = None
    try:
        if not check(wait_for(lambda: os.path.exists(ctl)) is not None, f"{renderer}: compositor ready"):
            return
        info = ask(ctl, {"cmd": "info"})
        print("    " + info["backend"], flush=True)
        check(not info["dmabuf"], f"{renderer}: no linux-dmabuf offered without a GPU")

        # 1. Idle: the first frame, then nothing.
        wait_for(lambda: frames(ctl) >= 1, 5)
        n0 = frames(ctl)
        time.sleep(1.0)
        n1 = frames(ctl)
        check(n0 == 1 and n1 == n0, f"{renderer}: idle compositor drew its first frame and then none ({n0} -> {n1})")

        # 2. A window.
        cenv = dict(env, WAYLAND_DISPLAY="wayland-check", PROBE_CONTROL=ctl)
        client = subprocess.Popen(
            [os.path.join(target, "examples", "test-client"), str(WIN_SIZE[0]), str(WIN_SIZE[1]),
             "%02x%02x%02x" % WIN, "check window"],
            env=cenv, stdout=subprocess.DEVNULL)

        def mapped():
            ws = ask(ctl, {"cmd": "windows"})["windows"]
            return ws if ws and ws[0]["mapped"] else None

        ws = wait_for(mapped)
        if not check(ws is not None and len(ws) == 1, f"{renderer}: one window listed"):
            return
        w = ws[0]
        print("    " + json.dumps(w), flush=True)
        check(w["title"] == "check window" and w["app_id"] == "org.rouge.CompositorTest",
              f"{renderer}: title and app id")
        check((w["width"], w["height"]) == WIN_SIZE, f"{renderer}: geometry {w['width']}x{w['height']}")
        check(w["focused"], f"{renderer}: the new window has the keyboard")

        # 3. The picture.
        time.sleep(0.1)  # let the frame with the window be drawn
        r = ask(ctl, {"cmd": "picture"})
        if not check(r.get("ok") and len(r.get("png", b"")) == r.get("bytes"), f"{renderer}: picture returned"):
            return
        width, height, rows = png_rgba(r["png"])
        check((width, height) == SIZE, f"{renderer}: picture is {width}x{height}")
        x, y = w["x"], w["y"]
        # Not the output's centre: the pointer starts there and is drawn.
        inside = [(x + 2, y + 2), (x + w["width"] // 4, y + w["height"] // 4), (x + w["width"] - 3, y + w["height"] - 3)]
        outside = [(2, 2), (x - 3, y + 10), (x + w["width"] + 2, y + 10), (SIZE[0] - 3, SIZE[1] - 3)]
        got_in = [pixel(rows, *p) for p in inside]
        got_out = [pixel(rows, *p) for p in outside]
        check(all(close(c, WIN) for c in got_in), f"{renderer}: window pixels where it is listed {got_in}")
        check(all(close(c, BG) for c in got_out), f"{renderer}: background around it {got_out}")

        # 4. Idle with a window open.
        n0 = frames(ctl)
        time.sleep(1.0)
        n1 = frames(ctl)
        check(n1 == n0, f"{renderer}: idle with a window, no frame drawn ({n0} -> {n1})")

        # 5. The client leaves.
        client.terminate()
        client.wait(5)
        client = None
        gone = wait_for(lambda: ask(ctl, {"cmd": "windows"})["windows"] == [] or None)
        check(gone is not None, f"{renderer}: window gone with its client")

        # 6. A control client that reads nothing.
        stalled_reader(renderer, ctl, target, cenv)

        f = ask(ctl, {"cmd": "frames"})["frames"]
        print("    frames: " + json.dumps({k: f[k] for k in ("drawn", "empty", "ready_ms", "first_frame_ms", "first_window_frame_ms")}), flush=True)
    finally:
        if client:
            client.kill()
        # 7. Leaving.
        comp.send_signal(signal.SIGTERM)
        try:
            rc = comp.wait(10)
        except subprocess.TimeoutExpired:
            comp.kill()
            rc = "killed"
        check(rc == 0, f"{renderer}: SIGTERM, exit status {rc}")
        left = sorted(os.listdir(rt))
        check(not any(n.startswith("wayland-check") for n in left), f"{renderer}: sockets removed (left: {left})")
        log.close()
        print("    log: " + open(os.path.join(rt, "compositor.log")).read().strip().replace("\n", "\n    "), flush=True)


def stalled_reader(renderer, ctl, target, cenv):
    anim = subprocess.Popen(
        [os.path.join(target, "examples", "test-client"), "64", "64", "ff0000", "animated", "animate"],
        env=cenv, stdout=subprocess.PIPE, text=True)
    lines = []
    import threading
    threading.Thread(target=lambda: [lines.append(l) for l in anim.stdout], daemon=True).start()
    hog = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    try:
        wait_for(lambda: len(lines) > 5, 5)
        hog.connect(ctl)
        # Ask for pictures and read nothing: far more than a socket buffer
        # holds (the next is answered only once the last has been sent).
        hog.sendall(b'{"cmd":"picture"}\n' * 2000)
        start = len(lines)
        slow = 0.0
        for _ in range(10):
            t = time.monotonic()
            ok = ask(ctl, {"cmd": "frames"}, timeout=2).get("ok")
            slow = max(slow, time.monotonic() - t)
            if not ok:
                break
            time.sleep(0.1)
        got = len(lines) - start
        check(slow < 0.5, f"{renderer}: with a stalled reader, frames answered within {slow * 1000:.0f} ms")
        r = ask(ctl, {"cmd": "picture"}, timeout=2)
        check(not r.get("ok") and "busy" in r.get("error", ""), f"{renderer}: a second picture while one is being sent is refused: {r.get('error')} (security 5)")
        check(got >= 20, f"{renderer}: with a stalled reader, the animated window got {got} frame callbacks in about 1 s")

        # The stalled client is dropped once its answer is not all read
        # within 5 s; then its socket ends after what was in flight.
        time.sleep(5.0)
        hog.settimeout(3)
        try:
            while hog.recv(1 << 20):
                pass
            ended = True
        except socket.timeout:
            ended = False
        except OSError:
            ended = True
        check(ended, f"{renderer}: the stalled control client is dropped")
    finally:
        hog.close()
        anim.terminate()
        anim.wait(5)


class Probe:
    """examples/probe-client: one command a line, one answer a line."""

    def __init__(self, target, cenv):
        self.p = subprocess.Popen([os.path.join(target, "examples", "probe-client")], env=cenv,
                                  stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, bufsize=1)

    def __call__(self, line, timeout=10):
        try:
            self.p.stdin.write(line + "\n")
            self.p.stdin.flush()
        except (OSError, ValueError):  # gone, or closed already
            return "(probe gone)"
        r, _, _ = select.select([self.p.stdout], [], [], timeout)
        return self.p.stdout.readline().strip() if r else "(no answer)"

    def close(self):
        """Asks the client to quit, then closes both pipes before it ends,
        whatever state they are in (T578): a line left in the input pipe's
        buffer by a write to a client that had already gone was flushed
        again when Python finalized the file, and printed a broken pipe's
        traceback that no check counted. A second close (a step's own,
        then its run's) only waits."""
        if not self.p.stdin.closed:
            try:
                self.p.stdin.write("quit\n")
                self.p.stdin.flush()
            except OSError:
                pass
        for f in (self.p.stdin, self.p.stdout):
            try:
                f.close()
            except OSError:
                pass  # closed all the same: its buffer is dropped
        try:
            self.p.wait(5)
        except subprocess.TimeoutExpired:
            self.p.kill()
            self.p.wait()


def start(renderer, target, rt, name, extra_env=None, extra_args=(), preexec_fn=None, plain=True):
    """A compositor for a step; `plain`: with no wallpaper, so that what is
    behind windows is one color (BG) that a step can compare with."""
    env = dict(os.environ, XDG_RUNTIME_DIR=rt, **(extra_env or {}))
    env.pop("WAYLAND_DISPLAY", None)
    env.pop("NOTIFY_SOCKET", None)
    log = open(os.path.join(rt, name + ".log"), "w")
    comp = subprocess.Popen(
        [os.path.join(target, "rouge-compositor"), "--headless", "--size", f"{SIZE[0]}x{SIZE[1]}",
         "--renderer", renderer, "--socket", name, "--control", *(extra_args or ("--no-shell-folders",)),
         *(("--wallpaper", "none") if plain else ())],
        env=env, stdout=log, stderr=subprocess.STDOUT, preexec_fn=preexec_fn)
    ctl = os.path.join(rt, name + ".control")
    wait_for(lambda: os.path.exists(ctl))
    # PROBE_CONTROL: a probe's window opens as one the person asked for.
    return comp, ctl, dict(env, WAYLAND_DISPLAY=name, PROBE_CONTROL=ctl), log


def stop(comp, log):
    comp.send_signal(signal.SIGTERM)
    try:
        comp.wait(10)
    except subprocess.TimeoutExpired:
        comp.kill()
    log.close()


def window(ctl, app_id="org.rouge.CompositorProbe", nth=0):
    ws = [w for w in ask(ctl, {"cmd": "windows"})["windows"] if w["app_id"] == app_id]
    return ws[nth] if len(ws) > nth else None


def protocol(renderer, target, work):
    """The review's protocol findings (T239), each a check."""
    rt = os.path.join(work, renderer + "-protocol")
    os.mkdir(rt, 0o700)
    comp, ctl, cenv, log = start(renderer, target, rt, "wayland-proto")
    probes = []
    try:
        # 2. The first frame comes without any event to wake the loop (within
        # the second it had as a fixed sleep).
        wait_for(lambda: ask(ctl, {"cmd": "frames"})["frames"]["first_frame_ms"] is not None, 1.0)
        f = ask(ctl, {"cmd": "frames"})["frames"]
        late = (f["first_frame_ms"] or 1e9) - (f["ready_ms"] or 0)
        check(f["first_frame_ms"] is not None and late < 200,
              f"{renderer}: first frame drawn with no client, {late:.0f} ms after ready (finding 2)")

        # 13. Two requests in one write: two answers.
        with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as s:
            s.settimeout(2)
            s.connect(ctl)
            s.sendall(b'{"cmd":"info"}\n{"cmd":"frames"}\n')
            buf = b""
            try:
                while buf.count(b"\n") < 2:
                    c = s.recv(1 << 16)
                    if not c:
                        break
                    buf += c
            except socket.timeout:
                pass
            check(buf.count(b"\n") == 2, f"{renderer}: two batched control requests, {buf.count(b'\n')} answers (finding 13)")

        # 14. A request, then the client's writing half closed: still answered.
        with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as s:
            s.settimeout(2)
            s.connect(ctl)
            s.sendall(b'{"cmd":"frames"}\n')
            s.shutdown(socket.SHUT_WR)
            try:
                buf = s.recv(1 << 16)
            except socket.timeout:
                buf = b""
            check(buf.endswith(b"\n"), f"{renderer}: answered after the client closed its writing half (finding 14)")

        # Security 5: at most four control connections at once.
        held = []
        for _ in range(4):
            c = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
            c.connect(ctl)
            held.append(c)
        time.sleep(0.2)
        fifth = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        fifth.settimeout(2)
        fifth.connect(ctl)
        try:
            fifth.sendall(b'{"cmd":"frames"}\n')
            got = fifth.recv(1 << 16)
        except OSError:
            got = b""
        check(got == b"", f"{renderer}: a fifth control connection is closed (security 5)")
        for c in held + [fifth]:
            c.close()
        time.sleep(0.2)
        check(ask(ctl, {"cmd": "frames"}, timeout=2).get("ok"), f"{renderer}: connections closed, the socket answers again (security 5)")

        # 11. A window mapped under the pointer gets the pointer without a motion.
        a = Probe(target, cenv)
        probes.append(a)
        check(a("toplevel 300 200 3355aa feedback") == "ok", f"{renderer}: probe window mapped")
        # 6. Presentation feedback for the window's first frame.
        r = a("feedback 1000")
        check(r == "presented 1 discarded 0", f"{renderer}: feedback for the first frame: {r} (finding 6)")
        r = a("pointer")
        check(r.startswith("enter 1"), f"{renderer}: the pointer enters a window mapped under it: {r} (finding 11)")

        # 8. set_maximized twice, and the decoration mode twice: each answered by a configure.
        r1, r2 = a("maximize"), a("maximize")
        check(r1 != "configures 0" and r2 != "configures 0", f"{renderer}: set_maximized twice: {r1}; {r2} (finding 8)")
        d1, d2 = a("decoration"), a("decoration")
        check(not d1.startswith("configures 0") and not d2.startswith("configures 0") and not d1.endswith(" 0") and not d2.endswith(" 0"),
              f"{renderer}: decoration set_mode twice: {d1}; {d2} (finding 8)")

        # 5. Unmapped by a null buffer, then mapped again. (The unmap resets
        # the window's title and app id: it is followed by its id.)
        wid = window(ctl)["id"]
        by_id = lambda: next((x for x in ask(ctl, {"cmd": "windows"})["windows"] if x["id"] == wid), None)
        a("unmap")
        w = wait_for(lambda: (lambda x: x if x and not x["mapped"] and not x["focused"] else None)(by_id()), 2)
        check(w is not None, f"{renderer}: a null buffer unmaps the window and takes its focus: {by_id()} (finding 5)")
        r = a("remap", 3)
        w = wait_for(lambda: (lambda x: x if x and x["mapped"] else None)(by_id()), 2)
        check(r == "ok" and w is not None and w["x"] is not None, f"{renderer}: mapped again: {r}, {by_id()} (finding 5)")
        r = a("frame 1000")
        check(r == "done 1", f"{renderer}: frame callbacks after the remap: {r} (finding 5)")

        try:
            # 7. A popup destroyed on an idle desktop leaves no pixels behind.
            d = Probe(target, cenv)
            probes.append(d)
            d("toplevel 120 120 3355aa")
            r = d("popup 40 40 ff0000")
            w = [x for x in ask(ctl, {"cmd": "windows"})["windows"] if x["focused"]][0]
            time.sleep(0.2)
            px = (w["x"] + 10, w["y"] + 10)
            _, _, rows = png_rgba(ask(ctl, {"cmd": "picture"})["png"])
            check(close(pixel(rows, *px), (255, 0, 0)), f"{renderer}: the popup is drawn at {px}: {pixel(rows, *px)}")
            d("popup-destroy")
            time.sleep(0.3)
            _, _, rows = png_rgba(ask(ctl, {"cmd": "picture"})["png"])
            check(not close(pixel(rows, *px), (255, 0, 0)), f"{renderer}: the destroyed popup is gone: {pixel(rows, *px)} (finding 7)")
        except Exception as e:
            check(False, f"{renderer}: finding 7 raised {e!r}")

        try:
            # 9. A second window opened maximized fills the output, no cascade.
            b = Probe(target, cenv)
            probes.append(b)
            b("toplevel 200 100 aa5533")
            c = Probe(target, cenv)
            probes.append(c)
            c("toplevel 100 100 55aa33 maximized")
            ws = [w for w in ask(ctl, {"cmd": "windows"})["windows"] if w["app_id"] == "org.rouge.CompositorProbe"]
            m = [w for w in ws if (w["width"], w["height"]) == SIZE]
            check(len(m) == 1 and (m[0]["x"], m[0]["y"]) == (0, 0), f"{renderer}: a window opened maximized is at 0,0 and fills the output: {ws} (finding 9)")
        except Exception as e:
            check(False, f"{renderer}: finding 9 raised {e!r}")

    finally:
        for p in probes:
            p.close()
        stop(comp, log)
        print("    log: " + open(os.path.join(rt, "wayland-proto.log")).read().strip().replace("\n", "\n    "), flush=True)


def popup_grabs(renderer, target, work):
    """Security review 1: a client without the focus cannot take a popup grab."""
    rt = os.path.join(work, renderer + "-grabs")
    os.mkdir(rt, 0o700)
    comp, ctl, cenv, log = start(renderer, target, rt, "wayland-grabs", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"})
    probes = []
    try:
        b = Probe(target, cenv)
        probes.append(b)
        b("toplevel 500 60 aa5533")  # wider than A and lower: neither covers the other
        a = Probe(target, cenv)
        probes.append(a)
        a("toplevel 300 200 3355aa")
        focused = lambda: [w["id"] for w in ask(ctl, {"cmd": "windows"})["windows"] if w["focused"]]
        before = focused()
        r = b("popup 40 40 ff0000 grab 0")
        check(r == "ok done 1", f"{renderer}: a popup grab by a client without the focus is refused with popup_done: {r} (security 1)")
        check(focused() == before and before, f"{renderer}: the focused window keeps the keyboard: {before} -> {focused()} (security 1)")
        u = Probe(target, cenv)
        probes.append(u)
        u("toplevel 100 100 5533aa nobuffer")
        r = u("popup 40 40 ff0000 grab 1")
        check(r == "ok done 1", f"{renderer}: a popup grab on an unmapped window is refused: {r} (security 1)")
        check(focused() == before, f"{renderer}: the focused window still keeps the keyboard: {focused()} (security 1)")

        # A genuine but old serial: B is clicked, then the user moves on to
        # A (a click and a key); B's serial no longer gives it a grab.
        u.close()
        probes.remove(u)
        wins = {w["id"]: w for w in ask(ctl, {"cmd": "windows"})["windows"] if w["mapped"]}
        wb, wa = sorted(wins.values(), key=lambda w: w["id"])[:2]
        inside = lambda w, x, y: w["x"] <= x < w["x"] + w["width"] and w["y"] <= y < w["y"] + w["height"]
        # A point of each that the other does not cover (whichever is on top).
        free = lambda w, o: next((x, y) for y in range(w["y"] + 2, w["y"] + w["height"], 4)
                                 for x in range(w["x"] + 2, w["x"] + w["width"], 4) if not inside(o, x, y))
        pb, pa = free(wb, wa), free(wa, wb)
        ask(ctl, {"cmd": "test_click", "x": pb[0], "y": pb[1]})
        sb = b("serial")
        check(focused() == [wb["id"]] and sb != "serial 0", f"{renderer}: a click gives B the focus and a serial: {focused()}, {sb} (security 1)")
        ask(ctl, {"cmd": "test_click", "x": pa[0], "y": pa[1]})
        ask(ctl, {"cmd": "test_key", "code": 30})
        check(focused() == [wa["id"]], f"{renderer}: a click gives A the focus back: {focused()} (security 1)")
        b("popup-destroy")
        r = b(f"popup 40 40 ff0000 grab {sb.split()[1]}")
        check(r == "ok done 1", f"{renderer}: B's genuine serial from before A was used is refused: {r} (security 1)")
        check(focused() == [wa["id"]], f"{renderer}: A keeps the keyboard: {focused()} (security 1)")
        # The ordinary case: a client clicked just now opens its menu.
        ask(ctl, {"cmd": "test_click", "x": pa[0], "y": pa[1]})
        a("popup-destroy")
        r = a("popup 40 40 ff0000 grab last")
        check(r == "ok done 0", f"{renderer}: a menu opened with the serial of the click just made keeps its grab: {r} (security 1)")

        # The keyboard held by something that is no menu, as an emoji picker
        # will: A keeps its focus, and that opens no menu for it (T890).
        a("popup-destroy")
        held = ask(ctl, {"cmd": "test_keys_held", "on": True})
        none, last = a("popup 40 40 ff0000 grab 0"), (a("popup-destroy"), a("popup 40 40 ff0000 grab last"))[1]
        check(held["ok"] and (none, last) == ("ok done 1", "ok done 1") and focused() == [wa["id"]],
              f"{renderer}: with the keyboard held by something else, the client that has its focus gets no menu: with no serial {none}, with its click's {last}, {held} (T890)")
        a("popup-destroy")
        ask(ctl, {"cmd": "test_keys_held", "on": False})
        ask(ctl, {"cmd": "test_click", "x": pa[0], "y": pa[1]})
        r = a("popup 40 40 ff0000 grab last")
        check(r == "ok done 0", f"{renderer}: and once it is let go, it does: {r} (T890)")
    finally:
        for p in probes:
            p.close()
        stop(comp, log)


def popup_parents(renderer, target, work):
    """A popup's parents are walked by the compositor, at most 32 of them, and none may repeat:
    what a client asks for, each on a compositor of its own, whether that client is ended, and
    that the compositor answers after."""
    asked = (("32", False), ("33", True), ("own", True), ("round", True), ("again", True), ("twice", True), ("no-role", True))
    for how, refused in asked:
        rt = os.path.join(work, f"{renderer}-popup-parents-{how}")
        os.mkdir(rt, 0o700)
        comp, ctl, cenv, log = start(renderer, target, rt, "wayland-popup-parents")
        p = Probe(target, cenv)
        try:
            p("toplevel 300 200 3355aa")
            r = p(f"popup-parents {how}", timeout=5)
            try:
                answers = ask(ctl, {"cmd": "info"}, timeout=5).get("ok") is True
            except (OSError, ValueError):
                answers = False
            check(answers and (r.startswith("dead") and "error 3 " in r if refused else r == "ok"),
                  f"{renderer}: popups with the parents `{how}`: {r}, want {'the client ended' if refused else 'ok'}; the compositor answers after: {answers}")
        finally:
            p.close()
            stop(comp, log)


def surface_parents(renderer, target, work):
    """A surface's parents are walked by the compositor, at most 32 of them, whichever way a client
    puts its subsurfaces together: each on a compositor of its own, whether that client is ended,
    and that the compositor answers after."""
    for how in ("down", "up", "joined"):
        for n in (32, 33):
            rt = os.path.join(work, f"{renderer}-surface-parents-{how}-{n}")
            os.mkdir(rt, 0o700)
            comp, ctl, cenv, log = start(renderer, target, rt, "wayland-surface-parents")
            p = Probe(target, cenv)
            try:
                p("toplevel 300 200 3355aa")
                r = p(f"surface-parents {how} {n}", timeout=5)
                answers = ask(ctl, {"cmd": "info"}, timeout=5).get("ok") is True
                check(answers and (r.startswith("dead") and "error 1 " in r if n > 32 else r == "ok"),
                      f"{renderer}: {n} subsurfaces one below the other ({how}): {r}, want {'the client ended' if n > 32 else 'ok'}; the compositor answers after: {answers}")
            finally:
                p.close()
                stop(comp, log)


def bad_options(target):
    """Security 18: options that would break the output are refused (exit 2);
    security 11: a control socket outside XDG_RUNTIME_DIR is refused, first:
    before the renderer starts or the socket is made (the log at debug says
    nothing of either), so that a slow start of the renderer cannot hold
    the refusal (a first run on a cold runner took over 10 s, T106)."""
    with tempfile.TemporaryDirectory() as rt, tempfile.TemporaryDirectory() as other:
        os.chmod(rt, 0o700)
        env = dict(os.environ, XDG_RUNTIME_DIR=rt, ROUGE_COMPOSITOR_LOG="debug")
        r = subprocess.run([os.path.join(target, "rouge-compositor"), "--headless", "--control", "--control-path",
                            os.path.join(other, "c")], env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=10, text=True)
        check(r.returncode == 1 and not os.listdir(other), f"a control socket outside XDG_RUNTIME_DIR is refused: exit {r.returncode} (security 11)")
        before = [l[:120] for l in r.stdout.splitlines() if "control socket" not in l]
        check("must be inside" in r.stdout and not before and not os.listdir(rt),
              f"the refusal comes first: nothing of the renderer, the seat or the socket before it ({len(before)} other line(s): {before[:3]}) (security 11)")
    for opts in (["--scale", "0"], ["--scale", "nan"], ["--scale", "10000"], ["--size", "0x600"], ["--size", "99999x99999"], ["--wallpaper", "photo"]):
        r = subprocess.run([os.path.join(target, "rouge-compositor"), "--headless", *opts],
                           stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=10)
        check(r.returncode == 2, f"{' '.join(opts)} is refused: exit {r.returncode} (security 18)")


def faults(renderer, target, work):
    """1. Failed renders: the next frames still come (the test-only
    injection makes the first N renders of the headless backend fail)."""
    rt = os.path.join(work, renderer + "-faults")
    os.mkdir(rt, 0o700)
    comp, ctl, cenv, log = start(renderer, target, rt, "wayland-faults", {"ROUGE_COMPOSITOR_TEST_FAIL_RENDERS": "3"})
    try:
        wait_for(lambda: ask(ctl, {"cmd": "frames"})["frames"]["drawn"] >= 1, 1.0)  # the second it had as a fixed sleep
        f = ask(ctl, {"cmd": "frames"})["frames"]
        check(f["drawn"] >= 1, f"{renderer}: after 3 failed renders the first frame is drawn: {f['drawn']} (finding 1)")
        a = Probe(target, cenv)
        try:
            a("toplevel 100 100 3355aa")
            r = a("frame 1000")
            check(r == "done 1", f"{renderer}: frame callbacks after failed renders: {r} (finding 1)")
        finally:
            a.close()
    finally:
        stop(comp, log)


# A process that opens connections and holds them: argv is the socket and how
# many. It says how many it opened (a queue that is full ends it sooner), then
# waits for its standard input to end.
HOLDER = """
import socket, sys
held = []
for _ in range(int(sys.argv[2])):
    s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    s.settimeout(0.5)
    try:
        s.connect(sys.argv[1])
    except OSError:
        break
    held.append(s)
print(len(held), flush=True)
sys.stdin.read()
"""


def connections(renderer, target, work):
    """T609: how many connections and descriptors there may be (clients.rs),
    with limits of 150 (soft) and 256 (hard) on the compositor's descriptors:
    a process has its share of connections and no more; with no descriptor to
    be had, or only the reserve left, the session goes on, a shell piece
    starts again, and who connects meanwhile is taken when there is room."""
    rt = os.path.join(work, renderer + "-connections")
    os.mkdir(rt, 0o700)
    sock = os.path.join(rt, "probe.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(sock)
    listener.listen(4)
    probe = os.path.join(target, "examples", "probe-client")
    name = "wayland-connections"
    # The soft limit under the ceiling: a shell piece started again at the
    # ceiling has its connection at a number past its own limit.
    SOFT, HARD, SHARE, CEILING = 150, 256, 128, 192
    comp, ctl, cenv, log = start(renderer, target, rt, name, None, ("--shell", f"{probe} --connect {sock}"),
                                 lambda: resource.setrlimit(resource.RLIMIT_NOFILE, (SOFT, HARD)))
    probes, holders, mine = [], [], []
    sh = None

    def alive():
        return comp.poll() is None

    def held():
        try:
            return len(os.listdir(f"/proc/{comp.pid}/fd"))
        except OSError:
            return -1

    def opens(pr, size):
        """Whether the client gets a window of this size, in the list."""
        pr(f"toplevel {size} {size} 3355aa")
        return bool(wait_for(lambda: any(w["mapped"] and w["width"] == size for w in ask(ctl, {"cmd": "windows"})["windows"]), 5))

    def hold(n):
        p = subprocess.Popen([sys.executable, "-I", "-c", HOLDER, os.path.join(rt, name), str(n)],
                             stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
        holders.append(p)
        return int(p.stdout.readline() or 0)

    def let_go():
        for p in holders:
            p.stdin.close()
            p.wait(5)
            p.stdout.close()
        holders.clear()

    try:
        sh = ShellProbe(listener)
        first = Probe(target, cenv)
        probes.append(first)
        check(opens(first, 101), f"{renderer}: a window before anything (T609)")
        limits = [l.split()[3:5] for pid in (comp.pid, int(sh("pid").split()[1]))
                  for l in open(f"/proc/{pid}/limits") if l.startswith("Max open files")]
        check(limits == [[str(HARD)] * 2, [str(SOFT), str(HARD)]],
              f"{renderer}: the compositor has its limit raised, its shell piece has the one we started with: {limits} (T609)")
        base = held()

        # One process, more connections than its share: this one. The ones
        # past it are closed, and a window of another process opens.
        for _ in range(SHARE + 60):
            s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
            s.settimeout(2)
            try:
                s.connect(os.path.join(rt, name))
            except OSError:
                s.close()
                break
            mine.append(s)

        def closed():
            r, _, _ = select.select(mine, [], [], 0)
            return len(r)
        wait_for(lambda: not alive() or (len(mine) == SHARE + 60 and closed() >= 60), 5)
        # (Here and below: a control connection that just closed may still be
        # counted, or just not.)
        check(alive() and closed() == 60 and abs(held() - base - SHARE) <= 2,
              f"{renderer}: of {len(mine)} connections of one process {closed()} are closed, {held() - base} held (want 60 and {SHARE}) (T609)")
        if not alive():
            return
        second = Probe(target, cenv)
        probes.append(second)
        check(opens(second, 102), f"{renderer}: a window of another process opens beside them (T609)")
        for s in mine:
            s.close()
        mine.clear()
        # Its share is its own again.
        wait_for(lambda: held() < base + 20, 5)
        again = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        again.connect(os.path.join(rt, name))
        mine.append(again)
        time.sleep(0.2)
        check(closed() == 0, f"{renderer}: once they are closed the process may connect again (T609)")

        # Several processes, more than there are descriptors: none is taken
        # past the ceiling, and what runs goes on.
        asked = sum(hold(100) for _ in range(3))
        wait_for(lambda: held() >= CEILING - 1, 5)
        time.sleep(0.5)
        full = held()
        check(alive() and asked > CEILING and CEILING - 2 <= full <= CEILING + 8,
              f"{renderer}: {asked} connections of three processes: {full} descriptors in use, a ceiling of {CEILING} (T609)")
        r = first("frame 1000")
        check(r == "done 1", f"{renderer}: with no room for a connection, a window gets its frames: {r} (T609)")
        os.kill(int(sh("pid").split()[1]), signal.SIGKILL)
        sh.close()
        try:
            sh = ShellProbe(listener, 5)
        except OSError:
            sh = None
        r = sh and sh("layer bar top 0 20 ff00ff anchor=tlr")
        check(bool(r) and r.startswith("configured"), f"{renderer}: and a shell piece that ended is started again and drawn: {r} (T609)")
        # Who connects now waits, and has its window when there is room.
        third = Probe(target, cenv)
        probes.append(third)
        third.p.stdin.write("toplevel 103 103 3355aa\n")
        third.p.stdin.flush()
        time.sleep(1.2)
        early = any(w["width"] == 103 for w in ask(ctl, {"cmd": "windows"})["windows"])
        let_go()
        late = wait_for(lambda: any(w["mapped"] and w["width"] == 103 for w in ask(ctl, {"cmd": "windows"})["windows"]), 5)
        check(not early and bool(late), f"{renderer}: a client that connected meanwhile waited ({not early}) and has its window after ({bool(late)}) (T609)")

        # No descriptor at all: the limit lowered under what is in use.
        third.p.stdout.readline()
        with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as c:
            c.settimeout(5)
            c.connect(ctl)
            c.sendall(b'{"cmd":"frames"}\n')
            c.recv(1 << 16)
            resource.prlimit(comp.pid, resource.RLIMIT_NOFILE, (10, HARD))
            fourth = Probe(target, cenv)
            probes.append(fourth)
            fourth.p.stdin.write("toplevel 104 104 3355aa\n")
            fourth.p.stdin.flush()
            time.sleep(1.5)
            try:
                c.sendall(b'{"cmd":"frames"}\n')
                answered = c.recv(1 << 16).endswith(b"\n")
            except OSError:
                answered = False
            r = first("frame 1000")
            if alive():
                resource.prlimit(comp.pid, resource.RLIMIT_NOFILE, (HARD, HARD))
        check(alive() and answered and r == "done 1",
              f"{renderer}: with no descriptor to be had the session goes on: answers {answered}, frames {r} (T609)")
        late = alive() and wait_for(lambda: any(w["mapped"] and w["width"] == 104 for w in ask(ctl, {"cmd": "windows"})["windows"]), 5)
        check(bool(late), f"{renderer}: and who connected then has its window once there are some (T609)")
        paused = sum("Wayland socket" in l and "paused" in l for l in open(os.path.join(rt, name + ".log"), errors="replace"))
        check(2 <= paused <= 12, f"{renderer}: the log says each pause, one a second: {paused} (T609)")
    finally:
        let_go()
        for s in mine:
            s.close()
        for pr in probes:
            pr.close()
        if sh:
            sh.close()
        stop(comp, log)
        listener.close()


# A client that keeps descriptors with the compositor, on the wire: argv is the
# socket, a way and how many. "pools" makes that many pools of shared memory;
# "buffers" a buffer from each pool, whose own object it destroys; "planes"
# that many planes of buffers from the graphics card, four each. It says how
# many it made before it was disconnected, and the error it was told ("-" for
# none), then waits for its standard input to end.
KEEPER = """
import array, os, select, socket, struct, sys
way, many = sys.argv[2], int(sys.argv[3])
s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
s.connect(sys.argv[1])
s.settimeout(5)
def msg(obj, op, body=b""):
    return struct.pack("<IHH", obj, op, 8 + len(body)) + body
def events(buf):
    while len(buf) >= 8:
        obj, op, size = struct.unpack("<IHH", buf[:8])
        if len(buf) < size:
            break
        yield obj, op, buf[8:size]
        buf = buf[size:]
def string(b):
    n = struct.unpack("<I", b[:4])[0]
    return b[4:3 + n].decode()
s.sendall(msg(1, 1, struct.pack("<I", 2)) + msg(1, 0, struct.pack("<I", 3)))
buf = b""
while not any(o == 3 for o, _, _ in events(buf)):
    buf += s.recv(65536)
names = {string(b[4:]): struct.unpack("<I", b[:4])[0] for o, op, b in events(buf) if o == 2 and op == 0}
want = "zwp_linux_dmabuf_v1" if way == "planes" else "wl_shm"
if want not in names:
    print("0 not offered", flush=True)
    sys.exit()
raw = want.encode() + b"\\0"
raw += b"\\0" * (-len(raw) % 4)
s.sendall(msg(2, 0, struct.pack("<II", names[want], len(want) + 1) + raw + struct.pack("<II", 1, 4)))
f = os.memfd_create("pool")
os.ftruncate(f, 4096)
anc = [(socket.SOL_SOCKET, socket.SCM_RIGHTS, array.array("i", [f]))]
made, nid, late = 0, 5, b""
if way == "shown":
    raw = b"wl_compositor\\0\\0\\0"
    s.sendall(msg(2, 0, struct.pack("<II", names["wl_compositor"], 14) + raw + struct.pack("<II", 4, 5)))
    nid = 6
if way == "one":
    s.sendmsg([msg(4, 0, struct.pack("<II", 5, 4096))], anc)
    nid = 6
try:
    while made < many:
        if way == "planes":
            if made % 4 == 0:
                params, nid = nid, nid + 1
                s.sendall(msg(4, 1, struct.pack("<I", params)))
            s.sendmsg([msg(params, 1, struct.pack("<IIIII", made % 4, 0, 256, 0, 0))], anc)
        elif way == "one":
            s.sendall(msg(5, 0, struct.pack("<IIIIII", nid, 0, 16, 16, 64, 0)))
            nid += 1
        elif way == "shown":
            # A surface shows it, and the client has neither it nor its pool.
            pool, buffer, surface, nid = nid, nid + 1, nid + 2, nid + 3
            s.sendmsg([msg(4, 0, struct.pack("<II", pool, 4096))], anc)
            s.sendall(msg(pool, 0, struct.pack("<IIIIII", buffer, 0, 16, 16, 64, 0)) + msg(5, 0, struct.pack("<I", surface))
                      + msg(surface, 1, struct.pack("<III", buffer, 0, 0)) + msg(surface, 6) + msg(buffer, 0) + msg(pool, 1))
        else:
            pool, nid = nid, nid + 1
            s.sendmsg([msg(4, 0, struct.pack("<II", pool, 4096))], anc)
            if way == "buffers":
                s.sendall(msg(pool, 0, struct.pack("<IIIIII", nid, 0, 16, 16, 64, 0)) + msg(pool, 1))
                nid += 1
        made += 1
        # What it is told is read as it goes: a client that reads nothing
        # may miss the error at the end.
        while select.select([s], [], [], 0)[0]:
            chunk = s.recv(65536)
            if not chunk:
                raise OSError
            late += chunk
except OSError:
    pass
told, buf = "-", late
s.settimeout(1)
try:
    while True:
        chunk = s.recv(65536)
        if not chunk:
            break
        buf += chunk
except OSError:
    pass
for o, op, b in events(buf):
    if o == 1 and op == 0:
        told = str(struct.unpack("<II", b[:8])[1]) + " " + string(b[8:])
print(made, told, flush=True)
sys.stdin.read()
"""


def buffers_held(renderer, target, work):
    """T609: what clients' buffers hold of the compositor's descriptors
    (clients.rs, `relieve`), with a limit of 4,096: the process that holds
    the most is disconnected and told why when the reserve is reached, the
    other clients keep their windows, and one that holds many but leaves
    room is let be."""
    rt = os.path.join(work, renderer + "-buffers-held")
    os.mkdir(rt, 0o700)
    name = "wayland-buffers"
    LIMIT, CEILING = 4096, 4096 - 256
    comp, ctl, cenv, log = start(renderer, target, rt, name, None, (),
                                 lambda: resource.setrlimit(resource.RLIMIT_NOFILE, (LIMIT, LIMIT)))
    probes, keepers = [], []

    def held():
        try:
            return len(os.listdir(f"/proc/{comp.pid}/fd"))
        except OSError:
            return -1

    def keep(way, n, path=os.path.join(rt, name)):
        p = subprocess.Popen([sys.executable, "-I", "-c", KEEPER, path, way, str(n)],
                             stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
        keepers.append(p)
        r, _, _ = select.select([p.stdout], [], [], 20)
        made, _, told = (p.stdout.readline().strip() if r else "-1 no answer").partition(" ")
        return int(made or -1), told

    def widths():
        return [w["width"] for w in ask(ctl, {"cmd": "windows"})["windows"] if w["mapped"]]

    try:
        first = Probe(target, cenv)
        probes.append(first)
        first("toplevel 101 101 3355aa")
        wait_for(lambda: 101 in widths(), 5)
        # (A control connection that just closed may still be counted.)
        base = held()
        made, told = keep("pools", 1500)
        check((made, told) == (1500, "-") and held() >= base + 1490,
              f"{renderer}: a client with {made} pools is let be: told {told!r}, {held() - base} descriptors held (T609)")
        # Many buffers of one pool are one descriptor: never the one that
        # holds the most (seen at the end).
        made, told = keep("one", 2500)
        check((made, told) == (2500, "-") and held() <= base + 1510,
              f"{renderer}: a client with {made} buffers of one pool: told {told!r}, {held() - base} descriptors held in all (T609)")
        for i, (way, n) in enumerate([("pools", 6000), ("buffers", 6000), ("shown", 6000), ("planes", 6000)]):
            made, told = keep(way, n)
            if told == "not offered":
                print(f"    NOTE {renderer}: buffers from the graphics card are not offered here: not checked", flush=True)
                continue
            back = wait_for(lambda: 0 <= held() < base + 1600, 5)
            check(comp.poll() is None and made > 0 and told.startswith("2 ") and bool(back),
                  f"{renderer}: one that goes on past the ceiling ({way}) is disconnected and told so: made {made}, told {told!r}; {held()} descriptors after (T609)")
            if comp.poll() is not None:
                return
            pr = Probe(target, cenv)
            probes.append(pr)
            pr(f"toplevel {110 + i} 60 aa3355")
            wait_for(lambda: 110 + i in widths(), 5)
            r = first("frame 1000")
            check(101 in widths() and 110 + i in widths() and r == "done 1",
                  f"{renderer}: the first window is still there with its frames ({r}), and a new one opens: {widths()} (T609)")
        # One that stops just short of the ceiling and is quiet, with nobody
        # else asking anything: the next connections find no room.
        near = CEILING - held() - 4
        made, told = keep("pools", near)
        quiet = keepers[-1].pid
        keepers.append(subprocess.Popen([sys.executable, "-I", "-c", HOLDER, os.path.join(rt, name), "20"],
                                        stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True))
        back = wait_for(lambda: 0 <= held() < base + 1600, 5)
        text = open(os.path.join(rt, name + ".log"), errors="replace").read()
        check((made, told) == (near, "-") and f"process {quiet}: its buffers hold" in text and bool(back),
              f"{renderer}: one quiet with {made} pools is disconnected when a connection finds no room: {held()} descriptors after (T609)")
        last = Probe(target, cenv)
        probes.append(last)
        last("toplevel 120 60 aa3355")
        check(bool(wait_for(lambda: 120 in widths(), 5)), f"{renderer}: and the next client has its window: {widths()} (T609)")
        # An app counts as one, whatever number of processes it has: three
        # here, none of which holds a lot.
        app = Sandbox(rt, "app", os.path.join(rt, name), engine="org.example.Sandbox", app="org.example.Keeper")
        try:
            each = [keep("pools", 850, app.path) for _ in range(3)]
            back = wait_for(lambda: 0 <= held() < base + 1600, 5)
            text = open(os.path.join(rt, name + ".log"), errors="replace").read()
            check(all(m <= 850 for m, _ in each) and 'app "org.example.Keeper" of "org.example.Sandbox": its buffers hold' in text and bool(back),
                  f"{renderer}: an app in a sandbox with three processes of up to 850 pools is disconnected as one: {each}; {held()} descriptors after (T609)")
        finally:
            app.close()
        r = [k.pid for k in keepers[:2]]
        text = open(os.path.join(rt, name + ".log"), errors="replace").read()
        gone = re.findall(r"process (\d+): its buffers hold up to (\d+)", text)
        check(not {str(p) for p in r} & {p for p, _ in gone} and all(1024 <= int(n) <= CEILING + 8 for _, n in gone) and len(gone) >= 4,
              f"{renderer}: the log names each, and neither the client with 1,500 pools nor the one with 2,500 buffers of one: {gone} (T609)")
    finally:
        for p in keepers:
            p.stdin.close()
            p.stdout.close()
            p.wait(5)
        for pr in probes:
            pr.close()
        stop(comp, log)


class Wire:
    """A client written on the wire: what the probe's library does not let one
    do (bind a global by a number it was not told, a request twice)."""

    def __init__(self, path):
        self.s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        self.s.settimeout(5)
        self.s.connect(path)
        self.buf, self.next_id, self.error = b"", 3, None
        # What it is offered: a global's name -> its number.
        self.globals = {}
        self.send(1, 1, struct.pack("<I", 2))
        self.sync()

    @staticmethod
    def string(text):
        raw = text.encode() + b"\0"
        return struct.pack("<I", len(raw)) + raw + b"\0" * (-len(raw) % 4)

    def new_id(self):
        self.next_id += 1
        return self.next_id - 1

    def send(self, obj, op, body=b"", fds=()):
        m = struct.pack("<IHH", obj, op, 8 + len(body)) + body
        anc = [(socket.SOL_SOCKET, socket.SCM_RIGHTS, struct.pack(f"{len(fds)}i", *fds))] if fds else []
        try:
            self.s.sendmsg([m], anc)
        except OSError:
            pass  # disconnected: what it was told is read by the next sync

    def sync(self):
        """Whether everything sent so far was taken; an error is kept as (code, text)."""
        done = self.new_id()
        self.send(1, 0, struct.pack("<I", done))
        while True:
            while len(self.buf) >= 8:
                obj, op, size = struct.unpack("<IHH", self.buf[:8])
                if len(self.buf) < size:
                    break
                b, self.buf = self.buf[8:size], self.buf[size:]
                if obj == 2 and op == 0:
                    n = struct.unpack("<I", b[4:8])[0]
                    self.globals[b[8:7 + n].decode()] = struct.unpack("<I", b[:4])[0]
                elif obj == 1 and op == 0:
                    n = struct.unpack("<I", b[8:12])[0]
                    self.error = (struct.unpack("<I", b[4:8])[0], b[12:11 + n].decode())
                elif obj == done:
                    return True
            try:
                chunk = self.s.recv(1 << 16)
            except OSError:
                return False
            if not chunk:
                return False
            self.buf += chunk

    def bind(self, name, number=None):
        obj = self.new_id()
        number = self.globals.get(name) if number is None else number
        self.send(2, 0, struct.pack("<I", number) + self.string(name) + struct.pack("<II", 1, obj))
        return obj

    def context(self, listen, close, engine=None, app=None, instance=None):
        """A security context, not committed yet."""
        manager = self.bind("wp_security_context_manager_v1")
        ctx = self.new_id()
        self.send(manager, 1, struct.pack("<I", ctx), (listen, close))
        for op, text in ((1, engine), (2, app), (3, instance)):
            if text is not None:
                self.send(ctx, op, self.string(text))
        return ctx

    def close(self):
        self.s.close()


class Sandbox:
    """A stand-in for a sandbox: a socket of its own that the compositor is
    told of, and that is gone from it once `close` is called. Who told the
    compositor is gone as soon as it has. `gives`: what the compositor gets
    to know of its end by; Flatpak gives a pipe's writing end."""

    def __init__(self, rt, name, path, gives="write", keep=False, **said):
        self.path = os.path.join(rt, name)
        listen = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        listen.bind(self.path)
        listen.listen(1024)
        if gives == "socket":
            theirs, self.end = (s.detach() for s in socket.socketpair())
        else:
            read, write = os.pipe()
            theirs, self.end = (write, read) if gives == "write" else (read, write)
        w = Wire(path)
        w.send(w.context(listen.fileno(), theirs, **said), 4)
        self.taken = w.sync()
        w.close()
        # (keep: who made the socket still has it.)
        self.listen = listen if keep else listen.close()
        os.close(theirs)

    def close(self):
        if self.end is not None:
            os.close(self.end)
            self.end = None
        if self.listen:
            self.listen.close()
            self.listen = None


# Who is offered what (globals.rs), written down a second time: a global that
# is added, or that goes to someone else, changes here as well.
EVERYONE = {
    "wl_compositor", "wl_subcompositor", "wl_shm", "wl_seat", "xdg_wm_base", "rouge_material_manager_v1",
    "xdg_activation_v1", "wl_data_device_manager", "zwp_pointer_gestures_v1", "wp_presentation", "wl_output", "zxdg_output_manager_v1",
    "wp_fractional_scale_manager_v1", "wp_viewporter", "wp_cursor_shape_manager_v1",
    "zxdg_decoration_manager_v1", "org_kde_kwin_server_decoration_manager", "rouge_window_shape_manager_v1",
    "zwp_idle_inhibit_manager_v1", "xdg_wm_dialog_v1", "zxdg_exporter_v2"}
NOT_APPS = {"wp_security_context_manager_v1", "rouge_popup_exit_manager_v1", "zxdg_importer_v2"}
SHELLS = {"zwlr_layer_shell_v1", "rouge_painter_manager_v1", "ext_idle_notifier_v1"}


def sandboxed(renderer, target, work):
    """T609: a client that came through a sandbox's socket is known as that
    app (sandbox.rs), and each kind of client is offered what the table says
    (globals.rs), no more and no less."""
    rt = os.path.join(work, renderer + "-sandboxed")
    os.mkdir(rt, 0o700)
    sock = os.path.join(rt, "probe.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(sock)
    listener.listen(4)
    probe = os.path.join(target, "examples", "probe-client")
    name = "wayland-sandboxed"
    path = os.path.join(rt, name)
    comp, ctl, cenv, log = start(renderer, target, rt, name, None, ("--shell", f"{probe} --connect {sock}"))
    probes, boxes, wires, sh = [], [], [], None

    def box(n, **said):
        b = Sandbox(rt, n, path, **said)
        boxes.append(b)
        return b

    def inside(b):
        pr = Probe(target, dict(cenv, WAYLAND_DISPLAY=b.path))
        probes.append(pr)
        return pr

    def wire(p):
        w = Wire(p)
        wires.append(w)
        return w

    def told(width):
        w = wait_for(lambda: next((w for w in ask(ctl, {"cmd": "windows"})["windows"] if w["mapped"] and w["width"] == width), None), 5)
        return (w["app_id"], w["sandbox"]) if w else None

    def count(words):
        return sum(words in l for l in open(os.path.join(rt, name + ".log"), errors="replace"))

    try:
        sh = ShellProbe(listener)
        person = Probe(target, cenv)
        probes.append(person)
        person("toplevel 101 60 3355aa")
        r = told(101)
        check(r == ("org.rouge.CompositorProbe", None), f"{renderer}: a program of the person's is in no sandbox: {r} (T609)")

        # Who told of the socket is gone before the app connects.
        first = box("one", engine="org.example.Sandbox", app="org.example.App", instance="17")
        app = inside(first)
        app("toplevel 102 60 aa3355")
        r = told(102)
        want = {"engine": "org.example.Sandbox", "app": "org.example.App", "instance": "17"}
        check(first.taken and r == ("org.rouge.CompositorProbe", want),
              f"{renderer}: an app is known by what its sandbox says, whatever its window claims: {r} (T609)")

        # What each is offered.
        for who, pr, want in (("the shell's piece", sh, EVERYONE | NOT_APPS | SHELLS), ("a program of the person's", person, EVERYONE | NOT_APPS),
                              ("an app", app, EVERYONE)):
            got = set(pr("globals").split()) - {"zwp_linux_dmabuf_v1"}  # (on a graphics card only)
            check(got == want, f"{renderer}: {who} is offered what the table says: {len(got)} globals, "
                               f"besides {sorted(got - want)}, without {sorted(want - got)} (T609)")

        # Copy and paste, both ways between a program of the person's and an
        # app: what is copied. What is only selected is nobody's (no global
        # of it in the table above), and nor is a way around the keyboard's
        # focus (a data-control one).
        for i, (who, a, b) in enumerate((("a program of the person's to an app", person, app), ("an app to a program of the person's", app, person))):
            for pr in (a, b):
                pr("clipboard")
            a("extra 1 60 40 335533")  # (the newest window has the keyboard)
            a(f"copy from {i}")
            # (In the second round it holds the offer of its own copy.)
            early = b("paste")
            if early == "asked":
                a("frame 200")
                early = b("pasted")
            check(f"from {i}" not in early, f"{renderer}: a client without the keyboard cannot read what is copied: {early!r} (T609)")
            b("extra 1 60 40 553333")
            asked = b("paste")
            a("frame 200")
            r = b("pasted") if asked == "asked" else asked
            check(r == f"text from {i}", f"{renderer}: copy and paste from {who}: {r!r} (T609)")

        # A global it was not told of, by its number.
        numbers = wire(path).globals
        for g in sorted(NOT_APPS | {"wl_shm"}):
            w = wire(first.path)
            w.bind(g, numbers[g])
            ok = w.sync()
            check(ok == (g == "wl_shm"), f"{renderer}: an app that binds {g} by its number is {'let' if ok else 'refused'}: {w.error} (T609)")

        # The shell's, whose numbers neither of them is told: how long a
        # person has been away is told to no program but the shell's (T764).
        for who, p in (("a program of the person's", path), ("an app", first.path)):
            let = []
            for g in sorted(SHELLS):
                w = wire(p)
                w.bind(g, int(sh(f"number {g}")))
                let += [g] if w.sync() else []
            check(not let, f"{renderer}: {who} that binds one of the shell's {len(SHELLS)} globals by its number is refused: let to {let} (T609, T764)")

        # The sandbox closes its end: nobody new, and who is there stays.
        # Whatever it gave to know that by, and waiting for it costs nothing.
        def refused(b):
            try:
                Wire(b.path).close()
                return False
            except OSError:
                return True
        ends = {gives: box(f"end-{gives}", gives=gives) for gives in ("write", "read", "socket")}
        before = [refused(b) for b in ends.values()]
        a = cpu_sample(comp.pid)
        time.sleep(0.3)
        busy = cpu_sample(comp.pid)[2] - a[2]
        for b in (first, *ends.values()):
            b.close()
        gone = {gives: bool(wait_for(lambda: refused(b), 5)) for gives, b in {"first": first, **ends}.items()}
        r = app("frame 1000")
        check(before == [False] * 3 and all(gone.values()) and r == "done 1",
              f"{renderer}: once the sandbox closes its end nobody new is taken: {gone} (before: {before}), and the app goes on ({r}) (T609)")
        check(busy <= 0.05, f"{renderer}: waiting for their ends takes no time: {busy:.2f} s of 0.3 (T609)")

        # Who made the socket has it still, and does as it likes with it.
        kept = box("kept", keep=True)
        for i in range(3):
            kept.listen.setblocking(True)
            inside(kept)(f"toplevel {130 + i} 60 553355")
        r = [bool(told(130 + i)) for i in range(3)]
        check(r == [True] * 3, f"{renderer}: a sandbox's socket that is made to block again: three apps come through it, and the session goes on: {r} (T609)")
        kept.listen.shutdown(socket.SHUT_RDWR)
        said = wait_for(lambda: count("not listened to any more"), 5)
        a = cpu_sample(comp.pid)
        time.sleep(0.3)
        busy = cpu_sample(comp.pid)[2] - a[2]
        check(said == 1 and busy <= 0.05 and person("frame 1000") == "done 1",
              f"{renderer}: one that is shut down is let go: the log says so ({said}), and it takes no time ({busy:.2f} s of 0.3) (T609)")

        # Said in no form that is one: an app all the same, with no id.
        for i, (what, said) in enumerate((("nothing", {}), ("an id of 300 letters", {"app": "a" * 300}), ("control characters", {"app": "a\nINFO b\x1b[0m"}),
                                          ("an empty one", {"app": "", "engine": ""}), ("a space", {"app": "org.example.App ", "instance": "1 2"}),
                                          ("a letter that looks like another", {"app": "org.example.\u0410pp"}), ("text turned around", {"engine": "\u202egro"}))):
            b = box(f"bad{i}", **said)
            pr = inside(b)
            pr(f"toplevel {110 + i} 60 33aa55")
            r = told(110 + i)
            hidden = pr("has wp_security_context_manager_v1")
            check(b.taken and r is not None and r[1] == {"engine": None, "app": None, "instance": None} and hidden == "no",
                  f"{renderer}: a sandbox that says {what}: an app with no id: {r and r[1]}, offered the manager: {hidden} (T609)")
        text = open(os.path.join(rt, name + ".log"), errors="replace").read()
        check("\nINFO b" not in text and "\x1b" not in text, f"{renderer}: none of it is in the log as it came (T609)")

        # An app has one share for all its sandboxes; another app, and one
        # with no id, has its own.
        def closed(socks):
            poll = select.poll()
            for s in socks:
                poll.register(s, select.POLLIN)
            return len(poll.poll(0))
        two = [box(f"two{i}", engine="org.example.Sandbox", app="org.example.Two", instance=str(i)) for i in range(2)]
        for i in (0, 1):
            inside(two[i])(f"toplevel {140 + i} 60 555533")
        r = [told(140 + i) for i in (0, 1)]
        check([x and x[1]["instance"] for x in r] == ["0", "1"], f"{renderer}: two instances of an app are each known as itself: {r} (T609)")
        mine = []
        try:
            for i in range(510 + 30):
                s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
                s.settimeout(5)
                s.connect(two[i % 2].path)
                mine.append(s)
            wait_for(lambda: closed(mine) >= 30, 5)
            for i, said in enumerate(({"engine": "org.example.Sandbox", "app": "org.example.Three"}, {})):
                inside(box(f"other{i}", **said))(f"toplevel {120 + i} 60 335555")
            r = [told(120), told(121)]
            check(closed(mine) == 30 and all(r) and r[0][1]["app"] == "org.example.Three" and r[1][1]["app"] is None,
                  f"{renderer}: of {len(mine)} connections of one app in two sandboxes {closed(mine)} are closed (want 30); another app's window opens, "
                  f"and one's with no id: {[x and x[1]['app'] for x in r]} (T609)")
        finally:
            for s in mine:
                s.close()

        # How many sandboxes one app has: past them its socket is let go,
        # and another app's is listened to.
        many = [box(f"many{i}", app="org.example.Many") for i in range(256 + 2)]

        def let_go(b):
            with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as s:
                try:
                    s.connect(b.path)
                    return False
                except ConnectionRefusedError:
                    return True
        r = [let_go(b) for b in (many[0], many[255], many[256], many[257], box("after", app="org.example.After"))]
        many[0].close()
        again = wait_for(lambda: not let_go(box(f"again{len(boxes)}", app="org.example.Many")), 5)
        check(r == [False, False, True, True, False] and bool(again),
              f"{renderer}: one app's sandboxes past 256 are not listened to: {r}; one more once one has closed: {bool(again)} (T609)")

        # Those with no id have as many together: nine are here.
        for b in many:
            b.close()
        nameless = [box(f"nameless{i}", engine=f"org.example.Sandbox{i}") for i in range(256 - 9 + 1)]
        r = [let_go(b) for b in (nameless[0], nameless[-2], nameless[-1], box("named", app="org.example.Named"))]
        check(r == [False, False, True, False], f"{renderer}: sandboxes with no app id are listened to up to 256 together: {r} (T609)")

        # What the protocol calls an error.
        tcp = socket.socket()
        tcp.bind(("127.0.0.1", 0))
        tcp.listen(1)
        plain = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        ear = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        ear.bind(os.path.join(rt, "ear"))
        ear.listen(1)
        packets = socket.socket(socket.AF_UNIX, socket.SOCK_SEQPACKET)
        packets.bind(os.path.join(rt, "packets"))
        packets.listen(1)
        end, hold = os.pipe()

        def twice(w):
            w.send(w.context(ear.fileno(), end, app="a"), 2, w.string("b"))

        def after(w):
            c = w.context(ear.fileno(), end, app="a")
            w.send(c, 4)
            w.send(c, 4)
        for what, code, do in (
            ("a socket that does not listen", 1, lambda w: w.context(plain.fileno(), end)),
            ("one that listens to the network", 1, lambda w: w.context(tcp.fileno(), end)),
            ("one that listens for packets", 1, lambda w: w.context(packets.fileno(), end)),
            ("an app id given twice", 2, twice),
            ("a context committed twice", 1, after),
        ):
            w = wire(path)
            do(w)
            ok = w.sync()
            check(not ok and w.error is not None and w.error[0] == code, f"{renderer}: {what} is an error: {w.error} (want {code}) (T609)")
        # An end that would never tell: not listened to, the log says so, and
        # nothing else happens.
        os.mkfifo(os.path.join(rt, "fifo"))
        never = {"a file": os.open("/dev/null", os.O_RDONLY), "an event counter": os.eventfd(0), "the socket itself": os.dup(ear.fileno()),
                 "a pipe opened both ways": os.open(os.path.join(rt, "fifo"), os.O_RDWR)}
        said = {}
        for what, f in never.items():
            n = count("its end is neither")
            w = wire(path)
            w.send(w.context(ear.fileno(), f, app="a"), 4)
            said[what] = w.sync() and count("its end is neither") - n
            os.close(f)
        for fd in (end, hold):
            os.close(fd)
        for s in (tcp, plain, ear, packets):
            s.close()
        r = person("frame 1000")
        check(all(n == 1 for n in said.values()) and r == "done 1", f"{renderer}: an end that would never tell is refused, and the log says so: {said}; {r} (T609)")
    finally:
        for w in wires:
            w.close()
        for b in boxes:
            b.close()
        for pr in probes:
            pr.close()
        if sh:
            sh.close()
        stop(comp, log)
        listener.close()


def unreadable(renderer, target, work):
    """T588: a client's buffer that was drawn is made unreadable (its pool's
    file cut under it), and the pointer then moves over its window, so that
    the next frame reads it. On the CPU painter that read ends the client
    and fails the draw: the frame must still be drawn for everyone else, at
    once, without that client's window. A hundred rounds, a new client each
    (a client that reconnects and repeats): no frame lost, frames drawn after
    each, each failed draw drawn again at once (the frame log's `spared`).
    On OpenGL ES the buffer was uploaded at commit and is not read again:
    nothing to lose, the client lives on."""
    rt = os.path.join(work, renderer + "-unreadable")
    os.mkdir(rt, 0o700)
    name = "wayland-unreadable"
    comp, ctl, cenv, log = start(renderer, target, rt, name, {"ROUGE_COMPOSITOR_TEST_INPUT": "1"})

    def count(words):
        return sum(words in l for l in open(os.path.join(rt, name + ".log"), errors="replace"))
    try:
        wait_for(lambda: ask(ctl, {"cmd": "frames"})["frames"]["drawn"] >= 1, 2.0)
        # The cure's cost on frames with nothing wrong: whole frames of eight
        # windows drawn as they are and watched (draw_sparing), in turns.
        quiet = [Probe(target, cenv) for _ in range(8)]
        try:
            for k, q in enumerate(quiet):
                q(f"toplevel {160 + 10 * k} {120 + 10 * k} {k * 0x1f2f3f % 0xffffff:06x}")
            wait_for(lambda: sum(w["mapped"] for w in ask(ctl, {"cmd": "windows"})["windows"]) >= 8, 5)
            plain, watched = [], []
            for _ in range(5):
                plain += ask(ctl, {"cmd": "bench", "frames": 40}, timeout=60).get("ms") or []
                watched += ask(ctl, {"cmd": "bench", "frames": 40, "watched": True}, timeout=60).get("ms") or []
            med = lambda v: f"{sorted(v)[len(v) // 2]:.3f} ms" if v else "none"  # noqa: E731
            print(f"    NOTE {renderer}: a whole frame of eight windows, median of {len(plain)} and {len(watched)}: as they are {med(plain)}, "
                  f"watched {med(watched)} (T588's cost on a frame with nothing wrong)", flush=True)
        finally:
            for q in quiet:
                q.close()
        lost0, again0 = count("frame not drawn"), ask(ctl, {"cmd": "frames"})["frames"]["spared"]
        rounds, ended, after = 100, 0, []
        t0 = time.monotonic()
        for k in range(rounds):
            a = Probe(target, cenv)
            try:
                before = {w["id"] for w in ask(ctl, {"cmd": "windows"})["windows"]}
                a("toplevel 200 150 3355aa")
                r = a("frame 1000")
                wid = wait_for(lambda: next((w["id"] for w in ask(ctl, {"cmd": "windows"})["windows"] if w["id"] not in before and w["mapped"]), None), 5)
                w = next((w for w in ask(ctl, {"cmd": "windows"})["windows"] if w["id"] == wid), None)
                # The pointer on the window, drawn there; then the cut, and one move off it: its
                # pixels that were under the pointer are drawn again. (Off and back on would be
                # two moves in one pass: the same picture, and no frame due.)
                ask(ctl, {"cmd": "test_motion", "x": w["x"] + 50, "y": w["y"] + 50})
                time.sleep(0.04)
                a("pool-cut")
                drawn0 = ask(ctl, {"cmd": "frames"})["frames"]["drawn"]
                ask(ctl, {"cmd": "test_motion", "x": 2, "y": 2})
                ok = wait_for(lambda: ask(ctl, {"cmd": "frames"})["frames"]["drawn"] > drawn0, 1.0, 0.01)
                after.append(bool(ok))
                if a("frame 200", timeout=3) != "done 1":
                    ended += 1
                if k == 0 and r != "done 1":
                    print(f"    NOTE {renderer}: the first window's frame before the cut: {r!r}", flush=True)
            finally:
                a.close()
        took = time.monotonic() - t0
        lost, again = count("frame not drawn") - lost0, ask(ctl, {"cmd": "frames"})["frames"]["spared"] - again0
        alive = comp.poll() is None
        print(f"    NOTE {renderer}: {rounds} rounds in {took:.1f} s: frames not drawn {lost}, drawn again at once {again}, "
              f"clients ended {ended}, a frame drawn after the cut {sum(after)} of {rounds}", flush=True)
        check(alive and lost == 0 and all(after),
              f"{renderer}: a buffer made unreadable after it was drawn, {rounds} rounds of a new client: frames not drawn {lost} "
              f"(drawn again at once {again}), a frame drawn after each cut {sum(after)} of {rounds}, clients ended {ended}, "
              f"the compositor lives on {alive} (T588 unreadable)")
    finally:
        stop(comp, log)


class ShellProbe:
    """examples/probe-client started by the compositor as a shell process
    (--shell): it connects to our socket and takes its commands there."""

    def __init__(self, listener, timeout=10):
        listener.settimeout(timeout)
        self.s, _ = listener.accept()
        self.buf = b""

    def __call__(self, line, timeout=10):
        try:
            self.s.sendall((line + "\n").encode())
        except OSError:
            return "(probe gone)"
        end = time.monotonic() + timeout
        while b"\n" not in self.buf:
            left = end - time.monotonic()
            r, _, _ = select.select([self.s], [], [], max(left, 0))
            if not r:
                return "(no answer)"
            chunk = self.s.recv(4096)
            if not chunk:
                return "(probe gone)"
            self.buf += chunk
        line, self.buf = self.buf.split(b"\n", 1)
        return line.decode().strip()

    def close(self):
        self.s.close()


def kept_awake(renderer, target, work):
    """T868: an app keeps the screen on while its window is seen (awake.rs).
    The piece whose file says `awake = yes` is told on its feed which app does,
    by the name its sandbox or its unit gave it, and can stop it there until it
    allows it again or the app's last connection has gone. (Which unit a program
    is in is said by the check; how the kernel's answer is read is a unit test.)"""
    rt = os.path.join(work, renderer + "-kept-awake")
    folder, entries = (os.path.join(rt, d) for d in ("shell.d", "entries"))
    for d in (rt, folder, entries):
        os.mkdir(d, 0o700)
    for app in ("org.example.Term", "org.example.Film"):
        open(os.path.join(entries, app + ".desktop"), "w").close()
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    listeners = {}
    for k, order in (("bar", 10), ("late", 20)):
        path = os.path.join(rt, k + ".sock")
        listeners[k] = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        listeners[k].bind(path)
        listeners[k].listen(4)
        with open(os.path.join(folder, k + ".shell"), "w") as f:
            f.write(f"command = {probe} --connect {path}\norder = {order}\nfeed = yes\nawake = yes\n")
    name = "wayland-kept-awake"
    # (The bar reads its feed when it is asked for it here, and only then.)
    comp, ctl, cenv, log = start(renderer, target, rt, name, {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_TAKEN_MS": "1500"},
                                 ("--shell-folders", folder))
    probes, boxes, bar, late = [], [], None, None
    FILM, SLIDES, TERM, TALK = "org.example.Film", "org.example.Slides", "org.example.Term", "org.example.Talk"
    WHERE = "/user.slice/user-1000.slice/user@1000.service/app.slice/"

    def lines(piece):
        r = piece("feed")
        return [json.loads(l) for l in json.loads(r)["lines"]] if r.startswith("{") else []

    def told():
        """The last list the bar was told, as {id: whether it is stopped}."""
        states = [l for l in lines(bar) if "focus" in l]
        listed = states[-1].get("awake") if states else None
        return None if listed is None else {a["id"]: a["stopped"] for a in listed}

    def on():
        return ask(ctl, {"cmd": "test_idle"})["awake"]

    def stops():
        return ask(ctl, {"cmd": "test_idle"})["stops"]

    def comes(want, awake):
        """The bar is told this list, and the screen is kept on or not."""
        wait_for(lambda: told() == want and on() == awake, 5)
        r = told(), on()
        return r == (want, awake), r

    def then(want, awake):
        """The same, on the way to a check: said only when it does not come."""
        ok, r = comes(want, awake)
        if not ok:
            check(False, f"{renderer}: on the way to the next check: wanted {(want, awake)}, got {r} (T868)")

    def stops_are(n):
        return bool(wait_for(lambda: stops() == n, 5))

    def say(what, app):
        return bar("feed-write " + (json.dumps({"awake": what, "id": app}) + "\n").encode().hex())

    def count(words):
        return sum(words in l for l in open(os.path.join(rt, name + ".log"), errors="replace"))

    def box(n, app):
        b = Sandbox(rt, n, os.path.join(rt, name), engine="org.example.Sandbox", app=app)
        boxes.append(b)
        return b

    def window(env, asks=True, size="200 150"):
        """A program with a window that asks to keep the screen on."""
        pr = Probe(target, env)
        probes.append(pr)
        pr(f"toplevel {size} aa5533")
        if asks:
            pr("keep-awake on")
        return pr

    def inside(b, **how):
        return window(dict(cenv, WAYLAND_DISPLAY=b.path), **how)

    def unit(group):
        """The unit of who connects from now on."""
        return ask(ctl, {"cmd": "test_units", "entries": entries, "group": group and WHERE + group})

    def refuses(b):
        """The compositor takes nobody any more from this sandbox's socket."""
        with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as s:
            try:
                s.connect(b.path)
            except OSError:
                return True
        return False

    def windows_of(app):
        return [w for w in ask(ctl, {"cmd": "windows"})["windows"] if w["sandbox"] and w["sandbox"]["app"] == app]

    try:
        bar, late = ShellProbe(listeners["bar"]), ShellProbe(listeners["late"])
        wait_for(lambda: len(lines(bar)) >= 2 and len(lines(late)) >= 2, 5)
        first, other = lines(bar)[:2], lines(late)[:2]
        refused = late("feed-write")
        check(first == [{"feed": 1}, {"focus": None, "awake": []}] and other == [{"feed": 1}, {"focus": None}] and refused.startswith("refused")
              and count("shell piece `late`: `awake = yes` refused") == 1,
              f"{renderer}: one piece is told what keeps the screen on, the first that asks: {first}; the second is not, and cannot write: {other}, {refused} (T868)")

        # Seen, it counts, and the bar is told who: not what the window claims.
        unit(None)
        bar("idle-ask screen 400")
        wait_for(lambda: bar("idle-told screen").split()[-2:-1] == ["idled"], 5)
        film_box = box("film", FILM)
        film = inside(film_box)
        ok, r = comes({FILM: False}, True)
        ask(ctl, {"cmd": "test_motion", "x": 310, "y": 300})
        time.sleep(0.6)
        held = bar("idle-told screen").split()[-2:-1]
        check(ok and held == ["resumed"], f"{renderer}: an app's window keeps the screen on, and the bar is told which app: {r}, the screen's time {held} (T868)")

        # Stopped, the screen's time runs from then.
        t0 = time.monotonic()
        wrote = say("stop", FILM)
        ok, r = comes({FILM: True}, False)
        wait_for(lambda: bar("idle-told screen").split()[-2:-1] == ["idled"], 5)
        t = time.monotonic() - t0
        idled = bar("idle-told screen").split()[-2:-1]
        check(wrote == "wrote" and ok and idled == ["idled"] and t >= 0.4, f"{renderer}: the bar stops it: {r}, and the screen's time runs from then: {idled} after {t * 1000:.0f} ms (T868)")
        bar("idle-drop screen")

        # The stop is the app's, while any connection of its is there: a new
        # window, a second connection, another sandbox of it, and the first
        # one's going. Another app is not stopped, and its going changes nothing.
        film("toplevel 210 160 5533aa")
        film("keep-awake on")
        film("frame 1000")
        ok, r = comes({FILM: True}, False)
        check(ok and len(windows_of(FILM)) == 2, f"{renderer}: the stop holds for the app's next window: {r}, {len(windows_of(FILM))} windows (T868)")
        second = inside(film_box)
        second("frame 1000")
        third = inside(box("film-2", FILM))
        third("frame 1000")
        ok, r = comes({FILM: True}, False)
        n = len(windows_of(FILM))
        film.close()
        second.close()
        went = bool(wait_for(lambda: len(windows_of(FILM)) == 1, 5))
        ok2, r2 = comes({FILM: True}, False)
        check(ok and n == 4 and went and ok2 and stops() == 1, f"{renderer}: and for its next connections: {r}, {n} windows, also when the first have gone: {r2} (T868)")
        film = third
        slides_box = box("slides", SLIDES)
        slides = inside(slides_box)
        ok, r = comes({FILM: True, SLIDES: False}, True)
        slides.close()
        ok2, r2 = comes({FILM: True}, False)
        check(ok and ok2 and stops() == 1, f"{renderer}: another app is not stopped: {r}, and when it goes the stop holds: {r2} (T868)")
        slides = inside(slides_box)
        then({FILM: True, SLIDES: False}, True)
        say("stop", SLIDES)
        both, r = comes({FILM: True, SLIDES: True}, False)
        say("allow", FILM)
        one, r2 = comes({FILM: False, SLIDES: True}, True)
        check(both and one, f"{renderer}: both stopped, nothing keeps it on: {r}; one allowed again: {r2} (T868)")

        # What it says of an app that asks for nothing is ignored.
        before = stops()
        for app in ("org.example.Nobody", "", "\n", "a" * 400):
            say("stop", app)
        time.sleep(0.2)
        r = told(), stops()
        check(before == 1 and r == ({FILM: False, SLIDES: True}, 1), f"{renderer}: a stop of an app that asks for nothing is none: {r} (T868)")
        # One that is stopped may be allowed when it asks for nothing now.
        slides("keep-awake off")
        ok, r = comes({FILM: False}, True)
        say("allow", SLIDES)
        left = stops_are(0)
        slides("keep-awake on")
        ok2, r2 = comes({FILM: False, SLIDES: False}, True)
        check(ok and left and ok2, f"{renderer}: a stopped app that asks for nothing now: {r}, is allowed again: {r2} (T868)")

        # Many in one go: nothing waits for them, each is done, and the last
        # one on an app holds. (The last of all is on the other app.)
        many = [("allow", FILM), ("stop", FILM)] * 300 + [("stop", SLIDES)]
        many = "".join(json.dumps({"awake": w, "id": app}) + "\n" for w, app in many)
        n = len(lines(bar))
        t0 = time.monotonic()
        wrote = bar("feed-write " + many.encode().hex())
        ask(ctl, {"cmd": "frames"})
        t = time.monotonic() - t0
        ok, r = comes({FILM: True, SLIDES: True}, False)
        whole = time.monotonic() - t0
        n = len(lines(bar)) - n
        check(wrote == "wrote" and ok and t < 1 and whole < 2 and n < 20,
              f"{renderer}: 601 lines in one go: the last hold: {r} after {whole * 1000:.0f} ms, the compositor answers in {t * 1000:.0f} ms, and says {n} lines back (T868)")

        # Its last connection gone, it is not stopped any more, whatever else
        # of it is there: its sandboxes are open.
        still = stops()
        film.close()
        left = stops_are(1)
        film = inside(film_box)
        ok, r = comes({FILM: False, SLIDES: True}, True)
        check(still == 2 and left and ok and not refuses(film_box), f"{renderer}: a stop ends with the app's last connection ({still} stops before): {r} (T868)")
        # And no sooner: its sandbox takes nobody any more, and it is connected.
        say("stop", FILM)
        then({FILM: True, SLIDES: True}, False)
        film_box.close()
        ended = bool(wait_for(lambda: refuses(film_box), 5))
        film("keep-awake off")
        then({SLIDES: True}, False)
        film("keep-awake on")
        ok, r = comes({FILM: True, SLIDES: True}, False)
        still = stops()
        film.close()
        left = stops_are(1)
        check(ended and ok and still == 2 and left, f"{renderer}: a stop holds for a program whose sandbox has ended: {r}, {still} stops, and goes with it (T868)")
        film_box = box("film-3", FILM)
        film = inside(film_box)
        then({FILM: False, SLIDES: True}, True)

        # Only what is seen: covered whole, hidden; and one column of it left.
        slides("unmap")
        then({FILM: False}, True)
        for what, end, again in (("covered whole", lambda: bar(f"layer cover overlay {SIZE[0]} {SIZE[1]} 202020 anchor=tblr"), lambda: bar("layer-destroy cover")),
                                 ("hidden", lambda: film("unmap"), lambda: film("remap"))):
            end()
            ok, r = comes({}, False)
            again()
            ok2, r2 = comes({FILM: False}, True)
            check(ok and ok2, f"{renderer}: a window that is {what} does not keep the screen on: {r}; seen again it does: {r2} (T868)")
        w = next(w for w in windows_of(FILM) if w["mapped"])
        x, y = w["x"] + w["width"] - 1, w["y"] + w["height"] // 2

        def seen():
            """The column left to see, and the one beside it under the cover."""
            _, _, rows = png_rgba(ask(ctl, {"cmd": "picture"})["png"])
            return pixel(rows, x, y), pixel(rows, x - 1, y)

        bar(f"layer cover overlay {x} {SIZE[1]} 202020 anchor=tl")
        covered = wait_for(lambda: close(seen()[1], (0x20, 0x20, 0x20)), 5)
        time.sleep(0.3)
        r = told(), on()
        check(covered and not close(seen()[0], (0x20, 0x20, 0x20)) and not close(seen()[0], BG) and r == ({FILM: False}, True),
              f"{renderer}: with one column of it left to see, it does: {r}, {seen()} (T868)")
        bar("layer-destroy cover")

        # A program of the person's is the app its unit is named after, as one
        # started in a terminal is the terminal.
        film.close()
        then({}, False)
        unit("app-org.example.Term-1.scope")
        one = window(cenv)
        ok, r = comes({TERM: False}, True)
        say("stop", TERM)
        ok2, r2 = comes({TERM: True}, False)
        check(ok and ok2, f"{renderer}: a program outside a sandbox is the app of its unit: {r}, and is stopped as that: {r2} (T868)")
        # Another unit of it is the same app, while one of the two is connected.
        unit("app-org.example.Term-2.scope")
        two = window(cenv, asks=False)
        one.close()
        then({}, False)
        two("keep-awake on")
        ok, r = comes({TERM: True}, False)
        still = stops()
        two.close()
        left = stops_are(1)
        three = window(cenv)
        ok2, r2 = comes({TERM: False}, True)
        check(ok and still == 2 and left and ok2, f"{renderer}: the stop holds for what another unit of it runs: {r}, {still} stops; with the last one gone it counts when it is back: {r2} (T868)")
        three.close()
        then({}, False)
        # A unit named after an app that the image has not is no part of the
        # app that a sandbox calls so.
        talk = inside(box("talk", TALK))
        then({TALK: False}, True)
        say("stop", TALK)
        ok, r = comes({TALK: True}, False)
        still = stops()
        unit("app-org.example.Talk-1.scope")
        other = window(cenv, asks=False)
        talk.close()
        left = stops_are(1)
        check(ok and still == 2 and left, f"{renderer}: a program in a unit with a sandboxed app's name does not hold its stop: {r}, {still} stops (T868)")
        other.close()
        then({}, False)

        # Nobody the person could be told of: not counted, one line of the log.
        for what, start_it in (("in no unit of an app", lambda: unit("run-u7.scope") and window(cenv)),
                               ("in the unit of an app that is not installed", lambda: unit("app-org.example.Gone-1.scope") and window(cenv)),
                               ("in a sandbox that gave no id", lambda: inside(box("no-id", ""))),
                               ("in a sandbox that gave no app's id", lambda: inside(box("odd-id", "Film")))):
            n = count("not counted, no installed app is known for it")
            pr = start_it()
            pr("keep-awake on")
            pr("frame 1000")
            time.sleep(0.1)
            r = told(), on(), count("not counted, no installed app is known for it") - n
            check(r == ({}, False, 1), f"{renderer}: a program {what} does not keep the screen on, and the log says so once: {r} (T868)")
            pr.close()

        # An app has 64 surfaces that ask, and no more.
        crowd = inside(film_box, asks=False)
        # (The other app's hidden window asks still.)
        before = ask(ctl, {"cmd": "test_idle"})["keepers"]
        crowd("keep-awake many 64")
        crowd("keep-awake on")
        crowd("frame 1000")
        r = told(), on(), ask(ctl, {"cmd": "test_idle"})["keepers"] - before, count("one more is not counted")
        crowd("keep-awake off")
        crowd("keep-awake many 63")
        crowd("keep-awake on")
        ok, r2 = comes({FILM: False}, True)
        check(r == ({}, False, 64, 1) and ok, f"{renderer}: the 65th surface of an app that asks is not counted: {r}; the 64th is: {r2} (T868)")
        # A request that was one too many, and a later one for the same surface
        # that counts: the end of the first is not the end of the second.
        crowd("keep-awake off")
        then({}, False)
        crowd("keep-awake many 64")
        crowd("keep-awake on")
        crowd("keep-awake drop 0")
        crowd("frame 1000")
        r = told(), on()
        crowd("keep-awake on")
        ok, r2 = comes({FILM: False}, True)
        crowd("keep-awake drop 63")
        crowd("frame 1000")
        time.sleep(0.2)
        r3 = told(), on()
        check(r == ({}, False) and ok and r3 == ({FILM: False}, True), f"{renderer}: of two requests for a surface the one that counts holds when the other ends: {r}, {r2}, {r3} (T868)")
        crowd.close()

        # The bar says something else: it is not heard any more, so no app may
        # be stopped, and none keeps the screen on. It still reads. What it said
        # together with it is not done (below: still stopped).
        slides("remap")
        film = inside(film_box)
        ok, r = comes({FILM: False, SLIDES: True}, True)
        bar("feed-write " + (json.dumps({"awake": "allow", "id": SLIDES}) + "\nx\n").encode().hex())
        ok2, r2 = comes({}, False)
        film("title after")
        reads = bool(wait_for(lambda: (lines(bar)[-1].get("focus") or {}).get("title") == "after", 5))
        wrote = say("allow", SLIDES)
        check(ok and ok2 and reads and wrote.startswith("refused") and count("says a line that is not known on its feed") == 1,
              f"{renderer}: after a line that is none the bar is not heard ({wrote}) and no app counts: {r}, then {r2}; it still reads its feed: {reads} (T868)")

        # Started again it is, with what was stopped before.
        bar("exit 1 again")
        bar.close()
        bar = ShellProbe(listeners["bar"])
        ok, r = comes({FILM: False, SLIDES: True}, True)
        check(ok and lines(bar)[0] == {"feed": 1}, f"{renderer}: a bar that starts again is told all of it, the stops too: {r} (T868)")
        # A bar that restarts for no fault of its feed is no fault of the feed.
        n = count("on its feed")
        bar("exit 1 again")
        bar.close()
        bar = ShellProbe(listeners["bar"])
        ok, r = comes({FILM: False, SLIDES: True}, True)
        check(ok and count("on its feed") == n, f"{renderer}: one that ends and starts is said nothing of but that: {r}, {count('on its feed') - n} lines (T868)")

        # While it is away, nobody can be told or stop an app: none counts.
        # (Its third end in a row: 400 ms.) Back, it is told what is then.
        bar("exit 1 again")
        away = bool(wait_for(lambda: not on(), 0.3, 0.01))
        slides("keep-awake off")
        bar.close()
        bar = ShellProbe(listeners["bar"])
        ok, r = comes({FILM: False}, True)
        never = all(a["id"] != SLIDES for l in lines(bar) for a in l.get("awake", []))
        check(away and ok and never, f"{renderer}: while the bar is away no app keeps the screen on ({away}); back, it does, and what changed meanwhile is told: {r}, {never} (T868)")
        slides("keep-awake on")
        then({FILM: False, SLIDES: True}, True)

        # It runs and reads nothing: what it shows is not what is.
        before = count("has not read its feed")
        film("title unread")
        early = on()
        t0 = time.monotonic()
        off = bool(wait_for(lambda: not on(), 5))
        t = time.monotonic() - t0
        n = count("has not read its feed") - before
        ok, r = comes({FILM: False, SLIDES: True}, True)
        check(early and off and t > 1 and n == 1 and ok, f"{renderer}: a bar that reads nothing for 1.5 s: no app keeps the screen on after {t:.1f} s, {n} line of the log; once it has read, it does: {r} (T868)")

        # Its last word is done, also when it ends right after it: more than is
        # read in a turn, and its end, all there when the compositor looks.
        many = "".join(json.dumps({"awake": w, "id": FILM}) + "\n" for w in ("allow",) * 200 + ("stop",))
        comp.send_signal(signal.SIGSTOP)
        try:
            wrote = bar("feed-write " + many.encode().hex())
            bar("exit 1 again")
            time.sleep(0.2)
        finally:
            comp.send_signal(signal.SIGCONT)
        bar.close()
        bar = ShellProbe(listeners["bar"])
        ok, r = comes({FILM: True, SLIDES: True}, False)
        check(wrote == "wrote" and ok, f"{renderer}: what the bar says last before it ends is done: {r} (T868)")
        say("allow", FILM)
        then({FILM: False, SLIDES: True}, True)
        bar("exit 69 enough")
        time.sleep(0.3)
        check(not on(), f"{renderer}: with the bar left stopped no app keeps the screen on: {on()} (T868)")
    finally:
        for p in (bar, late, *probes, *boxes):
            if p:
                p.close()
        for l in listeners.values():
            l.close()
        stop(comp, log)



def copied_types(renderer, target, work):
    """A copy's list of types is bounded (src/copied.rs): the first ones are
    kept, whether it is copied or dragged, and it pastes as before."""
    rt = os.path.join(work, renderer + "-copied-types")
    os.mkdir(rt, 0o700)
    comp, ctl, cenv, log = start(renderer, target, rt, "wayland-copied-types", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"})
    probes = []
    try:
        a, b = (Probe(target, cenv) for _ in range(2))
        probes += [a, b]
        for pr in (a, b):
            pr("toplevel 300 200 3355aa")
            pr("clipboard")
        windows = ask(ctl, {"cmd": "windows"})["windows"]

        def told(i, types):
            """What the second window is told of the first's copy, and what it pastes."""
            ask(ctl, {"cmd": "test_focus", "id": windows[0]["id"]})
            a(types)
            a(f"copy {i}")
            ask(ctl, {"cmd": "test_focus", "id": windows[1]["id"]})
            r = b("told-types")
            asked = b("paste")
            a("told-types")  # (it reads its events)
            return r, b("pasted") if asked == "asked" else asked

        for i, (what, types, want) in enumerate((
                ("a list of 30 types of 40 letters is told whole", "types 29 40", "30 types 1170 bytes first text/plain last x/28"),
                ("of 256 types all are", "types 255 20", "256 types 5110 bytes first text/plain last x/254"),
                ("of 257 the first 256", "types 256 20", "256 types 5110 bytes first text/plain last x/254"),
                ("of 1,000 types the first 256", "types 999 20", "256 types 5110 bytes first text/plain last x/254"),
                # (30 KB: a client's library gives up on much more than its socket takes at once.)
                ("of 150 types with names of 200 letters, the first ones up to 16 KiB", "types 149 200", "82 types 16210 bytes first text/plain last x/80"))):
            r = told(i, types)
            check(r == (want, f"text {i}"), f"{renderer}: what is copied: {what}, and it pastes: {r} (T1008)")

        # The same of a drag, over the other window.
        ask(ctl, {"cmd": "test_focus", "id": windows[0]["id"]})
        w = [next(w for w in ask(ctl, {"cmd": "windows"})["windows"] if w["id"] == x["id"]) for x in windows]
        at = (w[0]["x"] + 5, w[0]["y"] + 5)
        n = int(a("pointer").split()[3])
        ask(ctl, {"cmd": "test_motion", "x": at[0], "y": at[1]})
        ask(ctl, {"cmd": "test_button", "x": at[0], "y": at[1], "state": "press", "still": True})
        wait_for(lambda: int(a("pointer").split()[3]) > n, 2)
        a("types 999 20")
        r = a("drag")
        over = (w[1]["x"] + w[1]["width"] - 5, w[1]["y"] + w[1]["height"] - 5)
        ask(ctl, {"cmd": "test_motion", "x": over[0], "y": over[1]})
        r = (r, b("told-types"))
        ask(ctl, {"cmd": "test_button", "x": over[0], "y": over[1], "state": "release", "still": True})
        check(r == ("ok", "256 types 5110 bytes first text/plain last x/254"), f"{renderer}: what is dragged: of 1,000 types the first 256: {r} (T1008)")
    finally:
        for p in probes:
            p.close()
        stop(comp, log)


def nobody_there(renderer, target, work):
    """T764: a piece of the shell is told when nobody has used the machine
    for the time it asks for, and at the first input again (idle.rs); what
    keeps the screen on holds that back while it is seen, and no longer. (Who
    may ask at all is in `sandboxed`. The devices are the check's stand-ins:
    which of a real one's events count is `of_the_person`, udev.rs.)"""
    rt = os.path.join(work, renderer + "-nobody-there")
    os.mkdir(rt, 0o700)
    sock = os.path.join(rt, "probe.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(sock)
    listener.listen(4)
    piece = f"{os.path.join(target, 'examples', 'probe-client')} --connect {sock}"
    comp, ctl, cenv, log = start(renderer, target, rt, "wayland-nobody-there", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"},
                                 ("--shell", piece, "--shell", piece))
    sh, film, person = None, None, None

    def told(name):
        """What the notice was told: [("idled", ms since it was asked for), ...]."""
        t = sh(f"idle-told {name}").split()
        return [] if t == ["-"] else list(zip(t[::2], map(int, t[1::2])))

    def words(name):
        return [w for w, _ in told(name)]

    def idle(*names):
        return all(words(n)[-1:] == ["idled"] for n in names)

    def awake():
        return ask(ctl, {"cmd": "test_idle"})["awake"]

    def move(x):
        return ask(ctl, {"cmd": "test_motion", "x": x, "y": 300})

    try:
        sh, film = ShellProbe(listener), ShellProbe(listener)

        # Its time from when it asked, not from the last input or the start.
        time.sleep(0.5)
        sh("idle-ask screen 400")
        sh("idle-ask light 400 input")
        wait_for(lambda: idle("screen", "light"), 5)
        r = told("screen") + told("light")
        check([w for w, _ in r] == ["idled"] * 2 and all(t >= 400 for _, t in r),
              f"{renderer}: asked for 400 ms with nobody there: each told once, not before: {r} (T764)")

        # Each kind of input is the person; then its time again.
        want = ["idled"]
        for what, reqs in (("the pointer moved", [{"cmd": "test_motion", "x": 300, "y": 300}]),
                           ("a key", [{"cmd": "test_key", "code": 30}]),
                           ("a click", [{"cmd": "test_click", "x": 300, "y": 300}]),
                           ("a scroll", [{"cmd": "test_scroll", "source": "wheel", "dy": 15, "v120_y": 120}]),
                           ("fingers laid on the touchpad", [{"cmd": "test_hold", "phase": "begin", "fingers": 2}, {"cmd": "test_hold", "phase": "end"}])):
            t0 = time.monotonic()
            ok = all(ask(ctl, q)["ok"] for q in reqs)
            wait_for(lambda: idle("screen", "light") and len(told("light")) > len(want), 5)
            t = time.monotonic() - t0
            want += ["resumed", "idled"]
            check(ok and words("screen") == want == words("light") and t >= 0.4,
                  f"{renderer}: {what}: told that someone is back, and that nobody is {t * 1000:.0f} ms after, each once (T764)")

        # What is no input: a window that opens under the pointer, the
        # keyboard given to one, the pointer's window moved from under it.
        person = Probe(target, cenv)
        person("toplevel 300 200 3355aa")
        w = wait_for(lambda: next((w for w in ask(ctl, {"cmd": "windows"})["windows"] if w["mapped"]), None), 5)
        ask(ctl, {"cmd": "test_focus", "id": w["id"]})
        person("frame 1000")
        person.close()
        person = None
        time.sleep(0.2)
        check(words("screen") == want and words("light") == want, f"{renderer}: a window that opens, takes the keyboard and goes is no input (T764)")
        sh("idle-drop screen")
        sh("idle-drop light")

        # The timer: while someone types it never wakes, and nobody is told;
        # once told, never.
        sh("idle-ask light 1000 input")
        sh("idle-ask screen 600000")
        r0, t0, gap, last = ask(ctl, {"cmd": "test_idle"}), time.monotonic(), 0, time.monotonic()
        while time.monotonic() - t0 < 3:
            ask(ctl, {"cmd": "test_key", "code": 30})
            now = time.monotonic()
            gap, last = max(gap, now - last), now
            time.sleep(0.05)
        r1, took = ask(ctl, {"cmd": "test_idle"}), time.monotonic() - t0
        if gap >= 0.9:
            print(f"    NOTE {renderer}: the check itself paused {gap:.2f} s between two keys: the wake-ups while typing are not judged")
        else:
            check(r1["wakes"] == r0["wakes"] and told("light") == [] and r1["asked"] == 2,
                  f"{renderer}: a key every 50 ms for {took:.1f} s with 1 s asked for: {r1['wakes'] - r0['wakes']} wake-ups, nobody told {told('light')} (T764)")
        wait_for(lambda: idle("light"), 5)
        sh("idle-drop screen")
        r0 = ask(ctl, {"cmd": "test_idle"})["wakes"]
        time.sleep(1.5)
        r1 = ask(ctl, {"cmd": "test_idle"})["wakes"]
        check(idle("light") and r0 == r1, f"{renderer}: once told, no wake-up: {r1 - r0} in 1.5 s (T764)")
        sh("idle-drop light")

        # The loop held up past the time while a key waits: the devices are
        # read before the timers, so the time runs from that key. (Told first,
        # it would be from about 900 ms on, not 1300.)
        with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as keys, socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as stall:
            for s in (keys, stall):
                s.settimeout(5)
                s.connect(ctl)
                s.sendall(b'{"cmd":"frames"}\n')
                s.makefile().readline()
            sh("idle-ask light 400 input")
            stall.sendall(b'{"cmd":"test_stall","ms":900}\n')
            time.sleep(0.2)
            keys.sendall(b'{"cmd":"test_key","code":30}\n')
            keys.makefile().readline()
        wait_for(lambda: idle("light"), 5)
        r = told("light")
        check(len(r) == 1 and r[0][1] >= 1300, f"{renderer}: a key that waits while the loop is held past the time is read first: {r} (T764)")
        sh("idle-drop light")

        # No time at all: told at once, and once after each input.
        sh("idle-ask now 0")
        wait_for(lambda: idle("now"), 5)
        move(305)
        wait_for(lambda: len(told("now")) >= 3, 5)
        r0 = ask(ctl, {"cmd": "test_idle"})["wakes"]
        time.sleep(0.3)
        r1 = ask(ctl, {"cmd": "test_idle"})["wakes"]
        check(words("now") == ["idled", "resumed", "idled"] and r0 == r1, f"{renderer}: asked for 0 ms: told at once, once after an input, and no loop ({r1 - r0} wake-ups): {told('now')} (T764)")
        sh("idle-drop now")

        # Kept awake by a window that is seen. It is not the person: who is
        # told that nobody is there stays told when it starts.
        sh("idle-ask screen 400")
        sh("idle-ask light 400 input")
        wait_for(lambda: idle("screen", "light"), 5)
        film("toplevel 200 150 aa5533")
        film("keep-awake on")
        on = bool(wait_for(awake, 5))
        time.sleep(0.2)
        check(on and words("screen") == words("light") == ["idled"], f"{renderer}: a film that starts with nobody there tells nobody that someone is back: {words('screen')} (T764)")

        def drop():
            film("exit 0 gone")
        ends = (("is covered", lambda: sh(f"layer cover overlay {SIZE[0]} {SIZE[1]} 202020 anchor=tblr"), lambda: sh("layer-destroy cover")),
                ("is hidden", lambda: film("unmap"), lambda: film("remap")),
                ("asks no longer", lambda: film("keep-awake off"), lambda: (film("keep-awake on"), film("keep-awake on"))),
                ("ends", drop, None))
        for what, end, again in ends:
            move(310)
            back = words("screen")[-1], words("light")[-1]
            wait_for(lambda: idle("light"), 5)
            time.sleep(0.5)
            held = words("screen")[-1]
            t0 = time.monotonic()
            end()
            wait_for(lambda: idle("screen"), 5)
            t = time.monotonic() - t0
            check(back == ("resumed", "resumed") and held == "resumed" and idle("screen", "light") and t >= 0.4 and not awake(),
                  f"{renderer}: a film keeps the screen on ({held}) and not what asks for input alone; once it {what} the screen's time runs, {t * 1000:.0f} ms (T764)")
            if again:
                again()
                check(bool(wait_for(awake, 5)) and idle("screen"), f"{renderer}: a film seen again keeps the screen on from the next time (T764)")

        # With no piece that says which app does it, none does (T868).
        b = Sandbox(rt, "app", os.path.join(rt, "wayland-nobody-there"), engine="org.example.Sandbox", app="org.example.Film")
        person = Probe(target, dict(cenv, WAYLAND_DISPLAY=b.path))
        person("toplevel 200 150 aa5533")
        person("keep-awake on")
        person("frame 1000")
        time.sleep(0.2)
        r = ask(ctl, {"cmd": "test_idle"})
        check(r["keepers"] == 1 and not r["awake"], f"{renderer}: an app that asks where no piece shows it keeps nothing awake: {r} (T868)")
        person.close()
        person = None
        b.close()

        # Never shown, it keeps nothing awake.
        film.close()
        film = ShellProbe(listener, 20)
        film("toplevel 200 150 aa5533 nobuffer")
        film("keep-awake on")
        move(320)
        wait_for(lambda: idle("screen", "light"), 5)
        check(idle("screen", "light") and not awake(), f"{renderer}: a surface that was never shown keeps nothing awake (T764)")
    finally:
        for p in (sh, film):
            if p:
                p.close()
        if person:
            person.close()
        listener.close()
        stop(comp, log)


def layer_first(renderer, target, work):
    """A layer surface's first buffer (the shell's pieces: the background
    is the first thing a session shows) gets its frame callback and its
    presentation feedback within a frame or two; and what a commit without
    damage, and one under a fullscreen window, get."""
    rt = os.path.join(work, renderer + "-layer-first")
    os.mkdir(rt, 0o700)
    sock = os.path.join(rt, "probe.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(sock)
    listener.listen(4)
    probe = os.path.join(target, "examples", "probe-client")
    comp, ctl, cenv, log = start(renderer, target, rt, "wayland-layer-first", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"},
                                 ("--shell", f"{probe} --connect {sock}"))
    sh, o = None, None
    try:
        sh = ShellProbe(listener)
        r = sh("layer bg background 0 0 202020 anchor=tblr first")
        got = sh("layer-first 1000 1 1")
        m = re.match(r"done (\d+) presented (\d+) discarded (\d+) after (-?\d+) (-?\d+)$", got)
        check(r == f"configured {SIZE[0]} {SIZE[1]}" and m and int(m[1]) >= 1 and (m[2], m[3]) == ("1", "0")
              and 0 <= int(m[4]) <= 50 and 0 <= int(m[5]) <= 50,
              f"{renderer}: a background's first buffer: its frame callback and `presented` within 50 ms (three frames): {got} (layer first frame)")
        # A commit without damage, nothing else changing.
        sh("layer-commit bg")
        got = sh("layer-first 500 2 2")
        print(f"    seen: a background's commit without damage: {got}", flush=True)
        m = re.match(r"done (\d+) presented (\d+) discarded (\d+)", got)
        check(m and int(m[1]) >= 2, f"{renderer}: a background's commit without damage still gets its frame callback: {got} (layer first frame)")
        # Under a fullscreen window: covered, with damage.
        o = Probe(target, cenv)
        o("toplevel 300 200 3355aa fullscreen")
        time.sleep(0.2)
        sh("layer-commit bg damage")
        got = sh("layer-first 1500 3 3")
        print(f"    seen: a background's commit under a fullscreen window: {got}", flush=True)
        m = re.match(r"done (\d+) presented (\d+) discarded (\d+) after (-?\d+)", got)
        check(m and int(m[1]) >= 3, f"{renderer}: a covered background still gets its frame callback within the throttle (1 s), the screen idle: {got} (layer first frame)")
        # Its last callback was sent at the commit without damage, more than
        # 200 ms before this commit: the wake is at that callback's second,
        # not a fresh second from now.
        check(m and 0 <= int(m[4]) < 900, f"{renderer}: and at its own deadline, not a fresh second later: {got} (D: C, the wake-up)")
    finally:
        for p in (sh, o):
            if p:
                p.close()
        stop(comp, log)
        listener.close()


def shell(renderer, target, work):
    """T241: the shell's processes, on connections the compositor makes;
    layer-shell there only; layer surfaces laid out; restarts."""
    rt = os.path.join(work, renderer + "-shell")
    os.mkdir(rt, 0o700)
    sock = os.path.join(rt, "probe.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(sock)
    listener.listen(4)
    probe = os.path.join(target, "examples", "probe-client")
    comp, ctl, cenv, log = start(renderer, target, rt, "wayland-shell", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"},
                                 ("--shell", f"{probe} --connect {sock}"))
    ordinary = []
    sh = None
    try:
        sh = ShellProbe(listener)
        o = Probe(target, cenv)
        ordinary.append(o)
        check(o("has zwlr_layer_shell_v1") == "no", f"{renderer}: an ordinary client is not offered layer-shell (T241)")
        check(sh("has zwlr_layer_shell_v1") == "yes", f"{renderer}: the shell process is offered layer-shell (T241)")

        def picture():
            r = ask(ctl, {"cmd": "picture"})
            return png_rgba(r["png"])[2]

        def win(probe_id):
            return next(w for w in ask(ctl, {"cmd": "windows"})["windows"] if w["id"] == probe_id)

        def newest():
            return max(ask(ctl, {"cmd": "windows"})["windows"], key=lambda w: w["id"])

        focused = lambda: [w["id"] for w in ask(ctl, {"cmd": "windows"})["windows"] if w["focused"]]

        # Background under a window, overlay over it.
        r = sh("layer bg background 0 0 202020 anchor=tblr")
        check(r == f"configured {SIZE[0]} {SIZE[1]}", f"{renderer}: a background anchored to four edges is given the output's size: {r} (T241)")
        o("toplevel 300 200 3355aa")
        a = newest()
        time.sleep(0.1)
        rows = picture()
        check(close(pixel(rows, a["x"] + 20, a["y"] + 20), (0x33, 0x55, 0xAA)), f"{renderer}: the window is drawn over the background (T241)")
        check(close(pixel(rows, 5, SIZE[1] - 5), (0x20, 0x20, 0x20)), f"{renderer}: the background is drawn where no window is: {pixel(rows, 5, SIZE[1] - 5)} (T241)")
        m = max(a["x"], a["y"]) + 10
        sh(f"layer ov overlay 60 60 ff00ff anchor=tl margin={m}")
        time.sleep(0.1)
        rows = picture()
        check(close(pixel(rows, m + 10, m + 10), (0xFF, 0x00, 0xFF)), f"{renderer}: an overlay is drawn over the window: {pixel(rows, m + 10, m + 10)} (T241)")
        sh("layer-destroy ov")
        time.sleep(0.1)
        rows = picture()
        check(close(pixel(rows, m + 10, m + 10), (0x33, 0x55, 0xAA)), f"{renderer}: a destroyed overlay is gone from the screen (T241)")

        # The two middle layers: a bottom-layer surface over the background
        # and under the window; a top-layer surface over the window and
        # under an overlay. Each straddles the window's top-left corner.
        corner = f"margin={a['y'] - 30},0,0,{a['x'] - 30}"
        sh(f"layer bot bottom 60 60 00aa00 anchor=tl {corner}")
        time.sleep(0.1)
        rows = picture()
        check(close(pixel(rows, a["x"] - 20, a["y"] - 20), (0x00, 0xAA, 0x00)), f"{renderer}: a bottom-layer surface is drawn over the background: {pixel(rows, a['x'] - 20, a['y'] - 20)} (T241)")
        check(close(pixel(rows, a["x"] + 20, a["y"] + 20), (0x33, 0x55, 0xAA)), f"{renderer}: a bottom-layer surface is drawn under the window: {pixel(rows, a['x'] + 20, a['y'] + 20)} (T241)")
        sh("layer-destroy bot")
        sh(f"layer tp top 60 60 aaaa00 anchor=tl {corner}")
        sh(f"layer ov2 overlay 10 10 ff00ff anchor=tl margin={a['y'] + 5},0,0,{a['x'] + 5}")
        time.sleep(0.1)
        rows = picture()
        check(close(pixel(rows, a["x"] + 25, a["y"] + 25), (0xAA, 0xAA, 0x00)), f"{renderer}: a top-layer surface is drawn over the window: {pixel(rows, a['x'] + 25, a['y'] + 25)} (T241)")
        check(close(pixel(rows, a["x"] + 10, a["y"] + 10), (0xFF, 0x00, 0xFF)), f"{renderer}: a top-layer surface is drawn under an overlay: {pixel(rows, a['x'] + 10, a['y'] + 10)} (T241)")
        sh("layer-destroy ov2")
        sh("layer-destroy tp")

        # On-demand keyboard: a press on the surface gives it the keys, a
        # press on a window gives them back.
        od = (SIZE[0] - 50, SIZE[1] - 50)
        sh(f"layer od top 40 40 00aaaa anchor=tl margin={od[1] - 20},0,0,{od[0] - 20} keyboard=ondemand")
        check(focused() == [a["id"]], f"{renderer}: an on-demand surface does not take the keyboard by mapping: {focused()} (T241)")
        s0, k0 = sh("keys"), o("keys")
        ask(ctl, {"cmd": "test_click", "x": od[0], "y": od[1]})
        ask(ctl, {"cmd": "test_key", "code": 30})
        s1, k1 = sh("keys"), o("keys")
        check(focused() == [] and s1.split()[1] == str(int(s0.split()[1]) + 1) and k1.split()[1] == k0.split()[1],
              f"{renderer}: a press on an on-demand surface gives it the keys: {focused()}, {s0}->{s1}, {k0}->{k1} (T241)")
        ask(ctl, {"cmd": "test_click", "x": a["x"] + 50, "y": a["y"] + 50})
        ask(ctl, {"cmd": "test_key", "code": 30})
        s2, k2 = sh("keys"), o("keys")
        check(focused() == [a["id"]] and k2.split()[1] == str(int(k1.split()[1]) + 1) and s2.split()[1] == s1.split()[1],
              f"{renderer}: a press on a window takes the keys back: {focused()}, {s1}->{s2}, {k1}->{k2} (T241)")
        sh("layer-destroy od")

        # A bar with an exclusive zone: new and maximized windows avoid it.
        r = sh("layer bar top 0 30 cc0000 anchor=tlr exclusive=30")
        check(r == f"configured {SIZE[0]} 30", f"{renderer}: a top bar is as wide as the output: {r} (T241)")
        o2 = Probe(target, cenv)
        ordinary.append(o2)
        o2("toplevel 200 100 aa5533 maximized")
        mx = newest()
        want = {"x": 0, "y": 30, "width": SIZE[0], "height": SIZE[1] - 30}
        check({k: mx[k] for k in want} == want, f"{renderer}: a maximized window fills the output less the bar: {mx} (T241)")
        o3 = Probe(target, cenv)
        ordinary.append(o3)
        o3("toplevel 100 500 5533aa")
        c = newest()
        check(c["y"] >= 30, f"{renderer}: a new window is placed below the bar: y {c['y']} (T241)")
        # A menu over the maximized window's top edge slides below the bar,
        # not under it: a window's popups are kept in the usable area (T535).
        t_menu = time.monotonic()
        r = o2("popup-up 60 20 22aa22")
        py = int(r.split()[2]) if r.startswith("ok ") else None
        check(py is not None and mx["y"] + py >= 30,
              f"{renderer}: a window's popup that would reach over the bar slides below it: {r}, at y {None if py is None else mx['y'] + py} (T535, {(time.monotonic() - t_menu) * 1000:.0f} ms)")
        o2("popup-destroy")
        sh("layer-destroy bar")
        o2("frame 500")
        mx2 = win(mx["id"])
        check((mx2["y"], mx2["height"]) == (0, SIZE[1]), f"{renderer}: with the bar gone, the maximized window is given the whole output: {mx2} (T241)")

        # An exclusive-keyboard overlay takes the keys and gives them back.
        check(focused() == [c["id"]], f"{renderer}: the newest window has the keyboard: {focused()} (T241)")
        k0, s0 = o3("keys"), sh("keys")
        sh("layer kb overlay 100 100 00ff00 keyboard=exclusive")
        check(focused() == [], f"{renderer}: an exclusive overlay takes the keyboard from the window: {focused()} (T241)")
        ask(ctl, {"cmd": "test_key", "code": 30})
        k1, s1 = o3("keys"), sh("keys")
        check(k1 == k0 and s1.split()[1] == str(int(s0.split()[1]) + 1), f"{renderer}: the key goes to the overlay, not the window: {k0}->{k1}, {s0}->{s1} (T241)")
        ask(ctl, {"cmd": "test_click", "x": c["x"] + 10, "y": c["y"] + c["height"] - 10})
        check(focused() == [], f"{renderer}: a click on a window does not take the keyboard from it: {focused()} (T241)")
        sh("layer-destroy kb")
        check(focused() == [c["id"]], f"{renderer}: the keyboard goes back to the window when the overlay goes: {focused()} (T241)")
        ask(ctl, {"cmd": "test_key", "code": 30})
        k2 = o3("keys")
        check(k2.split()[1] == str(int(k1.split()[1]) + 1), f"{renderer}: the window gets the keys again: {k1}->{k2} (T241)")

        # A killed shell process is started again each time, after a wait
        # twice as long (T809; the longest and the return to the first are
        # the unit test's). The rest of the desktop goes on. Its bar's space
        # is held while it is away: a window maximized in the gap still goes
        # below where the bar was, and nothing moves when the bar comes back;
        # when the process is left stopped (it exits 69), the space is
        # released.
        r = sh("layer menu-bar top 0 30 cc0000 anchor=tlr exclusive=30")
        o2("frame 500")
        check(win(mx["id"])["y"] == 30, f"{renderer}: the maximized window moves below a new bar: {win(mx['id'])} (T241)")
        o5 = None
        for n in range(1, 6):
            pid = int(sh("pid").split()[1])
            os.kill(pid, signal.SIGKILL)
            sh.close()
            t0 = time.monotonic()
            sh = ShellProbe(listener)
            away = round((time.monotonic() - t0) * 1000)
            least = 100 * 2 ** (n - 1)
            check(least - 20 <= away <= least + 900, f"{renderer}: shell process killed ({n} in a row): started again after {away} ms, {least} asked (T809)")
            check(ask(ctl, {"cmd": "frames"}).get("ok"), f"{renderer}: the compositor answers after shell death {n} (T241)")
            # The top window (one covered by another gets no frame callbacks).
            top = o5 or o3
            check(top("frame 1000") == "done 1", f"{renderer}: a window keeps its frames after shell death {n} (T241)")
            if n == 1:
                o5 = Probe(target, cenv)
                ordinary.append(o5)
                o5("toplevel 150 150 33aa55 maximized")
                g = newest()
                check((g["y"], g["height"]) == (30, SIZE[1] - 30), f"{renderer}: a window maximized while the bar's process is away goes below where the bar was: {g} (T241)")
                r = sh("layer menu-bar top 0 30 cc0000 anchor=tlr exclusive=30")
                o5("frame 500")
                g2 = win(g["id"])
                check((g2["y"], g2["height"]) == (30, SIZE[1] - 30), f"{renderer}: nothing moves when the bar comes back: {g2} (T241)")
            if n > 1:
                o2("frame 500")
                check(win(mx["id"])["y"] == 30, f"{renderer}: the bar's space is held after shell death {n}: {win(mx['id'])} (T241)")
            check(sh("has zwlr_layer_shell_v1") == "yes", f"{renderer}: the restarted shell process is offered layer-shell (T241)")
        sh("exit 69 enough")
        wait_for(lambda: win(mx["id"])["y"] == 0, 3)
        o2("frame 500")
        final = win(mx["id"])
        check((final["y"], final["height"]) == (0, SIZE[1]), f"{renderer}: when the process is left stopped, the bar's space is released: {final} (T241)")
        check(len(ask(ctl, {"cmd": "windows"})["windows"]) == 4, f"{renderer}: the windows are all still there (T241)")
    finally:
        for p in ordinary:
            p.close()
        if sh is not None:
            sh.close()
        stop(comp, log)

    # Exit status 69 asks not to be started again (its last line is
    # logged); and on the compositor's clean exit, its shell processes end.
    name = "wayland-shell2"
    cmdline = f"{probe} --connect {sock}"
    comp, ctl, cenv, log = start(renderer, target, rt, name, None, ("--shell", cmdline, "--shell", cmdline))
    try:
        quitter, stayer = ShellProbe(listener), ShellProbe(listener)
        quitter("exit 69 no shell surface can be had here")
        try:
            listener.settimeout(3)
            again = listener.accept()[0]
            again.close()
            restarted = True
        except OSError:
            restarted = False
        check(not restarted, f"{renderer}: a shell process that exits 69 is not started again (T241)")
        pid = int(stayer("pid").split()[1])
    finally:
        stop(comp, log)
        listener.close()
    text = open(os.path.join(rt, name + ".log")).read()
    check("no shell surface can be had here" in text, f"{renderer}: its last line is in the compositor's log (T241)")
    gone = wait_for(lambda: not os.path.exists(f"/proc/{pid}") or open(f"/proc/{pid}/stat").read().split(") ")[1][0] == "Z", 3)
    check(gone and comp.returncode == 0, f"{renderer}: on a clean exit (status {comp.returncode}) the shell process is ended (T241)")
    quitter.close()
    stayer.close()


def callback_times(renderer, target, work):
    """T609: what a client is told of a frame's time does not hold how long
    the compositor took to draw it (here 40 ms, as a slow blur would): the
    frame callback comes when the pass begins, and the presentation time is
    of then where no hardware says it. Also for a surface shown for the
    first time; and one that is uncovered gets its callback soon after."""
    rt = os.path.join(work, renderer + "-callback-times")
    os.mkdir(rt, 0o700)
    sock = os.path.join(rt, "probe.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(sock)
    listener.listen(4)
    probe = os.path.join(target, "examples", "probe-client")
    comp, ctl, cenv, log = start(renderer, target, rt, "wayland-callback-times", {"ROUGE_COMPOSITOR_TEST_DRAW_MS": "40"},
                                 ("--shell", f"{probe} --connect {sock}"))
    sh, probes = None, []
    try:
        sh = ShellProbe(listener)
        sh("layer bar top 0 30 202020 anchor=tlr first")
        got = sh("layer-first 1000 1 1")
        m = re.search(r"after (-?\d+) (-?\d+)$", got)
        check(m and 0 <= int(m[1]) <= int(m[2]) - 30,
              f"{renderer}: a new surface's callback comes when its first pass begins, at least 30 ms before the frame's end: {got} (T609)")
        a = Probe(target, cenv)
        probes.append(a)
        a("toplevel 200 150 3355aa")
        rows = []
        for _ in range(5):
            time.sleep(0.1)
            rows.append([float(x) for x in a("timed").split()[1::2]])
        # (The least of five: a loaded machine makes one late, never early.)
        callback, shown = (min(r[i] for r in rows) for i in (0, 1))
        check(0 <= callback <= 15 and 0 <= shown <= 15,
              f"{renderer}: a frame that takes 40 ms to draw: its callback {callback} ms after the commit, presented at {shown} (T609)")
        # Covered, it is told once a second; uncovered, at once again.
        top = Probe(target, cenv)
        probes.append(top)
        top("toplevel 300 200 aa3355 fullscreen")
        time.sleep(0.2)
        a("frame 1500")
        a.p.stdin.write("frame 1500\n")
        a.p.stdin.flush()
        time.sleep(0.2)
        early = select.select([a.p.stdout], [], [], 0)[0] != []
        t = time.monotonic()
        top.close()
        r = a.p.stdout.readline().strip()
        took = (time.monotonic() - t) * 1000
        check(not early and r == "done 1" and took < 400,
              f"{renderer}: a covered window's callback waits (came early: {early}), and comes {took:.0f} ms after it is uncovered: {r} (T609)")
    finally:
        for p in (sh, *probes):
            if p:
                p.close()
        stop(comp, log)
        listener.close()


def cascade(renderer, target, work):
    """New windows cascade from the centre by the first step no open
    window holds: a closed window frees its step."""
    rt = os.path.join(work, renderer + "-cascade")
    os.mkdir(rt, 0o700)
    comp, ctl, cenv, log = start(renderer, target, rt, "wayland-cascade")
    probes = []
    try:
        centre = ((SIZE[0] - 100) // 2, (SIZE[1] - 100) // 2)
        newest = lambda: max(ask(ctl, {"cmd": "windows"})["windows"], key=lambda w: w["id"])
        at = lambda: (newest()["x"], newest()["y"])

        def open_one():
            p = Probe(target, cenv)
            probes.append(p)
            p("toplevel 100 100 3355aa")
            return p

        def close_one(p):
            p.close()
            probes.remove(p)
            wait_for(lambda: len(ask(ctl, {"cmd": "windows"})["windows"]) == len(probes), 3)

        for _ in range(3):
            open_one()
        for p in list(probes):
            close_one(p)
        open_one()
        check(at() == centre, f"{renderer}: with no window open, a new window is at the centre: {at()} (cascade)")
        close_one(probes[0])
        first = open_one()
        open_one()
        check(at() == (centre[0] + 32, centre[1] + 32), f"{renderer}: the second window takes the first step: {at()} (cascade)")
        close_one(first)
        open_one()
        check(at() == centre, f"{renderer}: a new window takes the step a closed window freed: {at()} (cascade)")
    finally:
        for p in probes:
            p.close()
        stop(comp, log)


def session_ready(renderer, target, work):
    """T351: under systemd (NOTIFY_SOCKET), READY=1 is sent once every shell
    process is in (its first layer surface's first state committed, so its
    exclusive zone counts, or the painter's global bound), or at the bound
    (2 s from the compositor's start), whichever comes first. A window
    opened at READY is placed above a shell's zone. Here NOTIFY_SOCKET is a
    socket of the check's, and `systemctl` a stand-in that writes down what
    it is asked."""
    rt = os.path.join(work, renderer + "-ready")
    os.mkdir(rt, 0o700)
    bindir = os.path.join(rt, "bin")
    os.mkdir(bindir)
    calls = os.path.join(rt, "systemctl.calls")
    with open(os.path.join(bindir, "systemctl"), "w") as f:
        f.write(f'#!/bin/sh\necho "$*" >> {calls}\n')
    os.chmod(os.path.join(bindir, "systemctl"), 0o755)
    probe = os.path.join(target, "examples", "probe-client")
    tp = os.path.abspath(os.path.join(target, "examples", "test-painter"))
    BOUND, ZONE = 2.0, 32

    def case(name, shells, body):
        ns = os.path.join(rt, name + ".notify")
        note = socket.socket(socket.AF_UNIX, socket.SOCK_DGRAM)
        note.bind(ns)
        env = dict(os.environ, XDG_RUNTIME_DIR=rt, NOTIFY_SOCKET=ns, PATH=bindir + ":" + os.environ.get("PATH", ""),
                   ROUGE_COMPOSITOR_TEST_INPUT="1")
        env.pop("WAYLAND_DISPLAY", None)
        args = ["--no-shell-folders"]
        reserving = False
        for s in shells:
            if s == "--shell-reserving":
                reserving = True
                continue
            args += ["--shell-reserving" if reserving else "--shell", s]
            reserving = False
        log = open(os.path.join(rt, name + ".log"), "w")
        t0 = time.monotonic()
        comp = subprocess.Popen(
            [os.path.join(target, "rouge-compositor"), "--headless", "--size", f"{SIZE[0]}x{SIZE[1]}",
             "--renderer", renderer, "--socket", name, "--control", *args],
            env=env, stdout=log, stderr=subprocess.STDOUT)

        def ready(timeout):
            """The seconds from the compositor's start to READY=1, or None."""
            r, _, _ = select.select([note], [], [], max(timeout, 0))
            if not r:
                return None
            msg = note.recv(4096).decode(errors="replace")
            return time.monotonic() - t0 if "READY=1" in msg.split("\n") else None

        def lines(*words):
            text = open(os.path.join(rt, name + ".log"), errors="replace").read().splitlines()
            return [l for l in text if all(w in l for w in words)]

        ctl = os.path.join(rt, name + ".control")
        cenv = dict(env, WAYLAND_DISPLAY=name, PROBE_CONTROL=ctl)
        cenv.pop("NOTIFY_SOCKET")
        try:
            body(ready, lines, ctl, cenv, t0, name)
        finally:
            stop(comp, log)
            note.close()

    # (a) A shell process gives its zone late: READY only after its first
    # commit; a window opened at READY is placed above the zone.
    def late(ready, lines, ctl, cenv, t0, name):
        sock = os.path.join(rt, "late.sock")
        listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        listener.bind(sock)
        listener.listen(1)
        sh = pr = None

        def open_window():
            nonlocal pr
            pr = Probe(target, cenv)
            pr(f"toplevel 300 {SIZE[1] - 40} 3355aa")

        try:
            sh = ShellProbe(listener)
            check(sh("has zwlr_layer_shell_v1") == "yes", f"{renderer}: the late shell process is connected (T351)")
            early = ready(0.4 - (time.monotonic() - t0))
            check(early is None, f"{renderer}: no READY=1 while a shell process has not committed its layer surface: READY at {early} s (T351 a)")
            if early is not None:
                # READY came first: the window is opened at READY, as the
                # session's units do, before the zone.
                open_window()
            time.sleep(max(0.0, 0.4 - (time.monotonic() - t0)))
            before = time.monotonic() - t0
            r = sh(f"layer strip bottom 0 {ZONE} cc0000 anchor=blr exclusive={ZONE}")
            got = early if early is not None else ready(1.5)
            check(got is not None and before <= got < before + 1.0,
                  f"{renderer}: READY=1 comes with the shell's first commit: layer asked at {before:.2f} s ({r}), READY at {got} (T351 a)")
            if pr is None:
                open_window()
            w = window(ctl)
            bottom = w and w["y"] + w["height"]
            check(w is not None and bottom <= SIZE[1] - ZONE,
                  f"{renderer}: a window opened at READY lies above the shell's zone: bottom {bottom}, zone from {SIZE[1] - ZONE} (T351 a)")
            calls_text = open(calls).read() if os.path.exists(calls) else ""
            check(f"set-environment WAYLAND_DISPLAY={name}" in calls_text,
                  f"{renderer}: WAYLAND_DISPLAY is in the manager's environment by READY: {calls_text.strip()!r} (T351 a)")
        finally:
            if pr:
                pr.close()
            if sh:
                sh.close()
            listener.close()

    case("ready-late", [f"{probe} --connect {os.path.join(rt, 'late.sock')}"], late)

    # (f) The image's case (kit's shell surface, read on the remote machine):
    # the first commit and the first buffer carry no zone (Neutral), the zone
    # comes on a later commit, after the client's first layout. A piece that
    # says it reserves space (--shell-reserving, `reserves = yes`): READY
    # waits for the zone; a window opened at READY lies above it.
    def zone_later(ready, lines, ctl, cenv, t0, name):
        sock = os.path.join(rt, "zone-later.sock")
        listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        listener.bind(sock)
        listener.listen(1)
        sh = pr = None
        try:
            sh = ShellProbe(listener)
            asked = time.monotonic() - t0
            # Sent without waiting: the probe answers once the zone is in.
            sh.s.sendall(f"layer strip top 0 {ZONE} cc0000 anchor=blr exclusive={ZONE} zone-later=300\n".encode())
            got = ready(BOUND + 1 - (time.monotonic() - t0))
            pr = Probe(target, cenv)
            pr(f"toplevel 300 {SIZE[1] - 40} 3355aa")
            answer = sh("layer-size")
            check(got is not None and got >= asked + 0.3,
                  f"{renderer}: READY=1 waits for a zone that comes after the first commit and the first buffer: layer asked at {asked:.2f} s, "
                  f"its zone 0.3 s after its configure, READY at {got} s ({answer}) (T351 f)")
            w = window(ctl)
            bottom = w and w["y"] + w["height"]
            check(w is not None and bottom <= SIZE[1] - ZONE,
                  f"{renderer}: a window opened at READY lies above a zone given after the first buffer: bottom {bottom}, zone from {SIZE[1] - ZONE} (T351 f)")
            said = lines("READY=1 sent", "usable area")
            check(said and f"usable area 0,0 {SIZE[0]}x{SIZE[1] - ZONE}" in said[-1],
                  f"{renderer}: READY's line names the usable area with the zone: {said} (T351 f)")
        finally:
            if pr:
                pr.close()
            if sh:
                sh.close()
            listener.close()

    case("ready-zone-later", ["--shell-reserving", f"{probe} --connect {os.path.join(rt, 'zone-later.sock')}"], zone_later)

    # (g) A piece that says it reserves space and never sets a zone: READY
    # at the bound, with a warning that names it and why.
    def no_zone(ready, lines, ctl, cenv, t0, name):
        sock = os.path.join(rt, "no-zone.sock")
        listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        listener.bind(sock)
        listener.listen(1)
        sh = None
        try:
            sh = ShellProbe(listener)
            r = sh(f"layer strip top 0 {ZONE} cc0000 anchor=blr")
            early = ready(BOUND - 0.15 - (time.monotonic() - t0))
            check(early is None, f"{renderer}: a piece that reserves space and sets no zone holds READY=1 ({r}): READY at {early} s (T351 g)")
            got = early if early is not None else ready(1.5)
            check(got is not None and BOUND - 0.15 <= got < BOUND + 0.6, f"{renderer}: then READY=1 at the bound ({BOUND} s): at {got} s (T351 g)")
            warned = wait_for(lambda: lines("WARN", "not waited for", "reserves space, and no exclusive zone yet"), 2)
            check(warned, f"{renderer}: the warning names it and why: {lines('not waited for')} (T351 g)")
        finally:
            if sh:
                sh.close()
            listener.close()

    case("ready-no-zone", ["--shell-reserving", f"{probe} --connect {os.path.join(rt, 'no-zone.sock')}"], no_zone)

    # (h) A reserving piece whose zone comes after READY at the bound (seen
    # on a laptop with a slow disk: the strip's first frame 5.5 s after the
    # start, T361). The windows opened at READY were placed against the
    # whole screen; when the zone comes, a window nobody moved that is no
    # longer inside the usable area is placed again from its home as at a
    # change of scale: A, too tall now, fitted (asked its size); D, which
    # only overhangs, moved in at its size; B, moved by the person, left
    # where it is; C, inside, left alone, no configure sent.
    def zone_after(ready, lines, ctl, cenv, t0, name):
        sock = os.path.join(rt, "zone-after.sock")
        listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        listener.bind(sock)
        listener.listen(1)
        sh = None
        probes = []

        def wins():
            try:
                return {w["id"]: w for w in ask(ctl, {"cmd": "windows"})["windows"]}
            except Exception:
                return {}

        def new(line):
            pr = Probe(target, cenv)
            probes.append(pr)
            before = set(wins())
            pr(line)
            return pr, next((i for i in wins() if i not in before), None)

        def rect(w):
            return (w["x"], w["y"], w["width"], w["height"]) if w else None

        def inside(r, area):
            return bool(r) and r[0] >= area[0] and r[1] >= area[1] and r[0] + r[2] <= area[0] + area[2] and r[1] + r[3] <= area[1] + area[3]

        try:
            sh = ShellProbe(listener)
            # The strip declared, shown, its zone not yet in.
            declared = sh(f"layer strip bottom 0 {ZONE} cc0000 anchor=blr")
            got = ready(BOUND + 1 - (time.monotonic() - t0))
            check(got is not None and got >= BOUND - 0.15, f"{renderer}: a reserving piece whose zone is not in yet ({declared}): READY=1 at the bound: at {got} s (T361 h, ready)")
            pa, a = new(f"toplevel 300 {SIZE[1] - 20} 3355aa")
            pb, b = new("toplevel 200 100 55aa33")
            pc, c = new("toplevel 120 80 aa3355")
            pd, d = new(f"toplevel 200 {SIZE[1] - 40} 777777")
            w = wins()
            if b in w:
                x, y = w[b]["x"] + 10, w[b]["y"] + 10
                to = (40, SIZE[1] - 120)
                for code in (29, 125):
                    ask(ctl, {"cmd": "test_key", "code": code, "state": "press"})
                ask(ctl, {"cmd": "test_drag", "x": x, "y": y, "to_x": x + to[0] - w[b]["x"], "to_y": y + to[1] - w[b]["y"]})
                for code in (125, 29):
                    ask(ctl, {"cmd": "test_key", "code": code, "state": "release"})
            w0 = wins()
            c0 = pc("configures")
            a0 = pa("configures")
            d0 = pd("configures")
            r = sh(f"layer-zone strip {ZONE}")
            area = (0, 0, SIZE[0], SIZE[1] - ZONE)
            wait_for(lambda: lines("usable area is now", f"{SIZE[0]}x{SIZE[1] - ZONE}"), 3)
            for pr in (pa, pb, pc, pd):
                pr("frame 500")
            w1 = wins()
            c1 = pc("configures")
            a1 = pa("configures")
            d1 = pd("configures")
            ra0, ra = rect(w0.get(a)), rect(w1.get(a))
            na = int(a1.split()[1]) - int(a0.split()[1]) if a0.startswith("configures") and a1.startswith("configures") else None
            check((inside(ra, area) and ra[3] < ra0[3] and na == 1) if ra and ra0 else False,
                  f"{renderer}: a window nobody moved, {ra0}, taller than the room left when the zone comes after READY ({r}), is fitted into {area}, with one configure: {ra}, {na} configure(s) (T361 h, fitted)")
            rd0, rd = rect(w0.get(d)), rect(w1.get(d))
            check(rd0 and not inside(rd0, area) and inside(rd, area) and rd[2:] == rd0[2:] and d1 == d0,
                  f"{renderer}: a window nobody moved that only overhangs the zone, {rd0}, is moved inside at its size, no configure sent: {rd}; {d0}, then {d1} (T361 h, moved in)")
            rb0, rb = rect(w0.get(b)), rect(w1.get(b))
            check(rb0 and rb0[:2] == (40, SIZE[1] - 120) and rb == rb0,
                  f"{renderer}: a window the person moved over the zone's place stays where they put it: {rb0}, then {rb} (T361 h, moved by the person)")
            rc0, rc = rect(w0.get(c)), rect(w1.get(c))
            check(rc0 and inside(rc0, area) and rc == rc0 and c1 == c0,
                  f"{renderer}: a window still inside is left alone, no configure sent: {rc0}, then {rc}; {c0}, then {c1} (T361 h, inside)")
        finally:
            for pr in probes:
                pr.close()
            if sh:
                sh.close()
            listener.close()

    case("ready-zone-after", ["--shell-reserving", f"{probe} --connect {os.path.join(rt, 'zone-after.sock')}"], zone_after)

    # (b) A shell process that never makes a surface: READY at the bound,
    # not before and not much after, with a warning naming it.
    def never(ready, lines, ctl, cenv, t0, name):
        early = ready(BOUND - 0.15 - (time.monotonic() - t0))
        check(early is None, f"{renderer}: no READY=1 before the bound while a shell process makes nothing: READY at {early} s (T351 b)")
        got = early if early is not None else ready(1.5)
        check(got is not None and BOUND - 0.15 <= got < BOUND + 0.6, f"{renderer}: READY=1 at the bound ({BOUND} s): at {got} s (T351 b)")
        warned = wait_for(lambda: lines("WARN", "not waited for", "sleep 30"), 2)
        check(warned, f"{renderer}: a warning names the shell process not waited for: {lines('not waited for')} (T351 b)")

    case("ready-never", ["sleep 30"], never)

    # (c) No shell process: READY at once, as before.
    def none(ready, lines, ctl, cenv, t0, name):
        got = ready(1.5)
        check(got is not None and got < 0.5, f"{renderer}: with no shell process READY=1 comes at once: at {got} s (T351 c)")

    case("ready-none", [], none)

    # (d) The painter's rule: a piece that only binds the painter's global
    # (it makes no surface) does not hold READY to the bound.
    def painter_only(ready, lines, ctl, cenv, t0, name):
        got = ready(BOUND + 1)
        check(got is not None and got < BOUND - 0.5, f"{renderer}: a painter (no surface, the painter's global bound) does not hold READY=1 to the bound: at {got} s (T351 d)")
        check(not lines("not waited for"), f"{renderer}: no shell process left unwaited with a painter: {lines('not waited for')} (T351 d)")

    case("ready-painter", [f"{tp} --set a --color 3366cc"], painter_only)

    # (e) A shell process left stopped (it asks not to be started again) is
    # no longer waited for: READY before the bound.
    def stopped(ready, lines, ctl, cenv, t0, name):
        got = ready(BOUND + 1)
        check(got is not None and got < BOUND - 0.5, f"{renderer}: a shell process left stopped does not hold READY=1 to the bound: at {got} s (T351 e)")

    case("ready-stopped", ["sh -c 'exit 69'"], stopped)


def pieces(renderer, target, work):
    """T253: the shell's pieces from folders (README, "The shell's pieces
    from folders"). Each piece is the probe, which connects to our socket;
    which pieces started, and in which order, is read from the log. The
    folders are the check's own (--shell-folders, lowest first), which the
    rule on owners and modes does not cover (its unit test does)."""
    rt = os.path.join(work, renderer + "-pieces")
    os.mkdir(rt, 0o700)
    img, mach = (os.path.join(rt, d) for d in ("image", "machine"))
    for d in (img, mach):
        os.mkdir(d)
    sock = os.path.join(rt, "probe.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(sock)
    listener.listen(16)
    # A piece's program must be an absolute path (the workflow gives a relative --target).
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))

    def piece(folder, name, text):
        with open(os.path.join(folder, name + ".shell"), "w") as f:
            f.write(text)

    def cmd(tag):
        return f"command = {probe} --connect {sock} {tag}\n"

    piece(img, "background", cmd("from-image") + "order = 10\n")
    piece(mach, "background", "# the machine's own\n" + cmd("from-machine") + "order = 10\n")
    piece(img, "dock", cmd("dock") + "order = 30\n")
    piece(img, "menu-bar", cmd("menu-bar") + "order = 20\n")
    piece(img, "launcher", cmd("launcher"))
    piece(mach, "launcher", "\n")
    piece(img, "no-command", "order = 5\n")
    piece(mach, "missing-program", "command = /nonexistent/program --x\n")
    piece(img, "typo", cmd("typo") + "ordr = 3\n")
    with open(os.path.join(img, "notes.txt"), "w") as f:
        f.write(cmd("not-a-piece"))

    comp, ctl, cenv, log = start(renderer, target, rt, "wayland-pieces", None, ("--shell-folders", f"{img}:{mach}"))
    got = []
    try:
        listener.settimeout(5)
        try:
            while len(got) < 3:
                got.append(listener.accept()[0])
        except OSError:
            pass
        time.sleep(0.5)
    finally:
        stop(comp, log)
        for c in got:
            c.close()
    text = open(os.path.join(rt, "wayland-pieces.log")).read()
    started = [l for l in text.splitlines() if "started (pid" in l]
    names = [m.group(1) for m in (re.search(r"shell process `([^`]*)`", l) for l in started) if m]
    check(names == ["background", "menu-bar", "dock"] and len(got) == 3, f"{renderer}: the folders' pieces start, in order: {names}, {len(got)} connected (T253)")
    check(any("from-machine" in l for l in started) and not any("from-image" in l for l in started),
          f"{renderer}: the machine's file replaces the image's of the same name (T253)")
    check("launcher" not in names, f"{renderer}: an empty file in the later folder removes the piece (T253)")
    for bad in ("no-command", "missing-program", "typo"):
        lines = [l for l in text.splitlines() if bad in l and "skipped" in l]
        check(len(lines) == 1, f"{renderer}: a bad file ({bad}) is logged in one line and skipped: {lines} (T253)")
    check("not-a-piece" not in text, f"{renderer}: a file that does not end in .shell is not read (T253)")

    # Nothing under the user's control is read: a piece in the user's
    # config folder does not start, with the default folders.
    cfg = os.path.join(rt, "config")
    os.makedirs(os.path.join(cfg, "rouge", "shell.d"))
    piece(os.path.join(cfg, "rouge", "shell.d"), "background", cmd("user-folder"))
    comp, ctl, cenv, log = start(renderer, target, rt, "wayland-pieces2", {"XDG_CONFIG_HOME": cfg}, ("--socket", "wayland-pieces2"))
    try:
        listener.settimeout(3)
        try:
            listener.accept()[0].close()
            came = True
        except OSError:
            came = False
    finally:
        stop(comp, log)
    check(not came, f"{renderer}: a piece in the user's config folder is not started (T253)")
    listener.close()


def pieces_review(renderer, target, work):
    """T253, the outside reviews' points on the reader and on starting a
    piece (README, "The shell's pieces from folders"). Each check names its
    point (A1 to A5, B6 to B8, B10); B9 and the owner rules are unit tests."""
    rt = os.path.join(work, renderer + "-review")
    os.mkdir(rt, 0o700)
    img, mach, real = (os.path.join(rt, d) for d in ("image", "machine", "real"))
    for d in (img, mach, real):
        os.mkdir(d)
    linked = os.path.join(rt, "linked")
    os.symlink(real, linked)
    sock = os.path.join(rt, "probe.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(sock)
    listener.listen(16)
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))

    def piece(folder, name, text, mode="w"):
        with open(os.path.join(folder, name + ".shell") if isinstance(name, str) else os.path.join(folder.encode(), name), mode) as f:
            f.write(text)

    def cmd(tag, program=probe):
        return f"command = {program} --connect {sock} {tag}\n"

    def accept_all(n, timeout):
        got = []
        listener.settimeout(timeout)
        try:
            while len(got) < n:
                got.append(ShellProbe.__new__(ShellProbe))
                got[-1].s, _ = listener.accept()
                got[-1].buf = b""
        except OSError:
            got.pop()
        return got

    def lines_of(name):
        return open(os.path.join(rt, name + ".log"), errors="replace").read().splitlines()

    # --- The reader (one start, two folders, and a folder given as a link).
    piece(img, "keep", cmd("keep-image"))
    piece(mach, "keep", cmd("keep-machine") + "ordr = 1\n")                 # A1: bad, the image's stays
    piece(img, "comments", cmd("comments-image"))
    piece(mach, "comments", "# only a comment\n")                           # A4: bad, does not remove
    piece(real, "target", cmd("via-link"))
    os.symlink(os.path.join(real, "target.shell"), os.path.join(mach, "link.shell"))  # A2: a link is bad
    os.mkfifo(os.path.join(img, "fifo.shell"))                               # A2: a pipe, no hang
    piece(img, "big", cmd("big") + "#" * 5000 + "\n")                       # A2: over 4 KiB
    piece(img, "nbsp", cmd("nbsp").replace(" --connect", "\u00a0--connect"))  # A4: blanks are space and tab
    piece(img, "plus", cmd("plus") + "order = +10\n")                      # A4: order is digits only
    piece(img, b"bad\xffname.shell", cmd("not-utf8").encode(), "wb")         # A5: a name not UTF-8
    piece(img, "nothing", "")                                                # A5: removes nothing: no line
    piece(img, "gone", cmd("gone"))
    piece(mach, "gone", "\n")                                               # removes: one line
    if os.geteuid() != 0:
        noexec = os.path.join(rt, "probe-noexec")
        shutil.copy(probe, noexec)
        os.chmod(noexec, 0o070)                                              # A3: not executable by us
        piece(img, "noexec", cmd("noexec", noexec))
    comp, ctl, cenv, log = start(renderer, target, rt, "wayland-review", None,
                                 ("--shell-folders", f"{img}:{mach}:{linked}"))
    try:
        got = accept_all(3, 5)
    finally:
        stop(comp, log)
        for g in got:
            g.s.close()
    text = lines_of("wayland-review")
    started = [l for l in text if "started (pid" in l]
    check(len(got) == 2 and any("keep-image" in l for l in started),
          f"{renderer}: A1: a bad file in the later folder leaves the earlier good one: {len(got)} connected, {[l.split(': ', 1)[-1][-40:] for l in started]}")
    check(any("comments-image" in l for l in started) and any("machine/comments.shell: no `command`" in l for l in text),
          f"{renderer}: A4: a file of comments only is bad (no `command`) and does not remove")
    for name, why in (("link", "symbolic link"), ("fifo", "not a regular file"), ("big", "larger than"),
                      ("nbsp", "cannot be run"), ("plus", "`order`")):
        bad = [l for l in text if f"/{name}.shell" in l and "skipped" in l]
        check(len(bad) == 1 and why in bad[0], f"{renderer}: A2/A4: {name}.shell is bad ({why}), in one line: {bad}")
    check(any("linked" in l and "folder" in l and "skipped" in l for l in text) and not any("via-link" in l for l in started),
          f"{renderer}: A2: a folder given as a symbolic link is skipped")
    check(any("not UTF-8" in l and "skipped" in l for l in text), f"{renderer}: A5: a .shell name that is not UTF-8 is logged")
    check(not any("`nothing`" in l for l in text) and sum("`gone` removed" in l for l in text) == 1,
          f"{renderer}: A5: \"removed\" is logged only when there was a piece to remove")
    if os.geteuid() != 0:
        bad = [l for l in text if "/noexec.shell" in l and "skipped" in l]
        check(len(bad) == 1 and "not executable by this user" in bad[0], f"{renderer}: A3: a program this user cannot execute is a bad file: {bad}")
    else:
        print(f"UNJUDGED {renderer}: A3: running as root, which may execute any file with an execute bit")

    # --- B6, B7, B10 (the long line): a folder piece and a --shell one, with
    # variables planted in the compositor's environment.
    one = os.path.join(rt, "one")
    os.mkdir(one)
    piece(one, "envp", cmd("envp"))
    planted = {"NODE_OPTIONS": "--require=/nonexistent-t253.js", "LD_PRELOAD": "/nonexistent-t253.so", "KIT_T253": "1",
               "XDG_CONFIG_HOME": rt + "/cfg", "XDG_CACHE_HOME": rt + "/cache", "XDG_DATA_HOME": rt + "/data",
               "XDG_STATE_HOME": rt + "/state", "XDG_DATA_DIRS": rt + "/dirs"}
    bases = ("XDG_CONFIG_HOME", "XDG_CACHE_HOME", "XDG_DATA_HOME", "XDG_STATE_HOME")
    comp, ctl, cenv, log = start(renderer, target, rt, "wayland-env", planted,
                                 ("--shell-folders", one, "--shell", f"{probe} --connect {sock} shell"))
    try:
        got = accept_all(2, 10)
        answers = {}
        for g in got:
            who = "shell" if g("env KIT_T253") == "env KIT_T253 1" else "piece"
            answers[who] = {v: (lambda a: a.split(" ", 2)[2] if a.startswith("env ") else a)(g(f"env {v}")) for v in ("NODE_OPTIONS", "LD_PRELOAD", "XDG_RUNTIME_DIR", "PATH", "WAYLAND_DISPLAY", "XDG_DATA_DIRS", *bases)}
            answers[who]["stdin"] = g("stdin").removeprefix("stdin ")
            if who == "shell":
                answers[who]["spew"] = g("spew 10000")
        time.sleep(0.3)
    finally:
        stop(comp, log)
        for g in got:
            g.s.close()
    pa, sa = answers.get("piece", {}), answers.get("shell", {})
    check(pa.get("NODE_OPTIONS") == "-" and pa.get("LD_PRELOAD") == "-" and pa.get("XDG_RUNTIME_DIR") == rt
          and pa.get("PATH") == "/usr/bin" and pa.get("WAYLAND_DISPLAY") == "wayland-env",
          f"{renderer}: B6: a folder piece gets a clean environment: {pa}")
    check(all(pa.get(v) == planted[v] for v in bases) and pa.get("XDG_DATA_DIRS") == "-",
          f"{renderer}: B6: a folder piece sees the user's four base folders, not XDG_DATA_DIRS: {[pa.get(v) for v in (*bases, 'XDG_DATA_DIRS')]}")
    check(sa.get("NODE_OPTIONS") == planted["NODE_OPTIONS"], f"{renderer}: B6: a --shell line keeps the compositor's environment: {sa.get('NODE_OPTIONS')}")
    check(pa.get("stdin") == "/dev/null" and sa.get("stdin") == "/dev/null", f"{renderer}: B7: standard input is /dev/null: {pa.get('stdin')}, {sa.get('stdin')}")
    text = lines_of("wayland-env")
    check(any("Q" * 4000 in l and "(cut)" in l for l in text), f"{renderer}: B10: an over-long line of standard error is logged, cut")

    # --- B8: a child that started is never abandoned (test-only faults).
    def faulty(fault, name, then):
        folder = os.path.join(rt, "fault-" + fault)
        os.mkdir(folder)
        piece(folder, name, cmd(name))
        env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_FAULT": fault}
        comp, ctl, cenv, log = start(renderer, target, rt, "wayland-" + fault, env, ("--shell-folders", folder))
        try:
            result = then()
        finally:
            stop(comp, log)
        return result, lines_of("wayland-" + fault)

    def ours_alive():
        found = []
        for pid in os.listdir("/proc"):
            if pid.isdigit():
                try:
                    if sock.encode() in open(f"/proc/{pid}/cmdline", "rb").read():
                        found.append(pid)
                except OSError:
                    pass
        return found

    def after_watch():
        time.sleep(2.0)
        for g in accept_all(8, 0.2):
            g.s.close()
        return ours_alive()

    # Tried again at 0.1, 0.3, 0.7 and 1.5 s, then at 3.1 s (T809).
    alive, text = faulty("watch", "watched", after_watch)
    tries = [l for l in text if "could not watch" in l]
    waits = [int(m.group(1)) for m in (re.search(r"starting it again in (\d+) ms", l) for l in tries) if m]
    check(waits[:5] == [100, 200, 400, 800, 1600] and len(waits) == len(tries) <= 6 and alive == [],
          f"{renderer}: B8: a child whose watch cannot be set up is killed, reaped and counted, one line a try: waits {waits} ms in {len(tries)} lines, alive {alive}")

    def after_timer():
        g = accept_all(1, 10)
        if g:
            g[0]("exit 1 timer-test")
            g[0].s.close()
        time.sleep(1.0)
        return len(accept_all(1, 1))

    again, text = faulty("timer", "timed", after_timer)
    check(again == 0 and any("restart timer" in l and "left stopped" in l for l in text),
          f"{renderer}: B8: a restart that cannot be scheduled leaves the piece stopped, said in the log ({again} restarts)")

    def after_stderr():
        g = accept_all(1, 10)
        if not g:
            return "no connection"
        answer = g[0]("spew 300000", timeout=5)
        g[0].s.close()
        return answer

    answer, text = faulty("stderr", "noisy", after_stderr)
    check(answer is not None and answer.startswith("spewed") and any("standard error" in l and "not read" in l for l in text),
          f"{renderer}: B8: when its error output cannot be read, the child is not blocked on it: {answer!r}")

    # --- B10: a failed start never reports the previous run's last line.
    copy = os.path.join(rt, "probe-copy")
    shutil.copy(probe, copy)
    folder = os.path.join(rt, "lastline")
    os.mkdir(folder)
    piece(folder, "lastline", cmd("lastline", copy))
    comp, ctl, cenv, log = start(renderer, target, rt, "wayland-lastline", None, ("--shell-folders", folder))
    try:
        g = accept_all(1, 10)
        os.remove(copy)
        if g:
            g[0]("exit 1 first-run-line")
            g[0].s.close()
        time.sleep(1.5)
    finally:
        stop(comp, log)
    text = lines_of("wayland-lastline")
    first = [l for l in text if "ended (exit status: 1)" in l]
    failed = [l for l in text if "did not start" in l]
    check(len(first) == 1 and "first-run-line" in first[0] and len(failed) >= 2 and not any("first-run-line" in l for l in failed),
          f"{renderer}: B10: a failed start does not report the previous run's line: {first}, {failed}")
    listener.close()


def stage1(renderer, target, work):
    """T120 stage 1 (docs/window-frames.md): ping and pong, and the
    modifier drag that moves or resizes any window without its app. Each
    check names its point."""
    rt = os.path.join(work, renderer + "-stage1")
    os.mkdir(rt, 0o700)
    env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_PING_MS": "600"}
    comp, ctl, cenv, log = start(renderer, target, rt, "wayland-stage1", env)
    CTRL, LOGO = 29, 125
    p = Probe(target, cenv)
    try:
        p("toplevel 300 200 3355aa")
        w = window(ctl)
        mid = lambda w: (w["x"] + w["width"] / 2, w["y"] + w["height"] / 2)
        click = lambda x, y: ask(ctl, {"cmd": "test_click", "x": x, "y": y})
        keys = lambda state, *codes: [ask(ctl, {"cmd": "test_key", "code": c, "state": state}) for c in codes]
        drag = lambda x, y, dx, dy: ask(ctl, {"cmd": "test_drag", "x": x, "y": y, "to_x": x + dx, "to_y": y + dy})
        pings = lambda: int(p("pings").split()[1])
        buttons = lambda: int(p("pointer").split()[3])

        # Ping on an action; answering while the client reads its events.
        # The ping reaches the probe when the compositor next flushes: read
        # until it has come, to a bound (T355).
        click(*mid(w))
        time.sleep(0.3)
        wait_for(lambda: pings() >= 1, 3)
        n = pings()
        check(n == 1 and window(ctl).get("answering") is True,
              f"{renderer}: a press on a window pings its client, which answers: pings {n}, answering {window(ctl).get('answering')} (ping)")

        # No more than one ping a second.
        time.sleep(1.1)
        before = pings()
        for _ in range(10):
            click(*mid(w))
            time.sleep(0.05)
        time.sleep(0.2)
        wait_for(lambda: pings() - before >= 1, 3)
        n = pings() - before
        check(n == 1, f"{renderer}: ten presses in half a second send one ping: {n} (ping limit)")

        # A client that stops reading is marked within the delay, and
        # unmarked on its pong.
        time.sleep(1.1)
        p("freeze")
        t0 = time.monotonic()
        click(*mid(w))
        marked = wait_for(lambda: window(ctl).get("answering") is False, 3)
        took = time.monotonic() - t0
        check(marked and took < 0.6 + 0.5, f"{renderer}: a client that stops reading is marked not answering in {took:.2f} s (delay 0.6 s) (ping)")
        check(any("not answering" in l for l in open(os.path.join(rt, "wayland-stage1.log"))), f"{renderer}: and the log says so (ping)")
        p("thaw")
        check(wait_for(lambda: window(ctl).get("answering") is True, 2), f"{renderer}: its pong marks it answering again (ping)")

        # T357: a client that answers in time while the compositor itself is
        # held past the delay (a slow frame) is not marked: its pong, read
        # late, counts before the delay is judged.
        time.sleep(1.1)
        n0 = pings()
        late0 = sum(1 for l in open(os.path.join(rt, "wayland-stage1.log")) if "did not answer a ping" in l)
        click(*mid(w))
        ask(ctl, {"cmd": "test_stall", "ms": 1000})
        wait_for(lambda: pings() > n0, 3)
        n1 = pings()
        late1 = sum(1 for l in open(os.path.join(rt, "wayland-stage1.log")) if "did not answer a ping" in l)
        a = window(ctl).get("answering")
        check(n1 == n0 + 1 and a is True and late1 == late0,
              f"{renderer}: a pong sent in time while the compositor was held past the delay counts: pings {n0} -> {n1}, answering {a}, "
              f"'did not answer' lines {late0} -> {late1} (T357)")

        # T357: the frame drawn after a press is slow (held 1 s, past the
        # delay, test only): the press's ping still reaches the client at
        # once, so its pong in time counts, and a menu it opens with the
        # press's serial keeps its grab (CI's GLES runs lost it 3 times).
        # The client answers 100 ms after the ping comes, well within the
        # delay: so the verdict does not hang on whether its pong beats the
        # compositor's next turn once the hold ends.
        time.sleep(1.1)
        p("pong-delay 100")
        n0 = pings()
        late0 = late1
        ask(ctl, {"cmd": "test_click", "x": mid(w)[0], "y": mid(w)[1], "slow_frame_ms": 1000})
        g = p("popup 60 40 22aa22 grab last")
        wait_for(lambda: pings() > n0, 3)
        n1 = pings()
        late1 = sum(1 for l in open(os.path.join(rt, "wayland-stage1.log")) if "did not answer a ping" in l)
        p("popup-destroy")
        p("pong-delay 0")
        check(n1 == n0 + 1 and late1 == late0 and g == "ok done 0",
              f"{renderer}: after a press whose frame is slow, its ping is answered in time and a menu opened with its serial keeps its grab: "
              f"pings {n0} -> {n1}, 'did not answer' lines {late0} -> {late1}, menu {g} (T357)")

        # The modifier drag moves a window whose client never reads its events.
        p("freeze")
        w = window(ctl)
        keys("press", CTRL, LOGO)
        drag(*mid(w), 50, 40)
        keys("release", LOGO, CTRL)
        w2 = window(ctl)
        check((w2["x"] - w["x"], w2["y"] - w["y"]) == (50, 40),
              f"{renderer}: Control-Command-drag moves a window whose client does not read: by {(w2['x'] - w['x'], w2['y'] - w['y'])} (modifier drag)")
        p("thaw")
        b0 = buttons()

        # The modifier press does not reach the app; plain and Command-only presses do.
        keys("press", CTRL, LOGO)
        drag(*mid(w2), 0, 0)
        keys("release", LOGO, CTRL)
        b1 = buttons()
        check(b1 == b0, f"{renderer}: the modifier press and its release do not reach the app: {b1 - b0} button events (modifier drag)")
        click(*mid(w2))
        b2 = buttons()
        keys("press", LOGO)
        click(*mid(w2))
        keys("release", LOGO)
        b3 = buttons()
        check(b2 - b1 == 2 and b3 - b2 == 2 and window(ctl)["x"] == w2["x"],
              f"{renderer}: a plain press and a Command press without Control reach the app: {b2 - b1}, {b3 - b2} (modifier drag)")

        # A resize from the right edge, then from the bottom-left corner.
        w = window(ctl)
        keys("press", CTRL, LOGO)
        drag(w["x"] + w["width"] - 3, w["y"] + w["height"] / 2, 40, 0)
        keys("release", LOGO, CTRL)
        p("frame 500")
        r = window(ctl)
        check((r["width"], r["height"], r["x"]) == (w["width"] + 40, w["height"], w["x"]),
              f"{renderer}: a modifier drag at the right edge resizes from it: {r['width']}x{r['height']} at {r['x']} (resize)")
        keys("press", CTRL, LOGO)
        drag(r["x"] + 3, r["y"] + r["height"] - 3, -30, 20)
        keys("release", LOGO, CTRL)
        p("frame 500")
        time.sleep(0.2)
        c = window(ctl)
        check((c["width"], c["height"], c["x"], c["y"]) == (r["width"] + 30, r["height"] + 20, r["x"] - 30, r["y"]),
              f"{renderer}: from the bottom-left corner: {c['width']}x{c['height']} at {c['x']},{c['y']} (resize)")

        # A modifier move of a maximized window un-maximizes it.
        p("maximize")
        p("frame 500")
        m = window(ctl)
        keys("press", CTRL, LOGO)
        drag(m["x"] + 100, m["y"] + 100, 60, 50)
        keys("release", LOGO, CTRL)
        p("frame 500")
        time.sleep(0.2)
        u = window(ctl)
        # It is then at its saved size, under the pointer at the same
        # proportion across it as across the maximized window (T263).
        px, py = m["x"] + 160, m["y"] + 150
        under = u["x"] <= px < u["x"] + u["width"] and u["y"] <= py < u["y"] + u["height"]
        check(m.get("maximized") is True and u.get("maximized") is False and under,
              f"{renderer}: a modifier move of a maximized window un-maximizes it, under the pointer at {px},{py}: {m.get('maximized')} at {m['x']},{m['y']}"
              f" then {u.get('maximized')} at {u['x']},{u['y']} {u['width']}x{u['height']} (modifier drag)")

        # close ID sends the polite close. It reaches the probe when the
        # compositor next flushes, after the control socket has answered:
        # read until it has come, to a bound, then it is exactly one (T355).
        ask(ctl, {"cmd": "close", "id": c["id"]})
        wait_for(lambda: p("pings").split()[3] != "0", 3)
        seen = p("pings")
        check(seen.split()[3] == "1", f"{renderer}: close ID sends the app its close request: {seen} (close)")
    finally:
        p.close()
        stop(comp, log)


def painter(renderer, target, work):
    """T120 stage 2 (i): rouge_painter_v1 and the piece store, with the test
    painter (examples/test-painter.rs), after the outside reviews' smaller
    model: one painter, a violation is a protocol error, a set comes in at
    once when every piece shown is answered. Each check names its point
    (README, the table)."""
    rt = os.path.join(work, renderer + "-painter")
    os.mkdir(rt, 0o700)
    tp = os.path.abspath(os.path.join(target, "examples", "test-painter"))
    # The pointer starts off the output: its cursor is a piece on screen
    # (T312), and these checks count the pieces shown.
    env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_POINTER": "off"}
    BLUE, RED, GREY, BACK = (0x33, 0x66, 0xcc), (0xcc, 0x33, 0x33), (0x80, 0x80, 0x80), (40, 46, 58)
    # The fallback made in code: a plain bar, a disc, no title.
    FALLBACK = [(0xd8, 0xd8, 0xd8), GREY, BACK]
    shown = [  # kind, state, w, h, x, y
        (1, 0, 120, 24, 40, 40),   # bar_middle
        (3, 0, 20, 20, 200, 42),   # button: close
        (6, 0, 160, 24, 260, 40),  # title
    ]

    def show(ctl):
        for kind, state, w, h, x, y in shown:
            r = ask(ctl, {"cmd": "test_piece", "kind": kind, "state": state, "width": w, "height": h,
                          "text": "Title" if kind == 6 else "", "x": x, "y": y})
            assert r.get("ok"), r

    def colours(ctl):
        _, _, rows = png_rgba(ask(ctl, {"cmd": "picture"})["png"])
        return [pixel(rows, x + w // 2, y + h // 2) for _, _, w, h, x, y in shown]

    def all_of(ctl, c):
        return all(close(x, c) for x in colours(ctl))

    def lines(name, *words):
        text = open(os.path.join(rt, name + ".log"), errors="replace").read().splitlines()
        return [l for l in text if all(w in l for w in words)]

    def comp_with(name, *painters, extra_env=None):
        args = ["--no-shell-folders"]
        for pa in painters:
            args += ["--shell", f"{tp} {pa}"]
        return start(renderer, target, rt, name, dict(env, **(extra_env or {})), tuple(args))

    # --- One painter, nothing shown at its hello; then placed; then killed.
    comp, ctl, cenv, log = comp_with("wayland-paint1", "--set a --color 3366cc")
    p = Probe(target, cenv)
    try:
        check(p("has rouge_painter_manager_v1").endswith("no"), f"{renderer}: an ordinary client is not offered the painter's global (painter)")
        ok = wait_for(lambda: lines("wayland-paint1", "switched to set `a` (0 pieces"), 3)
        check(ok, f"{renderer}: a hello with nothing shown switches to the set at once (A3, empty)")
        show(ctl)
        placed = wait_for(lambda: all_of(ctl, BLUE), 5)
        check(placed, f"{renderer}: the painter's pieces are placed where asked: {colours(ctl)} (painter)")
        before = ask(ctl, {"cmd": "picture"})["png"]
        pid = int(re.search(r"started \(pid (\d+)\)", "\n".join(lines("wayland-paint1", "started (pid"))).group(1))
        os.kill(pid, signal.SIGKILL)
        time.sleep(0.05)
        during = ask(ctl, {"cmd": "picture"})["png"]
        wait_for(lambda: len(lines("wayland-paint1", "started (pid")) >= 2, 3)
        time.sleep(0.5)
        after = ask(ctl, {"cmd": "picture"})["png"]
        check(before == during == after, f"{renderer}: the painter killed and started again: every picture unchanged (painter)")
        # Wanted means on screen: with nothing shown, a new set needs nothing.
        ask(ctl, {"cmd": "test_piece_clear"})
    finally:
        p.close()
        stop(comp, log)

    # --- Each violation: a protocol error, one log line, the painter gone,
    # the compositor fine.
    for mode, code in (("wrong-size", "bad_size"), ("over-bound", "over_bound"), ("unasked", "unasked"),
                       ("bad-numbers", "bad_numbers"), ("bad-name", "bad_set_name"), ("hello-flood", "too_many_hellos"),
                       ("bind-twice", "already_bound")):
        name = "wayland-v-" + mode
        comp, ctl, cenv, log = comp_with(name, f"--set v --mode {mode}")
        try:
            show(ctl)
            got = wait_for(lambda: lines(name, "painter:", "protocol error"), 3) or []
            time.sleep(0.3)
            errs = lines(name, "painter:", "protocol error")
            starts = len(lines(name, "started (pid"))
            check(got and all(code in l for l in errs) and len(errs) <= starts and starts >= 2
                  and ask(ctl, {"cmd": "info"}).get("ok") is True,
                  f"{renderer}: {mode}: a protocol error `{code}`, one line a time, the painter gone and started again "
                  f"({len(errs)} lines, {starts} starts) (A2)")
        finally:
            stop(comp, log)

    # --- A pool made empty under the piece: refused, and nothing kept, over
    # many tries (24 painters, each started again and again).
    name = "wayland-v-truncate"
    comp, ctl, cenv, log = comp_with(name, *[f"--set t --mode truncate --wait {150 * i}" for i in range(24)])
    try:
        r = ask(ctl, {"cmd": "test_piece", "kind": 6, "state": 0, "width": 2048, "height": 128, "text": "T", "x": 0, "y": 0})
        wait_for(lambda: lines(name, "protocol error"), 5)

        def rss():
            with open(f"/proc/{comp.pid}/status") as f:
                return int(next(l for l in f if l.startswith("VmRSS:")).split()[1]) // 1024
        r0 = rss()
        wait_for(lambda: len(lines(name, "starting it again in")) >= 96 and len(lines(name, "protocol error")) >= 50, 40, 0.5)
        errs = lines(name, "protocol error")
        grew = rss() - r0
        check(r.get("ok") and len(errs) >= 50 and all("bad_pool" in l for l in errs) and grew < 24
              and ask(ctl, {"cmd": "info"}).get("ok") is True,
              f"{renderer}: a pool made empty under its piece: {len(errs)} protocol errors `bad_pool`, the compositor grew {grew} MiB (B6)")
    finally:
        stop(comp, log)

    # --- A second painter replaces the first: the first's late answers are
    # ignored; the new set comes all at once; the fallback before it.
    name = "wayland-paint-replace"
    comp, ctl, cenv, log = comp_with(name, "--set a --color 3366cc --slow 1500", "--set b --color cc3333 --wait 800 --slow 300")
    try:
        show(ctl)
        wait_for(lambda: all(close(c, f) for c, f in zip(colours(ctl), FALLBACK)), 1)
        got = colours(ctl)
        check(all(close(c, f) for c, f in zip(got, FALLBACK)), f"{renderer}: before the first piece, the fallback made in code: {got} (painter)")
        wait_for(lambda: lines(name, "replaces shell process 0"), 3)
        mixed = []
        end = time.monotonic() + 4
        while time.monotonic() < end and not lines(name, "switched to set `b`"):
            cs = colours(ctl)
            if not (all(close(c, f) for c, f in zip(cs, FALLBACK)) or all(close(c, RED) for c in cs)):
                mixed.append(cs)
            time.sleep(0.1)
        time.sleep(2.5)
        cs = colours(ctl)
        check(not mixed and all(close(c, RED) for c in cs) and not lines(name, "protocol error"),
              f"{renderer}: a new painter replaces the old, whose late answers are ignored, and its set comes all at once: "
              f"mixed {len(mixed)}, last {cs} (A1, painter)")
    finally:
        stop(comp, log)

    # --- What does not take the shown set's place: a set of which nothing
    # could be painted, and one its painter takes back (a hello of the set
    # shown).
    for mode, extra, said in (("fail", "", "could not paint"), ("back", " --back a", "cancelled")):
        name = "wayland-kept-" + mode
        comp, ctl, cenv, log = comp_with(name, "--set a --color 3366cc", f"--set b --color cc3333 --wait 1000 --mode {mode}{extra}")
        try:
            show(ctl)
            wait_for(lambda: all_of(ctl, BLUE), 5)
            got = wait_for(lambda: lines(name, "painter:", said), 5) or []
            time.sleep(1.0)
            escaped = mode != "fail" or any("on purpose\\nwith" in l for l in got)
            check(got and all_of(ctl, BLUE) and not lines(name, "protocol error") and not lines(name, "switched to set `b`") and escaped,
                  f"{renderer}: {mode}: the set shown stays: {got[:1]} (A3, A4)")
        finally:
            stop(comp, log)

    # --- One picture that does not come (T867): refused, or later than a
    # question stays open. It counts as answered: the set comes in whole but
    # for that one, over a set shown and as the first, and the painter is
    # asked for what is shown afterwards. A late picture is used when it
    # comes; a refused one is not asked for again.
    def later(ctl):
        """A piece shown now, that nothing was asked for before: its color
        once it is painted, or what it is after 3 s."""
        at = lambda: pixel(png_rgba(ask(ctl, {"cmd": "picture"})["png"])[2], 85, 132)
        ask(ctl, {"cmd": "test_piece", "kind": 1, "state": 1, "width": 90, "height": 24, "x": 40, "y": 120})
        wait_for(lambda: close(at(), RED), 3)
        return at()

    for how, mode in (("refused", "--mode fail-first --count 1"), ("late", "--mode late --first-delay 2500")):
        for over in (True, False):
            what = f"{how}, {'over a set shown' if over else 'the first set'}"
            name = f"wayland-one-{how}-{'over' if over else 'first'}"
            painters = (["--set a --color 3366cc"] if over else []) + [f"--set b --color cc3333 --wait 1000 {mode}"]
            comp, ctl, cenv, log = comp_with(name, *painters, extra_env={"ROUGE_COMPOSITOR_TEST_ASK_MS": "700"})
            try:
                show(ctl)
                if over:
                    wait_for(lambda: all_of(ctl, BLUE), 5)
                switched = wait_for(lambda: lines(name, "switched to set `b`"), 4)
                time.sleep(0.2)
                cs = colours(ctl)
                check(switched and close(cs[0], FALLBACK[0]) and all(close(c, RED) for c in cs[1:]),
                      f"{renderer}: {what}: the set comes in, the one picture its fallback: {switched and switched[0][-60:]} {cs} (T867)")
                ended = lines(name, "test-painter: disconnected")
                check(not ended, f"{renderer}: {what}: no painter lost its connection: {ended[-1:]} (T867)")
                if how == "late":
                    done = wait_for(lambda: all_of(ctl, RED), 4)
                    check(done and not lines(name, "protocol error"), f"{renderer}: {what}: it is used when it comes: {colours(ctl)} (T867)")
                c = later(ctl)
                check(close(c, RED), f"{renderer}: {what}: a piece shown afterwards is painted: {c} (T867)")
                if how == "refused":
                    n = len(lines(name, "could not paint"))
                    check(n == 1, f"{renderer}: {what}: it is asked for once: refused {n} times (T867)")
            finally:
                stop(comp, log)

    # Nothing in time, over a set shown: that one stays until there is a
    # picture to show, and every late picture is used.
    name = "wayland-all-late"
    comp, ctl, cenv, log = comp_with(name, "--set a --color 3366cc", "--set b --color cc3333 --wait 1000 --slow 1200",
                                     extra_env={"ROUGE_COMPOSITOR_TEST_ASK_MS": "500"})
    try:
        show(ctl)
        wait_for(lambda: all_of(ctl, BLUE), 5)
        wait_for(lambda: lines(name, "not answered in time"), 5)
        time.sleep(0.2)
        kept = all_of(ctl, BLUE)
        done = wait_for(lambda: all_of(ctl, RED), 6)
        check(kept and done and not lines(name, "protocol error"),
              f"{renderer}: every answer late: the set shown stays until one comes ({kept}), then all are used: {colours(ctl)} (T867)")
    finally:
        stop(comp, log)

    # No room for one of the pictures (the store cut to 14,000 bytes; the
    # title takes 15,360): the same.
    name = "wayland-no-room"
    comp, ctl, cenv, log = comp_with(name, "--set b --color cc3333 --wait 1000", extra_env={"ROUGE_COMPOSITOR_TEST_STORE_BYTES": "14000"})
    try:
        show(ctl)
        switched = wait_for(lambda: lines(name, "switched to set `b`"), 4)
        time.sleep(0.2)
        cs = colours(ctl)
        ask(ctl, {"cmd": "test_piece", "kind": 3, "state": 4, "width": 12, "height": 12, "x": 40, "y": 120})
        at = lambda: pixel(png_rgba(ask(ctl, {"cmd": "picture"})["png"])[2], 46, 126)
        wait_for(lambda: close(at(), RED), 3)
        check(switched and close(cs[0], RED) and close(cs[1], RED) and close(cs[2], FALLBACK[2]) and close(at(), RED),
              f"{renderer}: no room for one picture: the set comes in without it, and a piece shown afterwards is painted: {cs} {at()} (T867)")
    finally:
        stop(comp, log)

    # A refusal is remembered while its painter lives, also of a piece that
    # leaves the screen and comes back.
    name = "wayland-refused-back"
    comp, ctl, cenv, log = comp_with(name, "--set a --mode fail")
    try:
        show(ctl)
        wait_for(lambda: len(lines(name, "could not paint")) >= 3, 4)
        for _ in range(3):
            ask(ctl, {"cmd": "test_piece_clear"})
            time.sleep(0.2)
            show(ctl)
            time.sleep(0.3)
        n = len(lines(name, "could not paint"))
        check(n == 3, f"{renderer}: three refused pieces that leave the screen and come back three times are asked for once each: {n} refusals (T867)")
    finally:
        stop(comp, log)

    # Titles that change without end cannot hold every open question: a
    # painter that answers no title still paints a button at once.
    name = "wayland-titles"
    comp, ctl, cenv, log = comp_with(name, "--set b --color cc3333 --mode no-titles")
    try:
        wait_for(lambda: lines(name, "switched to set `b`"), 3)
        for turn in range(3):
            ask(ctl, {"cmd": "test_piece_clear"})
            for i in range(40):
                ask(ctl, {"cmd": "test_piece", "kind": 6, "state": 0, "width": 40, "height": 10, "text": f"{turn} {i}",
                          "x": 40 + (i % 10) * 70, "y": 300 + (i // 10) * 40})
        ask(ctl, {"cmd": "test_piece", "kind": 3, "state": 0, "width": 20, "height": 20, "x": 200, "y": 42})
        at = lambda: pixel(png_rgba(ask(ctl, {"cmd": "picture"})["png"])[2], 210, 52)
        ok = wait_for(lambda: close(at(), RED), 2)
        check(ok, f"{renderer}: with 120 titles asked and none answered, a button is painted at once: {at()} (T867)")
    finally:
        stop(comp, log)

    # --- Bound once for a client's whole life: after a destroy, and after
    # being replaced (the new painter's coming set untouched).
    name = "wayland-destroy-rebind"
    comp, ctl, cenv, log = comp_with(name, "--set a --mode destroy-rebind --exit-on-error 69")
    try:
        got = wait_for(lambda: lines(name, "protocol error already_bound"), 3)
        check(got, f"{renderer}: a painter that destroys its link and binds again is a protocol error `already_bound` (1)")
    finally:
        stop(comp, log)
    name = "wayland-replaced-rebind"
    comp, ctl, cenv, log = comp_with(name, "--set a --mode silent --rebind 2000 --exit-on-error 69",
                                     "--set b --color cc3333 --wait 800 --slow 600")
    try:
        show(ctl)
        ok = wait_for(lambda: lines(name, "switched to set `b`"), 6)
        time.sleep(0.3)
        check(lines(name, "shell process 0", "protocol error already_bound") and ok and all_of(ctl, RED)
              and not lines(name, "set `b`", "abandoned"),
              f"{renderer}: a replaced painter that binds again is a protocol error, and the new painter's set comes in untouched (1)")
    finally:
        stop(comp, log)

    # --- More pieces shown than questions may be open, the first answers
    # failing: every question freed asks the next, on a still screen.
    name = "wayland-forty"
    comp, ctl, cenv, log = comp_with(name, "--set a --color 3366cc --mode fail-first --count 32 --first-delay 1500")
    try:
        wait_for(lambda: lines(name, "switched to set `a`"), 3)
        forty = [(20 + i, 40 + (i % 10) * 70, 300 + (i // 10) * 40) for i in range(40)]
        for w, x, y in forty:
            ask(ctl, {"cmd": "test_piece", "kind": 1, "state": 0, "width": w, "height": 10, "x": x, "y": y})

        def last8():
            _, _, rows = png_rgba(ask(ctl, {"cmd": "picture"})["png"])
            return [pixel(rows, x + w // 2, y + 5) for w, x, y in forty[32:]]
        ok = wait_for(lambda: all(close(c, BLUE) for c in last8()), 5)
        check(ok, f"{renderer}: with 40 pieces shown and the first 32 answers failed, the last 8 are asked and placed: {last8()[:2]} (2)")
    finally:
        stop(comp, log)

    # --- Serials belong to a link; a second answer to one is dropped.
    name = "wayland-serials"
    comp, ctl, cenv, log = comp_with(name, "--set a --color 3366cc --mode twice", "--set a --wait 1500 --mode low-serial --exit-on-error 69")
    try:
        show(ctl)
        placed = wait_for(lambda: all_of(ctl, BLUE), 5)
        twice_ok = placed and not lines(name, "shell process 0", "protocol error")
        got = wait_for(lambda: lines(name, "shell process 1", "protocol error unasked"), 4)
        check(twice_ok, f"{renderer}: a second answer to a question is dropped without an error (4)")
        check(got, f"{renderer}: a piece for a serial asked of the painter before it is a protocol error `unasked` (4)")
    finally:
        stop(comp, log)

    # --- Wanted means on screen: with nothing shown, a new painter's set
    # needs nothing.
    name = "wayland-wanted"
    comp, ctl, cenv, log = comp_with(name, "--set a --color 3366cc", "--set b --wait 1200")
    try:
        show(ctl)
        wait_for(lambda: all_of(ctl, BLUE), 5)
        ask(ctl, {"cmd": "test_piece_clear"})
        ok = wait_for(lambda: lines(name, "switched to set `b` (0 pieces"), 4)
        check(ok, f"{renderer}: once nothing is shown, a new set asks for nothing and switches at once (A5)")
    finally:
        stop(comp, log)


def painter_front(renderer, target, work):
    """T867: more pieces than are painted (WANTED_MAX, 48): the pointer and
    the windows in front keep theirs, those furthest behind go without. 42
    windows with our bar, each with a title of its own (55 pieces)."""
    rt = os.path.join(work, renderer + "-painter-front")
    os.mkdir(rt, 0o700)
    tp = os.path.abspath(os.path.join(target, "examples", "test-painter"))
    env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1"}
    comp, ctl, cenv, log = start(renderer, target, rt, "wayland-front", env, ("--no-shell-folders", "--shell", f"{tp} --set s --styled"))
    probes = []
    try:
        for i in range(42):
            pr = Probe(target, cenv)
            probes.append(pr)
            pr("toplevel 300 200 3355aa")
            pr(f"title window {i}")
            pr("decoration server")
        ws = ask(ctl, {"cmd": "windows"})["windows"]
        w = next(w for w in ws if w["title"] == "window 41")
        # A place that is nobody's, for the pointer.
        px, py = next((x, y) for y in range(SIZE[1] - 60, 0, -20) for x in range(SIZE[0] - 60, 0, -20)
                      if not any(o["x"] - 40 < x < o["x"] + o["width"] + 40 and o["y"] - 70 < y < o["y"] + o["height"] + 40 for o in ws))
        ask(ctl, {"cmd": "test_motion", "x": px, "y": py})

        def seen():
            _, _, rows = png_rgba(ask(ctl, {"cmd": "picture"})["png"])
            x, y = w["x"], w["y"]
            return {"bar": pixel(rows, x + 66, y - 14), "close": pixel(rows, x + 15, y - 14), "title": pixel(rows, x + 182, y - 14),
                    "pointer": pixel(rows, px + 5, py + 5)}
        want = {"bar": (0x33, 0x66, 0xcc), "close": (0xcc, 0x88, 0x00), "title": (0x22, 0x22, 0x22), "pointer": cursor_color("default")}
        ok = wait_for(lambda: all(close(c, want[k]) for k, c in seen().items()), 5)
        got = seen()
        check(ok and w["focused"], f"{renderer}: with 42 titled windows, the front one and the pointer are painted: "
              + ", ".join(f"{k} {got[k]}" + ("" if close(got[k], want[k]) else f" not {want[k]}") for k in want) + " (T867)")
    finally:
        for pr in probes:
            pr.close()
        stop(comp, log)


def cpu_sample(pid):
    """Busy CPU time of the machine and of one process, and that process's
    wait for a core, all in seconds (Linux /proc)."""
    with open("/proc/stat") as f:
        v = [int(x) for x in f.readline().split()[1:]]
    busy = (sum(v) - v[3] - v[4]) / os.sysconf("SC_CLK_TCK")
    with open(f"/proc/{pid}/stat") as f:
        st = f.read().rsplit(")", 1)[1].split()
    own = (int(st[11]) + int(st[12])) / os.sysconf("SC_CLK_TCK")
    with open(f"/proc/{pid}/schedstat") as f:
        wait = int(f.read().split()[1]) / 1e9
    return time.monotonic(), busy, own, wait


def frame_verdict(ms, bound, free, waited, others_ms):
    """PASS, FAIL or UNJUDGED for the frame times `ms` against `bound`, their
    p95's (T586); with it the p95, and the excess: what must come off the
    slowest frames for the p95 to be inside. `free` cores were left, the
    compositor's main thread waited for a core `waited` of the time, and
    other programs ran for `others_ms`.

    Load only adds time to a frame, so inside the bound is a pass whatever
    the load. Over it, the load can be the reason only if the machine was
    loaded and other programs ran for at least the excess: whenever another
    program holds a frame up, it is on a core. The main thread's wait alone
    does not say so: with OpenGL ES in software it is mostly behind the
    compositor's own drawing threads."""
    kept = sorted(ms)[:int(len(ms) * 0.95)]
    p95, excess = kept[-1], sum(m - bound for m in kept if m > bound)
    if p95 <= bound:
        return "PASS", p95, 0.0
    loaded = free < 1.0 or waited > 0.1
    return "UNJUDGED" if loaded and others_ms >= excess else "FAIL", p95, excess


def judge_frames(who, bound, what, ms, a, b, tag="frame time"):
    """The verdict on a bench's frame times, printed with all it was judged
    on, and counted if it failed; `a` and `b`: `cpu_sample` before and
    after."""
    span = b[0] - a[0]
    others = max(0.0, (b[1] - a[1]) - (b[2] - a[2]))
    free, waited = os.cpu_count() - others / span, (b[3] - a[3]) / span
    verdict, p95, excess = frame_verdict(ms, bound, free, waited, 1000 * others)
    seen = (f"{what}, mean {sum(ms) / len(ms):.2f} ms, p95 {p95:.2f} ms (bound {bound} ms); free cores {free:.1f}, waited {100 * waited:.0f}% of the time, "
            f"other programs ran {1000 * others:.0f} ms in {1000 * span:.0f} ms")
    if verdict != "PASS":
        seen += f"; {excess:.0f} ms must come off the slowest frames for the p95 to be inside"
    if verdict == "UNJUDGED":
        print(f"UNJUDGED {who}: frame time not judged, the machine is loaded, enough to be the reason: {seen} ({tag})", flush=True)
    else:
        check(verdict == "PASS", f"{who}: frame time, {seen} ({tag})")


def frame_rule(_target):
    """T586: when a frame time is judged (`frame_verdict`), on made-up
    figures; and an unjudged one says why, and is no failure."""
    bound = 16.7
    even, slow6 = [20.0] * 100, [3.0] * 94 + [40.0] * 6  # 313.5 ms and 23.3 ms over
    for what, want, ms, free, waited, others in (
            ("inside the bound, the machine idle", "PASS", [3.0] * 100, 4.0, 0.0, 0),
            ("inside, the main thread waiting behind its own threads", "PASS", [3.0] * 100, 4.0, 0.2, 5),
            ("inside, the machine loaded", "PASS", [16.0] * 100, 0.1, 0.5, 5000),
            ("on the bound", "PASS", [bound] * 100, 4.0, 0.0, 0),
            ("five frames of a hundred over", "PASS", [3.0] * 95 + [500.0] * 5, 4.0, 0.0, 0),
            ("six frames of a hundred over, the machine idle", "FAIL", slow6, 4.0, 0.0, 0),
            ("over, the main thread waiting behind its own threads", "FAIL", even, 4.0, 0.2, 40),
            ("over, no core free, by more than other programs ran", "FAIL", even, 0.9, 0.2, 313),
            ("over, no core free, by less than other programs ran", "UNJUDGED", even, 0.9, 0.0, 314),
            ("over, waiting, by less than other programs ran", "UNJUDGED", slow6, 3.0, 0.2, 24),
            ("over, other programs running but cores free and no wait", "FAIL", even, 1.0, 0.1, 5000)):
        got = frame_verdict(ms, bound, free, waited, others)[0]
        # In lower case: a search of a run's log for UNJUDGED finds none here.
        check(got == want, f"a frame time {what}: {got.lower()}, wanted {want.lower()} (T586)")
    # Two seconds, the compositor on a core for one of them, others for 0.4 s.
    out, n = io.StringIO(), len(failures)
    with contextlib.redirect_stdout(out):
        judge_frames("example", bound, "a scene", even, (0.0, 0.0, 0.0, 0.0), (2.0, 1.4, 1.0, 0.3))
    line = out.getvalue().strip()
    check(line.startswith("UNJUDGED ") and len(failures) == n
          and all(f in line for f in ("p95 20.00 ms (bound 16.7 ms)", "waited 15%", "ran 400 ms in 2000 ms", "314 ms must come off")),
          f"an unjudged frame time says why, and is no failure: {line.lower()!r} (T586)")


def window_frames(renderer, target, work):
    """T120 stage 2 (ii): shadows and corners from window geometry, from the
    test painter's pieces (a band all round: black reaching 24 points when
    active, grey 0x606060 reaching 12 when inactive; hard-edged corners of
    a 12-point radius). Each check names its point."""
    rt = os.path.join(work, renderer + "-frames")
    os.mkdir(rt, 0o700)
    tp = os.path.abspath(os.path.join(target, "examples", "test-painter"))
    env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1"}
    BACK, BLACK, GREY = (40, 46, 58), (0, 0, 0), (0x60, 0x60, 0x60)
    C1, C2 = (0x33, 0x55, 0xaa), (0xaa, 0x55, 0x33)
    CTRL, LOGO, R = 29, 125, 12
    comp, ctl, cenv, log = start(renderer, target, rt, "wayland-frames", env, ("--no-shell-folders", "--shell", f"{tp} --set a"))
    p1, p2 = Probe(target, cenv), Probe(target, cenv)
    try:
        p1("toplevel 300 200 3355aa")
        id1 = window(ctl)["id"]
        p2("toplevel 100 80 aa5533")
        byid = lambda i: next(w for w in ask(ctl, {"cmd": "windows"})["windows"] if w["id"] == i)
        id2 = next(w["id"] for w in ask(ctl, {"cmd": "windows"})["windows"] if w["id"] != id1)
        w2 = byid(id2)
        keys = lambda state, *codes: [ask(ctl, {"cmd": "test_key", "code": c, "state": state}) for c in codes]
        ask(ctl, {"cmd": "test_key", "code": CTRL, "state": "press"})
        ask(ctl, {"cmd": "test_key", "code": LOGO, "state": "press"})
        ask(ctl, {"cmd": "test_drag", "x": w2["x"] + 50, "y": w2["y"] + 40, "to_x": 110, "to_y": 100})
        keys("release", LOGO, CTRL)
        w1 = byid(id1)
        ask(ctl, {"cmd": "test_click", "x": w1["x"] + 150, "y": w1["y"] + 100})
        w1, w2 = byid(id1), byid(id2)
        pic = lambda: png_rgba(ask(ctl, {"cmd": "picture"})["png"])[2]

        def outside_corners(w):
            x, y, wd, ht = w["x"], w["y"], w["width"], w["height"]
            return [(x + 1, y + 1), (x + wd - 2, y + 1), (x + 1, y + ht - 2), (x + wd - 2, y + ht - 2)]

        # No radius declared: square corners and no shadow.
        time.sleep(0.3)
        rows = pic()
        got = [pixel(rows, *q) for q in outside_corners(w1)] + [pixel(rows, w1["x"] - 1, w1["y"] + 100)]
        check(all(close(c, C1) for c in got[:4]) and close(got[4], BACK) and not byid(id1)["framed"],
              f"{renderer}: a window that declared no radius has square corners and no shadow: {got} (frames)")

        # Declared: rounded corners and a shadow, from the painter's pieces.
        for i in (id1, id2):
            ask(ctl, {"cmd": "test_radius", "id": i, "radius": R})
        wait_for(lambda: close(pixel(pic(), w1["x"] - 1, w1["y"] + 100), BLACK), 5)
        rows = pic()
        x, y, wd, ht = w1["x"], w1["y"], w1["width"], w1["height"]
        out = [pixel(rows, *q) for q in outside_corners(w1)]
        inside = [pixel(rows, x + 4, y + 4), pixel(rows, x + wd - 5, y + ht - 5), pixel(rows, x, y + ht // 2), pixel(rows, x + wd // 2, y)]
        check(all(close(c, BACK) for c in out) and all(close(c, C1) for c in inside),
              f"{renderer}: pixels outside a rounded corner are the background's, inside the window's: {out}, {inside} (corners)")
        mx, my = x + wd // 2, y + ht // 2
        reach = {"left": (pixel(rows, x - 24, my), pixel(rows, x - 25, my)), "top": (pixel(rows, mx, y - 24), pixel(rows, mx, y - 25)),
                 "right": (pixel(rows, x + wd + 23, my), pixel(rows, x + wd + 24, my)),
                 "bottom": (pixel(rows, mx, y + ht + 23), pixel(rows, mx, y + ht + 24))}
        check(all(close(a, BLACK) and close(b, BACK) for a, b in reach.values()),
              f"{renderer}: the active window's shadow reaches 24 points and no further, all round: {reach} (shadow extent)")
        x2, y2, h2 = w2["x"], w2["y"], w2["height"]
        got = (pixel(rows, x2 - 12, y2 + h2 // 2), pixel(rows, x2 - 13, y2 + h2 // 2))
        check(close(got[0], GREY) and close(got[1], BACK) and byid(id2)["framed"],
              f"{renderer}: an inactive window's shadow is the inactive piece, reaching 12 points: {got} (shadow, inactive)")

        # Maximized: none.
        p1("maximize")
        p1("frame 500")
        wait_for(lambda: not byid(id1)["framed"], 3)
        time.sleep(0.2)
        rows = pic()
        got = [pixel(rows, 1, 1), pixel(rows, SIZE[0] - 2, 1), pixel(rows, SIZE[0] - 2, SIZE[1] - 2), pixel(rows, 1, SIZE[1] - 2)]
        check(byid(id1)["maximized"] and not byid(id1)["framed"] and all(close(c, C1) for c in got),
              f"{renderer}: nothing is drawn for a maximized window: its corners are its own: {got} (maximized)")
    finally:
        p1.close()
        p2.close()
        stop(comp, log)

    # The frame time with six framed windows, drawn in full, against a
    # bound (`judge_frames`).
    comp, ctl, cenv, log = start(renderer, target, rt, "wayland-frames6", env, ("--no-shell-folders", "--shell", f"{tp} --set a"))
    probes = []
    try:
        for i in range(6):
            pr = Probe(target, cenv)
            probes.append(pr)
            pr(f"toplevel {300 + 20 * i} {200 + 10 * i} {0x224466 + 0x101010 * i:06x}")
        ids = [w["id"] for w in ask(ctl, {"cmd": "windows"})["windows"]]
        for i in ids:
            ask(ctl, {"cmd": "test_radius", "id": i, "radius": R})
        framed = wait_for(lambda: all(w["framed"] for w in ask(ctl, {"cmd": "windows"})["windows"]), 5)
        ask(ctl, {"cmd": "bench", "frames": 10}, timeout=60)
        a = cpu_sample(comp.pid)
        ms = sorted(ask(ctl, {"cmd": "bench", "frames": 100}, timeout=60)["ms"])
        b = cpu_sample(comp.pid)
        check(len(ids) == 6 and framed, f"{renderer}: six framed windows for the timing: {len(ids)} (frame time)")
        judge_frames(renderer, FRAME_P95_BOUND_MS[renderer], "six windows", ms, a, b)
    finally:
        for pr in probes:
            pr.close()
        stop(comp, log)


def server_frames(renderer, target, work):
    """T120 stage 3: server frames for windows that ask for them
    (xdg-decoration), from the test painter's styled pieces. Each check
    names its point."""
    rt = os.path.join(work, renderer + "-ssd")
    os.mkdir(rt, 0o700)
    tp = os.path.abspath(os.path.join(target, "examples", "test-painter"))
    env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_PING_MS": "600"}
    BAR, BACK = 28, (40, 46, 58)
    ACTIVE, INACTIVE, BUTTON, PRESSED, DIMMED, TITLE = (0x33, 0x66, 0xcc), (0xa0, 0xa8, 0xb0), (0xcc, 0x88, 0x00), (0x66, 0x44, 0x00), (0x99, 0x99, 0x99), (0x22, 0x22, 0x22)
    FB_BAR, FB_BAR_INACTIVE, FB_DISC_INACTIVE = (0xd8, 0xd8, 0xd8), (0xf0, 0xf0, 0xf0), (0xc0, 0xc0, 0xc0)
    BLACK, GREY, C1 = (0, 0, 0), (0x60, 0x60, 0x60), (0x33, 0x55, 0xaa)

    def run_one(name, scale, body, painter=True):
        extra = ("--no-shell-folders",) + (("--shell", f"{tp} --set s --styled") if painter else ()) + (("--scale", str(scale)) if scale != 1 else ())
        comp, ctl, cenv, log = start(renderer, target, rt, name, env, extra)
        probes = []
        try:
            body(comp, ctl, cenv, probes, scale)
        finally:
            for pr in probes:
                pr.close()
            stop(comp, log)

    def pic(ctl):
        return png_rgba(ask(ctl, {"cmd": "picture"})["png"])[2]

    def byid(ctl, i):
        return next(w for w in ask(ctl, {"cmd": "windows"})["windows"] if w["id"] == i)

    def at(rows, scale, x, y):
        return pixel(rows, int(x * scale), int(y * scale))

    def points(w):
        x, y, wd = w["x"], w["y"], w["width"]
        return {"start": (x + 4, y - 14), "middle": (x + 66, y - 14), "end": (x + wd - 4, y - 14),
                "close": (x + 15, y - 14), "minimize": (x + 35, y - 14), "zoom": (x + 55, y - 14),
                "title": (x + 182, y - 14), "above": (x + 150, y - BAR - 30)}

    def open_window(ctl, cenv, probes, rgb, mode):
        pr = Probe(target, cenv)
        probes.append(pr)
        before = {w["id"] for w in ask(ctl, {"cmd": "windows"})["windows"]}
        pr(f"toplevel 300 200 {rgb}")
        i = next(w["id"] for w in ask(ctl, {"cmd": "windows"})["windows"] if w["id"] not in before)
        if mode:
            pr("decoration" + (" server" if mode == "server" else ""))
            pr("frame 500")
        return pr, i

    def main_steps(comp, ctl, cenv, probes, scale):
        name = renderer
        p1, id1 = open_window(ctl, cenv, probes, "3355aa", "server")
        p2, id2 = open_window(ctl, cenv, probes, "aa5533", "client")
        w1, w2 = byid(ctl, id1), byid(ctl, id2)
        # Move the second aside so that the first's frame is clear.
        ask(ctl, {"cmd": "test_key", "code": 29, "state": "press"})
        ask(ctl, {"cmd": "test_key", "code": 125, "state": "press"})
        ask(ctl, {"cmd": "test_drag", "x": w2["x"] + 150, "y": w2["y"] + 100, "to_x": 120, "to_y": 480})
        ask(ctl, {"cmd": "test_key", "code": 125, "state": "release"})
        ask(ctl, {"cmd": "test_key", "code": 29, "state": "release"})
        w2 = byid(ctl, id2)
        ask(ctl, {"cmd": "test_click", "x": w1["x"] + 150, "y": w1["y"] + 100})
        w1 = byid(ctl, id1)
        fr = w1.get("frame") or {}
        check(w1.get("decorated") is True and fr == {"x": w1["x"], "y": w1["y"] - BAR, "width": w1["width"], "height": w1["height"] + BAR},
              f"{name}: a window that asks server side gets a frame whose bar is above its content: {w1.get('decorated')} {fr} (frame)")
        check(w2.get("decorated") is False and not w2.get("frame"),
              f"{name}: one that asks client side gets none: {w2.get('decorated')} (frame)")
        wait_for(lambda: close(at(pic(ctl), scale, *points(byid(ctl, id1))["end"]), ACTIVE), 5)
        rows = pic(ctl)
        q = points(w1)
        got = {k: at(rows, scale, *v) for k, v in q.items()}
        want = {"start": ACTIVE, "middle": ACTIVE, "end": ACTIVE, "close": BUTTON, "minimize": DIMMED, "zoom": BUTTON, "title": TITLE, "above": BACK}
        check(all(close(got[k], want[k]) for k in want), f"{name}: the bar, its three buttons on the left and the title, from the painter's pieces, "
              f"minimize drawn disabled (its inactive piece) on the active window: {got} (bar; D202 3)")
        x2, y2 = w2["x"], w2["y"]
        check(close(at(rows, scale, x2 + 150, y2 - 10), BACK), f"{name}: no bar above the client-side window (frame)")

        # The shadow goes around the whole frame (bar and content), and the
        # frame is rounded: the bar's top corners, the content's bottom ones.
        fx, fy, fw, fh = fr["x"], fr["y"], fr["width"], fr["height"]
        mx, my = fx + fw // 2, fy + fh // 2
        reach = {"top": (at(rows, scale, mx, fy - 24), at(rows, scale, mx, fy - 25)), "left": (at(rows, scale, fx - 24, my), at(rows, scale, fx - 25, my)),
                 "right": (at(rows, scale, fx + fw + 23, my), at(rows, scale, fx + fw + 24, my)),
                 "bottom": (at(rows, scale, mx, fy + fh + 23), at(rows, scale, mx, fy + fh + 24))}
        check(all(close(a, BLACK) and close(b, BACK) for a, b in reach.values()),
              f"{name}: the active frame's shadow goes around the bar and the content, 24 points and no further: {reach} (shadow)")
        x, y, wd, ht = w1["x"], w1["y"], w1["width"], w1["height"]
        cut = [at(rows, scale, fx + 1, fy + 1), at(rows, scale, fx + fw - 2, fy + 1), at(rows, scale, x + 1, y + ht - 2), at(rows, scale, x + wd - 2, y + ht - 2)]
        kept = [at(rows, scale, fx + 1, fy + 16), at(rows, scale, fx + fw - 2, fy + 16), at(rows, scale, x + 1, y + ht - 16), at(rows, scale, x + wd - 2, y + ht - 16)]
        # (What is outside the content's bottom corners may be the window below.)
        check(all(close(c, BACK) for c in cut[:2]) and not any(close(c, C1) for c in cut[2:]) and all(close(c, k) for c, k in zip(kept, (ACTIVE, ACTIVE, C1, C1))),
              f"{name}: the frame's four corners are rounded (the bar's top, the content's bottom): outside {cut}, inside {kept} (corners)")
        # At the design's window radius (`rounded-window`, 18 points,
        # kit/design/tokens.md), as a shaped window's, top and bottom alike
        # (T450: they were 10, and on a large screen beside a window at 18
        # the bottom ones read as square). In pixels from each corner, at
        # scale 1: (3, 3) and (1, 8) are outside the continuous corner at 18
        # and inside it at 10; (6, 6) is inside both; on the top row, (12, 0)
        # is outside the curve's anti-aliased edge at 18 (the bar's start
        # and end pieces must be as wide as the corner), (13, 1) inside.
        def corner(i, j, right, bottom):
            return at(rows, scale, (fx + fw - 1 - i) if right else (fx + i), (y + ht - 1 - j) if bottom else (fy + j))
        out_px, in_px = [(3, 3), (1, 8), (8, 1)], [(6, 6)]
        top = [corner(i, j, rt, False) for rt in (False, True) for i, j in out_px]
        bottom = [corner(i, j, rt, True) for rt in (False, True) for i, j in out_px]
        inside = [corner(i, j, rt, b) for b in (False, True) for rt in (False, True) for i, j in in_px]
        edge = [corner(12, 0, rt, False) for rt in (False, True)]
        edge_in = [corner(13, 1, rt, False) for rt in (False, True)]
        check(all(close(c, BACK) for c in top) and not any(close(c, C1) for c in bottom)
              and all(close(c, k) for c, k in zip(inside, (ACTIVE, ACTIVE, C1, C1)))
              and not any(close(c, ACTIVE) for c in edge) and all(close(c, ACTIVE) for c in edge_in),
              f"{name}: the frame's corners are the design's window radius, 18 points, top and bottom: outside {top} {bottom}, "
              f"inside {inside}, the top row's edge {edge} {edge_in} (corners, T450)")

        # Active and inactive follow the focus.
        ask(ctl, {"cmd": "test_click", "x": x2 + 150, "y": y2 + 100})
        ok = wait_for(lambda: close(at(pic(ctl), scale, *points(w1)["end"]), INACTIVE) and close(at(pic(ctl), scale, *points(w1)["close"]), DIMMED), 3)
        check(ok, f"{name}: with the focus elsewhere the bar and the buttons are the inactive pieces (active, inactive)")
        got = wait_for(lambda: (lambda r: (at(r, scale, fx - 12, my), at(r, scale, fx - 13, my)))(pic(ctl)) if close(at(pic(ctl), scale, fx - 12, my), GREY) else None, 3) \
            or (at(pic(ctl), scale, fx - 12, my), None)
        check(close(got[0], GREY) and got[1] is not None and close(got[1], BACK),
              f"{name}: an inactive frame's shadow is the inactive piece, reaching 12 points: {got} (shadow, inactive)")
        ask(ctl, {"cmd": "test_click", "x": w1["x"] + 150, "y": w1["y"] + 100})
        ok = wait_for(lambda: close(at(pic(ctl), scale, *points(w1)["end"]), ACTIVE), 3)
        check(ok, f"{name}: and the active ones when it comes back (active, inactive)")

        # A drag on the bar moves the window; the app sees no press.
        b0 = int(p1("pointer").split()[3])
        sx, sy = points(w1)["middle"]
        ask(ctl, {"cmd": "test_drag", "x": sx, "y": sy, "to_x": sx + 40, "to_y": sy + 30})
        w1b = byid(ctl, id1)
        b1 = int(p1("pointer").split()[3])
        check((w1b["x"] - w1["x"], w1b["y"] - w1["y"]) == (40, 30) and b1 == b0,
              f"{name}: a drag on the bar moves the window by (40,30): {(w1b['x'] - w1['x'], w1b['y'] - w1['y'])}, {b1 - b0} button events to the app (move)")
        w1 = w1b
        ok = wait_for(lambda: close(at(pic(ctl), scale, *points(w1)["end"]), ACTIVE), 3)
        check(ok, f"{name}: and its frame stays active (move, T560)")

        # An edge outside the content resizes from it.
        ask(ctl, {"cmd": "test_drag", "x": w1["x"] + w1["width"] + 3, "y": w1["y"] + 100, "to_x": w1["x"] + w1["width"] + 43, "to_y": w1["y"] + 100})
        p1("frame 500")
        r = byid(ctl, id1)
        check((r["width"], r["x"]) == (w1["width"] + 40, w1["x"]), f"{name}: a drag just outside the right edge resizes: {r['width']} at {r['x']} (resize)")
        ask(ctl, {"cmd": "test_drag", "x": r["x"] + 150, "y": r["y"] - BAR + 1, "to_x": r["x"] + 150, "to_y": r["y"] - BAR - 19})
        p1("frame 500")
        time.sleep(0.2)
        r2 = byid(ctl, id1)
        check((r2["height"], r2["y"]) == (r["height"] + 20, r["y"] - 20), f"{name}: a drag on the bar's top edge resizes from the top: {r2['height']} at {r2['y']} (resize)")
        w1 = r2

        # Double press on the bar: zoom, and back. Its first press comes
        # within half a second of the bar drag above, and is still a first
        # press: a press that became a move is none (T560: it was, the first
        # press zoomed, and the second fell on the desktop where the bar had
        # been, which made the window inactive).
        sx, sy = points(w1)["middle"]
        ask(ctl, {"cmd": "test_click", "x": sx, "y": sy})
        first = byid(ctl, id1)
        ask(ctl, {"cmd": "test_click", "x": sx, "y": sy})
        check(not first.get("maximized") and first.get("focused"),
              f"{name}: the first press of a double press soon after a drag on the bar does not zoom, and the window keeps the focus: maximized {first.get('maximized')}, focused {first.get('focused')} (double press, T560)")
        p1("frame 500")
        time.sleep(0.2)
        m = byid(ctl, id1)
        out = (int(SIZE[0] / scale), int(SIZE[1] / scale))
        check(m.get("maximized") and (m["x"], m["y"], m["width"], m["height"]) == (0, BAR, out[0], out[1] - BAR),
              f"{name}: a double press on the bar zooms, the bar inside the output: {m['x']},{m['y']} {m['width']}x{m['height']} (double press)")
        wait_for(lambda: close(at(pic(ctl), scale, 1, 1), ACTIVE), 3)
        rows = pic(ctl)
        sq = [at(rows, scale, 1, 1), at(rows, scale, out[0] - 2, 1), at(rows, scale, 1, out[1] - 2), at(rows, scale, out[0] - 2, out[1] - 2)]
        check(all(close(c, k) for c, k in zip(sq, (ACTIVE, ACTIVE, C1, C1))), f"{name}: a maximized frame is square, with no shadow: {sq} (corners)")
        sx, sy = points(m)["middle"]
        for _ in range(2):
            ask(ctl, {"cmd": "test_click", "x": sx, "y": sy})
        p1("frame 500")
        time.sleep(0.2)
        u = byid(ctl, id1)
        check(not u.get("maximized") and (u["x"], u["y"], u["width"], u["height"]) == (w1["x"], w1["y"], w1["width"], w1["height"]),
              f"{name}: and again back to where and how large it was: {u['x']},{u['y']} {u['width']}x{u['height']} (double press)")

        # The zoom button, the minimize button (nothing yet), the pressed look.
        ask(ctl, {"cmd": "test_click", "x": points(u)["zoom"][0], "y": points(u)["zoom"][1]})
        p1("frame 500")
        z = byid(ctl, id1)
        ask(ctl, {"cmd": "test_click", "x": points(z)["zoom"][0], "y": points(z)["zoom"][1]})
        p1("frame 500")
        time.sleep(0.2)
        z2 = byid(ctl, id1)
        check(z.get("maximized") and not z2.get("maximized") and (z2["x"], z2["y"]) == (u["x"], u["y"]),
              f"{name}: the zoom button zooms, and back (zoom button)")
        # A drag on a zoomed window's bar leaves the zoom with the window under the pointer.
        ask(ctl, {"cmd": "test_click", "x": points(z2)["zoom"][0], "y": points(z2)["zoom"][1]})
        p1("frame 500")
        z3 = byid(ctl, id1)
        gx, gy = z3["x"] + 400, z3["y"] - 14
        ask(ctl, {"cmd": "test_drag", "x": gx, "y": gy, "to_x": gx, "to_y": gy + 100})
        p1("frame 500")
        time.sleep(0.2)
        d = byid(ctl, id1)
        under = d["x"] <= gx < d["x"] + d["width"] and d["y"] - BAR <= gy + 100 < d["y"]
        check(z3.get("maximized") and not d.get("maximized") and d["width"] == z2["width"] and under,
              f"{name}: a drag on a zoomed window's bar gives back its size with the bar under the pointer: {d['x']},{d['y']} {d['width']}x{d['height']} (move)")
        ask(ctl, {"cmd": "test_key", "code": 29, "state": "press"})
        ask(ctl, {"cmd": "test_key", "code": 125, "state": "press"})
        ask(ctl, {"cmd": "test_drag", "x": d["x"] + 150, "y": d["y"] + 100, "to_x": z2["x"] + 150, "to_y": z2["y"] + 100})
        ask(ctl, {"cmd": "test_key", "code": 125, "state": "release"})
        ask(ctl, {"cmd": "test_key", "code": 29, "state": "release"})
        mx_, my_ = points(z2)["minimize"]
        ask(ctl, {"cmd": "test_button", "x": mx_, "y": my_, "state": "press"})
        time.sleep(0.2)
        held_mn = at(pic(ctl), scale, mx_ - 4, my_ - 4)
        ask(ctl, {"cmd": "test_button", "x": mx_, "y": my_, "state": "release"})
        mn = byid(ctl, id1)
        check((mn["x"], mn["y"], mn.get("maximized")) == (z2["x"], z2["y"], False) and close(held_mn, DIMMED),
              f"{name}: the minimize button is disabled: a press on it shows no pressed piece ({held_mn}) and does nothing (minimize; D202 3)")
        cx, cy = points(z2)["close"]
        ask(ctl, {"cmd": "test_button", "x": cx, "y": cy, "state": "press"})
        # Read up and left of the pointer, whose arrow is drawn at it.
        held = wait_for(lambda: close(at(pic(ctl), scale, cx - 4, cy - 4), PRESSED), 3)
        held_px = at(pic(ctl), scale, cx - 4, cy - 4)
        ask(ctl, {"cmd": "test_button", "x": cx + 100, "y": cy + 60, "state": "release"})
        closes0 = p1("pings").split()[3]
        back = wait_for(lambda: close(at(pic(ctl), scale, cx, cy), BUTTON), 3)
        check(held and closes0 == "0" and back,
              f"{name}: a button shows its pressed piece while held, and a release outside it does nothing: held {held} {held_px}, closes {closes0}, back {back} (pressed)")
        ask(ctl, {"cmd": "test_click", "x": cx, "y": cy})
        # The close reaches the probe when the compositor next flushes.
        sent = wait_for(lambda: p1("pings").split()[3] == "1", 3)
        check(sent, f"{name}: the close button sends close: {p1('pings')} (close button)")

        # An app that does not answer: moved and zoomed all the same; close
        # only logged (after the ping of the last press: one a second).
        time.sleep(1.1)
        p1("freeze")
        ask(ctl, {"cmd": "test_click", "x": z2["x"] + 150, "y": z2["y"] + 100})
        wait_for(lambda: byid(ctl, id1).get("answering") is False, 3)
        sx, sy = points(z2)["middle"]
        ask(ctl, {"cmd": "test_drag", "x": sx, "y": sy, "to_x": sx - 30, "to_y": sy + 20})
        f1 = byid(ctl, id1)
        ask(ctl, {"cmd": "test_click", "x": points(f1)["zoom"][0], "y": points(f1)["zoom"][1]})
        f2 = byid(ctl, id1)
        ask(ctl, {"cmd": "test_click", "x": points(f2)["close"][0], "y": points(f2)["close"][1]})
        logged = any("not answering" in l and "close" in l for l in open(os.path.join(rt, renderer + "-main.log")))
        p1("thaw")
        time.sleep(0.3)
        closes = p1("pings").split()[3]
        check(f1["answering"] is False and (f1["x"] - z2["x"], f1["y"] - z2["y"]) == (-30, 20) and f2.get("maximized") and logged and closes == "1",
              f"{name}: a window whose app does not answer is moved and zoomed by its frame, and its close is only logged: answering {f1['answering']}, "
              f"moved {(f1['x'] - z2['x'], f1['y'] - z2['y'])}, zoomed {f2.get('maximized')}, logged {logged}, closes {closes} (not answering)")

        # A painter killed changes nothing on screen.
        before = ask(ctl, {"cmd": "picture"})["png"]
        pid = int(re.search(r"started \(pid (\d+)\)", open(os.path.join(rt, renderer + "-main.log")).read()).group(1))
        os.kill(pid, signal.SIGKILL)
        time.sleep(0.6)
        check(ask(ctl, {"cmd": "picture"})["png"] == before, f"{name}: the painter killed changes nothing on screen (painter killed)")

    run_one(renderer + "-main", 1, main_steps)

    def scale2(comp, ctl, cenv, probes, scale):
        p1, id1 = open_window(ctl, cenv, probes, "3355aa", "server")
        w = byid(ctl, id1)
        wait_for(lambda: close(at(pic(ctl), scale, *points(byid(ctl, id1))["end"]), ACTIVE), 5)
        rows = pic(ctl)
        q = points(w)
        got = {k: at(rows, scale, *q[k]) for k in ("start", "end", "close", "title", "above")}
        want = {"start": ACTIVE, "end": ACTIVE, "close": BUTTON, "title": TITLE, "above": BACK}
        check(all(close(got[k], want[k]) for k in want), f"{renderer}: at scale 2, the bar and its pieces where expected: {got} (scale 2)")

    run_one(renderer + "-scale2", 2, scale2)

    def fallback(comp, ctl, cenv, probes, scale):
        p1, id1 = open_window(ctl, cenv, probes, "3355aa", "server")
        w = byid(ctl, id1)
        q = points(w)
        ok = wait_for(lambda: close(at(pic(ctl), scale, *q["end"]), FB_BAR), 5)
        rows = pic(ctl)
        got = {k: at(rows, scale, *q[k]) for k in ("start", "middle", "end", "close", "title")}
        want = {"start": FB_BAR, "middle": FB_BAR, "end": FB_BAR, "close": (0x80, 0x80, 0x80), "title": FB_BAR}
        check(ok and all(close(got[k], want[k]) for k in want),
              f"{renderer}: with no painter the frame is the fallback made in code, a plain bar and gray buttons, no title: {got} (fallback)")
        # Another window takes the focus: the inactive fallback is paler.
        p2 = Probe(target, cenv)
        probes.append(p2)
        p2("toplevel 200 100 aa5533")
        ok = wait_for(lambda: close(at(pic(ctl), scale, *q["end"]), FB_BAR_INACTIVE), 3)
        rows = pic(ctl)
        got = {k: at(rows, scale, *q[k]) for k in ("end", "close")}
        check(ok and close(got["close"], FB_DISC_INACTIVE) and not byid(ctl, id1)["focused"],
              f"{renderer}: the inactive fallback is visibly paler (bar f0, discs c0): {got} (fallback, inactive)")

    run_one(renderer + "-fallback", 1, fallback, painter=False)

    def kde(comp, ctl, cenv, probes, scale):
        # KDE's older protocol (GTK 3's way to ask): server side is the same frame.
        p1, id1 = open_window(ctl, cenv, probes, "3355aa", None)
        r1 = p1("kde-decoration server")
        p1("frame 300")
        w = byid(ctl, id1)
        ok = wait_for(lambda: close(at(pic(ctl), scale, *points(byid(ctl, id1))["end"]), ACTIVE), 5)
        check(w.get("decorated") is True and w.get("frame") and ok and r1.endswith("modes 1"),
              f"{renderer}: a window that asks server side through KDE's protocol gets the same frame: {r1}, {w.get('decorated')} (kde)")
        r2 = p1("kde-decoration client")
        w = byid(ctl, id1)
        check(w.get("decorated") is False and r2.endswith("modes 1"), f"{renderer}: and client side through it, none: {r2}, {w.get('decorated')} (kde)")

    run_one(renderer + "-kde", 1, kde)

    def timing(comp, ctl, cenv, probes, scale):
        for i in range(6):
            open_window(ctl, cenv, probes, f"{0x224466 + 0x101010 * i:06x}", "server")
        ws = ask(ctl, {"cmd": "windows"})["windows"]
        ask(ctl, {"cmd": "bench", "frames": 10}, timeout=60)
        a = cpu_sample(comp.pid)
        ms = sorted(ask(ctl, {"cmd": "bench", "frames": 100}, timeout=60)["ms"])
        b = cpu_sample(comp.pid)
        check(len(ws) == 6 and all(w.get("decorated") for w in ws), f"{renderer}: six server-framed windows for the timing (frame time)")
        judge_frames(renderer, FRAME_P95_BOUND_MS[renderer], "six server-framed windows", ms, a, b)

    run_one(renderer + "-timing", 1, timing)


def shapes(renderer, target, work):
    """T120 stage 4, the compositor's half: rouge_window_shape_v1, with the
    styled test painter. Each check names its point."""
    rt = os.path.join(work, renderer + "-shape")
    os.mkdir(rt, 0o700)
    tp = os.path.abspath(os.path.join(target, "examples", "test-painter"))
    env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_PING_MS": "600"}
    BACK, C1, BUTTON, ACTIVE, DIMMED = (40, 46, 58), (0x33, 0x55, 0xaa), (0xcc, 0x88, 0x00), (0x33, 0x66, 0xcc), (0x99, 0x99, 0x99)
    extra = ("--no-shell-folders", "--shell", f"{tp} --set s --styled")
    comp, ctl, cenv, log = start(renderer, target, rt, renderer + "-shape", env, extra)
    logname = os.path.join(rt, renderer + "-shape.log")
    probes = []

    def pic():
        return png_rgba(ask(ctl, {"cmd": "picture"})["png"])[2]

    def byid(i):
        return next(w for w in ask(ctl, {"cmd": "windows"})["windows"] if w["id"] == i)

    def new(rgb="3355aa", w=300, h=200):
        pr = Probe(target, cenv)
        probes.append(pr)
        before = {x["id"] for x in ask(ctl, {"cmd": "windows"})["windows"]}
        pr(f"toplevel {w} {h} {rgb}")
        return pr, next(x["id"] for x in ask(ctl, {"cmd": "windows"})["windows"] if x["id"] not in before)

    def logged(word):
        return any(f"protocol error {word}" in l for l in open(logname, errors="replace"))

    def click(x, y):
        ask(ctl, {"cmd": "test_click", "x": x, "y": y})

    def drag(x, y, dx, dy):
        ask(ctl, {"cmd": "test_drag", "x": x, "y": y, "to_x": x + dx, "to_y": y + dy})

    try:
        name = renderer
        p1, id1 = new()
        w = byid(id1)
        x, y = w["x"], w["y"]

        # Pending until the commit.
        p1("shape radius 10")
        p1("shape controls 10 20")
        p1("shape drag 0 0 300 40")
        s0 = byid(id1).get("shape") or {}
        check("radius" not in s0, f"{name}: set without a commit changes nothing: {s0} (pending)")
        p1("shape commit")
        s1 = byid(id1).get("shape") or {}
        check(s1.get("radius") == 10 and s1.get("controls") == [10, 20] and s1.get("drag") == [["add", 0, 0, 300, 40]],
              f"{name}: at the commit the three are current: {s1} (pending)")

        # By picture: the corners cut, the shadow, the buttons at the place asked.
        ok = wait_for(lambda: close(pixel(pic(), x + 10 + 3, y + 20), BUTTON), 5)
        rows = pic()
        corners = [pixel(rows, x, y), pixel(rows, x + 299, y + 199)]
        btn = [pixel(rows, x + 10 + 3 + 20 * i, y + 20) for i in range(3)]
        check(ok and close(btn[0], BUTTON) and close(btn[1], DIMMED) and close(btn[2], BUTTON),
              f"{name}: the three buttons at the place asked, minimize drawn disabled: {btn} (controls; D202 3)")
        check(not any(close(c, C1) for c in corners) and close(pixel(rows, x - 20, y + 100), (0, 0, 0)),
              f"{name}: the corners cut and the painter's shadow around: {corners} (radius)")

        # The appearance (T812): light until said, at the commit, and back. The styled test
        # painter paints a dark piece with its red and blue exchanged, and a dark shadow blue.
        DARK_BUTTON, DARK_SHADOW = BUTTON[::-1], (0, 0, 0x80)

        def looks():
            rows = pic()
            return pixel(rows, x + 10 + 3, y + 20), pixel(rows, x - 20, y + 100)
        said = [(byid(id1).get("shape") or {}).get("dark")]
        p1("shape appearance 1")
        said.append((byid(id1).get("shape") or {}).get("dark"))
        p1("shape commit")
        said.append((byid(id1).get("shape") or {}).get("dark"))
        in_dark = wait_for(lambda: (lambda b, s: close(b, DARK_BUTTON) and close(s, DARK_SHADOW))(*looks()), 5)
        dark_looks = looks()
        check(said == [False, False, True] and in_dark,
              f"{name}: a window that says it is dark has dark's shadow and buttons, from its commit: said {said}, button and shadow {dark_looks} (appearance; T812)")
        p1("shape appearance 0")
        p1("shape commit")
        in_light = wait_for(lambda: (lambda b, s: close(b, BUTTON) and close(s, (0, 0, 0)))(*looks()), 5)
        check(in_light and (byid(id1).get("shape") or {}).get("dark") is False,
              f"{name}: and light's again when it says so: button and shadow {looks()} (appearance; T812)")

        # A press in the drag region moves the window; the client sees no press.
        b0 = int(p1("pointer").split()[3])
        drag(x + 150, y + 30, 30, 20)
        w2 = byid(id1)
        b1 = int(p1("pointer").split()[3])
        check((w2["x"] - x, w2["y"] - y) == (30, 20) and b1 == b0,
              f"{name}: a press in the drag region moves by {(w2['x'] - x, w2['y'] - y)}, {b1 - b0} presses to the client (drag)")
        x, y = w2["x"], w2["y"]
        # Outside the region, the press is the client's.
        click(x + 150, y + 100)
        check(int(p1("pointer").split()[3]) > b1, f"{name}: a press outside the drag region goes to the client (drag)")
        # The resize band outside the geometry, with no modifier.
        drag(x + 303, y + 100, 40, 0)
        p1("frame 500")
        r = byid(id1)
        check(r["width"] == 340, f"{name}: a drag just outside the right edge resizes a shaped window: {r['width']} (resize)")
        # A double press in the drag region zooms, and back.
        time.sleep(0.6)
        click(x + 150, y + 30)
        click(x + 150, y + 30)
        p1("frame 500")
        m = byid(id1)
        check(m.get("maximized"), f"{name}: a double press in the drag region zooms (drag)")
        time.sleep(0.2)
        rows = pic()
        check(close(pixel(rows, 1, 1), C1) and close(pixel(rows, 10 + 3, 20), BUTTON),
              f"{name}: maximized, square corners and the buttons still drawn: {pixel(rows, 1, 1)}, {pixel(rows, 13, 20)} (states)")
        # Maximized, a drag in the region leaves the zoom on its first motion.
        drag(150, 30, 0, 100)
        p1("frame 500")
        d = byid(id1)
        check(not d.get("maximized"), f"{name}: on a maximized window the drag region moves it out of the zoom (states)")
        time.sleep(0.6)

        # The buttons while the client does not read: zoom works, close is logged.
        x, y = d["x"], d["y"]
        p1("frame 300")
        time.sleep(1.1)
        p1("freeze")
        click(x + 150, y + 100)
        wait_for(lambda: byid(id1).get("answering") is False, 3)
        # Its declared drag region still moves it.
        drag(x + 150, y + 30, 20, 10)
        hd = byid(id1)
        check((hd["x"] - x, hd["y"] - y) == (20, 10),
              f"{name}: a client that has stopped reading: a press in its declared drag region still moves its window by {(hd['x'] - x, hd['y'] - y)} (drag; D202 3)")
        x, y = hd["x"], hd["y"]
        click(x + 10 + 3 + 40, y + 20)
        z = byid(id1)
        click(z["x"] + 10 + 3, z["y"] + 20)
        logged_close = any("not answering" in l and "close" in l for l in open(logname, errors="replace"))
        p1("thaw")
        time.sleep(0.3)
        check(z.get("maximized") and logged_close and p1("pings").split()[3] == "0",
              f"{name}: zoom and close at the place asked work while the client does not read (close only logged) (controls)")
        click(z["x"] + 10 + 3 + 40, z["y"] + 20)
        p1("frame 500")
        time.sleep(0.6)
        z = byid(id1)
        # A working close.
        click(z["x"] + 10 + 3, z["y"] + 20)
        check(wait_for(lambda: p1("pings").split()[3] == "1", 3), f"{name}: the close button sends close (controls)")

        # With a server frame the frame wins (no error).
        p1("decoration server")
        p1("frame 300")
        s = byid(id1)
        rows = pic()
        b4 = int(p1("pointer").split()[3])
        drag(s["x"] + 150, s["y"] + 30, 20, 20)
        s2 = byid(id1)
        b5 = int(p1("pointer").split()[3])
        check(s["decorated"] and close(pixel(rows, s["x"] + 13 + 40, s["y"] + 20), C1) and (s2["x"], s2["y"]) == (s["x"], s["y"]) and b5 > b4,
              f"{name}: a server-framed window ignores its shape: no controls, the drag region inert (server frame)")
        # But for its appearance, which the compositor's bar follows (T812).
        fr = byid(id1)["frame"]
        # Past the title's room and the buttons', at the bar's end.
        bar_at = lambda: pixel(pic(), fr["x"] + fr["width"] - 14, fr["y"] + 14)
        light_bar = bar_at()
        p1("shape appearance 1")
        p1("shape commit")
        followed = wait_for(lambda: close(bar_at(), light_bar[::-1]) and not close(light_bar, light_bar[::-1]), 5)
        check(followed, f"{name}: the bar of a server-framed window follows the appearance it says: {light_bar} then {bar_at()} (server frame; T812)")
        p1("shape appearance 0")
        p1("shape commit")
        p1("decoration")
        p1("frame 300")

        # The object destroyed: square at the next commit, not before.
        p1("shape destroy")
        before = byid(id1).get("shape") or {}
        p1("shape commit")
        after = byid(id1).get("shape") or {}
        check(before.get("radius") == 10 and "radius" not in after, f"{name}: destroyed, the window is unshaped at the next commit: {before} then {after} (destroy)")

        # Clipped and clamped.
        p5, id5 = new("aa5533", 200, 100)
        p5("shape drag -50 -50 1000 1000")
        p5("shape controls 1000 1000")
        p5("shape commit")
        s5 = byid(id5).get("shape") or {}
        check(s5.get("drag") == [["add", 0, 0, 200, 100]] and s5.get("controls") == [200 - 54, 100 - 7],
              f"{name}: a region and a place outside the window are clipped and clamped: {s5} (bounds)")

        # A flood of 10,000 sets before one commit costs one recompute.
        r0 = (byid(id5).get("shape") or {}).get("recomputes")
        p5("shape flood 10000")
        # (The flood ends on radius 0, the current one: one more set so that
        # the commit changes something; a commit that changes nothing
        # recomputes nothing, shape_review.)
        p5("shape radius 5")
        p5("shape commit")
        r1 = (byid(id5).get("shape") or {}).get("recomputes")
        check(r1 == r0 + 1, f"{name}: 10,000 sets then one commit: {r1 - r0} recompute (flood)")

        # Buttons drawn disabled (T858): at the commit, at the place asked and in a server frame. The press
        # on a disabled close still asks the client, which is what finds one that hangs; and one that
        # does not answer has its buttons live again.
        p6, id6 = new("55aa33")
        for c in ("shape radius 10", "shape controls 10 20", "shape commit"):
            p6(c)
        w6 = byid(id6)
        lit = (w6["x"] + 13, w6["y"] + 20)
        disabled = lambda: (byid(id6).get("shape") or {}).get("disabled")
        closes = lambda: int(p6("pings").split()[3])
        was = wait_for(lambda: close(pixel(pic(), *lit), BUTTON), 5)
        p6("shape disable 3")
        held = disabled()
        p6("shape commit")
        dim = wait_for(lambda: close(pixel(pic(), *lit), DIMMED), 5)
        check(was and held == [] and dim and disabled() == ["close", "minimize"],
              f"{name}: set_disabled_controls: nothing before the commit ({held}), then close drawn disabled: {pixel(pic(), *lit)}, {disabled()} (disabled)")
        c0 = closes()
        click(*lit)
        check(wait_for(lambda: closes() == c0 + 1, 3) and byid(id6), f"{name}: a press on a disabled close still asks the client, whose window stays (disabled)")
        p6("decoration server")
        p6("frame 300")
        f6 = byid(id6)
        bar = (f6["x"] + 8 + 3, f6["y"] - 14)
        dim = wait_for(lambda: close(pixel(pic(), *bar), DIMMED), 5)
        drawn = pixel(pic(), *bar)
        c0 = closes()
        click(*bar)
        check(f6["decorated"] and dim and wait_for(lambda: closes() == c0 + 1, 3),
              f"{name}: the same in a server frame: drawn {drawn}, and its press asks the client (disabled)")
        time.sleep(1.1)
        p6("freeze")
        click(f6["x"] + 150, f6["y"] + 100)
        stuck = wait_for(lambda: byid(id6).get("answering") is False, 3)
        live = wait_for(lambda: not close(pixel(pic(), *bar), DIMMED), 3)
        named = disabled()
        p6("thaw")
        back = wait_for(lambda: byid(id6).get("answering") and disabled() == ["close", "minimize"] and close(pixel(pic(), *bar), DIMMED), 3)
        check(stuck and live and named == [] and back, f"{name}: while the client does not answer its close is drawn live: {named}, and disabled again once it does: {pixel(pic(), *bar)} (disabled)")
        p6("shape disable 0")
        p6("shape commit")
        check(disabled() == [] and wait_for(lambda: close(pixel(pic(), *bar), BUTTON), 5), f"{name}: and live again when the client says so (disabled)")

        # A window in our frame that asked for that alone, and then draws its own title bar: a shape with
        # nothing in it, so no buttons, no drag region and square corners, but our resize band.
        p7, id7 = new("5533aa")
        beside = lambda: ask(ctl, {"cmd": "test_motion", "x": byid(id7)["x"] + 300 + 2, "y": byid(id7)["y"] + 100}).get("edges")
        plain = beside()
        for c in ("decoration server", "frame 300", "shape disable 1", "shape commit"):
            p7(c)
        framed = (byid(id7)["decorated"], (byid(id7).get("shape") or {}).get("disabled"))
        for c in ("decoration", "frame 300"):
            p7(c)
        s7 = byid(id7)
        own = s7.get("shape") or {}
        check(plain == 0 and framed == (True, ["close"]) and not s7["decorated"] and beside() == 8
              and [own.get(k) for k in ("radius", "drag", "controls", "disabled")] == [0, None, None, ["close"]],
              f"{name}: a window in our frame that has a close disabled, then draws its own title bar: {framed} then {own}, its right edge {plain} then {beside()} (disabled)")

        # The bounds as protocol errors.
        for cmds, word in ((["shape radius 33"], "bad_radius"), (["shape drag-many 65"], "too_complex"),
                           (["shape disable 4"], "bad_control"),
                           (["shape appearance 2"], "bad_appearance"), (["shape appearance 4294967295"], "bad_appearance"),
                           (["shape radius 1", "shape second"], "already_shaped")):
            pe, _ = new("777777", 100, 80)
            answers = [pe(c) for c in cmds]
            check(answers[-1].startswith("dead") and wait_for(lambda: logged(word), 2),
                  f"{name}: {' then '.join(cmds)}: a protocol error `{word}`: {answers[-1][:60]} (bounds)")
    finally:
        for pr in probes:
            pr.close()
        stop(comp, log)

    # Frame time with six shaped windows.
    comp, ctl, cenv, log = start(renderer, target, rt, renderer + "-shape-timing", env, extra)
    probes = []
    try:
        for i in range(6):
            pr = Probe(target, cenv)
            probes.append(pr)
            pr(f"toplevel 300 200 {0x224466 + 0x101010 * i:06x}")
            for c in ("shape radius 10", "shape controls 10 14", "shape drag 0 0 300 28", "shape commit"):
                pr(c)
            pr("frame 300")
        ws = ask(ctl, {"cmd": "windows"})["windows"]
        ask(ctl, {"cmd": "bench", "frames": 10}, timeout=60)
        a = cpu_sample(comp.pid)
        ms = sorted(ask(ctl, {"cmd": "bench", "frames": 100}, timeout=60)["ms"])
        b = cpu_sample(comp.pid)
        check(len(ws) == 6 and all((w.get("shape") or {}).get("radius") == 10 and w.get("framed") for w in ws),
              f"{renderer}: six shaped windows, rounded, for the timing (frame time)")
        judge_frames(renderer, FRAME_P95_BOUND_MS[renderer], "six shaped windows", ms, a, b)
    finally:
        for pr in probes:
            pr.close()
        stop(comp, log)


# T448: the corner radius of a server frame (decorations.rs, FRAME_RADIUS)
# and of the checks' shaped windows, the one place each is said here; what
# follows from a radius is computed (corner_cross, corner_reach).
FRAME_RADIUS = 18
SHAPE_RADIUS = 10


def corner_cross(r):
    """How far from the rectangle's corner, on each axis, the continuous
    corner of radius r crosses the diagonal: a superellipse of 1.25 r, of
    exponent 2^1.5 (corners.rs, `sd_continuous`; a window large enough that
    its corner is no pill's)."""
    return 1.25 * r * (1 - 2 ** (-1 / 2 ** 1.5))


def corner_reach(r):
    """How far along an edge, from the rectangle's corner, a corner's
    diagonal grip reaches (grips.rs, the defaults): the curve's span, 1.25 r,
    at least 12."""
    return max(1.25 * r, 12)


def corner_grips(renderer, target, work):
    """T448: a window's grips follow its rounded outline (src/grips.rs). On a
    shaped window (SHAPE_RADIUS) and on a server frame (FRAME_RADIUS, the
    values that follow from it computed): a diagonal resize from
    the notch between the curve and the rectangle's corner, and from beside
    each corner along each of its two edges; a press past the diagonal's
    depth inside the curve (`corner_inside` + 1, 7 points) on the corner's
    diagonal reaches the client; the band and notch of a
    window behind take no press that falls on the window in front; and the
    top 4 points of a maximized window's bar are its bar (a drag there takes
    it out of the zoom), not nothing. Each check names its point."""
    rt = os.path.join(work, renderer + "-grips")
    os.mkdir(rt, 0o700)
    env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1"}
    name = renderer
    comp, ctl, cenv, log = start(renderer, target, rt, renderer + "-grips", env)
    probes = []
    # From a radius: a point of the notch (half way to where the curve
    # crosses the diagonal), one point past the diagonal's depth inside the
    # curve on the diagonal, and
    # how far along an edge a point beside the corner is (2 points short of
    # the diagonal's reach).
    def notch(r):
        return corner_cross(r) / 2

    def deep(r):
        return corner_cross(r) + (GRIPS_DEFAULT["corner_inside"] + 1) / math.sqrt(2)

    def along(r):
        return corner_reach(r) - 2

    def windows():
        return ask(ctl, {"cmd": "windows"})["windows"]

    def byid(i):
        return next(w for w in windows() if w["id"] == i)

    def new(cmds, rgb="3355aa"):
        pr = Probe(target, cenv)
        probes.append(pr)
        before = {w["id"] for w in windows()}
        pr(f"toplevel 300 200 {rgb}")
        for c in cmds:
            pr(c)
        pr("frame 300")
        return pr, next(w["id"] for w in windows() if w["id"] not in before)

    def buttons(pr):
        return int(pr("pointer").split()[3])

    def outline(i):
        """The outline's rectangle: a server frame's whole frame, else the geometry."""
        w = byid(i)
        f = w.get("frame") or w
        return f["x"], f["y"], f["width"], f["height"]

    def corners_of(x, y, w, h):
        """Each corner: its point, the way into the window on x and y, its name."""
        return [((x, y), (1, 1), "top-left"), ((x + w, y), (-1, 1), "top-right"),
                ((x + w, y + h), (-1, -1), "bottom-right"), ((x, y + h), (1, -1), "bottom-left")]

    def diagonal(pr, i, px, py, sx, sy, what):
        """A drag of 10 points outward on both axes from (px, py): both sides
        of the corner move by 10, and the client sees no press."""
        x0, y0, w0, h0 = outline(i)
        b0 = buttons(pr)
        ask(ctl, {"cmd": "test_drag", "x": px, "y": py, "to_x": px - 10 * sx, "to_y": py - 10 * sy})
        pr("frame 500")
        time.sleep(0.1)
        x1, y1, w1, h1 = outline(i)
        want = (x0 - 10 * (sx > 0), y0 - 10 * (sy > 0), w0 + 10, h0 + 10)
        check((x1, y1, w1, h1) == want and buttons(pr) == b0,
              f"{name}: {what} at {px:.2f},{py:.2f}: a diagonal resize, {x0},{y0} {w0}x{h0} to {x1},{y1} {w1}x{h1} (want {want}), "
              f"{buttons(pr) - b0} button events to the client (T448)")

    try:
        for kind, r, cmds in (("shaped", SHAPE_RADIUS, [f"shape radius {SHAPE_RADIUS}", "shape commit"]), ("framed", FRAME_RADIUS, ["decoration server", "frame 500"])):
            pr, i = new(cmds)
            check(kind != "framed" or byid(i).get("decorated"), f"{name}: the {kind} window has its frame: {byid(i)} (T448)")
            for k in range(4):
                x, y, w, h = outline(i)
                (cx, cy), (sx, sy), corner = corners_of(x, y, w, h)[k]
                # The notch: inside the rectangle (a far side's last point is
                # under it), outside the curve.
                diagonal(pr, i, cx + sx * notch(r), cy + sy * notch(r), sx, sy, f"{kind}, the {corner} notch")
                x, y, w, h = outline(i)
                (cx, cy), _, _ = corners_of(x, y, w, h)[k]
                # Beside the corner, 3 points out of the vertical edge and
                # `along` along it; then out of the horizontal edge and along it.
                diagonal(pr, i, cx - sx * 3, cy + sy * along(r), sx, sy, f"{kind}, beside the {corner} corner along its side edge")
                x, y, w, h = outline(i)
                (cx, cy), _, _ = corners_of(x, y, w, h)[k]
                diagonal(pr, i, cx + sx * along(r), cy - sy * 3, sx, sy, f"{kind}, beside the {corner} corner along its {'top' if sy > 0 else 'bottom'} edge")
            # Past the diagonal's depth inside the curve, on the diagonal of
            # a corner of the content: the client's (a framed window's top corners are its
            # bar's, so its bottom ones).
            x, y, w, h = outline(i)
            for (cx, cy), (sx, sy), corner in corners_of(x, y, w, h)[(2 if kind == "framed" else 0):]:
                b0 = buttons(pr)
                px, py = cx + sx * deep(r), cy + sy * deep(r)
                ask(ctl, {"cmd": "test_click", "x": px, "y": py})
                b1 = buttons(pr)
                check(b1 > b0 and outline(i) == (x, y, w, h),
                      f"{name}: {kind}, {GRIPS_DEFAULT['corner_inside'] + 1} points inside the {corner} curve on its diagonal ({px:.2f},{py:.2f}): the client's press, {b1 - b0} button events, "
                      f"no resize: {outline(i)} (T448)")
            pr.close()
            probes.remove(pr)

        # A window in front wins over the band and the notch of one behind.
        pa, a = new([f"shape radius {SHAPE_RADIUS}", "shape commit"], "aa5533")
        pb, b = new([f"shape radius {SHAPE_RADIUS}", "shape commit"], "33aa55")
        ax, ay, aw, ah = outline(a)
        bx, by, bw, bh = outline(b)
        # B moved (Control and Command held) so that its content covers A's
        # top-left corner and the band around it; the drag raises it.
        ask(ctl, {"cmd": "test_key", "code": 29, "state": "press"})
        ask(ctl, {"cmd": "test_key", "code": 125, "state": "press"})
        ask(ctl, {"cmd": "test_drag", "x": bx + 150, "y": by + 100, "to_x": bx + 150 + (ax - 60 - bx), "to_y": by + 100 + (ay - 60 - by)})
        ask(ctl, {"cmd": "test_key", "code": 125, "state": "release"})
        ask(ctl, {"cmd": "test_key", "code": 29, "state": "release"})
        pb("frame 300")
        bx, by, bw, bh = outline(b)
        front = [w["id"] for w in windows()]
        check((bx, by) == (ax - 60, ay - 60), f"{name}: the front window over the corner of the one behind: {bx},{by}, the other at {ax},{ay}, order {front} (T448)")
        n, l = notch(SHAPE_RADIUS), along(SHAPE_RADIUS)
        for px, py, what in ((ax + n, ay + n, "notch"), (ax - 3, ay + l, "band beside the corner"), (ax + l, ay - 3, "band above, beside the corner")):
            ba, bb = buttons(pa), buttons(pb)
            ask(ctl, {"cmd": "test_drag", "x": px, "y": py, "to_x": px - 10, "to_y": py - 10})
            pa("frame 300")
            check(outline(a) == (ax, ay, aw, ah) and outline(b) == (bx, by, bw, bh) and buttons(pb) > bb and buttons(pa) == ba,
                  f"{name}: the behind window's {what} under the front window ({px},{py}): the front client's press ({buttons(pb) - bb} events), "
                  f"the behind one unchanged {outline(a)} ({buttons(pa) - ba} events) (T448)")
        pa.close()
        pb.close()
        probes.clear()

        # A maximized window's bar to its edges: a drag from its top 2
        # points takes it out of the zoom, as from anywhere on the bar.
        pr, i = new(["decoration server", "frame 500"])
        pr("maximize")
        pr("frame 500")
        m = byid(i)
        f = m.get("frame") or {}
        ok = m.get("maximized") and f
        if ok:
            ask(ctl, {"cmd": "test_drag", "x": f["x"] + f["width"] // 2, "y": f["y"] + 2, "to_x": f["x"] + f["width"] // 2, "to_y": f["y"] + 102})
            pr("frame 500")
            time.sleep(0.2)
        u = byid(i)
        check(ok and not u.get("maximized"),
              f"{name}: a maximized window's bar, 2 points from its top: a drag there takes it out of the zoom, was {m.get('maximized')} {f}, now maximized {u.get('maximized')} (T448)")
    finally:
        for pr in probes:
            pr.close()
        stop(comp, log)


# T448, second round: the grips' values (grips.rs, `Grips::DEFAULT`), as the
# `grips` command answers them; the checks read them from the compositor and
# compare with these, so that a change of a default is a change here too.
GRIPS_DEFAULT = {"out": 4.0, "inside": 3.0, "corner_inside": 6.0, "corner_reach": "curve", "corner_min": 12.0}


def grip_edges(g, rect, r, x, y):
    """grips.rs's rule for a resizable window, as the checks expect it: the
    edges a point resizes from (xdg-shell's bits), 0 for none (the curve is
    `sd_continuous`, below, the shader's)."""
    x0, y0, w, h = rect
    x1, y1 = x0 + w, y0 + h
    if not (x0 - g["out"] <= x < x1 + g["out"] and y0 - g["out"] <= y < y1 + g["out"]):
        return 0
    hx, hy = w / 2, h / 2
    r = max(0.0, min(r, hx, hy))
    d = sd_continuous((x - x0 - hx, y - y0 - hy), (hx, hy), r)
    in_rect = x0 <= x < x1 and y0 <= y < y1
    m = min(hx, hy)
    span = m if r >= m else min(1.25 * r, m)
    cr = g["corner_reach"]
    reach = lambda side: max(min(max(1.25 * r, g["corner_min"]) if cr == "curve" else cr, side / 3), span)
    rx, ry = reach(w), reach(h)
    e = (4 if x < x0 + rx else 8 if x >= x1 - rx else 0) | (1 if y < y0 + ry else 2 if y >= y1 - ry else 0)
    corner = e & 12 and e & 3
    if corner:
        ok = (-max(g["corner_inside"], g["inside"]) <= d <= g["out"]) or (in_rect and d > 0)
    else:
        ok = -g["inside"] <= d <= g["out"]
    return e if ok else 0


def edges_cursor(e):
    """cursor.rs's `for_edges`."""
    v, h = e & 3, e & 12
    if v and h:
        return "nwse-resize" if bool(e & 1) == bool(e & 4) else "nesw-resize"
    return "ns-resize" if v else "ew-resize"


def kit_controls():
    """The framework's toolbar metrics, from its sources (T448: the toolbar's
    end control and the window's lights keep their presses): the window
    radius, the toolbar inset, and each control size's height and radius."""
    root = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "kit", "packages", "components", "src")
    ctx = open(os.path.join(root, "window-context.ts")).read()
    sc = open(os.path.join(root, "scale.ts")).read()
    num = lambda text, key: float(re.search(re.escape(key) + r"\s*([0-9.]+)", text).group(1))
    sizes = [(num(m.group(0), "height:"), num(m.group(0), "radius:")) for m in re.finditer(r"(small|regular|large): \{[^}]*\}", sc)]
    return num(ctx, "export const WINDOW_RADIUS ="), num(ctx, "export const TOOLBAR_INSET ="), sizes


def grip_band(renderer, target, work):
    """T448, second round (docs/proposals/resize-grips.md): the band measured
    from the visible outline, at 1x, 1.5x, 1.75x and 2x, on a shaped window
    of radius 18 and of 10 and on a server frame (18). Through `test_motion`
    (the cursor shown and the frame's edges under the pointer, from the one
    function that also starts the resize): each edge's band at its inner and
    outer limits to the half point, 5 points outside no grip, each corner's
    square sampled across the curve and along each edge to its reach. Then
    drags: the press resizes where the shape says, inside the window too, and
    the client gets no press nor release; past the band inside, the client's.
    The app's side: a leave as the pointer enters the band from inside.
    Our controls keep their presses: a frame's close button under the
    corner's diagonal, a shaped window's lights, and the framework's toolbar
    end control (its place read from the framework's sources). A window in
    front wins over the inside band of one behind; a maximized window has
    no grips; a window flush with the screen's edge resizes from its inside
    band. `set_grips` and `grips`: each value moves its line for every
    window at once, read back, refused out of range; `show` tints the
    grips over every window where the rule says, and off takes it away."""
    rt = os.path.join(work, renderer + "-grip-band")
    os.mkdir(rt, 0o700)
    env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1"}
    for scale in (1, 1.5, 1.75, 2):
        at = f"{renderer} at {scale}x"
        more = ("--no-shell-folders",) + (("--scale", str(scale)) if scale != 1 else ())
        comp, ctl, cenv, log = start(renderer, target, rt, f"{renderer}-grip-band{scale}", env, more)
        probes = []
        try:
            g = ask(ctl, {"cmd": "grips"}).get("grips") or {}
            check({k: g.get(k) for k in GRIPS_DEFAULT} == GRIPS_DEFAULT, f"{at}: grips answers the defaults: {g} (T448)")
            g = dict(GRIPS_DEFAULT)

            def windows():
                return ask(ctl, {"cmd": "windows"})["windows"]

            def byid(i):
                return next(w for w in windows() if w["id"] == i)

            def new(cmds, size="220 150"):
                pr = Probe(target, cenv)
                probes.append(pr)
                before = {w["id"] for w in windows()}
                pr(f"toplevel {size} 3355aa")
                for c in cmds:
                    pr(c)
                pr("frame 300")
                return pr, next(w["id"] for w in windows() if w["id"] not in before)

            def outline(i):
                w = byid(i)
                f = w.get("frame") or w
                return f["x"], f["y"], f["width"], f["height"]

            def motion(x, y):
                return ask(ctl, {"cmd": "test_motion", "x": x, "y": y})

            def counts(pr):
                """The client's button events and pointer leaves so far."""
                return int(pr("pointer").split()[3]), int(pr("leaves").split()[1])

            def closes(pr):
                """The close requests the client has read (`serial` reads the
                connection for 100 ms; `pings` reads nothing)."""
                pr("serial")
                return int(pr("pings").split()[-1])

            def sample(rect, r, points, what, framed=False):
                """Each point's cursor and edges against the rule (a frame's
                buttons, hit first, are no grip): the misses, listed."""
                miss = []
                for x, y in points:
                    on_button = framed and any(8 + 20 * k <= x - rect[0] < 22 + 20 * k and 7 <= y - rect[1] < 21 for k in range(3))
                    want = 0 if on_button else grip_edges(g, rect, r, x, y)
                    got = motion(x, y)
                    if got.get("edges") != want or (want and got.get("cursor") != edges_cursor(want)) or (not want and str(got.get("cursor")).endswith("-resize")):
                        miss.append(f"{x - rect[0]:.2f},{y - rect[1]:.2f}: want {want} got {got.get('edges')} {got.get('cursor')}")
                check(not miss and len(points) > 0, f"{at}: {what}: {len(points)} points, the shape and the edges as the rule says; misses {miss[:6]} (T448)")

            kinds = (("shaped r 18", 18, ["shape radius 18", "shape commit"]), ("shaped r 10", 10, ["shape radius 10", "shape commit"]),
                     ("framed", FRAME_RADIUS, ["decoration server", "frame 500"]))
            for kind, r, cmds in kinds:
                pr, i = new(cmds)
                rect = outline(i)
                x0, y0, w, h = rect
                x1, y1 = x0 + w, y0 + h
                # Each edge's middle, at the band's limits to the half point
                # (0.25 either side), and 5 points out.
                lim = [-g["out"] - 5 + 4, -g["out"] - 0.25, -g["out"] + 0.25, -0.25, 0.25, g["inside"] - 0.25, g["inside"] + 0.25]
                mids = [((x0, y0 + h / 2), (1, 0)), ((x1, y0 + h / 2), (-1, 0)), ((x0 + w / 2, y0), (0, 1)), ((x0 + w / 2, y1), (0, -1))]
                pts = [(ex + dx * k, ey + dy * k) for (ex, ey), (dx, dy) in mids for k in lim]
                sample(rect, r, pts, f"{kind}, each edge's band from {g['inside']} inside to {g['out']} outside", kind == "framed")
                far = [(ex - dx * 5, ey - dy * 5) for (ex, ey), (dx, dy) in mids]
                far_hits = [motion(x, y).get("edges") for x, y in far]
                check(far_hits == [0, 0, 0, 0], f"{at}: {kind}, 5 points outside each edge's middle is no grip (the owner's \"way outside\"): {far_hits} (T448)")
                # Each corner's square, across the curve: a grid from `out`
                # outside the rectangle to the reach in; and along each edge,
                # 2 points out and 2 in, on both sides of the reach.
                reach = max(1.25 * r, g["corner_min"])
                corners = [((x0, y0), (1, 1)), ((x1, y0), (-1, 1)), ((x1, y1), (-1, -1)), ((x0, y1), (1, -1))]
                n = 9
                grid = [(cx + sx * (-g["out"] + (a + 0.5) * (reach + g["out"]) / n), cy + sy * (-g["out"] + (b + 0.5) * (reach + g["out"]) / n))
                        for (cx, cy), (sx, sy) in corners for a in range(n) for b in range(n)]
                sample(rect, r, grid, f"{kind}, each corner's square across the curve ({n}x{n})", kind == "framed")
                # On each corner's diagonal, at the diagonal's inner limit and
                # beyond the curve by `out`.
                cross = corner_cross(r)
                diag = []
                for (cx, cy), (sx, sy) in corners:
                    for depth in (g["corner_inside"] - 0.25, g["corner_inside"] + 0.25, -g["out"] + 0.25):
                        k = cross + depth / math.sqrt(2)
                        diag.append((cx + sx * k, cy + sy * k))
                    diag.append((cx + sx * 0.01, cy + sy * 0.01))
                sample(rect, r, diag, f"{kind}, on each corner's diagonal: {g['corner_inside']} inside the curve, the notch's tip", kind == "framed")
                along = [(cx + sx * d, cy + sy * l) for (cx, cy), (sx, sy) in corners for d in (-2, 2) for l in (reach - 0.5, reach + 0.5)]
                along += [(cx + sx * l, cy + sy * d) for (cx, cy), (sx, sy) in corners for d in (-2, 2) for l in (reach - 0.5, reach + 0.5)]
                sample(rect, r, along, f"{kind}, the diagonal's reach along each edge ({reach})", kind == "framed")
                # The press agrees: a drag from 2 points inside the right edge
                # resizes it, the client gets no press nor release; one from
                # 4 points inside the curve on the bottom-right diagonal
                # resizes both; one 5 points outside the right edge, nothing.
                motion(x0 + w / 2, y0 + h / 2)
                b0, _ = counts(pr)
                ask(ctl, {"cmd": "test_drag", "x": x1 - 2, "y": y0 + h / 2 + 10, "to_x": x1 + 18, "to_y": y0 + h / 2 + 10})
                pr("frame 500")
                time.sleep(0.1)
                r1 = outline(i)
                b1, _ = counts(pr)
                check(r1 == (x0, y0, w + 20, h) and b1 == b0,
                      f"{at}: {kind}, a drag from 2 points inside the right edge resizes it: {rect} to {r1}; {b1 - b0} button events to the client (T448)")
                x0, y0, w, h = r1
                k = corner_cross(r) + 4 / math.sqrt(2)
                px, py = x0 + w - k, y0 + h - k
                ask(ctl, {"cmd": "test_drag", "x": px, "y": py, "to_x": px + 10, "to_y": py + 10})
                pr("frame 500")
                time.sleep(0.1)
                r2 = outline(i)
                b2, _ = counts(pr)
                check(r2 == (x0, y0, w + 10, h + 10) and b2 == b0,
                      f"{at}: {kind}, a drag from 4 points inside the bottom-right curve resizes diagonally: {r1} to {r2}; {b2 - b0} button events (T448)")
                x0, y0, w, h = r2
                ask(ctl, {"cmd": "test_drag", "x": x0 + w + 5, "y": y0 + h / 2, "to_x": x0 + w + 25, "to_y": y0 + h / 2})
                pr("frame 300")
                r3 = outline(i)
                check(r3 == r2, f"{at}: {kind}, a drag from 5 points outside the right edge resizes nothing: {r2} to {r3} (T448)")
                # Past the band inside: the client's press (not on a frame's
                # bar: its left side, below the bar).
                ask(ctl, {"cmd": "test_click", "x": x0 + g["inside"] + 1.5, "y": y0 + h / 2})
                b4, _ = counts(pr)
                check(b4 == b2 + 2 and outline(i) == r2, f"{at}: {kind}, {g['inside'] + 1.5} points inside the left edge: the client's press and release ({b4 - b2} events), no resize (T448)")
                # The app's side: from inside the window into the band, a
                # leave; a press, a drag and a release there reach it not.
                motion(x0 + w / 2, y0 + h / 2)
                e0, l0 = counts(pr)
                got = motion(x0 + 1, y0 + h / 2)
                e1, l1 = counts(pr)
                ask(ctl, {"cmd": "test_button", "x": x0 + 1, "y": y0 + h / 2, "state": "press", "still": True})
                motion(x0 - 9, y0 + h / 2)
                ask(ctl, {"cmd": "test_button", "x": x0 - 9, "y": y0 + h / 2, "state": "release", "still": True})
                pr("frame 500")
                time.sleep(0.1)
                e2, l2 = counts(pr)
                r5 = outline(i)
                check(l1 == l0 + 1 and got.get("client") is False and got.get("cursor") == "ew-resize" and e2 == e1 and r5[2] == r2[2] + 10,
                      f"{at}: {kind}, the pointer from the content into the band 1 point inside the left edge: a leave ({l1 - l0}), the client has it not "
                      f"({got.get('client')}), {got.get('cursor')}; a press, drag and release there: {e2 - e1} button events to the client, the window {r2} to {r5} (T448)")
                if kind == "framed":
                    # The close button, where the corner's diagonal reaches
                    # under it, keeps its press: the window is asked to close.
                    x0, y0, w, h = outline(i)
                    bx, by = x0 + 8.5, y0 + 7.5
                    under = grip_edges(g, (x0, y0, w, h), r, bx, by)
                    c0 = closes(pr)
                    ask(ctl, {"cmd": "test_click", "x": bx, "y": by})
                    ok = wait_for(lambda: closes(pr) == c0 + 1, 3)
                    check(under != 0 and ok,
                          f"{at}: the frame's close button at {bx - x0},{by - y0}, in the corner's diagonal ({under}): its press closes ({c0} close requests, then {closes(pr)}) (T448)")
                pr.close()
                probes.remove(pr)

            # A shaped window as the framework's app window: its lights (the
            # compositor's buttons, `shape controls`) and its toolbar's end
            # control (the client's), at the framework's own places.
            wr, inset, sizes = kit_controls()
            check(wr == FRAME_RADIUS and sizes, f"{at}: the framework's window radius {wr} and control sizes {sizes} read from its sources (T448)")
            for height, cr in sizes:
                bar = height + 2 * inset
                pr, i = new(["shape radius %d" % wr, "shape controls %d %d" % (bar / 2 - 6, bar / 2), "shape commit"])
                x0, y0, w, h = outline(i)
                # The end control's point nearest the window's outline (its
                # continuous corner, every point sampled): the client's press.
                cx0, cy0 = x0 + w - inset - height, y0 + inset
                best = None
                for a in range(49):
                    for b in range(49):
                        px, py = cx0 + height * a / 48, cy0 + height * b / 48
                        if sd_continuous((px - cx0 - height / 2, py - cy0 - height / 2), (height / 2, height / 2), cr) > 0:
                            continue
                        d = sd_continuous((px - x0 - w / 2, py - y0 - h / 2), (w / 2, h / 2), wr)
                        if best is None or d > best[0]:
                            best = (d, px, py)
                d, px, py = best
                b0, _ = counts(pr)
                ask(ctl, {"cmd": "test_click", "x": px, "y": py})
                b1, _ = counts(pr)
                clear = -d - max(g["corner_inside"], g["inside"])
                check(b1 == b0 + 2 and outline(i) == (x0, y0, w, h) and clear > 1,
                      f"{at}: the framework's toolbar end control ({height} tall), its point nearest the corner {px - x0:.2f},{py - y0:.2f}, "
                      f"{-d:.2f} inside the outline, {clear:.2f} clear of the diagonal: the client's press ({b1 - b0} events) (T448)")
                # The first light, at its point nearest the corner: a close.
                lx, ly = x0 + bar / 2 - 6 + 0.5, y0 + bar / 2 - 7 + 0.5
                c0 = closes(pr)
                ask(ctl, {"cmd": "test_click", "x": lx, "y": ly})
                ok = wait_for(lambda: closes(pr) == c0 + 1, 3)
                check(ok, f"{at}: a shaped window's first light ({height} tall controls) at {lx - x0},{ly - y0}: its press closes ({c0} close requests, then {closes(pr)}) (T448)")
                pr.close()
                probes.remove(pr)

            # A window in front wins over the inside band of one behind.
            pa, a = new(["shape radius 18", "shape commit"])
            pb, b = new(["shape radius 18", "shape commit"])
            ax, ay, aw, ah = outline(a)
            bx, by, _, _ = outline(b)
            ask(ctl, {"cmd": "test_key", "code": 29, "state": "press"})
            ask(ctl, {"cmd": "test_key", "code": 125, "state": "press"})
            ask(ctl, {"cmd": "test_drag", "x": bx + 110, "y": by + 75, "to_x": bx + 110 + (ax - 60 - bx), "to_y": by + 75 + (ay + 20 - by)})
            ask(ctl, {"cmd": "test_key", "code": 125, "state": "release"})
            ask(ctl, {"cmd": "test_key", "code": 29, "state": "release"})
            pb("frame 300")
            bx, by, bw, bh = outline(b)
            px, py = ax + 1.5, ay + 60
            covered = bx <= px < bx + bw and by <= py < by + bh
            got = motion(px, py)
            ba, bb = counts(pa)[0], counts(pb)[0]
            ask(ctl, {"cmd": "test_drag", "x": px, "y": py, "to_x": px + 10, "to_y": py})
            pa("frame 300")
            check(covered and got.get("edges") == 0 and outline(a) == (ax, ay, aw, ah) and counts(pb)[0] > bb and counts(pa)[0] == ba,
                  f"{at}: the behind window's inside band under the front window ({px},{py}, covered {covered}): {got.get('edges')}, the front client's press, "
                  f"the behind one unchanged {outline(a)} (T448)")
            # One value set changes every window at once, and the cursor with
            # it: `out` 8 makes 7.5 points outside a grip on both windows.
            pa("frame 100")
            ax, ay, aw, ah = outline(a)
            bx, by, bw, bh = outline(b)
            before = [motion(ax + aw + 7.5, ay + ah / 2).get("edges"), motion(bx + bw + 7.5, by + bh / 2).get("edges")]
            s = ask(ctl, {"cmd": "set_grips", "out": 8})
            after = [motion(ax + aw + 7.5, ay + ah / 2), motion(bx + bw + 7.5, by + bh / 2)]
            check(s.get("ok") and s["grips"]["out"] == 8 and s["grips"]["inside"] == g["inside"] and before == [0, 0]
                  and [m.get("edges") for m in after] == [8, 8] and all(m.get("cursor") == "ew-resize" for m in after),
                  f"{at}: set_grips out 8: answered {s.get('grips')}; 7.5 points outside each window's right edge, before {before}, after {[(m.get('edges'), m.get('cursor')) for m in after]} (T448)")
            g["out"] = 8.0
            # Each other value moves its line, read back (on the behind
            # window's right side, which the front one does not cover).
            mid, ar = ay + ah / 2, ax + aw
            k = corner_cross(18) + 4 / math.sqrt(2)
            for req, pt, want, what in (
                ({"inside": 0}, (ar - 0.5, mid), 0, "inside 0: half a point inside the right edge is the client's"),
                ({"inside": 6}, (ar - 5.5, mid), 8, "inside 6: 5.5 points inside the right edge resizes"),
                ({"corner_inside": 2, "inside": 3}, (ar - k, ay + k), 0, "corner_inside 2: 4 points inside the top-right curve is the client's"),
                ({"corner_inside": 6, "corner_reach": 40}, (ar - 39.5, ay - 1), 9, "corner_reach 40: 39.5 along the top from the right, the diagonal"),
                ({"corner_reach": "curve"}, (ar - 39.5, ay - 1), 1, "corner_reach curve: 39.5 along the top from the right, the top alone"),
            ):
                s = ask(ctl, dict({"cmd": "set_grips"}, **req))
                back = ask(ctl, {"cmd": "grips"}).get("grips") or {}
                got = motion(*pt).get("edges")
                check(s.get("ok") and all(back.get(k) == v for k, v in req.items()) and got == want,
                      f"{at}: set_grips {req}: read back {back}; {what}: {got} (T448)")
            for req in ({"out": 16.5}, {"inside": -1}, {"corner_reach": "far"}, {"corner_min": 65}, {"default": True, "out": 3}, {}):
                before = ask(ctl, {"cmd": "grips"}).get("grips")
                s = ask(ctl, dict({"cmd": "set_grips"}, **req))
                check(s.get("ok") is False and s.get("error") and ask(ctl, {"cmd": "grips"}).get("grips") == before,
                      f"{at}: set_grips {req} is refused, nothing changed: {s.get('error')} (T448)")
            s = ask(ctl, {"cmd": "set_grips", "default": True})
            check(s.get("ok") and {k: s["grips"].get(k) for k in GRIPS_DEFAULT} == GRIPS_DEFAULT, f"{at}: set_grips default: the defaults again: {s.get('grips')} (T448)")
            g = dict(GRIPS_DEFAULT)

            # "show" tints the grips over every window, from the rule, and
            # off takes it away: pixels of the picture against the one
            # before, blended with the edge's blue (40%) or the diagonal's
            # orange (50%), premultiplied (grips_show.rs).
            def shot():
                """The screen (`picture` composes the scene as it is now)."""
                return png_rgba(ask(ctl, {"cmd": "picture"})["png"])[2]

            def px_at(rows, x, y):
                return pixel(rows, int(math.floor(x * scale)), int(math.floor(y * scale)))

            def tinted(c, tint, a):
                return tuple(round(t + v * (1 - a / 255)) for t, v in zip(tint, c))

            blue, orange = ((16, 48, 102), 102), ((128, 70, 0), 128)
            ax, ay, aw, ah = outline(a)
            bx, by, _, bh = outline(b)
            ar, ab, mid = ax + aw, ay + ah, ay + ah / 2
            motion(2, 2)
            spots = (
                ((ar + 2, mid), blue, "2 points outside the behind window's right edge"),
                ((ar + 6, mid), None, "6 points outside it"),
                ((ar - 2, mid), blue, "2 points inside it"),
                ((ar - 5, mid), None, "5 points inside it"),
                ((ar - 1, ab - 1), orange, "its bottom-right notch's tip"),
                ((ar - 39, ab + 2), blue, "2 points below its bottom edge, 39 from the right"),
                ((bx - 2, by + bh / 2), blue, "2 points outside the front window's left edge"),
            )
            plain = shot()
            s = ask(ctl, {"cmd": "set_grips", "show": True})
            shown = shot()
            back = ask(ctl, {"cmd": "grips"}).get("grips") or {}
            got = []
            for (x, y), tint, what in spots:
                c0, c1 = px_at(plain, x, y), px_at(shown, x, y)
                want = c0 if tint is None else tinted(c0, *tint)
                got.append((what, c0, c1, close(c1, want, 3)))
            check(s.get("ok") and back.get("show") is True and {k: back.get(k) for k in GRIPS_DEFAULT} == GRIPS_DEFAULT and all(x[3] for x in got),
                  f"{at}: set_grips show: the grips tinted where the rule says, the values unchanged ({back.get('show')}): "
                  f"{[(w, c0, c1) for w, c0, c1, ok in got if not ok] or len(got)} (T448)")
            s = ask(ctl, {"cmd": "set_grips", "show": False})
            gone = shot()
            back = ask(ctl, {"cmd": "grips"}).get("grips") or {}
            same = [(w, px_at(plain, x, y), px_at(gone, x, y)) for (x, y), _, w in spots if not close(px_at(plain, x, y), px_at(gone, x, y), 1)]
            check(s.get("ok") and back.get("show") is False and not same,
                  f"{at}: set_grips show false: the picture as before ({back.get('show')}): {same or len(spots)} (T448)")
            pa.close()
            pb.close()
            probes.clear()

            # A maximized window has no grips, inside its edges or out.
            pr, i = new(["decoration server", "frame 500"])
            pr("maximize")
            pr("frame 500")
            m = byid(i)
            f = m.get("frame") or m
            hits = [motion(x, y).get("edges") for x, y in ((f["x"] + 1, f["y"] + f["height"] / 2), (f["x"] + f["width"] / 2, f["y"] + f["height"] - 1),
                                                            (f["x"] + f["width"] - 1, f["y"] + f["height"] / 2), (f["x"] + 1, f["y"] + f["height"] - 1))]
            check(m.get("maximized") and hits == [0, 0, 0, 0], f"{at}: a maximized window has no grips inside its edges: {hits} (T448)")
            pr.close()
            probes.remove(pr)

            # A window flush with the screen's left edge: its band outside is
            # off the screen; from 1 point inside, a drag resizes it.
            pr, i = new(["shape radius 18", "shape commit"])
            x0, y0, w, h = outline(i)
            ask(ctl, {"cmd": "test_key", "code": 29, "state": "press"})
            ask(ctl, {"cmd": "test_key", "code": 125, "state": "press"})
            ask(ctl, {"cmd": "test_drag", "x": x0 + w / 2, "y": y0 + h / 2, "to_x": w / 2, "to_y": y0 + h / 2})
            ask(ctl, {"cmd": "test_key", "code": 125, "state": "release"})
            ask(ctl, {"cmd": "test_key", "code": 29, "state": "release"})
            pr("frame 300")
            x0, y0, w, h = outline(i)
            got = motion(1, y0 + h / 2)
            ask(ctl, {"cmd": "test_drag", "x": 1, "y": y0 + h / 2, "to_x": 21, "to_y": y0 + h / 2})
            pr("frame 500")
            time.sleep(0.1)
            r1 = outline(i)
            check(x0 == 0 and got.get("edges") == 4 and r1 == (20, y0, w - 20, h),
                  f"{at}: a window flush with the screen's left edge ({x0}): 1 point inside it {got.get('edges')} {got.get('cursor')}; a drag from there {(x0, y0, w, h)} to {r1} (T448)")
        finally:
            for pr in probes:
                pr.close()
            stop(comp, log)


def dark_fallback(renderer, target, work):
    """T812, with no painter: the frame made in code follows the appearance a window says; a window
    with our bar over one point of content keeps its shadow; and a shape object made at version 1,
    asked what only version 2 has."""
    rt = os.path.join(work, renderer + "-dark-fallback")
    os.mkdir(rt, 0o700)
    name, BACK = renderer, (40, 46, 58)
    comp, ctl, cenv, log = start(renderer, target, rt, renderer + "-dark-fallback")
    probes = []

    def pic():
        return png_rgba(ask(ctl, {"cmd": "picture"})["png"])[2]

    def new(w, h, *cmds):
        p = Probe(target, cenv)
        probes.append(p)
        before = {x["id"] for x in ask(ctl, {"cmd": "windows"})["windows"]}
        p(f"toplevel {w} {h} 3355aa")
        for c in cmds:
            p(c)
        p("frame 500")
        return p, next(x["id"] for x in ask(ctl, {"cmd": "windows"})["windows"] if x["id"] not in before)

    def byid(i):
        return next(w for w in ask(ctl, {"cmd": "windows"})["windows"] if w["id"] == i)

    def followed(p, i, place, light, dark):
        """What is drawn at a place, and what is reported, as the window says light, dark, light."""
        seen = []
        for said, want in ((None, light), (1, dark), (0, light)):
            if said is not None:
                p(f"shape appearance {said}")
                p("shape commit")
            wait_for(lambda: close(pixel(pic(), *place), (want,) * 3), 3)
            seen.append((pixel(pic(), *place), (byid(i).get("shape") or {}).get("dark")))
        return seen, all(close(got, (want,) * 3) and told is (want == dark) for (got, told), want in zip(seen, (light, dark, light)))

    try:
        p1, i1 = new(300, 200, "decoration server")
        fr = byid(i1)["frame"]
        seen, ok = followed(p1, i1, (fr["x"] + fr["width"] - 14, fr["y"] + 14), 0xd8, 0x38)
        check(ok, f"{name}: with no painter, our bar is dark on a window that says it is, and light again: {seen} (T812)")
        p2, i2 = new(300, 200, "shape radius 10", "shape controls 10 20", "shape commit")
        w = byid(i2)
        seen, ok = followed(p2, i2, (w["x"] + 13, w["y"] + 20), 0x80, 0x90)
        check(ok, f"{name}: and so are the buttons in a window that draws its own header: {seen} (T812)")
        while probes:
            probes.pop().close()
        wait_for(lambda: not ask(ctl, {"cmd": "windows"})["windows"], 3)

        _, i3 = new(300, 1, "decoration server")
        fr = byid(i3)["frame"]
        rows = pic()
        beside, away = pixel(rows, fr["x"] - 1, fr["y"] + 14), pixel(rows, fr["x"] - 60, fr["y"] + 14)
        check(close(away, BACK) and sum(beside) < 0.9 * sum(BACK),
              f"{name}: a window one point high under our bar has its shadow: {beside} beside {fr}, {away} away from it (T812)")

        # The protocol's version 1 has no appearance: asked for on an object made at version 1,
        # it ends that client, not reaching our code, and nobody else.
        wire = Wire(os.path.join(rt, cenv["WAYLAND_DISPLAY"]))
        try:
            compositor, base, manager = (wire.bind(g) for g in ("wl_compositor", "xdg_wm_base", "rouge_window_shape_manager_v1"))
            surface, xdg, toplevel, shape = (wire.new_id() for _ in range(4))
            wire.send(compositor, 0, struct.pack("<I", surface))
            wire.send(base, 2, struct.pack("<II", xdg, surface))
            wire.send(xdg, 1, struct.pack("<I", toplevel))
            wire.send(manager, 1, struct.pack("<II", shape, toplevel))
            wire.send(shape, 1, struct.pack("<I", 10))
            took = wire.sync()
            wire.send(shape, 4, struct.pack("<I", 1))
            refused = not wire.sync()
            check(took and refused and wire.error is not None and wire.error[0] == 1 and byid(i3)["mapped"],
                  f"{name}: an appearance on a shape object of version 1 is a protocol error, the version's own requests are not: {took}, {wire.error} (T812)")
        finally:
            wire.close()
    finally:
        for p in probes:
            p.close()
        stop(comp, log)


def shape_review(renderer, target, work):
    """T120 stage 4, the outside reviews' round on rouge_window_shape_v1.
    Each check names its point (1 to 7, the review's numbering)."""
    rt = os.path.join(work, renderer + "-shape-review")
    os.mkdir(rt, 0o700)
    tp = os.path.abspath(os.path.join(target, "examples", "test-painter"))
    env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_PING_MS": "600"}
    BACK, C1, BUTTON = (40, 46, 58), (0x33, 0x55, 0xaa), (0xcc, 0x88, 0x00)
    I32_MIN, I32_MAX = -2147483648, 2147483647
    extra = ("--no-shell-folders", "--shell", f"{tp} --set s --styled")
    name = renderer
    probes = []
    run = {"n": 0}

    def fresh():
        # A compositor of its own for each part, so that one that died in a
        # part fails that part's checks and not the next ones.
        global_comp = run.get("comp")
        if global_comp:
            close_all()
            stop(*global_comp)
        run["n"] += 1
        tag = f"{renderer}-review{run['n']}"
        comp, ctl, cenv, log = start(renderer, target, rt, tag, env, extra)
        run.update(comp=(comp, log), ctl=ctl, cenv=cenv, log=os.path.join(rt, tag + ".log"))

    def ctl_ask(req, timeout=10):
        return ask(run["ctl"], req, timeout)

    def pic():
        return png_rgba(ctl_ask({"cmd": "picture"})["png"])[2]

    def wins():
        try:
            return {w["id"]: w for w in ctl_ask({"cmd": "windows"})["windows"]}
        except Exception:
            return {}

    def byid(i):
        return wins().get(i)

    def new(w=300, h=200, rgb="3355aa"):
        pr = Probe(target, run["cenv"])
        probes.append(pr)
        before = set(wins())
        pr(f"toplevel {w} {h} {rgb}")
        return pr, next(i for i in wins() if i not in before)

    def shape(i):
        return (byid(i) or {}).get("shape") or {}

    def controls_inside(i):
        w = byid(i)
        c = (w.get("shape") or {}).get("controls")
        return c is None or (0 <= c[0] <= w["width"] - 54 and 7 <= c[1] <= w["height"] - 7)

    def press(x, y, button=None, state="press"):
        req = {"cmd": "test_button", "x": x, "y": y, "state": state}
        if button is not None:
            req["button"] = button
        ctl_ask(req)

    def drag(x, y, dx, dy):
        ctl_ask({"cmd": "test_drag", "x": x, "y": y, "to_x": x + dx, "to_y": y + dy})

    def presses(pr):
        return int(pr("pointer").split()[3])

    def alive():
        try:
            return ctl_ask({"cmd": "windows"}).get("ok") is True
        except Exception:
            return False

    def logged(word):
        return any(f"protocol error {word}" in l for l in open(run["log"], errors="replace"))

    def close_all():
        while probes:
            probes.pop().close()
        time.sleep(0.3)

    try:
        fresh()
        # --- 1. Arithmetic on numbers the client chooses.
        for cx, cy in ((0, I32_MIN), (I32_MAX, I32_MAX), (I32_MIN, I32_MAX)):
            if not alive():
                fresh()
            pr, i = new()
            r = pr(f"shape controls {cx} {cy}")
            pr("shape commit")
            check(r == "ok" and alive() and controls_inside(i) and shape(i).get("controls") is not None,
                  f"{name}: set_controls({cx}, {cy}): the compositor answers and the block is inside the window: {shape(i).get('controls')} (1)")
            close_all()
        for gx, gy in ((I32_MAX, I32_MAX), (I32_MIN, I32_MIN), (I32_MAX - 50, 0)):
            if not alive():
                fresh()
            pr, i = new()
            pr("shape controls 10 20")
            pr("shape drag 0 0 300 40")
            pr("shape commit")
            r = pr(f"geometry {gx} {gy} 100 100")
            ok = alive()
            w = byid(i)
            check(ok and (w is None or controls_inside(i)),
                  f"{name}: a window geometry at ({gx}, {gy}): the compositor answers ({r[:40]}), the buttons inside the window: {w and w.get('shape')} (1)")
            if ok:
                ctl_ask({"cmd": "picture"})
                check(alive(), f"{name}: and draws it (1)")
            close_all()
        for sx, sy in ((I32_MAX - 10, 0), (I32_MIN + 10, I32_MIN + 10)):
            if not alive():
                fresh()
            pr, i = new()
            pr("shape controls 10 20")
            pr("shape commit")
            r = pr(f"subsurface {sx} {sy} 20 20")
            ok = alive()
            if ok:
                ctl_ask({"cmd": "picture"})
                ctl_ask({"cmd": "test_click", "x": 400, "y": 300})
            check(ok and alive() and controls_inside(i),
                  f"{name}: a subsurface at ({sx}, {sy}): the compositor answers, draws and hits, the buttons inside the window (1)")
            close_all()
        if not alive():
            fresh()
        pr, i = new()
        r = pr(f"shape drag -5 -5 -10 -10 0 0 {I32_MAX} {I32_MAX} {I32_MIN} {I32_MIN} 5 5 sub 10 0 20 40 {I32_MAX - 10} 0 {I32_MAX} 10")
        pr("shape commit")
        d = shape(i).get("drag")
        check(r == "ok" and alive() and d == [["add", 0, 0, 300, 200], ["sub", 10, 0, 20, 40]],
              f"{name}: region rectangles negative, huge or empty are dropped or clipped, subtracts too, and the report shows the effective region: {d} (1)")
        close_all()

        fresh()
        # --- 2. The buttons and the drag region never leave the window.
        pr, i = new(1, 1)
        pr("shape controls 0 0")
        pr("shape drag 0 0 100 100")
        pr("shape commit")
        w = byid(i)
        time.sleep(0.3)
        rows = pic()
        check(shape(i).get("controls") is None and close(pixel(rows, w["x"] + 20, w["y"] + 7), BACK),
              f"{name}: a 1x1 window with controls at (0, 0) gets no buttons: {shape(i)} (2)")
        b0 = presses(pr)
        press(w["x"] + 20, w["y"] + 7)
        press(w["x"] + 20, w["y"] + 7, state="release")
        w2 = byid(i)
        check((w2["x"], w2["y"], w2.get("maximized")) == (w["x"], w["y"], False) and alive(),
              f"{name}: and a press beside it is nobody's: the window unmoved (2)")
        close_all()

        pr, i = new()
        pr("subsurface 0 0 400 300")
        pr("shape controls 330 250")
        pr("shape commit")
        c0 = shape(i).get("controls")
        pr("subsurface-size 10 10")
        time.sleep(0.2)
        w = byid(i)
        c1 = shape(i).get("controls")
        check(c0 == [330, 250] and w["width"] == 300 and c1 == [246, 193] and controls_inside(i),
              f"{name}: a subsurface's own commit shrinks the window: the buttons are clamped to it as it is: {c0} then {c1} (2)")
        rows = wait_for(lambda: (lambda r: r if close(pixel(r, w["x"] + 246 + 3, w["y"] + 193), BUTTON) else None)(pic()), 3) or pic()
        check(close(pixel(rows, w["x"] + 246 + 3, w["y"] + 193), BUTTON) and not close(pixel(rows, w["x"] + 330 + 3, w["y"] + 250), BUTTON),
              f"{name}: and drawn there, not at the old place (2)")
        close_all()

        pr, i = new()
        pr("geometry 12 8 276 184")
        pr("shape controls 10 20")
        pr("shape drag 0 0 50 20")
        pr("shape commit")
        w = byid(i)
        ok = wait_for(lambda: close(pixel(pic(), w["x"] + 10 + 3, w["y"] + 20), BUTTON), 3)
        check(ok and (w["width"], w["height"]) == (276, 184), f"{name}: with a geometry at (12, 8), the buttons are placed from the geometry's origin (2)")
        b0 = presses(pr)
        drag(w["x"] + 40, w["y"] + 10, 30, 20)
        w2 = byid(i)
        check((w2["x"] - w["x"], w2["y"] - w["y"]) == (30, 20) and presses(pr) == b0,
              f"{name}: and the drag region from it: moved {(w2['x'] - w['x'], w2['y'] - w['y'])} (2)")
        close_all()

        fresh()
        # --- 3. Input.
        pr, i = new()
        pr("shape controls 10 20")
        pr("shape drag 0 0 300 60")
        pr("shape commit")
        w = byid(i)
        b0 = presses(pr)
        press(w["x"] + 150, w["y"] + 40, button=0x111)
        press(w["x"] + 150, w["y"] + 40, button=0x111, state="release")
        check(presses(pr) > b0 and byid(i)["x"] == w["x"], f"{name}: the right button in the drag region goes to the client (3)")
        # Another button held: nothing of the shape starts.
        press(w["x"] + 150, w["y"] + 100, button=0x111)
        b1 = presses(pr)
        drag(w["x"] + 150, w["y"] + 40, 30, 20)
        press(w["x"] + 150, w["y"] + 100, button=0x111, state="release")
        w2 = byid(i)
        check((w2["x"], w2["y"]) == (w["x"], w["y"]) and presses(pr) > b1,
              f"{name}: with another button held, a press in the drag region is the client's: moved {(w2['x'] - w['x'], w2['y'] - w['y'])} (3)")
        # A popup over the buttons wins.
        pr("popup 80 40 aa0000")
        time.sleep(0.2)
        b2 = presses(pr)
        ctl_ask({"cmd": "test_click", "x": w["x"] + 10 + 3, "y": w["y"] + 20})
        time.sleep(0.2)
        w3 = byid(i)
        check(presses(pr) > b2 and not w3.get("maximized") and pr("pings").split()[3] == "0",
              f"{name}: a press on a popup over the buttons goes to the popup (3)")
        pr("popup-destroy")
        # A grab in progress: a popup with a grab, then a press in the drag region.
        ctl_ask({"cmd": "test_click", "x": w["x"] + 150, "y": w["y"] + 150})
        pr("popup 80 40 aa0000 grab last")
        drag(w["x"] + 200, w["y"] + 40, 30, 20)
        w4 = byid(i)
        check((w4["x"], w4["y"]) == (w["x"], w["y"]), f"{name}: while a popup's grab is in progress the drag region starts nothing (3)")
        pr("popup-destroy")
        close_all()

        pr, i = new()
        pr("shape radius 10")
        pr("shape commit")
        pr("maximize")
        pr("frame 500")
        time.sleep(0.2)
        s = shape(i)
        rows = pic()
        check(byid(i).get("maximized") and s.get("radius_drawn") == 0 and close(pixel(rows, 0, 0), C1),
              f"{name}: no radius while maximized: {s} (3)")
        close_all()
        pr, i = new(40, 30)
        pr("shape radius 32")
        pr("shape commit")
        # (radius_drawn is what the last frame drew: after one.)
        wait_for(lambda: shape(i).get("radius_drawn") == 15, 2)
        check(shape(i).get("radius_drawn") == 15, f"{name}: the radius is bounded by half the smaller side: {shape(i)} (3)")
        close_all()
        pr, i = new()
        ctl_ask({"cmd": "test_radius", "id": i, "radius": 10})
        pr("shape radius 0")
        pr("shape commit")
        time.sleep(0.2)
        w = byid(i)
        check(shape(i).get("radius_drawn") == 0 and not w.get("framed"), f"{name}: an explicit 0 from a shape object is square, with no fallback radius: {shape(i)} (3)")
        close_all()

        fresh()
        # --- 4. Cost.
        pr, i = new()
        pr("shape radius 10")
        pr("shape commit")
        r0 = shape(i).get("recomputes")
        pr("shape radius 10")
        pr("shape commit")
        check(shape(i).get("recomputes") == r0, f"{name}: a commit that changes nothing recomputes nothing: {r0} then {shape(i).get('recomputes')} (4)")
        close_all()

        fresh()
        # --- 5. The shape belongs to the toplevel.
        pr, i = new()
        pr("shape radius 4")
        pr("shape commit")
        pr("shape destroy-toplevel")
        r = pr("shape radius 3")
        check(r.startswith("dead") and wait_for(lambda: logged("gone"), 2), f"{name}: a request after the toplevel is destroyed is `gone`, the surface alive: {r[:50]} (5)")
        close_all()
        pr, i = new()
        pr("shape radius 5")
        pr("shape commit")
        pr("retoplevel")
        j = max(wins())
        s0 = shape(j)
        r = pr("shape radius 4")
        pr("shape commit")
        check(r == "ok" and "radius" not in s0 and shape(j).get("radius") == 4,
              f"{name}: a new toplevel on the same surface starts with no shape and may get one: {s0} then {shape(j)} (5)")
        close_all()

        fresh()
        # --- Second reading, A: the geometry is never larger than what the
        # client has on screen.
        pb, ib = new(700, 500, "885522")
        pr, i = new(1, 1)
        pr("input-empty")
        pr("shape controls 10 20")
        pr("shape drag 0 0 4000 4000")
        pr("shape commit")
        pr("geometry 0 0 4000 4000")
        time.sleep(0.2)
        w, b = byid(i), byid(ib)
        rows = pic()
        at = (w["x"] + 10 + 3, w["y"] + 20)
        under = b["x"] <= at[0] < b["x"] + 700 and b["y"] <= at[1] < b["y"] + 500
        n0 = presses(pb)
        ask_click = ctl_ask({"cmd": "test_click", "x": at[0], "y": at[1]})
        time.sleep(0.2)
        check(under and (w["width"], w["height"]) == (1, 1) and shape(i).get("controls") is None
              and not close(pixel(rows, at[0] - 2, at[1] - 4), BUTTON) and presses(pb) > n0 and pr("pings").split()[3] == "0",
              f"{name}: a 1x1 surface, empty input, geometry 4000x4000: geometry {w['width']}x{w['height']}, no buttons, a press there reaches the window beneath (A)")
        pr("decoration server")
        pr("frame 300")
        f = byid(i).get("frame") or {}
        check(f.get("width") == 1, f"{name}: with our frame, the bar is as wide as the surface, not the geometry asked: {f} (A)")
        close_all()

        # --- D: hitting the client's surface uses the true geometry origin
        # (the clamp to ±65536 is for our own sums only).
        pr, i = new(1, 1)
        pr("subsurface 70000 0 300 200")
        pr("geometry 70000 0 300 200")
        time.sleep(0.2)
        w = byid(i)
        n0 = presses(pr)
        ctl_ask({"cmd": "test_click", "x": w["x"] + 20, "y": w["y"] + 20})
        time.sleep(0.2)
        check((w["width"], w["height"]) == (300, 200) and presses(pr) > n0,
              f"{name}: a geometry starting at (70000, 0): a press on the window reaches its surface (D)")
        close_all()

        # --- B: decoration mode on the state the client committed.
        pr, i = new()
        pr("decoration server")
        pr("frame 300")
        d0 = byid(i)
        pr("noack on")
        pr("decoration")
        time.sleep(0.2)
        d1 = byid(i)
        rows = pic()
        check(d0.get("decorated") and d1.get("decorated") and d1.get("frame") is not None,
              f"{name}: a server-framed client asking for its own frame and not committing keeps ours: {d1.get('decorated')} (B)")
        pr("noack off")
        close_all()
        pr, i = new()
        pr("noack on")
        pr("decoration server")
        time.sleep(0.2)
        d2 = byid(i)
        check(not d2.get("decorated") and d2.get("frame") is None,
              f"{name}: a client asking for our frame and not committing gets none yet: {d2.get('decorated')} (B)")
        pr("noack off")
        pr("decoration server")
        pr("frame 300")
        check(byid(i).get("decorated"), f"{name}: and gets it once it acknowledges and commits (B)")
    finally:
        close_all()
        if run.get("comp"):
            stop(*run["comp"])


def modes(renderer, target, work):
    """T263: the window's mode (docs/window-frames.md, "Fullscreen and
    maximize: the window's mode"). Each check names its row of the table
    (R1 to R15), the guarantee (G), the layers (L), the popup (P), the
    backdrop (B), or the orders (O)."""
    rt = os.path.join(work, renderer + "-modes")
    os.mkdir(rt, 0o700)
    tp = os.path.abspath(os.path.join(target, "examples", "test-painter"))
    env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_PING_MS": "600"}
    C = (0x33, 0x55, 0xaa)
    I32_MAX = 2147483647
    extra = ("--no-shell-folders", "--shell", f"{tp} --set s --styled")
    name = renderer
    probes = []
    run = {"n": 0}

    def close_all():
        while probes:
            probes.pop().close()
        time.sleep(0.3)
        # Each part starts after the quiet time of the one before (mode.rs:
        # ten seconds after a take-out); the quiet time's own checks are
        # made between two of these.
        if run.get("comp"):
            try:
                ctl_ask({"cmd": "test_quiet_over"})
            except Exception:
                pass

    def fresh(more=()):
        if run.get("comp"):
            close_all()
            stop(*run["comp"])
        run["n"] += 1
        tag = f"{renderer}-modes{run['n']}"
        comp, ctl, cenv, log = start(renderer, target, rt, tag, env, extra + tuple(more))
        run.update(comp=(comp, log), ctl=ctl, cenv=cenv, log=os.path.join(rt, tag + ".log"))

    def ctl_ask(req, timeout=10):
        return ask(run["ctl"], req, timeout)

    def pic():
        return png_rgba(ctl_ask({"cmd": "picture"})["png"])[2]

    def wins():
        try:
            return {w["id"]: w for w in ctl_ask({"cmd": "windows"})["windows"]}
        except Exception:
            return {}

    def byid(i):
        return wins().get(i) or {}

    def md(i):
        return byid(i).get("mode") or {}

    def new(w=300, h=200, rgb="3355aa", flags=""):
        pr = Probe(target, run["cenv"])
        probes.append(pr)
        before = set(wins())
        pr(f"toplevel {w} {h} {rgb} {flags}".strip())
        return pr, next(i for i in wins() if i not in before)

    def place(i):
        w = byid(i)
        return (w.get("x"), w.get("y"), w.get("width"), w.get("height"))

    def presses(pr):
        return int(pr("pointer").split()[3])

    def alive():
        try:
            return ctl_ask({"cmd": "windows"}).get("ok") is True
        except Exception:
            return False

    def mod_drag(x, y, dx, dy):
        ctl_ask({"cmd": "test_key", "code": 29, "state": "press"})
        ctl_ask({"cmd": "test_key", "code": 125, "state": "press"})
        ctl_ask({"cmd": "test_drag", "x": x, "y": y, "to_x": x + dx, "to_y": y + dy})
        ctl_ask({"cmd": "test_key", "code": 125, "state": "release"})
        ctl_ask({"cmd": "test_key", "code": 29, "state": "release"})

    def follow(pr):
        pr("frame 500")
        time.sleep(0.2)

    def full(pr):
        """The fullscreen state of the probe's last configure."""
        return pr("states").split()[4:5] == ["1"]

    def mod_down():
        ctl_ask({"cmd": "test_key", "code": 29, "state": "press"})
        ctl_ask({"cmd": "test_key", "code": 125, "state": "press"})

    def mod_up():
        ctl_ask({"cmd": "test_key", "code": 125, "state": "release"})
        ctl_ask({"cmd": "test_key", "code": 29, "state": "release"})

    try:
        fresh()
        # --- R1: Normal, set_fullscreen: at once, saved written, one
        # configure; before the client follows, centered on the black
        # backdrop.
        pr, i = new()
        p0 = place(i)
        pr("noack on")
        r = pr("fullscreen on")
        m = md(i)
        rows = pic()
        check(r == "configures 1" and m.get("mode") == "fullscreen" and m.get("saved") == list(p0)
              and place(i)[:2] == (0, 0) and close(pixel(rows, 5, 5), (0, 0, 0)) and close(pixel(rows, 300, 250), C) and not close(pixel(rows, 200, 150), C),
              f"{name}: Normal + set_fullscreen, the client not acknowledging: fullscreen at once, saved {m.get('saved')}, placed at {place(i)[:2]}, drawn centered on black: {r}, {pixel(rows, 5, 5)}, {pixel(rows, 300, 250)} (R1)")
        pr("noack off")
        follow(pr)
        rows = pic()
        check(place(i) == (0, 0, 800, 600) and md(i).get("mode") == "fullscreen" and byid(i).get("frame") is None and close(pixel(rows, 0, 0), C),
              f"{name}: and once it follows: the whole output, nothing of a frame: {place(i)} (R1)")
        close_all()

        # --- R2, R3, R6, R5: Normal and Maximized.
        pr, i = new()
        p0 = place(i)
        a, b = pr("fullscreen off"), pr("unmaximize")
        check(a == "configures 1" and b == "configures 1" and md(i).get("mode") == "normal" and place(i) == p0,
              f"{name}: Normal + unset_fullscreen or unset_maximized: unchanged, answered with one configure each (xdg-shell): {a}, {b} (R3)")
        r = pr("maximize")
        m = md(i)
        check(r == "configures 1" and m.get("mode") == "maximized" and m.get("saved") == list(p0) and pr("states").startswith("states max 1 full 0"),
              f"{name}: Normal + set_maximized: maximized, saved {m.get('saved')} (R2)")
        a, b = pr("maximize"), pr("fullscreen off")
        check(a == "configures 1" and b == "configures 1" and md(i).get("mode") == "maximized" and md(i).get("saved") == list(p0),
              f"{name}: Maximized + set_maximized or unset_fullscreen: unchanged, one configure each: {a}, {b} (R6)")
        follow(pr)
        r = pr("unmaximize")
        s = pr("states")
        follow(pr)
        m = md(i)
        check(r == "configures 1" and s == "states max 0 full 0 size 300 200" and m.get("mode") == "normal" and m.get("saved") is None and place(i) == p0,
              f"{name}: Maximized + unset_maximized: back at the saved place and size: {s}, {place(i)} (R5)")
        close_all()

        # --- R5 (the zoom button), on a shaped window's controls.
        pr, i = new()
        p0 = place(i)
        for c in ("shape controls 10 20", "shape commit"):
            pr(c)
        ctl_ask({"cmd": "test_click", "x": p0[0] + 10 + 3 + 40, "y": p0[1] + 20})
        follow(pr)
        z = md(i).get("mode")
        w = byid(i)
        ctl_ask({"cmd": "test_click", "x": w["x"] + 10 + 3 + 40, "y": w["y"] + 20})
        follow(pr)
        check(z == "maximized" and md(i).get("mode") == "normal" and place(i) == p0,
              f"{name}: the zoom button: maximized, then back at the saved place: {z}, {place(i)} (R5)")
        close_all()

        # --- R4, R8, R9, R10, R11: fullscreen with maximized behind.
        pr, i = new()
        p0 = place(i)
        pr("maximize")
        follow(pr)
        r = pr("fullscreen on")
        m = md(i)
        check(r == "configures 1" and m.get("mode") == "fullscreen" and m.get("back_maximized") and m.get("saved") == list(p0),
              f"{name}: Maximized + set_fullscreen: fullscreen, back to maximized, saved kept: {m} (R4)")
        follow(pr)
        r = pr("fullscreen on")
        check(r == "configures 1" and md(i).get("mode") == "fullscreen" and md(i).get("back_maximized"),
              f"{name}: Fullscreen + set_fullscreen: unchanged, one configure: {r} (R11)")
        r = pr("unmaximize")
        m = md(i)
        check(r == "configures 1" and m.get("mode") == "fullscreen" and not m.get("back_maximized") and m.get("saved") == list(p0),
              f"{name}: Fullscreen + unset_maximized: back to normal, still fullscreen, saved kept: {r} (R10)")
        r = pr("maximize")
        m = md(i)
        check(r == "configures 1" and m.get("mode") == "fullscreen" and m.get("back_maximized") and m.get("saved") == list(p0),
              f"{name}: Fullscreen + set_maximized: back to maximized, still fullscreen: {r} (R9)")
        r = pr("fullscreen off")
        follow(pr)
        m = md(i)
        check(r == "configures 1" and m.get("mode") == "maximized" and m.get("saved") == list(p0) and place(i) == (0, 0, 800, 600),
              f"{name}: Fullscreen (back maximized) + unset_fullscreen: maximized, saved kept: {place(i)} (R8)")
        pr("unmaximize")
        follow(pr)
        check(place(i) == p0, f"{name}: and unmaximized: at the saved place and size: {place(i)} (R8)")
        pr("fullscreen on")
        follow(pr)
        pr("fullscreen off")
        follow(pr)
        check(md(i).get("mode") == "normal" and place(i) == p0, f"{name}: Fullscreen (back normal) + unset_fullscreen: at the saved place and size: {place(i)} (R8)")
        close_all()

        # --- O: every order of two and three, then out: the saved place.
        seqs = [("maximize", "fullscreen on"), ("fullscreen on", "maximize"), ("maximize", "fullscreen on", "unmaximize"),
                ("fullscreen on", "maximize", "fullscreen off"), ("fullscreen on", "unmaximize", "maximize"),
                ("maximize", "unmaximize", "fullscreen on"), ("fullscreen on", "fullscreen off", "maximize")]
        for seq in seqs:
            pr, i = new()
            p0 = place(i)
            for c in seq:
                pr(c)
                follow(pr)
            pr("fullscreen off")
            follow(pr)
            pr("unmaximize")
            follow(pr)
            check(md(i).get("mode") == "normal" and place(i) == p0, f"{name}: {' then '.join(seq)}, then out: at {place(i)}, saved {p0} (O)")
            close_all()
        # Two requests before one commit.
        pr, i = new()
        p0 = place(i)
        pr("noack on")
        a, b = pr("fullscreen on"), pr("fullscreen off")
        m = md(i)
        check(a == "configures 1" and b == "configures 1" and m.get("mode") == "normal" and place(i)[:2] == p0[:2] and m.get("saved") is None,
              f"{name}: fullscreen then back before any commit: normal at its place: {place(i)}, {m} (O)")
        close_all()

        # --- R7, R12, G: the person takes a window out.
        pr, i = new()
        p0 = place(i)
        pr("maximize")
        follow(pr)
        time.sleep(1.1)
        pr("freeze")
        mod_drag(400, 300, 60, 50)
        m = md(i)
        pr("thaw")
        check(m.get("mode") == "normal" and m.get("taken_out") and m.get("crop") == [300, 200],
              f"{name}: Maximized + the modifier drag, the client not reading: normal, flagged, cropped to {m.get('crop')} (R7; the third reading)")
        close_all()
        pr, i = new()
        p0 = place(i)
        pr("fullscreen on")
        follow(pr)
        time.sleep(1.1)
        pr("freeze")
        mod_drag(400, 300, 60, 50)
        g = byid(i)
        m = md(i)
        check(m.get("mode") == "normal" and m.get("taken_out") and (g["x"], g["y"]) != (0, 0) and m.get("crop") == [300, 200],
              f"{name}: Fullscreen + the modifier drag, the client not reading: normal, taken out, at {(g['x'], g['y'])} (R12)")
        pr("thaw")
        pr("buffer 800 600")
        time.sleep(0.2)
        g = byid(i)
        rows = pic()
        # (Away from the pointer, which the take-out leaves over the window.)
        inside = (g["x"] + 30, g["y"] + 30)
        beyond = (min(g["x"] + 400, 790), min(g["y"] + 100, 590))
        check(md(i).get("mode") == "normal" and close(pixel(rows, *inside), C) and not close(pixel(rows, *beyond), C),
              f"{name}: the client committing output-sized buffers stays out, drawn cropped to its saved size: {md(i)}, {pixel(rows, *inside)}, {pixel(rows, *beyond)} (G)")
        r = pr("fullscreen on")
        s = pr("states")
        check(r == "configures 1" and s.startswith("states max 0 full 0") and md(i).get("mode") == "normal",
              f"{name}: and asking for fullscreen again is refused: {r}, {s} (G)")
        pr("unmap")
        pr("remap")
        r = pr("fullscreen on")
        check(md(i).get("mode") == "normal" and md(i).get("taken_out") and pr("states").startswith("states max 0 full 0"),
              f"{name}: unmapped and mapped again, still refused: {r} (G)")
        before = set(wins())
        pr("toplevel 200 150 3355aa fullscreen")
        j = next(k for k in wins() if k not in before)
        check(md(j).get("mode") == "normal" and pr("states").startswith("states max 0 full 0"),
              f"{name}: a new window of that client asking for fullscreen at map is mapped normal: {md(j)} (G)")
        w = byid(j)
        ctl_ask({"cmd": "test_click", "x": w["x"] + 20, "y": w["y"] + 20})
        time.sleep(0.2)
        r = pr("fullscreen on")
        check(not md(j).get("taken_out") and md(j).get("mode") == "fullscreen",
              f"{name}: once the person presses in one of its windows, fullscreen is granted again: {md(j)} (G)")
        close_all()
        # A client never taken out may open a window that starts fullscreen.
        pr, i = new(flags="fullscreen")
        check(md(i).get("mode") == "fullscreen" and place(i)[:2] == (0, 0), f"{name}: a new client's window may start fullscreen: {place(i)} (G)")
        close_all()

        # --- R14: unmap in each mode, map again.
        for c in ("maximize", "fullscreen on"):
            pr, i = new()
            pr(c)
            follow(pr)
            pr("unmap")
            m = md(i)
            pr("remap")
            time.sleep(0.2)
            # (Its client still draws at the size it was last given: an
            # output-sized normal window, placed by the cascade.)
            check(m.get("mode") == "normal" and m.get("saved") is None and md(i).get("mode") == "normal"
                  and pr("states").startswith("states max 0 full 0"),
                  f"{name}: {c}, unmapped: normal, nothing saved; mapped again normal at {place(i)} (R14)")
            close_all()

        # --- R13: acknowledging and committing changes nothing, in each
        # mode: the client follows, commits again, and commits a buffer of
        # another size; the mode, what is saved and the place stay.
        for steps in (("noop",), ("maximize",), ("fullscreen on",), ("maximize", "fullscreen on")):
            pr, i = new()
            for c in steps:
                if c != "noop":
                    pr(c)
                    follow(pr)
            m0, p0 = md(i), place(i)
            for c in ("frame 300", "frame 300", "buffer 200 150", "frame 300", "buffer 260 180"):
                pr(c)
            time.sleep(0.2)
            m1, p1 = md(i), place(i)
            # The place stays (a fullscreen one's at the output's origin, its
            # last buffer, 260x180, drawn centered on the backdrop, which
            # still covers the output).
            placed = p1[:2] == p0[:2]
            if m0.get("mode") == "fullscreen":
                rows = pic()
                placed = placed and p0[:2] == (0, 0) and close(pixel(rows, 5, 5), (0, 0, 0)) and close(pixel(rows, 300, 250), C)
            # (Configures outstanding are the client's timing, not the mode.)
            same = {k: v for k, v in m0.items() if k != "outstanding"} == {k: v for k, v in m1.items() if k != "outstanding"}
            check(same and m0.get("mode") and placed,
                  f"{name}: {' then '.join(steps)}, then acknowledged and committed five times (two of other sizes): "
                  f"mode, saved and place unchanged (a fullscreen one's smaller buffer drawn centered): {m0.get('mode')} -> {m1.get('mode')}, at {p0[:2]} -> {p1[:2]} (R13)")
            close_all()

        # --- R15: the toplevel destroyed, and the client gone, in each
        # mode; nothing left in the windows report (the space and the
        # windows not yet mapped) once it is gone. Within the quiet time after
        # a take-out, a new toplevel asking fullscreen at map maps normal.
        n0 = len(wins())
        for steps in (("noop",), ("maximize",), ("fullscreen on",), ("maximize", "fullscreen on"), ("fullscreen on", "drag")):
            what = " then ".join(steps)
            for gone in ("toplevel", "client"):
                pr, i = new()
                for c in steps:
                    if c == "drag":
                        mod_drag(400, 300, 60, 50)
                        time.sleep(0.2)
                    elif c != "noop":
                        pr(c)
                        follow(pr)
                marked = bool(md(i).get("taken_out"))
                if gone == "toplevel":
                    pr("shape destroy-toplevel")
                    time.sleep(0.2)
                    left = wins()
                    ok = i not in left and len(left) == n0 and alive()
                    if marked:
                        # A new toplevel of the same connection, asking
                        # fullscreen at map within the quiet time: normal.
                        before = set(wins())
                        pr("toplevel 200 150 3355aa fullscreen")
                        j = next((k for k in wins() if k not in before), None)
                        ok = ok and j is not None and md(j).get("mode") == "normal"
                    check(ok, f"{name}: {what}, the toplevel destroyed: gone from the report ({len(left)} windows, {n0} before)"
                              + (", its next window maps normal within the quiet time" if marked else "") + " (R15)")
                    close_all()
                else:
                    close_all()
                    left = wins()
                    ok = len(left) == n0 and alive()
                    if marked:
                        # After the quiet time, a new client may start
                        # fullscreen.
                        pr, j = new(flags="fullscreen")
                        ok = ok and md(j).get("mode") == "fullscreen"
                        close_all()
                    check(ok, f"{name}: {what}, the client gone: nothing left in the report ({len(left)} windows, {n0} before)"
                              + (", and after the quiet time a new client starts fullscreen" if marked else "") + " (R15)")

        # === The two readings of the first build (T263, round two). Each
        # check names its class (A to D) and the findings it holds
        # (S: the security reading's, C: the correctness reading's).
        def out_by_person(pr, i, dx=60, dy=50):
            """Fullscreen, the client following with an output-sized buffer,
            then taken out by the modifier drag; its buffer not followed."""
            pr("fullscreen on")
            follow(pr)
            mod_drag(400, 300, dx, dy)
            time.sleep(0.2)

        def clicks(pr, x, y):
            b = presses(pr)
            ctl_ask({"cmd": "test_click", "x": x, "y": y})
            time.sleep(0.15)
            return presses(pr) - b

        # A: a geometry alone lifts nothing, and nothing of the buffer
        # beyond the saved rectangle is drawn or hit.
        pr, i = new()
        out_by_person(pr, i)
        x, y = place(i)[:2]
        pr("geometry 0 0 300 200")
        time.sleep(0.2)
        px, py = min(x + 340, 790), y + 100
        rows = pic()
        got = clicks(pr, px, py)
        check(md(i).get("crop") == [300, 200] and not close(pixel(rows, px, py), C) and got == 0,
              f"{name}: taken out, a geometry of the saved size over an output-sized buffer: still cropped, nothing beyond drawn or hit: "
              f"{md(i).get('crop')}, {pixel(rows, px, py)}, {got} presses (A: S1, C2)")
        # A subsurface reaching out of the saved rectangle keeps it cropped,
        # even with a main buffer of the saved size.
        pr("subsurface -200 -100 900 700")
        pr("buffer 300 200")
        time.sleep(0.2)
        rows = pic()
        qx, qy = max(x - 50, 2), y + 50
        got = clicks(pr, qx, qy)
        check(md(i).get("crop") == [300, 200] and not close(pixel(rows, qx, qy), (0x77, 0x77, 0x77)) and got == 0,
              f"{name}: and a subsurface reaching out of it: still cropped, not drawn or hit outside: {md(i).get('crop')}, {pixel(rows, qx, qy)}, {got} (A: S1, C2)")
        close_all()
        # The crop lifts once what the client has fits: its geometry at most
        # the saved size, and its surfaces within it and an app's own shadow.
        pr, i = new()
        out_by_person(pr, i)
        pr("buffer 340 240")
        pr("geometry 20 20 300 200")
        time.sleep(0.2)
        lifted = md(i).get("crop")
        check(lifted is None, f"{name}: a 300x200 geometry in a 340x240 buffer (a 20-point shadow): the crop lifts: {lifted} (A)")
        close_all()
        # Saved is the effective rectangle: maximize and back before the
        # client follows, and a second fullscreen before a commit.
        pr, i = new()
        out_by_person(pr, i)
        r1, r2 = pr("maximize"), pr("unmaximize")
        s = pr("states")
        check(md(i).get("mode") == "normal" and s.endswith("size 300 200") and md(i).get("crop") == [300, 200],
              f"{name}: taken out, maximized and back before following: the saved size, cropped: {s}, {md(i)} (A: S5, C1)")
        close_all()
        pr, i = new()
        pr("fullscreen on")
        follow(pr)
        pr("fullscreen off")
        pr("fullscreen on")
        m = md(i)
        pr("fullscreen off")
        s = pr("states")
        check(m.get("saved") == [*place(i)[:2], 300, 200] and s.endswith("size 300 200"),
              f"{name}: out of fullscreen and in again before a commit: saved stays the 300x200 window: {m.get('saved')}, {s} (A: C1)")
        close_all()
        # The frame, bar and resize follow the saved rectangle.
        pr, i = new()
        pr("decoration server")
        follow(pr)
        out_by_person(pr, i)
        f = byid(i).get("frame") or {}
        x, y = place(i)[:2]
        check(f.get("width") == 300 and f.get("height", 0) <= 200 + 28,
              f"{name}: a server-framed window taken out: its frame is the saved rectangle's: {f} (A: S9, C7)")
        ctl_ask({"cmd": "test_key", "code": 29, "state": "press"})
        ctl_ask({"cmd": "test_key", "code": 125, "state": "press"})
        ctl_ask({"cmd": "test_drag", "x": x + 300 - 3, "y": y + 100, "to_x": x + 300 - 3 + 40, "to_y": y + 100})
        ctl_ask({"cmd": "test_key", "code": 125, "state": "release"})
        ctl_ask({"cmd": "test_key", "code": 29, "state": "release"})
        s = pr("states")
        check(s.endswith("size 340 200"), f"{name}: and a resize from its right edge starts from the saved size: {s} (A: C7)")
        close_all()
        # A popup reaching past the crop is drawn and hit (not the body).
        pr, i = new()
        out_by_person(pr, i)
        x, y = place(i)[:2]
        # (Centered on the point (10, 10) of the window: it reaches 240
        # points left of it.)
        pr("popup 500 60 aa0000")
        time.sleep(0.2)
        qx, qy = x - 50, y + 10
        rows = pic()
        got = clicks(pr, qx, qy)
        check(close(pixel(rows, qx, qy), (0xaa, 0, 0)) and got == 2,
              f"{name}: a popup reaching past the crop is drawn and hit there: {pixel(rows, qx, qy)}, {got} (A: C8)")
        pr("popup-destroy")
        close_all()

        # B: the mark covers every fullscreen grant of the client.
        pr, a = new()
        pr("fullscreen on")
        follow(pr)
        before = set(wins())
        pr("toplevel 200 150 aa5533 fullscreen nobuffer")
        b = next(k for k in wins() if k not in before)
        held = md(b).get("mode")
        mod_drag(400, 300, 60, 50)
        time.sleep(0.2)
        demoted = md(b).get("mode")
        pr("buffer 200 150")
        time.sleep(0.2)
        check(held == "fullscreen" and demoted == "normal" and md(b).get("mode") == "normal" and pr("states").startswith("states max 0 full 0"),
              f"{name}: a second window granted fullscreen, waiting to map, when the first is taken out: demoted, maps normal: {held}, {demoted}, {md(b)} (B: S2, C3)")
        close_all()
        pr, b = new(flags="fullscreen")
        follow(pr)
        before = set(wins())
        pr("toplevel 300 200 3355aa fullscreen")
        a = next(k for k in wins() if k not in before)
        follow(pr)
        mod_drag(400, 300, 60, 50)
        time.sleep(0.2)
        check(md(a).get("taken_out") and md(b).get("mode") == "normal",
              f"{name}: a mapped fullscreen sibling behind it: demoted too: {md(b)} (B: S2, C3)")
        close_all()
        # The person's act begins on a fullscreen window: taken out at the
        # press, so the client leaving fullscreen after it changes nothing.
        pr, i = new()
        pr("fullscreen on")
        follow(pr)
        ctl_ask({"cmd": "test_key", "code": 29, "state": "press"})
        ctl_ask({"cmd": "test_key", "code": 125, "state": "press"})
        ctl_ask({"cmd": "test_button", "x": 400, "y": 300, "state": "press"})
        pr("fullscreen off")
        ctl_ask({"cmd": "test_button", "x": 460, "y": 350, "state": "release"})
        ctl_ask({"cmd": "test_key", "code": 125, "state": "release"})
        ctl_ask({"cmd": "test_key", "code": 29, "state": "release"})
        r = pr("fullscreen on")
        check(md(i).get("taken_out") and md(i).get("mode") == "normal" and pr("states").startswith("states max 0 full 0"),
              f"{name}: the client leaving fullscreen between the press and the motion: taken out, fullscreen refused: {md(i)} (B: S3, C14; N1)")
        close_all()
        pr, i = new()
        ctl_ask({"cmd": "test_key", "code": 29, "state": "press"})
        ctl_ask({"cmd": "test_key", "code": 125, "state": "press"})
        p0 = place(i)
        ctl_ask({"cmd": "test_button", "x": p0[0] + 150, "y": p0[1] + 100, "state": "press"})
        pr("fullscreen on")
        ctl_ask({"cmd": "test_button", "x": p0[0] + 200, "y": p0[1] + 150, "state": "release"})
        during = md(i)
        ctl_ask({"cmd": "test_drag", "x": 400, "y": 300, "to_x": 460, "to_y": 350})
        ctl_ask({"cmd": "test_key", "code": 125, "state": "release"})
        ctl_ask({"cmd": "test_key", "code": 29, "state": "release"})
        check(during.get("mode") == "normal" and during.get("taken_out") and md(i).get("mode") == "normal" and md(i).get("taken_out"),
              f"{name}: the client asking for fullscreen during the person's move of its normal window: refused, the window was flagged at the press; "
              f"the next modifier press leaves it out: {during}, {md(i)} (B: C14; the third reading)")
        close_all()
        # The mark lifts only on input delivered to a toplevel of the client.
        pr, i = new()
        pr("decoration server")
        follow(pr)
        out_by_person(pr, i)
        pr("buffer 300 200")
        time.sleep(0.2)
        x, y = place(i)[:2]
        k0 = pr("keys")
        ctl_ask({"cmd": "test_key", "code": 29})
        after_mod = md(i).get("taken_out")
        clicks(pr, x + 150, y - 14)
        after_bar = md(i).get("taken_out")
        ctl_ask({"cmd": "test_key", "code": 29, "state": "press"})
        ctl_ask({"cmd": "test_key", "code": 125, "state": "press"})
        ctl_ask({"cmd": "test_click", "x": x + 150, "y": y + 100})
        ctl_ask({"cmd": "test_key", "code": 125, "state": "release"})
        ctl_ask({"cmd": "test_key", "code": 29, "state": "release"})
        after_drag = md(i).get("taken_out")
        check(after_mod and after_bar and after_drag,
              f"{name}: a modifier key alone, a press on the bar, a press kept by the modifier drag: the mark stays: {after_mod}, {after_bar}, {after_drag} (B: S4, C5)")
        ctl_ask({"cmd": "test_key", "code": 30})
        r = pr("fullscreen on")
        check(md(i).get("taken_out") and pr("keys") != k0 and md(i).get("mode") == "normal" and not full(pr),
              f"{name}: a key delivered to it lifts nothing: {md(i)}, {r} (ruling 2; N3, N12)")
        pr("popup 80 40 aa0000")
        time.sleep(0.2)
        # (The popup is 80 by 40, centered on the window's point (10, 10).)
        on_popup = clicks(pr, x + 15, y + 15)
        after_popup = md(i).get("taken_out")
        pr("popup-destroy")
        time.sleep(0.2)
        on_content = clicks(pr, x + 150, y + 100)
        r = pr("fullscreen on")
        check(on_popup > 0 and after_popup and on_content > 0 and not md(i).get("taken_out") and md(i).get("mode") == "fullscreen" and full(pr),
              f"{name}: a press on its popup lifts nothing; a press on its content does, and fullscreen is granted again: "
              f"{on_popup}, {after_popup}, {on_content}, {md(i)}, {r} (ruling 2)")
        close_all()
        # A refused request: the reply alone, the outstanding size kept, one
        # log line per mark.
        pr, i = new()
        pr("fullscreen on")
        follow(pr)
        pr("noack on")
        mod_drag(400, 300, 60, 50)
        refused = lambda: sum(1 for l in open(run["log"], errors="replace") if "fullscreen refused" in l)
        before = refused()
        rs = [pr("fullscreen on") for _ in range(3)]
        s = pr("states")
        logged = refused() - before
        check(rs == ["configures 1"] * 3 and s == "states max 0 full 0 size 300 200" and logged == 1,
              f"{name}: three refused requests: one configure each, the saved size kept, one log line: {rs}, {s}, {logged} (B: S8, C9)")
        pr("noack off")
        close_all()

        # C: the place is the mode's; the centering is an offset.
        pr, i = new()
        pr("noack on")
        pr("fullscreen on")
        time.sleep(0.2)
        g = place(i)
        b0 = presses(pr)
        ctl_ask({"cmd": "test_click", "x": 300, "y": 250})
        time.sleep(0.15)
        at = pr("pointer").split()[5:7]
        check(g[:2] == (0, 0) and presses(pr) == b0 + 2 and at == ["50", "50"],
              f"{name}: fullscreen with a smaller buffer: placed at the output's origin, centered by an offset that hits agree with: {g}, at {at} (C: C11)")
        pr("decoration server")
        time.sleep(0.2)
        check(place(i)[:2] == (0, 0), f"{name}: a decoration change on a fullscreen window moves nothing: {place(i)} (C: S13, C10)")
        pr("noack off")
        close_all()

        # D: a take-out puts the window on the output, under the pointer.
        pr, i = new()
        pr("noack on")
        pr("fullscreen on")
        pr("buffer 100 100")
        time.sleep(0.2)
        mod_drag(780, 580, -10, -10)
        g = place(i)
        check(0 <= g[0] and g[0] + 300 <= 800 and 0 <= g[1] and g[1] + 200 <= 600,
              f"{name}: a 100x100 buffer taken out from the backdrop's corner: the 300x200 window on the output: {g} (D: S12, C4)")
        pr("noack off")
        close_all()
        pr, i = new()
        pr("fullscreen on")
        follow(pr)
        mod_drag(790, 590, -5, -5)
        g = place(i)
        check(0 <= g[0] and g[0] + 300 <= 800 and 0 <= g[1] and g[1] + 200 <= 600,
              f"{name}: taken out near the bottom right: on the output: {g} (D: C4)")
        close_all()
        # The pointer over a server frame is the default one.
        pr, i = new()
        pr("decoration server")
        pr("cursor 00ffff")
        follow(pr)
        x, y = place(i)[:2]
        ctl_ask({"cmd": "test_click", "x": x + 150, "y": y + 100})
        pr("pointer")  # (the probe reads the enter and sets its cursor)
        time.sleep(0.2)
        over = pixel(pic(), x + 154, y + 104)
        ctl_ask({"cmd": "test_click", "x": x + 150, "y": y - 20})
        time.sleep(0.1)
        bar = pixel(pic(), x + 154, y - 16)
        check(close(over, (0, 0xff, 0xff)) and not close(bar, (0, 0xff, 0xff)),
              f"{name}: the client's cursor over its window, the default one over its frame: {over}, {bar} (D: S11, C15)")
        close_all()

        # E: a client that reads and never acknowledges has at most 64
        # configures outstanding, whoever causes them; after one
        # acknowledgement it gets exactly one, with the latest state; and the
        # compositor's own record never waits.
        out = lambda i: md(i).get("outstanding")
        pr, i = new()
        pr("noack on")
        x, y = place(i)[:2]
        ctl_ask({"cmd": "test_key", "code": 29, "state": "press"})
        ctl_ask({"cmd": "test_key", "code": 125, "state": "press"})
        ctl_ask({"cmd": "test_button", "x": x + 300 - 3, "y": y + 100, "state": "press"})
        for k in range(1, 201):
            ctl_ask({"cmd": "test_motion", "x": x + 300 - 3 + k, "y": y + 100})
        ctl_ask({"cmd": "test_motion", "x": x + 300 - 3 + 150, "y": y + 100})
        n = out(i)
        ctl_ask({"cmd": "test_button", "x": x + 300 - 3 + 150, "y": y + 100, "state": "release"})
        ctl_ask({"cmd": "test_key", "code": 125, "state": "release"})
        ctl_ask({"cmd": "test_key", "code": 29, "state": "release"})
        n2 = out(i)
        a = pr("ack-last")
        s = pr("states")
        check(n == 64 and n2 == 64 and a == "configures 1" and s == "states max 0 full 0 size 450 200",
              f"{name}: a person's resize of 200 motions on a client that never acknowledges: 64 outstanding, then one configure with the latest size: "
              f"{n}, {n2}, {a}, {s} (E: S10)")
        pr("noack off")
        close_all()
        pr, i = new()
        pr("noack on")
        r = pr("toggle-maximize 201")
        n = out(i)
        m = md(i).get("mode")
        a = pr("ack-last")
        s = pr("states")
        check(n == 64 and m == "maximized" and a == "configures 1" and s.startswith("states max 1 full 0"),
              f"{name}: 201 maximize and unmaximize requests, never acknowledged: 64 outstanding, the mode followed at once, one configure with the latest state after an ack: "
              f"{r}, {n}, {m}, {a}, {s} (E: S10)")
        pr("noack off")
        close_all()
        pr, i = new()
        pr("fullscreen on")
        follow(pr)
        pr("noack on")
        pr("toggle-maximize 100")
        n = out(i)
        mod_drag(400, 300, 60, 50)
        g = place(i)
        check(n == 64 and md(i).get("mode") == "normal" and g[:2] != (0, 0) and out(i) == 64,
              f"{name}: a take-out while 64 configures are outstanding moves the window at once: {n}, {md(i)}, {g} (E)")
        pr("noack off")
        close_all()

        # --- Sizes near the limits.
        pr, i = new()
        pr(f"subsurface {I32_MAX - 10} 0 20 20")
        pr("maximize")
        follow(pr)
        pr("fullscreen on")
        follow(pr)
        pr("fullscreen off")
        pr("unmaximize")
        follow(pr)
        sv = md(i)
        check(alive() and md(i).get("mode") == "normal", f"{name}: a subsurface at the limits through maximize and fullscreen: the compositor answers: {sv} (R2)")
        close_all()

        # --- L, P, B: what a fullscreen window covers; its popups; the backdrop.
        # (Layer surfaces: a shell process of the check's own.)
        sock = os.path.join(rt, "shell.sock")
        listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        listener.bind(sock)
        listener.listen(2)
        probe = os.path.join(target, "examples", "probe-client")
        fresh(("--shell", f"{probe} --connect {sock}"))
        ov = ShellProbe(listener)
        ov("layer bar top 0 30 cc0000 anchor=tlr")
        ov("layer ov overlay 100 100 00cc00")
        pr, i = new()
        pr("cursor 00ffff")
        pr("noack on")
        pr("fullscreen on")
        time.sleep(0.2)
        rows = pic()
        check(close(pixel(rows, 20, 10), (0, 0, 0)) and close(pixel(rows, 360, 260), (0, 0xcc, 0)),
              f"{name}: a fullscreen window in front is above the top layer and below the overlay: {pixel(rows, 20, 10)}, {pixel(rows, 360, 260)} (L)")
        o0, p0 = presses(ov), presses(pr)
        ctl_ask({"cmd": "test_click", "x": 400, "y": 300})
        time.sleep(0.2)
        check(presses(ov) > o0 and presses(pr) == p0, f"{name}: a press on the overlay over it reaches the overlay (L)")
        ov("layer-destroy ov")
        ov("layer-destroy bar")
        time.sleep(0.2)
        # B: the backdrop (the window centered, not yet followed).
        p0 = presses(pr)
        ctl_ask({"cmd": "test_click", "x": 400, "y": 300})
        time.sleep(0.2)
        over_window = pixel(pic(), 404, 304)
        ctl_ask({"cmd": "test_click", "x": 100, "y": 100})
        time.sleep(0.2)
        rows = pic()
        p1 = presses(pr)
        # (A click is two button events, the press and the release: the
        # window's, then none for the one on the backdrop.)
        check(p1 == p0 + 2 and close(over_window, (0, 0xff, 0xff)) and not close(pixel(rows, 104, 104), (0, 0xff, 0xff)),
              f"{name}: a press on the backdrop reaches no client, and the pointer there is the default one: {p0} then {p1}, {over_window}, {pixel(rows, 104, 104)} (B)")
        pr("noack off")
        follow(pr)
        # P: a popup of the fullscreen window, drawn and hit above it.
        pr("popup 80 40 aa0000")
        time.sleep(0.2)
        rows = pic()
        p1 = presses(pr)
        ctl_ask({"cmd": "test_click", "x": 15, "y": 15})
        time.sleep(0.2)
        check(close(pixel(rows, 15, 15), (0xaa, 0, 0)) and presses(pr) > p1, f"{name}: a popup of a fullscreen window is drawn and hit above it: {pixel(rows, 15, 15)} (P)")
        pr("popup-destroy")
        close_all()
        # B: the modifier drag from the backdrop takes the window out.
        pr, i = new()
        pr("noack on")
        pr("fullscreen on")
        time.sleep(0.2)
        mod_drag(30, 30, 60, 50)
        check(md(i).get("mode") == "normal" and md(i).get("taken_out"), f"{name}: the modifier drag from the backdrop takes the window out: {md(i)} (B)")
        close_all()

        # === The escape at the press, and what it leaves (T263, the second
        # reading: rulings 1 and 2, findings N1 to N5 and N12), on an app
        # that answers and on one that has stopped reading.
        for stopped in (False, True):
            how = "a client that has stopped reading" if stopped else "a client that answers"
            # N1: taken out at the press, before any motion; the client
            # unmapping and mapping again before the release changes nothing.
            pr, i = new()
            pr("fullscreen on")
            follow(pr)
            if stopped:
                pr("freeze")
            mod_down()
            ctl_ask({"cmd": "test_button", "x": 400, "y": 300, "state": "press"})
            at_press = md(i)
            r = ""
            if not stopped:
                pr("unmap")
                pr("remap")
                r = pr("fullscreen on")
            ctl_ask({"cmd": "test_button", "x": 400, "y": 300, "state": "release"})
            mod_up()
            if stopped:
                pr("thaw")
                r = pr("fullscreen on")
            check(at_press.get("mode") == "normal" and at_press.get("taken_out") and md(i).get("mode") == "normal" and md(i).get("taken_out")
                  and r == "configures 1" and not full(pr),
                  f"{name}, {how}: the modifier press takes a fullscreen window out at the press, and it stays out"
                  + ("" if stopped else " through an unmap and a map before the release") + f": {at_press}, {md(i)}, {r} (ruling 1; N1)")
            close_all()
            # N2: a popup of the fullscreen window holding a grab: the
            # modifier press takes the window out all the same, and its
            # popups are dismissed.
            pr, i = new()
            pr("fullscreen on")
            follow(pr)
            ctl_ask({"cmd": "test_click", "x": 400, "y": 300})
            g = pr("popup 80 40 aa0000 grab last")
            if stopped:
                pr("freeze")
            mod_drag(400, 300, 60, 50)
            m = md(i)
            if stopped:
                pr("thaw")
            d = pr("popup-done")
            r = pr("fullscreen on")
            check(g == "ok done 0" and m.get("mode") == "normal" and m.get("taken_out") and d.startswith("done 1 ") and not full(pr),
                  f"{name}, {how}: a popup grab on the fullscreen window does not stop the modifier press; the popup is dismissed: {g}, {m}, {d}, {r} (ruling 1; N2)")
            close_all()

        # (b) The quiet time: for ten seconds after a take-out, fullscreen
        # only for a window pressed in since; any other app, any connection,
        # mapped or at its first map, is refused (a window that asked to
        # start fullscreen maps normal); a fullscreen window of another app
        # behind is brought out too. After the ten seconds, as on any
        # desktop, except the window taken out.
        pb, b = new(w=250, h=180, rgb="553322")
        pb("fullscreen on")
        follow(pb)
        pa, a = new()
        pa("fullscreen on")
        follow(pa)
        mod_drag(400, 300, 60, 50)
        t0 = time.monotonic()
        time.sleep(0.2)
        mb = md(b)
        pc, c = new(w=200, h=150, rgb="335533", flags="fullscreen")
        mc = md(c)
        rc = pc("fullscreen on")
        mc2 = md(c)
        rb = pb("fullscreen on")
        mb2 = md(b)
        within = time.monotonic() - t0
        check(md(a).get("taken_out") and mb.get("mode") == "normal" and mc.get("mode") == "normal" and mc2.get("mode") == "normal"
              and mb2.get("mode") == "normal" and not full(pc) and not full(pb) and within < 9,
              f"{name}: within the quiet time ({within:.1f} s): another app's fullscreen window behind is brought out, a new connection's window that asked to start "
              f"fullscreen maps normal, and its request once mapped is refused, as is the other app's: {mb}, {mc}, {mc2}, {mb2} (ruling 2 (b); N4)")
        w = byid(c)
        n = clicks(pc, w["x"] + 100, w["y"] + 75)
        rc = pc("fullscreen on")
        mc3 = md(c)
        within = time.monotonic() - t0
        check(n > 0 and mc3.get("mode") == "fullscreen" and full(pc) and within < 9,
              f"{name}: within the quiet time, a window the person pressed in since may go fullscreen: {n}, {mc3}, {rc} (ruling 2 (b))")
        pc("fullscreen off")
        follow(pc)
        time.sleep(max(0.0, 10.5 - (time.monotonic() - t0)))
        rc = pc("fullscreen on")
        mc4 = md(c)
        rb = pb("fullscreen on")
        mb3 = md(b)
        ra = pa("fullscreen on")
        check(mc4.get("mode") == "fullscreen" and full(pc) and mb3.get("mode") == "normal" and mb3.get("taken_out") and not full(pb)
              and md(a).get("mode") == "normal" and md(a).get("taken_out") and not full(pa),
              f"{name}: after the quiet time, a window not flagged is granted; the window taken out and the other app's window brought out (both flagged) "
              f"are still refused: {mc4}, {mb3}, {md(a)}, {ra} (ruling 2 (b); third reading)")
        close_all()

        # N5: the pointer's focus follows the scene without a motion: a layer
        # surface mapped over a window taken out, under a still pointer,
        # gets the press, and the window's flag stays.
        pr, i = new()
        pr("fullscreen on")
        follow(pr)
        mod_drag(400, 300, 60, 50)
        time.sleep(0.2)
        pr("buffer 300 200")
        time.sleep(0.2)
        x, y = place(i)[:2]
        ctl_ask({"cmd": "test_motion", "x": x + 150, "y": y + 100})
        o0, p0 = presses(ov), presses(pr)
        ov("layer cover top 0 0 cc0000 anchor=tblr")
        time.sleep(0.2)
        ctl_ask({"cmd": "test_button", "x": 0, "y": 0, "state": "press", "still": True})
        ctl_ask({"cmd": "test_button", "x": 0, "y": 0, "state": "release", "still": True})
        time.sleep(0.2)
        o1, p1 = presses(ov), presses(pr)
        ov("layer-destroy cover")
        time.sleep(0.2)
        check(o1 > o0 and p1 == p0 and md(i).get("taken_out"),
              f"{name}: a layer surface mapped over the window under a still pointer gets the press; the window's flag stays: "
              f"layer {o0} -> {o1}, window {p0} -> {p1}, {md(i)} (ruling 2 (a); N5)")
        close_all()

        # === The narrow reading of the take-out (T263, the third reading):
        # the chord press takes out without depending on a hit test or a
        # mode. N1: the client sees the chord's keys and leaves fullscreen
        # before the press (plain, and back to maximized).
        for first in ("", "maximize"):
            pr, i = new()
            if first:
                pr(first)
                follow(pr)
            pr("fullscreen on")
            follow(pr)
            mod_down()
            pr("fullscreen off")
            follow(pr)
            before = md(i).get("mode")
            ctl_ask({"cmd": "test_button", "x": 400, "y": 300, "state": "press"})
            ctl_ask({"cmd": "test_button", "x": 400, "y": 300, "state": "release"})
            mod_up()
            r = pr("fullscreen on")
            pc, c = new(w=200, h=150, rgb="335533", flags="fullscreen")
            check(before == ("maximized" if first else "normal") and md(i).get("taken_out") and md(i).get("mode") == "normal" and not full(pr)
                  and md(c).get("mode") == "normal",
                  f"{name}: the client leaving fullscreen{' (back to maximized)' if first else ''} when the chord's keys arrive, before the press: "
                  f"flagged all the same, fullscreen refused, and a new app's window maps normal in the quiet time: {before}, {md(i)}, {r}, {md(c)} (third reading, N1)")
            close_all()
        # N1 with a popup grab taken on the Ctrl key's serial, and N2: a
        # screen-sized popup grabbed on a normal window. The chord press
        # ends the grab and dismisses the popup, whatever the window's mode;
        # the pointer is free again, and the client cannot grab again with a
        # serial from before (nor with the chord keys' releases).
        for how in ("fullscreen, left at the chord's keys", "normal", "normal, stopped"):
            pb, b = new(w=200, h=150, rgb="553322")
            pr, i = new()
            if how.startswith("fullscreen"):
                pr("fullscreen on")
                follow(pr)
                mod_down()
                pr("fullscreen off")
                follow(pr)
                g = pr("popup 800 600 aa0000 grab last")
            else:
                w = byid(i)
                ctl_ask({"cmd": "test_click", "x": w["x"] + 150, "y": w["y"] + 100})
                g = pr("popup 800 600 aa0000 grab last")
                if how.endswith("stopped"):
                    pr("freeze")
                mod_down()
            d0 = pr("popup-done").split()[1] if not how.endswith("stopped") else None
            # The chord's drag carries the window off the other one.
            ctl_ask({"cmd": "test_drag", "x": 400, "y": 300, "to_x": 700, "to_y": 560})
            mod_up()
            if how.endswith("stopped"):
                pr("thaw")
            d1 = pr("popup-done").split()[1]
            pr("popup-destroy")
            regrab = pr("popup 800 600 aa0000 grab last")
            pr("popup-destroy")
            # The release of the way out's own keys is no serial to grab with.
            regrab_r = pr("popup 800 600 aa0000 grab release")
            pr("popup-destroy")
            time.sleep(0.2)
            wb = byid(b)
            nb = clicks(pb, wb["x"] + 100, wb["y"] + 75)
            check(g == "ok done 0" and int(d1) >= 1 and (d0 is None or int(d1) == int(d0) + 1) and nb > 0 and md(i).get("taken_out")
                  and regrab == "ok done 1" and regrab_r == "ok done 1",
                  f"{name}: a screen-sized popup grabbed on the {how} window: the chord press ends the grab and dismisses it, the pointer reaches another window, "
                  f"the window is flagged, and a grab with a serial from before the chord is refused: {g}, {d0} -> {d1}, {nb}, {md(i)}, {regrab}, {regrab_r} (third reading, N1, N2)")
            close_all()
        # N3: a normal window of the size of the output, above a fullscreen
        # one, takes the chord press: the fullscreen window is brought out
        # and flagged all the same, and the window on top is flagged too.
        for stopped in (False, True):
            pa, a = new()
            pa("fullscreen on")
            follow(pa)
            pt, t = new(w=800, h=600, rgb="224422")
            wt = byid(t)
            px, py = wt["x"] + 400, wt["y"] + 300
            if stopped:
                pa("freeze")
                pt("freeze")
            mod_drag(min(px, 790), min(py, 590), -30, -30)
            ma, mt = md(a), md(t)
            if stopped:
                pa("thaw")
                pt("thaw")
            r = pa("fullscreen on")
            check(ma.get("mode") == "normal" and ma.get("taken_out") and mt.get("taken_out") and md(a).get("mode") == "normal" and not full(pa),
                  f"{name}{', the clients stopped' if stopped else ''}: a normal window above a fullscreen one takes the chord press: the fullscreen one is brought out and "
                  f"flagged, the one on top flagged too: {ma}, {mt}, {r} (third reading, N3)")
            close_all()

        # === Rulings 3 to 5 (T263, the second reading). Ruling 3: a move or
        # a resize exists only while its window is Normal. A client's move
        # request on a maximized window takes it out at the first motion
        # (unmaximize by drag, T303: the `lesser` step).
        for what in ("resize 8",):
            pr, i = new()
            pr("maximize")
            follow(pr)
            p0, s0 = place(i), pr("states")
            ctl_ask({"cmd": "test_button", "x": 150, "y": 100, "state": "press"})
            r = pr(what)
            ctl_ask({"cmd": "test_motion", "x": 230, "y": 160})
            p1, s1, m1 = place(i), pr("states"), md(i)
            ctl_ask({"cmd": "test_button", "x": 230, "y": 160, "state": "release"})
            time.sleep(0.2)
            check(r == "ok" and m1.get("mode") == "maximized" and p1 == p0 and s1 == s0 and pr("states") == s0,
                  f"{name}: the client's {what.split()[0]} request on a maximized window is refused: {r}, {m1}, {p0} -> {p1}, {s0} -> {s1} (ruling 3; N7, Astra #2)")
            close_all()
        # The client maximizing its window during the person's resize: the
        # resize ends there, before the mode's size and place are written.
        pr, i = new()
        x, y = place(i)[:2]
        mod_down()
        ctl_ask({"cmd": "test_button", "x": x + 297, "y": y + 100, "state": "press"})
        ctl_ask({"cmd": "test_motion", "x": x + 330, "y": y + 100})
        pr("maximize")
        ctl_ask({"cmd": "test_motion", "x": x + 360, "y": y + 100})
        ctl_ask({"cmd": "test_button", "x": x + 360, "y": y + 100, "state": "release"})
        mod_up()
        time.sleep(0.2)
        s = pr("states")
        check(md(i).get("mode") == "maximized" and s == "states max 1 full 0 size 800 600" and place(i)[:2] == (0, 0),
              f"{name}: the client maximizing during the person's resize: the resize ends, the maximized size and place stand: {s}, {place(i)} (ruling 3; N8, Astra #2)")
        close_all()
        # A resize by the left edge, released; the client goes fullscreen
        # before committing the resize's last configure, then commits the
        # fullscreen one: placed at the output's origin, not by the resize.
        pr, i = new()
        x, y = place(i)[:2]
        pr("noack on")
        mod_down()
        ctl_ask({"cmd": "test_drag", "x": x + 2, "y": y + 100, "to_x": x - 48, "to_y": y + 100})
        mod_up()
        pr("maximize")
        pr("ack-last")
        pr("buffer 800 600")
        time.sleep(0.2)
        check(place(i)[:2] == (0, 0) and md(i).get("mode") == "maximized",
              f"{name}: a resize's last commit after the window was maximized moves nothing: {place(i)}, {md(i)} (ruling 3; Astra #1)")
        pr("noack off")
        close_all()
        # Unmapped during the person's resize: the resize ends, and nothing
        # of it reaches the toplevel afterwards, nor its next map.
        pr, i = new()
        x, y = place(i)[:2]
        mod_down()
        ctl_ask({"cmd": "test_button", "x": x + 297, "y": y + 100, "state": "press"})
        ctl_ask({"cmd": "test_motion", "x": x + 330, "y": y + 100})
        pr("unmap")
        c0 = pr("configures")
        ctl_ask({"cmd": "test_motion", "x": x + 360, "y": y + 100})
        ctl_ask({"cmd": "test_button", "x": x + 360, "y": y + 100, "state": "release"})
        mod_up()
        time.sleep(0.2)
        c1 = pr("configures")
        pr("remap")
        s = pr("states")
        check(c1 == c0 and s == "states max 0 full 0 size 0 0",
              f"{name}: unmapped during the person's resize: no configure after the unmap, and the next map starts afresh: {c0}, {c1}, {s} (ruling 3; Astra #4)")
        close_all()
        # The resize's last configure held back by the bound of 64: the
        # opposite edge is kept until the client commits that configure.
        pr, i = new()
        x, y = place(i)[:2]
        pr("noack on")
        mod_down()
        ctl_ask({"cmd": "test_button", "x": x + 2, "y": y + 100, "state": "press"})
        for k in range(1, 101):
            ctl_ask({"cmd": "test_motion", "x": x + 2 - k, "y": y + 100})
        ctl_ask({"cmd": "test_button", "x": x + 2 - 100, "y": y + 100, "state": "release"})
        mod_up()
        s64 = pr("states")
        w64 = int(s64.split()[6])
        a = pr("ack-last")
        pr(f"buffer {w64} 200")
        time.sleep(0.1)
        g1 = place(i)
        pr("ack-last")
        sf = pr("states")
        pr("buffer 400 200")
        time.sleep(0.2)
        g = place(i)
        check(a == "configures 1" and sf == "states max 0 full 0 size 400 200" and g1[0] + w64 == x + 300 and g[0] + 400 == x + 300,
              f"{name}: a left-edge resize whose last configure was held back: the right edge stays at {x + 300} through both commits: "
              f"{s64}, {a}, {sf}, {g1}, {g} (ruling 3; Astra #3)")
        pr("noack off")
        close_all()

        # Ruling 4: the crop holds only in Normal, from a restore the client
        # has reached, until the person resizes.
        pr, i = new()
        out_by_person(pr, i)
        pr("maximize")
        follow(pr)
        m = md(i)
        n = clicks(pr, 700, 500)
        check(m.get("crop") is None and m.get("mode") == "maximized" and n > 0 and not md(i).get("taken_out"),
              f"{name}: maximized after a take-out, before the client followed the restore: no crop, and a press anywhere on it counts: {m}, {n}, {md(i)} (ruling 4; N6, N11, Astra #6)")
        close_all()
        pr, i = new()
        pr("noack on")
        pr("maximize")
        pr("unmaximize")
        pr("buffer 300 200")
        c1 = md(i).get("crop")
        pr("buffer 800 600")
        c2 = md(i).get("crop")
        pr("ack-last")
        pr("buffer 300 200")
        c3 = md(i).get("crop")
        check(c1 == [300, 200] and c2 == [300, 200] and c3 is None,
              f"{name}: a commit before the client acknowledged the restore lifts no crop, one after it does: {c1}, {c2}, {c3} (ruling 4; Astra #7)")
        pr("noack off")
        close_all()
        pr, i = new()
        out_by_person(pr, i)
        x, y = place(i)[:2]
        mod_down()
        ctl_ask({"cmd": "test_drag", "x": x + 297, "y": y + 100, "to_x": x + 397, "to_y": y + 100})
        mod_up()
        follow(pr)
        m = md(i)
        s = pr("states")
        rows = pic()
        check(m.get("crop") is None and s == "states max 0 full 0 size 400 200" and close(pixel(rows, x + 380, y + 100), C),
              f"{name}: the person resizing a cropped window outward: the crop goes, the new size is shown: {m}, {s}, {pixel(rows, x + 380, y + 100)} (ruling 4; Astra #8)")
        close_all()
        # A desynchronized subsurface's own commit is a commit of the
        # window: the crop lifts when the whole tree fits.
        pr, i = new()
        out_by_person(pr, i)
        pr("subsurface 0 0 400 300")
        pr("buffer 300 200")
        time.sleep(0.1)
        c1 = md(i).get("crop")
        pr("subsurface-size 100 100")
        time.sleep(0.2)
        c2 = md(i).get("crop")
        check(c1 == [300, 200] and c2 is None,
              f"{name}: the root fitting with a subsurface reaching out keeps the crop; the subsurface's own commit that fits lifts it: {c1}, {c2} (Astra #9)")
        close_all()

        # Ruling 5: bounds. A popup's repositions while it acknowledges
        # nothing: at most 64 configures outstanding, then one with the
        # latest place after an acknowledgement.
        pr, i = new()
        pr("popup 80 40 aa0000")
        c0 = int(pr("popup-done").split()[3])
        pr("noack on")
        r = pr("popup-reposition 200")
        pr("noack off")
        pr("ack-last")
        time.sleep(0.2)
        c1 = int(pr("popup-done").split()[3])
        check(r == "configures 64" and c1 - c0 == 65,
              f"{name}: 200 popup repositions never acknowledged: {r}, then one after an acknowledgement ({c1 - c0} in all) (ruling 5; N10)")
        close_all()
        # The take-out from the output's far corner: the point pressed is
        # inside the window.
        pr, i = new()
        pr("fullscreen on")
        follow(pr)
        mod_down()
        ctl_ask({"cmd": "test_button", "x": 799, "y": 599, "state": "press"})
        g = place(i)
        # (The report gives the client's size; the window's is its crop.)
        ew, eh = md(i).get("crop") or g[2:4]
        ctl_ask({"cmd": "test_button", "x": 799, "y": 599, "state": "release"})
        mod_up()
        check(g[0] <= 799 < g[0] + ew and g[1] <= 599 < g[1] + eh,
              f"{name}: taken out from the output's far corner: the point pressed is inside the window: {g}, {ew}x{eh} (ruling 5; C4, S12, Astra #17)")
        close_all()
        # A move keeps some of every window on the output: 40 points across,
        # and its top between the usable area's top and 40 points above the
        # output's bottom.
        cases = []
        for gx, gy, tx, ty in ((20, 100, 799, None), (280, 100, 0, None), (150, 20, None, 599), (150, 20, None, 0)):
            pr, i = new()
            x, y = place(i)[:2]
            px, py = x + gx, y + gy
            mod_drag(px, py, 0 if tx is None else tx - px, 0 if ty is None else ty - py)
            cases.append(place(i))
            close_all()
        g1, g2, g3, g4 = cases
        check(800 - g1[0] >= 40 and g2[0] + 300 >= 40 and 600 - g3[1] >= 40 and g4[1] >= 0,
              f"{name}: dragged to each edge, some of the window stays on the output: {g1}, {g2}, {g3}, {g4} (ruling 5; C4, S12)")

        # C: the usable area changes. A maximized window waiting to map is
        # configured again; a usable area that moves without changing size
        # moves the window and sends nothing; a saved place below the new
        # usable area is brought onto it when consumed.
        pr, i = new(flags="maximized nobuffer")
        s0 = pr("states")
        ov("layer top30 top 0 30 cc0000 anchor=tlr exclusive=30")
        time.sleep(0.2)
        s1 = pr("states")
        check(s0.endswith("size 800 600") and s1.endswith("size 800 570"),
              f"{name}: maximized, waiting to map, the usable area shrinks: configured again: {s0}, {s1} (C: C13)")
        pr("buffer 800 570")
        time.sleep(0.2)
        y0 = place(i)[1]
        n0 = pr("configures")
        ov("layer-anchor top30 blr")
        time.sleep(0.2)
        n1 = pr("configures")
        check(y0 == 30 and place(i)[1] == 0 and n1 == n0,
              f"{name}: the usable area moves, its size kept: the window moves, nothing sent: {y0} -> {place(i)[1]}, {n0} -> {n1} (C: C16)")
        ov("layer-destroy top30")
        close_all()
        pr, i = new()
        mod_drag(place(i)[0] + 150, place(i)[1] + 100, 0, 380 - place(i)[1])
        p0 = place(i)
        # The drag flagged it: a click in it lets it go fullscreen.
        ctl_ask({"cmd": "test_click", "x": p0[0] + 150, "y": min(p0[1] + 100, 590)})
        pr("fullscreen on")
        follow(pr)
        ov("layer low bottom 0 300 cc0000 anchor=blr exclusive=300")
        time.sleep(0.2)
        pr("fullscreen off")
        g = place(i)
        check(p0[1] + 200 > 300 and 0 <= g[1] and g[1] + 200 <= 300,
              f"{name}: a saved place below a usable area that shrank since: brought onto it when consumed: {p0} -> {g} (C: C12)")
        ov("layer-destroy low")
        close_all()
        # D: an empty usable area (a layer reserving all of it).
        ov("layer all bottom 0 600 cc0000 anchor=blr exclusive=600")
        time.sleep(0.2)
        pr, i = new()
        for c in ("maximize", "unmaximize", "fullscreen on"):
            pr(c)
        mod_drag(400, 300, 30, 30)
        check(alive() and md(i).get("mode") == "normal", f"{name}: an empty usable area: maximize, fullscreen and a take-out; the compositor answers: {md(i)} (D: S6, C6)")
        ov("layer-destroy all")
        close_all()
        close_all()
        stop(*run["comp"])
        run["comp"] = None

        # Frame time, six windows, one of them fullscreen (in front).
        comp, ctl, cenv, log = start(renderer, target, rt, renderer + "-modes-timing", env, extra)
        run["comp"] = (comp, log)
        try:
            ps = []
            for k in range(6):
                p = Probe(target, cenv)
                probes.append(p)
                ps.append(p)
                p(f"toplevel 300 200 {0x224466 + 0x101010 * k:06x}")
                p("frame 300")
            ps[-1]("fullscreen on")
            ps[-1]("frame 500")
            ws = ask(ctl, {"cmd": "windows"})["windows"]
            ask(ctl, {"cmd": "bench", "frames": 10}, timeout=60)
            a = cpu_sample(comp.pid)
            ms = sorted(ask(ctl, {"cmd": "bench", "frames": 100}, timeout=60)["ms"])
            b = cpu_sample(comp.pid)
            check(len(ws) == 6 and sum(1 for w in ws if (w.get("mode") or {}).get("mode") == "fullscreen") == 1,
                  f"{renderer}: six windows, one of them fullscreen, for the timing (frame time)")
            judge_frames(renderer, FRAME_P95_BOUND_MS[renderer], "six windows, one fullscreen", ms, a, b)
        finally:
            close_all()
    finally:
        close_all()
        if run.get("comp"):
            stop(*run["comp"])


def scales(renderer, target, work):
    """T292 stage 1: a scale per output. The default from the panel's
    density, the start option, the control socket's `scale` and
    `set_scale`; at 2 a client that draws at the scale it is told is shown
    one for one, one that draws at 1 is enlarged with sharp edges, a frame's
    pieces are asked at 2 (its 1 pt line is 2 device pixels), the pointer
    lands where it is drawn; a change at run time leaves the pictures of a
    fresh start at each scale. Each check names its point."""
    rt = os.path.join(work, renderer + "-scale")
    os.mkdir(rt, 0o700)
    tp = os.path.abspath(os.path.join(target, "examples", "test-painter"))
    env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1"}
    name = renderer
    GREEN, BLUE, WHITE, BLACK = (0x00, 0xff, 0x40), (0x33, 0x55, 0xaa), (255, 255, 255), (0, 0, 0)
    seq = [0]

    def q(ctl, req, timeout=10):
        try:
            return ask(ctl, req, timeout)
        except Exception as e:
            return {"ok": False, "error": f"({e})"}

    probe_bin = os.path.join(target, "examples", "probe-client")

    def comp_at(args, painter=True, shell=False):
        """A compositor; with `shell`, a probe among its shell processes
        (layer-shell is offered there only), returned as the fifth."""
        seq[0] += 1
        extra = ("--no-shell-folders",) + (("--shell", f"{tp} --set s --styled --line") if painter else ()) + tuple(args)
        listener = None
        if shell:
            sock = os.path.join(rt, f"probe{seq[0]}.sock")
            listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
            listener.bind(sock)
            listener.listen(4)
            extra += ("--shell", f"{probe_bin} --connect {sock}")
        comp, ctl, cenv, log = start(renderer, target, rt, f"{renderer}-s{seq[0]}", env, extra)
        if not shell:
            return comp, ctl, cenv, log
        try:
            sh = ShellProbe(listener)
        except OSError:
            sh = lambda line, timeout=10: "(no shell probe)"
            sh.close = lambda: None
        finally:
            listener.close()
        return comp, ctl, cenv, log, sh

    def corner(ctl, scale):
        """The pointer out of the way: the output's bottom-right corner."""
        q(ctl, {"cmd": "test_motion", "x": (SIZE[0] - 20) / scale, "y": (SIZE[1] - 20) / scale})

    def out(ctl):
        a = q(ctl, {"cmd": "scale"})
        return (a.get("outputs") or [{}])[0] if a.get("ok") else {}

    def pic(ctl):
        a = q(ctl, {"cmd": "picture"})
        return png_rgba(a["png"])[2] if a.get("ok") else None

    def win(ctl, before):
        a = q(ctl, {"cmd": "windows"})
        ws = [w for w in a.get("windows", []) if w["id"] not in before]
        return ws[0] if ws else None

    def ids(ctl):
        return {w["id"] for w in q(ctl, {"cmd": "windows"}).get("windows", [])}

    def open_probe(ctl, cenv, probes, line):
        pr = Probe(target, cenv)
        probes.append(pr)
        before = ids(ctl)
        pr(line)
        return pr, win(ctl, before)

    def pattern_misses(rows, ox, oy, bw, bh, blue, block=1):
        """Pixels of a pattern buffer (bw x bh) shown from device (ox, oy),
        each buffer pixel a block x block square: how many differ."""
        if rows is None:
            return -1
        miss = 0
        for j in range(0, bh, 7):
            for i in range(0, bw, 5):
                for d in range(block):
                    want = (i & 255, j & 255, blue)
                    if pixel(rows, ox + i * block + d, oy + j * block + d) != want:
                        miss += 1
        return miss

    def finish(comp, log, probes):
        for pr in probes:
            pr.close()
        stop(comp, log)

    # 1. The default, from the panel's density (D208), and the start option.
    for args, want, what in (
        (("--size", "2560x1600"), 1.0, "no physical size: 1"),
        (("--size", "2560x1600", "--physical-size", "286x179", "--internal"), 2.0, "a 13-inch 2560x1600 laptop panel: 2"),
        (("--size", "1920x1080", "--physical-size", "16x9"), 1.0, "an aspect ratio given as a size: 1"),
        (("--size", "2560x1440", "--physical-size", "597x336"), 1.0, "a 27-inch 2560x1440 screen: 1"),
        (("--size", "2560x1600", "--physical-size", "286x179", "--internal", "--scale", "3"), 3.0, "the start option wins over the default: 3"),
        (("--size", "2560x1600", "--physical-size", "286x179", "--internal", "--scale", "auto"), 2.0, "--scale auto is the default: 2"),
    ):
        comp, ctl, cenv, log = comp_at(args, painter=False)
        try:
            o = out(ctl)
            check(o.get("scale") == want and o.get("whole") == int(-(-want // 1)) and bool(o.get("why")),
                  f"{name}: {what}: {o.get('scale')}, default {o.get('default')} ({o.get('why')}) (scale, default)")
        finally:
            stop(comp, log)

    # 2. At 2 from the start.
    comp, ctl, cenv, log, sh = comp_at(("--scale", "2"), shell=True)
    probes = [sh]
    try:
        corner(ctl, 2)
        o = out(ctl)
        check(o.get("scale") == 2 and o.get("logical") == [SIZE[0] // 2, SIZE[1] // 2] and o.get("size") == list(SIZE),
              f"{name}: at 2, the output is {SIZE[0]}x{SIZE[1]} pixels and half that in points: {o} (scale 2, output)")
        # A client that draws at the scale it is told.
        pr, w = open_probe(ctl, cenv, probes, "toplevel 150 100 33aa55 whole")
        told = pr("scale-told")
        check(told.startswith("buffer 2 "), f"{name}: a client is told its preferred buffer scale, 2: {told} (scale 2, told)")
        rows = wait_for(lambda: (r := pic(ctl)) and pattern_misses(r, 2 * w["x"], 2 * w["y"], 300, 200, 0x33) == 0 and r, 5) if w else None
        miss = pattern_misses(rows or pic(ctl), 2 * w["x"], 2 * w["y"], 300, 200, 0x33) if w else -1
        check(miss == 0, f"{name}: its 300x200 buffer at 2 is shown one for one: {miss} pixels of the pattern differ (scale 2, one for one)")
        pr.close()
        probes.remove(pr)
        # One that draws at the fractional scale it is told, through a viewport.
        pr, w = open_probe(ctl, cenv, probes, "toplevel 100 60 33aa55 fractional")
        told = pr("scale-told")
        check(told.endswith("fractional 240"), f"{name}: a fractional-scale client is told 240 (120ths): {told} (scale 2, fractional)")
        rows = wait_for(lambda: (r := pic(ctl)) and pattern_misses(r, 2 * w["x"], 2 * w["y"], 200, 120, 0x33) == 0 and r, 5) if w else None
        miss = pattern_misses(rows or pic(ctl), 2 * w["x"], 2 * w["y"], 200, 120, 0x33) if w else -1
        check(miss == 0, f"{name}: its 200x120 buffer for 100x60 points is shown one for one: {miss} differ (scale 2, fractional one for one)")
        pr.close()
        probes.remove(pr)
        # One that draws at 1 only: enlarged, each pixel an exact 2x2 block.
        pr, w = open_probe(ctl, cenv, probes, "toplevel 150 100 55aa33 pattern")
        rows = wait_for(lambda: (r := pic(ctl)) and pattern_misses(r, 2 * w["x"], 2 * w["y"], 150, 100, 0x55, 2) == 0 and r, 5) if w else None
        rows = rows or pic(ctl)
        miss = pattern_misses(rows, 2 * w["x"], 2 * w["y"], 150, 100, 0x55, 2) if w else -1
        edge = (pixel(rows, 2 * w["x"] + 299, 2 * w["y"] + 199), pixel(rows, 2 * w["x"] + 300, 2 * w["y"] + 100)) if w and rows else None
        check(miss == 0 and edge and edge[0] == (149, 99, 0x55) and close(edge[1], BG),
              f"{name}: a client that draws at 1 is enlarged to 300x200 pixels, each of its pixels a sharp 2x2 block: {miss} differ, edge {edge} (scale 2, at 1 enlarged)")
        pr.close()
        probes.remove(pr)
        # A frame's pieces at 2: its 1 pt line is 2 device pixels.
        pr, w = open_probe(ctl, cenv, probes, "toplevel 200 100 3355aa")
        pr("decoration server")
        pr("frame 500")
        w = next((v for v in q(ctl, {"cmd": "windows"}).get("windows", []) if w and v["id"] == w["id"]), w)
        x, y = 2 * w["x"] + 100, 2 * w["y"]
        rows = wait_for(lambda: (r := pic(ctl)) and pixel(r, x, y - 1) == GREEN and r, 5) or pic(ctl)
        n = 0
        while rows and n < 10 and pixel(rows, x, y - 1 - n) == GREEN:
            n += 1
        check(n == 2 and rows and close(pixel(rows, x, y), BLUE),
              f"{name}: a frame's pieces are asked at 2: the bar's 1 pt line is {n} device pixels, then the window (scale 2, frame line)")
        # The pointer lands where it is drawn. A painter runs here, so the
        # cursor is ours (T312): the test painter's stand-in for "default",
        # its hot spot one white pixel, its name's color below and right,
        # nothing of it above and left. Without a painter it would be the
        # built-in arrow, black at its tip (p3-A2 and cursors check that).
        px, py = w["x"] + 37, w["y"] + 21
        q(ctl, {"cmd": "test_motion", "x": px, "y": py})
        at = pr("pointer")
        rows = wait_for(lambda: (r := pic(ctl)) and pixel(r, 2 * px, 2 * py) == WHITE and r, 3) or pic(ctl)
        drawn = (pixel(rows, 2 * px, 2 * py), pixel(rows, 2 * px + 1, 2 * py + 1), pixel(rows, 2 * px + 2, 2 * py + 4), pixel(rows, 2 * px - 1, 2 * py - 1)) if rows else None
        ours = tuple(cursor_color("default"))
        check(at.endswith("at 37 21") and drawn and drawn[0] == WHITE and all(close(d, ours, 3) for d in drawn[1:3]) and close(drawn[3], BLUE),
              f"{name}: at 2, the pointer at ({px}, {py}) points is at (37, 21) in the window ({at}) and our cursor's hot spot is drawn at ({2 * px}, {2 * py}), 2 pixels a point: {drawn}, ours {ours} (scale 2, pointer)")
        pr.close()
        probes.remove(pr)
        # What a client may send about scale, at 2: a buffer its scale
        # does not divide, a buffer scale of 0, a huge viewport. The
        # compositor stays up and keeps drawing.
        said = []
        for line, then in (("toplevel 100 60 33aa55 whole", "buffer 151 101"), ("toplevel 100 60 33aa55 whole", "buffer-scale 0"),
                           ("toplevel 100 60 33aa55 whole", "buffer-scale -3"), ("toplevel 100 60 33aa55 fractional", "viewport 2000000000 2000000000"),
                           ("toplevel 100 60 33aa55 fractional", "viewport 0 0"), ("toplevel 100 60 33aa55 fractional", "viewport -5 7")):
            pr, w = open_probe(ctl, cenv, probes, line)
            said.append(pr(then))
            # Drawn and listed while the window is there, at the scale's
            # bounds too; a pointer over it.
            for sc in (0.25, 8, 2):
                q(ctl, {"cmd": "set_scale", "scale": sc})
            q(ctl, {"cmd": "test_motion", "x": 200, "y": 150})
            said[-1] += f", drawn {pic(ctl) is not None}, listed {bool(q(ctl, {'cmd': 'windows'}).get('ok'))}"
            corner(ctl, 2)
            pr.close()
            probes.remove(pr)
        drawn = pic(ctl) is not None and q(ctl, {"cmd": "windows"}).get("ok") and all(x.endswith("drawn True, listed True") for x in said)
        check(comp.poll() is None and drawn, f"{name}: at 2, an undivided buffer, a buffer scale of 0 or below and viewports huge, empty or negative leave the compositor up and drawing, through changes to 0.25 and 8 and back: {said} (scale 2, what a client may send)")
        # A layer surface (the shell's background) is laid out in points.
        got = sh("layer bg background 0 0 202020 anchor=tblr")
        check(got == f"configured {SIZE[0] // 2} {SIZE[1] // 2}", f"{name}: at 2, a background layer is configured to the output in points: {got} (scale 2, layer)")
    finally:
        finish(comp, log, probes)

    # 3. A change at run time, against fresh starts.
    def scene(ctl, cenv, probes, bg):
        bg("layer bg background 0 0 202020 anchor=tblr")
        a, wa = open_probe(ctl, cenv, probes, "toplevel 200 120 3355aa whole")
        a("decoration server")
        a("frame 500")
        b, wb = open_probe(ctl, cenv, probes, "toplevel 120 80 aa5533 whole")
        return bg, a, b

    def settled(ctl, scale, want=None):
        """The picture once the frame's pieces at this scale have come (the
        line under the first window's bar): equal to `want` if given."""
        def ok():
            r = pic(ctl)
            if r is None:
                return None
            ws = sorted(q(ctl, {"cmd": "windows"}).get("windows", []), key=lambda w: w["id"])
            if not ws:
                return None
            # The bar's start (the title is in its middle).
            x, y = int((ws[0]["x"] + 4) * scale), int(ws[0]["y"] * scale)
            if pixel(r, x, y - 1) != GREEN:
                return None
            return r if want is None or r == want else None
        return wait_for(ok, 8, 0.2)

    def differ(a, b):
        """How many pixels differ, and where (their bounding box, the first
        few with both values)."""
        if a is None or b is None:
            return -1
        n, box, some = 0, None, []
        for y, (ra, rb) in enumerate(zip(a, b)):
            for i in range(0, len(ra), 4):
                if ra[i:i + 3] != rb[i:i + 3]:
                    n += 1
                    x = i // 4
                    box = (min(box[0], x), min(box[1], y), max(box[2], x), max(box[3], y)) if box else (x, y, x, y)
                    if len(some) < 4 or n % 5000 == 0:
                        some.append(((x, y), tuple(ra[i:i + 3]), tuple(rb[i:i + 3])))
        return f"{n} in {box}, e.g. {some[:8]}" if n else 0

    fresh = {}
    for scale in (1, 2):
        comp, ctl, cenv, log, sh = comp_at(("--scale", str(scale)), shell=True)
        probes = [sh]
        try:
            scene(ctl, cenv, probes, sh)
            corner(ctl, scale)
            fresh[scale] = settled(ctl, scale)
            ws = sorted(q(ctl, {"cmd": "windows"}).get("windows", []), key=lambda w: w["id"])
            r = pic(ctl)
            seen = [(w["id"], w["x"], w["y"], w["width"], w.get("decorated"), pixel(r, int((w["x"] + 4) * scale), int(w["y"] * scale) - 1) if r else None) for w in ws]
            print("   windows fresh:", [(w[0], w[1], w[2], w[3]) for w in seen], flush=True)
            check(fresh[scale] is not None, f"{name}: a fresh start at {scale} shows its scene with the frame's pieces at {scale}: {seen} (live change, fresh {scale})")
        finally:
            finish(comp, log, probes)

    comp, ctl, cenv, log, sh = comp_at((), shell=True)
    probes = [sh]
    try:
        bg, a, b = scene(ctl, cenv, probes, sh)
        mx = Probe(target, cenv)
        probes.append(mx)
        corner(ctl, 1)
        settled(ctl, 1)
        before = frames(ctl) if q(ctl, {"cmd": "frames"}).get("ok") else 0
        for scale, back in ((2, False), (1, True)):
            got = q(ctl, {"cmd": "set_scale", "scale": scale})
            check(got.get("ok") and got.get("scale") == scale and (got.get("output") or {}).get("logical") == [SIZE[0] // scale, SIZE[1] // scale],
                  f"{name}: set_scale {scale} at run time answers the new scale and size in points: {got} (live change, set_scale {scale})")
            told = told_scale(a, f"buffer {scale} ")
            check(told.startswith(f"buffer {scale} "), f"{name}: after the change, a client is told {scale}: {told} (live change, told {scale})")
            a("redraw")
            b("redraw")
            pic_now = settled(ctl, scale, fresh.get(scale))
            n = differ(pic_now or pic(ctl), fresh.get(scale))
            if pic_now is None:
                print("   windows now:", [(w["id"], w["x"], w["y"], w["width"], w["height"]) for w in q(ctl, {"cmd": "windows"}).get("windows", [])], flush=True)
            check(pic_now is not None, f"{name}: changed to {scale} at run time{' and back' if back else ''}, the picture is a fresh start's at {scale}: {n} pixels differ (live change, picture at {scale})")
        after = frames(ctl) if q(ctl, {"cmd": "frames"}).get("ok") else 0
        check(after > before, f"{name}: a change of scale draws the output again: {before} to {after} frames (live change, damage)")
        # A maximized window fills the output in points at each scale.
        mx("toplevel 200 100 777777 maximized")
        sizes = [mx("states")]
        for scale in (2, 1):
            q(ctl, {"cmd": "set_scale", "scale": scale})
            sizes.append(mx("states"))
        want = [f"size {SIZE[0]} {SIZE[1]}", f"size {SIZE[0] // 2} {SIZE[1] // 2}", f"size {SIZE[0]} {SIZE[1]}"]
        check(all(s.endswith(w) for s, w in zip(sizes, want)), f"{name}: a maximized window is configured to the output in points at each scale: {sizes} (live change, maximized)")
        got = bg("layer-size")
        check(got == f"size {SIZE[0]} {SIZE[1]}", f"{name}: the background layer is laid out again at each change: {got} (live change, layer)")
        # What a control client cannot do: a scale out of bounds, not a
        # number, or another output.
        bad = []
        for v in (0, -1, 100, 0.1, "x", None, 1e308, [], "nan"):
            got = q(ctl, {"cmd": "set_scale", "scale": v})
            if got.get("ok"):
                bad.append(v)
        got = q(ctl, {"cmd": "set_scale", "scale": 2, "output": "nothing"})
        check(not bad and not got.get("ok") and comp.poll() is None and out(ctl).get("scale") == 1,
              f"{name}: set_scale refuses scales out of bounds, values that are not numbers and other outputs, and nothing changes: accepted {bad} (set_scale, refusals)")
        got = q(ctl, {"cmd": "set_scale", "scale": "default"})
        check(got.get("ok") and got.get("scale") == 1, f"{name}: set_scale \"default\" goes back to the default, 1 here: {got} (set_scale, default)")
    finally:
        finish(comp, log, probes)


def scale_ways(renderer, target, work):
    """T292 stage 2: the scales between 1 and 2, drawn the exact way and the
    shrink way (scale.rs), on a 1200x900 output (1.5 is 800x600 points; 1.75
    is nudged to 5/3, 720x540). Each check names its point."""
    rt = os.path.join(work, renderer + "-ways")
    os.mkdir(rt, 0o700)
    tp = os.path.abspath(os.path.join(target, "examples", "test-painter"))
    probe_bin = os.path.join(target, "examples", "probe-client")
    env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1"}
    name = renderer
    PX = (1200, 900)
    GREEN, BLUE = (0x00, 0xff, 0x40), (0x33, 0x55, 0xaa)
    seq = [0]

    def q(ctl, req, timeout=10):
        try:
            return ask(ctl, req, timeout)
        except Exception as e:
            return {"ok": False, "error": f"({e})"}

    def comp_at(args, shell=False):
        seq[0] += 1
        extra = ("--no-shell-folders", "--size", f"{PX[0]}x{PX[1]}", "--shell", f"{tp} --set s --styled --line") + tuple(args)
        listener = None
        if shell:
            sock = os.path.join(rt, f"probe{seq[0]}.sock")
            listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
            listener.bind(sock)
            listener.listen(4)
            extra += ("--shell", f"{probe_bin} --connect {sock}")
        comp, ctl, cenv, log = start(renderer, target, rt, f"{renderer}-w{seq[0]}", env, extra)
        sh = None
        if shell:
            try:
                sh = ShellProbe(listener)
            except OSError:
                sh = lambda line, timeout=10: "(no shell probe)"
                sh.close = lambda: None
            finally:
                listener.close()
        return comp, ctl, cenv, log, sh

    def out(ctl):
        a = q(ctl, {"cmd": "scale"})
        return (a.get("outputs") or [{}])[0] if a.get("ok") else {}

    def pic(ctl):
        a = q(ctl, {"cmd": "picture"})
        return png_rgba(a["png"])[2] if a.get("ok") else None

    def ids(ctl):
        return {w["id"] for w in q(ctl, {"cmd": "windows"}).get("windows", [])}

    def byid(ctl, i):
        return next((w for w in q(ctl, {"cmd": "windows"}).get("windows", []) if w["id"] == i), None)

    def open_probe(ctl, cenv, probes, line):
        pr = Probe(target, cenv)
        probes.append(pr)
        before = ids(ctl)
        pr(line)
        new = [w for w in q(ctl, {"cmd": "windows"}).get("windows", []) if w["id"] not in before]
        return pr, (new[0] if new else None)

    def finish(comp, log, probes):
        for pr in probes:
            pr.close()
        stop(comp, log)

    def corner(ctl, scale):
        q(ctl, {"cmd": "test_motion", "x": (PX[0] - 20) / scale, "y": (PX[1] - 20) / scale})

    def misses(rows, ox, oy, bw, bh, blue):
        if rows is None:
            return -1
        n = 0
        for j in range(0, bh, 3):
            for i in range(0, bw, 3):
                if pixel(rows, ox + i, oy + j) != (i & 255, j & 255, blue):
                    n += 1
        return n

    def stable(ctl, want=None, timeout=8):
        """The picture once it stops changing (or equal to `want`)."""
        last = [None]

        def ok():
            r = pic(ctl)
            if r is None:
                return None
            if want is not None:
                return r if r == want else None
            same = r == last[0]
            last[0] = r
            return r if same else None
        return wait_for(ok, timeout, 0.4)

    def mod_drag(ctl, x, y, dx, dy):
        q(ctl, {"cmd": "test_key", "code": 29, "state": "press"})
        q(ctl, {"cmd": "test_key", "code": 125, "state": "press"})
        q(ctl, {"cmd": "test_drag", "x": x, "y": y, "to_x": x + dx, "to_y": y + dy})
        q(ctl, {"cmd": "test_key", "code": 125, "state": "release"})
        q(ctl, {"cmd": "test_key", "code": 29, "state": "release"})

    # The scales: asked, and nudged where the screen does not divide.
    STEPS = ((1.25, 1.25), (1.5, 1.5), (1.75, 5 / 3))

    # 1. The exact way, at each scale.
    for step, scale in STEPS:
        comp, ctl, cenv, log, _ = comp_at(("--scale", "1"))
        probes = []
        try:
            got = q(ctl, {"cmd": "set_scale", "scale": step, "nudge": True, "way": "exact"})
            o = out(ctl)
            check(got.get("ok") and abs(o.get("scale", 0) - scale) < 1e-9 and o.get("way") == "exact" and o.get("logical") == [round(PX[0] / scale), round(PX[1] / scale)],
                  f"{name}: {step} asked with nudge is {scale:.4f}, the screen {o.get('logical')} points (exact {step}, nudged)")
            corner(ctl, scale)
            # A fractional-scale client: told the exact scale, shown one for one.
            pr, w = open_probe(ctl, cenv, probes, "toplevel 101 61 33aa55 fractional")
            told = pr("scale-told")
            want120 = round(scale * 120)
            bw, bh = int(101 * scale + 0.5), int(61 * scale + 0.5)
            ox, oy = (int(w["x"] * scale + 0.5), int(w["y"] * scale + 0.5)) if w else (0, 0)
            rows = wait_for(lambda: (r := pic(ctl)) and misses(r, ox, oy, bw, bh, 0x33) == 0 and r, 5) or pic(ctl)
            n = misses(rows, ox, oy, bw, bh, 0x33) if w else -1
            check(told.endswith(f"fractional {want120}") and n == 0,
                  f"{name}: at {scale:.4f} exact, a fractional-scale client is told {want120} ({told}) and its {bw}x{bh} buffer is shown one for one at ({ox}, {oy}): {n} differ (exact {step}, one for one)")
            # A client that knows only whole scales: told 2.
            pr2, w2 = open_probe(ctl, cenv, probes, "toplevel 80 50 aa3355 whole")
            told = pr2("scale-told")
            check(told.startswith("buffer 2 "), f"{name}: at {scale:.4f} exact, a whole-scale client is told 2 and shrunk: {told} (exact {step}, whole client)")
            pr.close(); pr2.close()
            probes.clear()
            # A frame's 1 pt line: the nearest whole number of pixels (D205),
            # unbroken across the bar's pieces, the content on the next row.
            pc, c = open_probe(ctl, cenv, probes, "toplevel 201 101 3355aa whole")
            pc("decoration server")
            pc("frame 500")
            c = byid(ctl, c["id"]) if c else None
            if c:
                x0, x1, y = round_half_up(c["x"] * scale), round_half_up((c["x"] + c["width"]) * scale), round_half_up(c["y"] * scale)
                rows = wait_for(lambda: (r := pic(ctl)) and pixel(r, x0 + 3, y - 1) == GREEN and r, 5) or pic(ctl)
                n = 0
                while rows and n < 10 and pixel(rows, x0 + 3, y - 1 - n) == GREEN:
                    n += 1
                broken = [x for x in list(range(x0 + 2, x0 + 40)) + list(range(x1 - 40, x1 - 2)) if pixel(rows, x, y - 1) != GREEN] if rows else ["no picture"]
                # The content: the probe's pattern, whose blue is 0x33.
                content = pixel(rows, x0 + 20, y)[2] == 0x33 if rows else False
                check(n == round_half_up(scale) and not broken and content,
                      f"{name}: at {scale:.4f} exact, a frame's 1 pt line is {n} pixels (want {round_half_up(scale)}), broken at {broken[:5]}, then the content on the next row: {content} (exact {step}, frame line)")
        finally:
            finish(comp, log, probes)

    # 2. Neighbours at 1.5 exact: a window's frame (bar, its line, its
    # content), and two windows side by side at odd points, meet with no gap
    # and no overlap.
    comp, ctl, cenv, log, _ = comp_at(("--scale", "1.5"))
    probes = []
    try:
        corner(ctl, 1.5)
        pa, a = open_probe(ctl, cenv, probes, "toplevel 101 61 33aa55 fractional")
        pb, b = open_probe(ctl, cenv, probes, "toplevel 75 61 55aa33 fractional")
        if a and b:
            # B to the right of A, at A's top: A at an odd point so that the
            # meeting falls on half a pixel.
            mod_drag(ctl, b["x"] + 10, b["y"] + 10, a["x"] + a["width"] - b["x"], a["y"] - b["y"])
            b = byid(ctl, b["id"]) or b
        at = (a["x"] + a["width"], a["y"]) if a else None
        check(a and b and (b["x"], b["y"]) == at, f"{name}: the second window is placed at the first's right edge, {at}: {b and (b['x'], b['y'])} (neighbours 1.5, placed)")
        meet = round_half_up(at[0] * 1.5) if at else 0
        top = round_half_up(a["y"] * 1.5) if a else 0
        rows = stable(ctl)
        if rows and a and b:
            bwa = round_half_up(101 * 1.5)
            left = [pixel(rows, meet - 1, top + j) for j in range(0, 60, 7)]
            right = [pixel(rows, meet, top + j) for j in range(0, 60, 7)]
            # The first window's buffer is round(151.5) = 152 pixels from
            # round(523.5) = 524: its last column may sit under the
            # second's first (an overlap of one pixel, never a gap).
            want_l = [[((bwa - k) & 255, j & 255, 0x33) for j in range(0, 60, 7)] for k in (1, 2)]
            want_r = [(0, j & 255, 0x55) for j in range(0, 60, 7)]
            ok = left in want_l and right == want_r
        else:
            ok, left, right = False, None, None
        check(ok, f"{name}: at 1.5, two fractional windows side by side meet at pixel {meet}: the first's last column and the second's first, unblended, no gap: {left and left[:3]} | {right and right[:3]} (neighbours 1.5, no gap or blur)")
        pa.close(); pb.close()
        probes.clear()
        # A framed window: its bar's 1 pt line is 2 pixels (1.5 rounded,
        # D205), unbroken across the bar's three pieces, and the content
        # starts on the next row.
        pc, c = open_probe(ctl, cenv, probes, "toplevel 201 101 3355aa whole")
        pc("decoration server")
        pc("frame 500")
        c = byid(ctl, c["id"]) if c else None
        if c:
            x0, x1, y = round_half_up(c["x"] * 1.5), round_half_up((c["x"] + c["width"]) * 1.5), round_half_up(c["y"] * 1.5)
            rows = wait_for(lambda: (r := pic(ctl)) and pixel(r, x0 + 3, y - 1) == GREEN and r, 5) or pic(ctl)
            n = 0
            while rows and n < 10 and pixel(rows, x0 + 3, y - 1 - n) == GREEN:
                n += 1
            # The line's rows across the whole bar (the corners aside).
            broken = [x for x in list(range(x0 + 2, x0 + 40)) + list(range(x1 - 40, x1 - 2)) if rows and pixel(rows, x, y - 1) != GREEN] if rows else ["no picture"]
            content = pixel(rows, x0 + 20, y)[2] == 0x33 if rows else False
            check(n == 2 and not broken and content,
                  f"{name}: at 1.5, a frame's 1 pt line is {n} pixels, broken at {broken[:5]}, then the content on the next row: {content} (neighbours 1.5, frame)")
        else:
            check(False, f"{name}: at 1.5, a framed window opens (neighbours 1.5, frame)")
    finally:
        finish(comp, log, probes)

    # 3. Each way at each scale gives a picture, and the shrink way tells
    # every client 2.
    for step, scale in STEPS:
        comp, ctl, cenv, log, _ = comp_at(("--scale", "1", "--scale-way", "shrink"))
        probes = []
        try:
            q(ctl, {"cmd": "set_scale", "scale": step, "nudge": True})
            o = out(ctl)
            corner(ctl, scale)
            pr, w = open_probe(ctl, cenv, probes, "toplevel 120 80 3355aa fractional")
            told = pr("scale-told")
            rows = stable(ctl)
            mid = pixel(rows, int((w["x"] + 60) * scale), int((w["y"] + 40) * scale)) if rows and w else None
            check(o.get("way") == "shrink" and o.get("drawn_at") == 2 and told == "buffer 2 fractional 240" and rows is not None and len(rows) == PX[1],
                  f"{name}: at {scale:.4f} the shrink way, every client is told 2 ({told}), composed at {o.get('drawn_at')} and shrunk to a {PX[0]}x{PX[1]} picture (shrink {step}, picture)")
            pr.close()
            probes.clear()
            # A plain window: its color where it is, the picture shrunk.
            pr, w = open_probe(ctl, cenv, probes, "toplevel 120 80 3355aa whole")
            rows = stable(ctl)
            mid = pixel(rows, int((w["x"] + 60) * scale), int((w["y"] + 40) * scale)) if rows and w else None
            found = None
            if rows:
                pts = [(x, y) for y in range(0, PX[1], 4) for x in range(0, PX[0], 4) if pixel(rows, x, y)[2] == 0x33]
                found = (min(p[0] for p in pts), min(p[1] for p in pts), max(p[0] for p in pts), max(p[1] for p in pts)) if pts else None
            want = (w["x"] * scale, w["y"] * scale, (w["x"] + 120) * scale, (w["y"] + 80) * scale) if w else None
            check(mid is not None and mid[2] == 0x33, f"{name}: at {scale:.4f} the shrink way, a window is drawn where it is: {mid}; its color found in {found}, expected about {want} (shrink {step}, window)")
        finally:
            finish(comp, log, probes)

    # 4. The switch between the ways at run time, against fresh starts.
    def scene(ctl, cenv, probes, bg):
        bg("layer bg background 0 0 202020 anchor=tblr")
        a, _ = open_probe(ctl, cenv, probes, "toplevel 200 120 3355aa fractional")
        a("decoration server")
        a("frame 500")
        b, _ = open_probe(ctl, cenv, probes, "toplevel 120 80 aa5533 whole")
        return a, b

    def differ(x, y):
        if x is None or y is None:
            return -1
        return sum(1 for ra, rb in zip(x, y) for i in range(0, len(ra), 4) if ra[i:i + 3] != rb[i:i + 3])

    fresh = {}
    for way in ("exact", "shrink"):
        comp, ctl, cenv, log, sh = comp_at(("--scale", "1.5", "--scale-way", way), shell=True)
        probes = [sh]
        try:
            scene(ctl, cenv, probes, sh)
            corner(ctl, 1.5)
            time.sleep(1.0)
            fresh[way] = stable(ctl)
            check(fresh[way] is not None, f"{name}: a fresh start at 1.5 the {way} way shows its scene (switch, fresh {way})")
        finally:
            finish(comp, log, probes)
    if fresh.get("exact") and fresh.get("shrink"):
        check(differ(fresh["exact"], fresh["shrink"]) > 0, f"{name}: the two ways' pictures at 1.5 differ: {differ(fresh['exact'], fresh['shrink'])} pixels (switch, two pictures)")
    comp, ctl, cenv, log, sh = comp_at(("--scale", "1.5"), shell=True)
    probes = [sh]
    try:
        a, b = scene(ctl, cenv, probes, sh)
        corner(ctl, 1.5)
        time.sleep(1.0)
        stable(ctl)
        for way, told_a, told_b in (("shrink", "buffer 2 fractional 240", "buffer 2 "), ("exact", "buffer 2 fractional 180", "buffer 2 ")):
            got = q(ctl, {"cmd": "set_scale", "way": way})
            ta, tb = told_scale(a, told_a), told_scale(b, told_b)
            a("redraw")
            b("redraw")
            now = stable(ctl, fresh.get(way))
            n = differ(now or pic(ctl), fresh.get(way))
            check(got.get("ok") and out(ctl).get("way") == way and ta == told_a and tb.startswith(told_b) and now is not None,
                  f"{name}: switched to the {way} way at run time, clients told {ta} and {tb}, the picture a fresh start's: {n} pixels differ (switch, to {way})")
        got = q(ctl, {"cmd": "set_scale", "way": "sideways"})
        check(not got.get("ok") and out(ctl).get("way") == "exact", f"{name}: an unknown way is refused: {got} (switch, refusal)")
        # The news of a change goes out before its first picture is drawn: the
        # loop is held for 1.5 s where it goes on to that one, as a slow
        # picture holds it, and the command is answered after that.
        for what, asked, told in (("way", {"way": "shrink"}, "buffer 2 fractional 240"), ("scale", {"scale": 1.25, "way": "exact"}, "buffer 2 fractional 150")):
            t0 = time.monotonic()
            with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as c:
                c.settimeout(20)
                c.connect(ctl)
                c.sendall((json.dumps({"cmd": "set_scale", "slow_frame_ms": 1500, **asked}) + "\n").encode())
                news = told_scale(a, told, 10, "scale-heard")
                t1 = time.monotonic()
                early = not select.select([c], [], [], 0)[0]
                answer = json.loads(c.makefile().readline())
                t2 = time.monotonic()
            check(answer.get("ok") and news == told and early,
                  f"{name}: a change of the {what}, the loop held for 1.5 s before its first picture: a client is told ({news}) after {(t1 - t0) * 1000:.0f} ms, "
                  f"the command is answered after {(t2 - t0) * 1000:.0f} ms (T830)")
        q(ctl, {"cmd": "set_scale", "scale": 1.5, "way": "exact"})
        got = q(ctl, {"cmd": "set_scale", "scale": 0.75, "way": "shrink"})
        o = out(ctl)
        check(got.get("ok") and o.get("drawn_at") == 0.75 and pic(ctl) is not None,
              f"{name}: below 1 the shrink way composes at the scale itself (no picture larger than the screen): drawn at {o.get('drawn_at')} (switch, below 1)")
    finally:
        finish(comp, log, probes)


def scale_follow(renderer, target, work):
    """T352, what the outside reading of T292 left (C1, C2 and the sibling),
    on a 1200x900 output with the test painter. Each check names its item;
    written before the fixes and seen to fail at the head they were found
    on."""
    rt = os.path.join(work, renderer + "-scale-follow")
    os.mkdir(rt, 0o700)
    tp = os.path.abspath(os.path.join(target, "examples", "test-painter"))
    env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1"}
    name = renderer
    PX = (1200, 900)
    GREEN = (0x00, 0xff, 0x40)
    seq = [0]

    def q(ctl, req, timeout=10):
        try:
            return ask(ctl, req, timeout)
        except Exception as e:
            return {"ok": False, "error": f"({e})"}

    def comp_at(args):
        seq[0] += 1
        extra = ("--no-shell-folders", "--size", f"{PX[0]}x{PX[1]}", "--shell", f"{tp} --set s --styled --line") + tuple(args)
        return start(renderer, target, rt, f"{renderer}-f{seq[0]}", env, extra)

    def pic(ctl):
        a = q(ctl, {"cmd": "picture"})
        return png_rgba(a["png"])[2] if a.get("ok") else None

    def windows(ctl):
        return q(ctl, {"cmd": "windows"}).get("windows", [])

    def byid(ctl, i):
        return next((w for w in windows(ctl) if w["id"] == i), None)

    def open_probe(ctl, cenv, probes, line):
        pr = Probe(target, cenv)
        probes.append(pr)
        before = {w["id"] for w in windows(ctl)}
        pr(line)
        new = [w for w in windows(ctl) if w["id"] not in before]
        return pr, (new[0] if new else None)

    def finish(comp, log, probes):
        for pr in probes:
            pr.close()
        stop(comp, log)

    def stable(ctl, timeout=8):
        last = [None]

        def ok():
            r = pic(ctl)
            if r is None:
                return None
            same = r == last[0]
            last[0] = r
            return r if same else None
        return wait_for(ok, timeout, 0.4)

    def mod_drag(ctl, x, y, dx, dy):
        q(ctl, {"cmd": "test_key", "code": 29, "state": "press"})
        q(ctl, {"cmd": "test_key", "code": 125, "state": "press"})
        q(ctl, {"cmd": "test_drag", "x": x, "y": y, "to_x": x + dx, "to_y": y + dy})
        q(ctl, {"cmd": "test_key", "code": 125, "state": "release"})
        q(ctl, {"cmd": "test_key", "code": 29, "state": "release"})

    def content_box(rows, cx, cy):
        """The probe's pattern around (cx, cy), in pixels: its first and
        last column and row, followed by the pattern's own steps (red goes
        up by one a column, green by one a row; blue is 0x33)."""
        def at(x, y):
            return pixel(rows, x, y) if 0 <= x < PX[0] and 0 <= y < PX[1] else (0, 0, 0)
        if at(cx, cy)[2] != 0x33:
            return None
        x0 = cx
        while at(x0 - 1, cy)[2] == 0x33 and at(x0 - 1, cy)[0] == (at(x0, cy)[0] - 1) & 255:
            x0 -= 1
        x1 = cx
        while at(x1 + 1, cy)[2] == 0x33 and at(x1 + 1, cy)[0] == (at(x1, cy)[0] + 1) & 255:
            x1 += 1
        y0 = cy
        while at(cx, y0 - 1)[2] == 0x33 and at(cx, y0 - 1)[1] == (at(cx, y0)[1] - 1) & 255:
            y0 -= 1
        y1 = cy
        while at(cx, y1 + 1)[2] == 0x33 and at(cx, y1 + 1)[1] == (at(cx, y1)[1] + 1) & 255:
            y1 += 1
        return x0, y0, x1, y1, at(x0, cy)[0], at(cx, y0)[1]

    # The sibling: in the shrink way, a window opened after the switch is
    # told the scale the screen is composed at (2), as the ones open at the
    # switch are, and not the screen's (1.5). It held before the change:
    # every commit tells the surface the scale again (state.rs, `commit`),
    # so the 1.5 told when its fractional object was made was corrected
    # before its first configure; kept as a guard.
    comp, ctl, cenv, log = comp_at(("--scale", "1.5"))
    probes = []
    try:
        q(ctl, {"cmd": "set_scale", "scale": 1.5, "way": "shrink"})
        pr, w = open_probe(ctl, cenv, probes, "toplevel 300 200 3355aa fractional")
        told = pr("scale-told")
        check(w is not None and told.endswith("fractional 240"),
              f"{name}: in the shrink way at 1.5, a window opened after the switch is told 2 (240 in 120ths): {told} (T352 sibling)")
    finally:
        finish(comp, log, probes)

    # C1 and C2 (b): a framed window at 1.25, 1.5 and 1.75 is drawn the
    # same wherever it sits: moved by 7 and 5 points at a time (a move of
    # a point is under the drag's threshold; 7 and 5 put its corner on
    # every fraction of a pixel these scales have), everything of it
    # (bar, line, buttons, shadow, content) is the same picture shifted by
    # whole pixels, its bar's line runs exactly over its content's columns,
    # and its content starts on the row under the line. At 1 and 2 this
    # held before; they are the control.
    for scale in (1, 2, 1.25, 1.5, 1.75):
        comp, ctl, cenv, log = comp_at(("--scale", str(scale)))
        probes = []
        try:
            pr, w = open_probe(ctl, cenv, probes, "toplevel 201 101 3355aa fractional")
            pr("decoration server")
            pr("frame 500")
            seen, faults, ref = [], [], None
            for k in range(4):
                before = (w["x"], w["y"]) if w else None
                if k and w:
                    mod_drag(ctl, w["x"] + 100, w["y"] + 50, 7, 5)
                w = byid(ctl, w["id"]) if w else None
                if not w:
                    faults.append("no window")
                    break
                if k and (w["x"], w["y"]) != (before[0] + 7, before[1] + 5):
                    faults.append(f"not moved by (7, 5) from {before}: at {(w['x'], w['y'])}")
                q(ctl, {"cmd": "test_motion", "x": (PX[0] - 4) / scale, "y": (PX[1] - 4) / scale})
                rows = stable(ctl)
                if not rows:
                    faults.append(f"{(w['x'], w['y'])}: no picture that stays the same within 8 s")
                    continue
                box = content_box(rows, int((w["x"] + 100) * scale), int((w["y"] + 50) * scale))
                if not box:
                    faults.append(f"{(w['x'], w['y'])}: no content")
                    continue
                x0, y0, x1, y1, r0, g0 = box
                seen.append(((w["x"], w["y"]), (x0, y0, x1, y1)))
                if (r0, g0) != (0, 0):
                    faults.append(f"{(w['x'], w['y'])}: the content's first column or row is covered ({r0}, {g0})")
                # The line at the bar's two ends (its middle is under the
                # test painter's title, which has no line).
                line = [x for x in list(range(x0, x0 + 40)) + list(range(x1 - 39, x1 + 1)) if pixel(rows, x, y0 - 1) != GREEN]
                beyond = [x for x in (x0 - 1, x1 + 1) if pixel(rows, x, y0 - 1) == GREEN]
                if line or beyond:
                    faults.append(f"{(w['x'], w['y'])}: the line over the content's columns {x0}..{x1} is not green at {line[:4]}, green beyond at {beyond}")
                # The window's picture, from its content's first pixel.
                patch = [pixel(rows, x0 + i, y0 + j) for j in range(-80, 0) for i in range(-30, x1 - x0 + 31)
                         if 0 <= x0 + i < PX[0] and 0 <= y0 + j < PX[1]]
                if ref is None:
                    ref = patch
                elif patch != ref:
                    n = sum(1 for a, b in zip(patch, ref) if a != b) + abs(len(patch) - len(ref))
                    faults.append(f"{(w['x'], w['y'])}: the bar and its surroundings differ from the first place's in {n} pixels")
            differ = [f for f in faults if "differ" in f]
            other = [f for f in faults if "differ" not in f]
            check(not faults and len(seen) == 4,
                  f"{name}: at {scale}, a framed window moved 7 and 5 points at a time is drawn the same, its bar's line exactly over its content: {other[:2]} {differ[:3]} at {seen} (T352 C1, C2 b)")
        finally:
            finish(comp, log, probes)

    # C2 (a): the filter. A window whose buffer is at 2 on a screen at 3 (it
    # has not drawn again since the change) is enlarged 1.5 times, smoothed:
    # where its pattern's red wraps from 255 to 0 (column 256 of its buffer)
    # a pixel between the two is drawn. A window drawn at 1 alone at 3 is
    # still enlarged sharp, each pixel a 3x3 block (the control).
    comp, ctl, cenv, log = comp_at(("--scale", "2"))
    probes = []
    try:
        pr, w = open_probe(ctl, cenv, probes, "toplevel 300 200 3355aa whole")
        q(ctl, {"cmd": "set_scale", "scale": 3})
        w = byid(ctl, w["id"]) if w else None
        q(ctl, {"cmd": "test_motion", "x": 390, "y": 290})
        rows = stable(ctl)
        if rows and w:
            x0, y = int(w["x"] * 3), int(w["y"] * 3) + 30
            reds = [pixel(rows, x0 + 384 + i, y)[0] for i in range(-3, 4)]
            ok = any(30 <= v <= 225 for v in reds)
        else:
            reds, ok = None, False
        check(ok, f"{name}: a buffer at 2 on a screen at 3 is enlarged smoothed: around its red's wrap {reds} (T352 C2 a)")
    finally:
        finish(comp, log, probes)
    comp, ctl, cenv, log = comp_at(("--scale", "3"))
    probes = []
    try:
        pr, w = open_probe(ctl, cenv, probes, "toplevel 100 60 55aa33 pattern")
        q(ctl, {"cmd": "test_motion", "x": 390, "y": 290})
        rows = stable(ctl)
        if rows and w:
            x0, y0 = int(w["x"] * 3), int(w["y"] * 3)
            blocks = [pixel(rows, x0 + 3 * i + d, y0 + 3 * j + e)[:2] == (i, j) for i in range(0, 20, 3) for j in range(0, 20, 3) for d in range(3) for e in range(3)]
            ok = all(blocks)
        else:
            ok = False
        check(ok, f"{name}: a buffer at 1 alone on a screen at 3 is enlarged sharp, each pixel a 3x3 block (T352 C2 a, control)")
    finally:
        finish(comp, log, probes)


def scale_follow_review(renderer, target, work):
    """T352, the outside readings of the follow-up: the filter's whole
    redraw (1, 2), what the filter is chosen from (3, 4, 8, B), the
    backdrop's last row (5), a popup on its frame's edge (6), a cursor's
    scale (9). Each check names the finding; written before the fixes and
    seen to fail at the head they were found on (B and the controls held
    there)."""
    rt = os.path.join(work, renderer + "-scale-review2")
    os.mkdir(rt, 0o700)
    tp = os.path.abspath(os.path.join(target, "examples", "test-painter"))
    env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1"}
    name = renderer
    seq = [0]

    def q(ctl, req, timeout=10):
        try:
            return ask(ctl, req, timeout)
        except Exception as e:
            return {"ok": False, "error": f"({e})"}

    def comp_at(size, args):
        seq[0] += 1
        extra = ("--no-shell-folders", "--size", f"{size[0]}x{size[1]}", "--shell", f"{tp} --set s --styled --line") + tuple(args)
        return start(renderer, target, rt, f"{renderer}-r{seq[0]}", env, extra)

    def pic(ctl):
        a = q(ctl, {"cmd": "picture"})
        return png_rgba(a["png"])[2] if a.get("ok") else None

    def windows(ctl):
        return q(ctl, {"cmd": "windows"}).get("windows", [])

    def open_probe(ctl, cenv, probes, line):
        pr = Probe(target, cenv)
        probes.append(pr)
        before = {w["id"] for w in windows(ctl)}
        pr(line)
        new = [w for w in windows(ctl) if w["id"] not in before]
        return pr, (new[0] if new else None)

    def finish(comp, log, probes):
        for pr in probes:
            pr.close()
        stop(comp, log)

    def log_of(ctl):
        return q(ctl, {"cmd": "frames"}).get("frames", {})

    def settle(ctl, timeout=8):
        """The picture once no frame has been drawn for 0.4 s."""
        last = [None]

        def ok():
            n = log_of(ctl).get("drawn")
            same = n is not None and n == last[0]
            last[0] = n
            return same
        wait_for(ok, timeout, 0.4)
        return pic(ctl)

    def after(ctl, do, timeout=5):
        """`do`, then the picture once a frame was drawn after it and none
        since."""
        n0 = log_of(ctl).get("drawn", 0)
        r = do()
        wait_for(lambda: log_of(ctl).get("drawn", 0) > n0, timeout)
        return r, settle(ctl)

    def blended(rows, x, ys, size):
        """Whether the pattern's red wrap (255 to 0) at column x is drawn
        smoothed on any of the rows ys: a value between the two."""
        if rows is None:
            return None
        vals = [pixel(rows, x + i, y)[0] for y in ys for i in range(-4, 5) if 0 <= x + i < size[0] and 0 <= y < size[1]]
        return any(30 <= v <= 225 for v in vals)

    PX = (1200, 900)

    # 1: the filter changes on two frames running (sharp, smoothed,
    # sharp): a still window drawn at 1 on a screen at 3 is sharp again in
    # the third frame, not left smoothed from the second. A second window
    # changes its buffer scale (1, 2, 1) to change the filter.
    # 2: the same with the still window fullscreen and opaque (its whole
    # surface declared opaque): nothing behind it may stop the redraw.
    for case in ("1", "2"):
        comp, ctl, cenv, log = comp_at(PX, ("--scale", "3"))
        probes = []
        try:
            if case == "1":
                pa, wa = open_probe(ctl, cenv, probes, "toplevel 300 100 3355aa pattern")
            else:
                pa, wa = open_probe(ctl, cenv, probes, "toplevel 400 300 3355aa pattern fullscreen")
                pa("opaque")
            pb, wb = open_probe(ctl, cenv, probes, "toplevel 20 20 aa3355")
            wa = next((w for w in windows(ctl) if wa and w["id"] == wa["id"]), None)
            q(ctl, {"cmd": "test_motion", "x": 398, "y": 298})
            states = []
            if wa and wb:
                x = int(wa["x"] * 3) + 3 * 256
                ys = [int(wa["y"] * 3) + d for d in (15, 45, 150, 280)]
                rows = settle(ctl)
                states.append((blended(rows, x, ys, PX), log_of(ctl).get("sharp")))
                for n in (2, 1):
                    _, rows = after(ctl, lambda: pb(f"rescale {n}"))
                    states.append((blended(rows, x, ys, PX), log_of(ctl).get("sharp")))
            want = [False, True, False]
            check([s[0] for s in states] == want,
                  f"{name}: a still window at 1 on a screen at 3 while the filter goes sharp, smoothed, sharp on frames running{' (it fullscreen and opaque)' if case == '2' else ''}: blended {[s[0] for s in states]}, want {want}; filters {[s[1] for s in states]} (T352 review {case})")
        finally:
            finish(comp, log, probes)

    # 3 and 8: a viewport's enlargement is read from what it samples. At
    # scale 1 a window of 100x100 points (its buffer 100x100) is sharp; it
    # shows 60x60 of its buffer at 100x100: enlarged 1.67 times,
    # smoothed (3); then all of it at 101x101: enlarged 1.01 times,
    # smoothed (8: no pixel of tolerance).
    comp, ctl, cenv, log = comp_at(PX, ("--scale", "1"))
    probes = []
    try:
        pr, w = open_probe(ctl, cenv, probes, "toplevel 100 100 3355aa fractional")
        q(ctl, {"cmd": "test_motion", "x": 1190, "y": 890})
        settle(ctl)
        first = log_of(ctl).get("sharp")
        after(ctl, lambda: pr("view 0 0 60 60 100 100 100 100"))
        cropped = log_of(ctl).get("sharp")
        check(w is not None and first and first[0] is True and cropped and cropped[0] is False,
              f"{name}: at 1, a window showing 60x60 of its buffer at 100x100 is enlarged smoothed: filters {first} then {cropped} (T352 review 3)")
        after(ctl, lambda: pr("view 0 0 100 100 100 100 100 100"))
        whole = log_of(ctl).get("sharp")
        after(ctl, lambda: pr("view 0 0 100 100 101 101 100 100"))
        bigger = log_of(ctl).get("sharp")
        check(whole and whole[0] is True and bigger and bigger[0] is False,
              f"{name}: at 1, a window's whole buffer of 100x100 shown at 101x101 is enlarged smoothed: filters {whole} then {bigger} (T352 review 8)")
    finally:
        finish(comp, log, probes)

    # B: a popup counts. At 3, a window and its popup drawn at 1 are sharp;
    # the popup at buffer scale 2 makes the frame smoothed.
    comp, ctl, cenv, log = comp_at(PX, ("--scale", "3"))
    probes = []
    try:
        pr, w = open_probe(ctl, cenv, probes, "toplevel 120 80 3355aa pattern")
        q(ctl, {"cmd": "test_motion", "x": 398, "y": 298})
        after(ctl, lambda: pr("popup 40 40 ff0000"))
        one = log_of(ctl).get("sharp")
        after(ctl, lambda: pr("popup-rescale 2 40 40 ff0000"))
        two = log_of(ctl).get("sharp")
        check(w is not None and one and one[0] is True and two and two[0] is False,
              f"{name}: at 3, a popup drawn at 1 leaves the frame sharp, at 2 makes it smoothed: filters {one} then {two} (T352 review B)")
    finally:
        finish(comp, log, probes)

    # 4: a client's cursor counts only where it is drawn. At 3, a window
    # drawn at 1 with a cursor of its own at buffer scale 2: with the
    # pointer over the window its cursor is drawn (enlarged 1.5 times,
    # smoothed: the control); over the background ours is drawn, and the
    # client's no longer decides: sharp. In the shrink way at 2.5 (the
    # picture composed at 3), the client's cursor is drawn in the output's
    # pass, never in the picture: the picture stays sharp.
    comp, ctl, cenv, log = comp_at(PX, ("--scale", "3"))
    probes = []
    try:
        pr, w = open_probe(ctl, cenv, probes, "toplevel 300 100 3355aa pattern")
        if w:
            q(ctl, {"cmd": "test_motion", "x": w["x"] + 150, "y": w["y"] + 50})
        pr("cursor ff00ff")
        after(ctl, lambda: pr("cursor-rescale 2"))
        over = log_of(ctl).get("sharp")
        x, ys = (int(w["x"] * 3) + 768, [int(w["y"] * 3) + 15, int(w["y"] * 3) + 280]) if w else (0, [0])
        _, rows = after(ctl, lambda: q(ctl, {"cmd": "test_motion", "x": 398, "y": 298}))
        off = log_of(ctl).get("sharp")
        check(w is not None and over and over[0] is False,
              f"{name}: at 3, a client's cursor at buffer scale 2 over its window makes the frame smoothed: filters {over} (T352 review 4, control)")
        check(off and off[0] is True and blended(rows, x, ys, PX) is False,
              f"{name}: at 3, with ours drawn over the background, the client's cursor at 2 does not decide: filters {off}, its window blended {blended(rows, x, ys, PX)} (T352 review 4)")
    finally:
        finish(comp, log, probes)
    comp, ctl, cenv, log = comp_at(PX, ("--scale", "2.5"))
    probes = []
    try:
        q(ctl, {"cmd": "set_scale", "scale": 2.5, "way": "shrink"})
        pr, w = open_probe(ctl, cenv, probes, "toplevel 200 100 3355aa pattern")
        if w:
            q(ctl, {"cmd": "test_motion", "x": w["x"] + 100, "y": w["y"] + 50})
        pr("cursor ff00ff")
        after(ctl, lambda: pr("cursor-rescale 2"))
        both = log_of(ctl).get("sharp")
        check(w is not None and both and both[1] is True,
              f"{name}: in the shrink way at 2.5, a client's cursor at buffer scale 2 leaves the picture (composed at 3) sharp: filters {both} (T352 review 4)")
    finally:
        finish(comp, log, probes)

    # 9: in the shrink way at 1.5, a cursor surface is drawn at 1.5 (in the
    # output's pass): a fractional scale object made for it after it
    # became the cursor is told 1.5 (180 in 120ths), not 2.
    comp, ctl, cenv, log = comp_at(PX, ("--scale", "1.5"))
    probes = []
    try:
        q(ctl, {"cmd": "set_scale", "scale": 1.5, "way": "shrink"})
        pr, w = open_probe(ctl, cenv, probes, "toplevel 300 200 3355aa")
        if w:
            q(ctl, {"cmd": "test_motion", "x": w["x"] + 150, "y": w["y"] + 100})
        pr("cursor ff00ff")
        told = pr("cursor-fractional")
        check(w is not None and told == "fractional 180",
              f"{name}: in the shrink way at 1.5, a cursor surface is told 1.5: {told} (T352 review 9)")
    finally:
        finish(comp, log, probes)

    # 5: a fullscreen window smaller than its screen, centered: its black
    # backdrop covers the screen to its last row and column. On 1366x768
    # at 1.25, 101 points down (400x412 points); on 1440x900 at 1.75, 103
    # points down (400x308): the second reading's two cases.
    for size, scale, (bw, bh), down in (((1366, 768), 1.25, (400, 412), 101), ((1440, 900), 1.75, (400, 308), 103)):
        comp, ctl, cenv, log = comp_at(size, ("--scale", str(scale)))
        probes = []
        try:
            pr, w = open_probe(ctl, cenv, probes, "toplevel 400 300 3355aa fullscreen")
            q(ctl, {"cmd": "test_motion", "x": 2, "y": 2})
            after(ctl, lambda: pr(f"buffer {bw} {bh}"))
            out = (q(ctl, {"cmd": "scale"}).get("outputs") or [{}])[0]
            rows = settle(ctl)
            W, H = size
            edges = [(x, y) for (x, y) in [(5, H - 1), (W // 2, H - 1), (W - 6, H - 1), (W - 1, 5), (W - 1, H // 2), (W - 1, H - 1)]
                     if rows is None or pixel(rows, x, y)[:3] != (0, 0, 0)]
            top = next((y for y in range(H) if rows and pixel(rows, W // 2, y)[2] >= 0x90), None)
            want = int(down * scale + 0.5)
            check(rows is not None and not edges and top in (want, want + 1),
                  f"{name}: a fullscreen window of {bw}x{bh} points at {scale} on {W}x{H} ({out.get('logical')} points), centered {down} points down (its first row {top}, want {want}): its backdrop black to the last row and column; not black at {edges} (T352 review 5)")
        finally:
            finish(comp, log, probes)

    # 6: a popup placed on its window's right edge meets the content there,
    # neither a gap nor an overlap, wherever the window sits, at 1.25 and
    # 1.5: its first column is the one after the content's last.
    for scale in (1.25, 1.5):
        comp, ctl, cenv, log = comp_at(PX, ("--scale", str(scale)))
        probes = []
        try:
            pr, w = open_probe(ctl, cenv, probes, "toplevel 101 81 3355aa fractional")
            pr("decoration server")
            faults, seen = [], []
            for k in range(4):
                if k and w:
                    for c in (29, 125):
                        q(ctl, {"cmd": "test_key", "code": c, "state": "press"})
                    q(ctl, {"cmd": "test_drag", "x": w["x"] + 50, "y": w["y"] + 40, "to_x": w["x"] + 57, "to_y": w["y"] + 45})
                    for c in (125, 29):
                        q(ctl, {"cmd": "test_key", "code": c, "state": "release"})
                w = next((x for x in windows(ctl) if w and x["id"] == w["id"]), None)
                if not w:
                    faults.append("no window")
                    break
                q(ctl, {"cmd": "test_motion", "x": (PX[0] - 4) / scale, "y": (PX[1] - 4) / scale})
                _, rows = after(ctl, lambda: pr("popup-at 101 20 20 20 ff0000"))
                cy = int((w["y"] + 30) * scale)
                cx = int((w["x"] + 50) * scale)
                x1 = cx
                while rows and x1 + 1 < PX[0] and pixel(rows, x1 + 1, cy)[2] == 0x33:
                    x1 += 1
                # The popup's first column: red over what is under it (an
                # edge pixman blends with the outside is still red first).
                first = next((x for x in range(x1 - 3, x1 + 5) if rows and (lambda p: p[0] >= 0x60 and p[1] < 0x30 and p[2] < 0x30)(pixel(rows, x, cy))), None)
                seen.append(((w["x"], w["y"]), x1, first))
                if first != x1 + 1:
                    faults.append(f"{(w['x'], w['y'])}: content ends at {x1}, popup starts at {first}")
                after(ctl, lambda: pr("popup-destroy"))
            check(not faults and len(seen) == 4,
                  f"{name}: at {scale}, a popup on its window's right edge meets the content, wherever the window sits: {faults[:3]} {seen} (T352 review 6)")
        finally:
            finish(comp, log, probes)


def scale_after(renderer, target, work):
    """T361: windows after a change of scale. A window moved or shrunk only
    to fit a smaller usable area goes back to its earlier place and size
    when the area allows again (each side on its own when only part of it
    fits); one the person moved or resized meanwhile, or whose client took
    a size of its own, stays as it is; a maximized or fullscreen window's
    saved place is its home; a reserving piece that comes and goes while a
    home is held leaves it. Each check names its case; written before the
    change and seen to fail at the head it was written on."""
    rt = os.path.join(work, renderer + "-scale-after")
    os.mkdir(rt, 0o700)
    tp = os.path.abspath(os.path.join(target, "examples", "test-painter"))
    probe_bin = os.path.join(target, "examples", "probe-client")
    env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1"}
    name = renderer
    seq = [0]
    PX = (1280, 800)

    def q(ctl, req, timeout=10):
        try:
            return ask(ctl, req, timeout)
        except Exception as e:
            return {"ok": False, "error": f"({e})"}

    def comp_at(args, shell=False):
        seq[0] += 1
        extra = ("--no-shell-folders", "--size", f"{PX[0]}x{PX[1]}", "--shell", f"{tp} --set s --styled --line") + tuple(args)
        listener = None
        if shell:
            sock = os.path.join(rt, f"probe{seq[0]}.sock")
            listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
            listener.bind(sock)
            listener.listen(4)
            extra += ("--shell", f"{probe_bin} --connect {sock}")
        comp, ctl, cenv, log = start(renderer, target, rt, f"{renderer}-a{seq[0]}", env, extra)
        sh = None
        if shell:
            try:
                sh = ShellProbe(listener)
            except OSError:
                sh = lambda line, timeout=10: "(no shell probe)"
                sh.close = lambda: None
            finally:
                listener.close()
        return comp, ctl, cenv, log, sh

    def windows(ctl):
        return q(ctl, {"cmd": "windows"}).get("windows", [])

    def byid(ctl, i):
        return next((w for w in windows(ctl) if w["id"] == i), None)

    def open_probe(ctl, cenv, probes, line):
        pr = Probe(target, cenv)
        probes.append(pr)
        before = {w["id"] for w in windows(ctl)}
        pr(line)
        new = [w for w in windows(ctl) if w["id"] not in before]
        return pr, (new[0] if new else None)

    def finish(comp, log, probes, sh=None):
        for pr in probes:
            pr.close()
        if sh:
            sh.close()
        stop(comp, log)

    def mod_drag(ctl, x, y, dx, dy):
        q(ctl, {"cmd": "test_key", "code": 29, "state": "press"})
        q(ctl, {"cmd": "test_key", "code": 125, "state": "press"})
        q(ctl, {"cmd": "test_drag", "x": x, "y": y, "to_x": x + dx, "to_y": y + dy})
        q(ctl, {"cmd": "test_key", "code": 125, "state": "release"})
        q(ctl, {"cmd": "test_key", "code": 29, "state": "release"})

    def rect(w):
        return (w["x"], w["y"], w["width"], w["height"]) if w else None

    def usable(ctl):
        a = q(ctl, {"cmd": "scale"})
        o = (a.get("outputs") or [{}])[0] if a.get("ok") else {}
        u = o.get("usable") or [0, 0, 0, 0]
        return tuple(u)

    def inside(r, area):
        if not r:
            return False
        x, y, w, h = r
        ax, ay, aw, ah = area
        return x >= ax and y >= ay and x + w <= ax + aw and y + h <= ay + ah

    def scale_to(ctl, prs, s):
        """A change of scale, then each probe draws what it was asked."""
        q(ctl, {"cmd": "set_scale", "scale": s})
        for pr in prs:
            pr("frame 500")

    def moved_to(ctl, w, x, y):
        if w:
            mod_drag(ctl, w["x"] + 10, w["y"] + 10, x - w["x"], y - w["y"])
        return byid(ctl, w["id"]) if w else None

    # 1. A window nobody moved, larger than the room at 1.5, of a client
    # that keeps within its bounds (as the framework's apps) and of one
    # that does not: fitted at 1.5, back at its place and size at 1.
    for flags in ("within", ""):
        kind = "a client that keeps within its bounds" if flags else "a client that ignores its bounds"
        comp, ctl, cenv, log, _ = comp_at(("--scale", "1"))
        probes = []
        try:
            pr, w = open_probe(ctl, cenv, probes, f"toplevel 980 640 3355aa {flags}".strip())
            r0 = rect(w)
            scale_to(ctl, [pr], 1.5)
            r1, area1 = rect(byid(ctl, w["id"]) if w else None), usable(ctl)
            scale_to(ctl, [pr], 1)
            r2 = rect(byid(ctl, w["id"]) if w else None)
            check(inside(r1, area1), f"{name}: a 980x640 window of {kind}, placed at 1 at {r0}, is fitted to the room at 1.5 ({area1}): {r1} (T361 back, untouched {flags or 'plain'}, fitted)")
            check(r0 and r2 == r0, f"{name}: the same window back at 1 is where and as large as it was: {r2}, was {r0} (T361 back, untouched {flags or 'plain'}, back)")
        finally:
            finish(comp, log, probes)

    # 2. A window the person moved, then fitted at 1.5: back at 1 at the
    # place they gave it and its size.
    comp, ctl, cenv, log, _ = comp_at(("--scale", "1"))
    probes = []
    try:
        pr, w = open_probe(ctl, cenv, probes, "toplevel 900 500 3355aa within")
        r0 = rect(moved_to(ctl, w, 300, 250))
        scale_to(ctl, [pr], 1.5)
        r1, area1 = rect(byid(ctl, w["id"]) if w else None), usable(ctl)
        scale_to(ctl, [pr], 1)
        r2 = rect(byid(ctl, w["id"]) if w else None)
        check(r0 and r0[:2] == (300, 250) and inside(r1, area1) and r2 == r0,
              f"{name}: a 900x500 window moved to (300, 250): {r0}; at 1.5 {r1} in {area1}; back at 1 {r2} (T361 back, moved)")
    finally:
        finish(comp, log, probes)

    # 3. Moved, or resized, by the person while fitted; or resized by its
    # client: it stays as it is then, at 1.
    for how in ("moved", "resized", "client"):
        comp, ctl, cenv, log, _ = comp_at(("--scale", "1"))
        probes = []
        try:
            pr, w = open_probe(ctl, cenv, probes, "toplevel 900 500 3355aa within")
            r0 = rect(moved_to(ctl, w, 300, 250))
            scale_to(ctl, [pr], 1.5)
            w1 = byid(ctl, w["id"]) if w else None
            if w1 and how == "moved":
                mod_drag(ctl, w1["x"] + 20, w1["y"] + 20, 4, 7)
            elif w1 and how == "resized":
                cx, cy = w1["x"] + 100, w1["y"] + 100
                q(ctl, {"cmd": "test_button", "x": cx, "y": cy, "state": "press"})
                pr("serial")
                pr("resize 10")
                q(ctl, {"cmd": "test_motion", "x": cx - 60, "y": cy - 40})
                pr("frame 500")
                q(ctl, {"cmd": "test_button", "x": cx - 60, "y": cy - 40, "state": "release"})
                pr("frame 500")
            elif w1:
                pr("buffer 700 400")
            r1 = rect(byid(ctl, w["id"]) if w else None)
            scale_to(ctl, [pr], 1)
            r2 = rect(byid(ctl, w["id"]) if w else None)
            changed = r1 and w1 and r1 != rect(w1)
            check(changed and r2 and r2[2:] == r1[2:] and r2[:2] != r0[:2] if r0 else False,
                  f"{name}: a window moved to {r0}, fitted at 1.5 to {rect(w1)}, then {how} there ({r1}), keeps that size and is not put back at 1: {r2} (T361 back, {how} meanwhile)")
        finally:
            finish(comp, log, probes)

    # 4. Only part of it fits: each side on its own. 900x700 at (200, 50):
    # at 1.25 (1024x640 points) its width fits and is kept, its height is
    # fitted; at 1.5 both are; back at 1.25 as it was there; at 1, home.
    comp, ctl, cenv, log, _ = comp_at(("--scale", "1"))
    probes = []
    try:
        pr, w = open_probe(ctl, cenv, probes, "toplevel 900 700 3355aa")
        r0 = rect(moved_to(ctl, w, 200, 50))
        seen = []
        for s in (1.25, 1.5, 1.25, 1):
            scale_to(ctl, [pr], s)
            seen.append((s, rect(byid(ctl, w["id"]) if w else None), usable(ctl)))
        (_, a, aa), (_, b, ba), (_, c, _), (_, d, _) = seen
        check(a and a[2] == 900 and inside(a, aa), f"{name}: 900x700 at {r0}, at 1.25 keeps its width and fits its height: {a} in {aa} (T361 part, 1.25)")
        check(inside(b, ba), f"{name}: the same at 1.5 fits: {b} in {ba} (T361 part, 1.5)")
        check(c == a, f"{name}: the same back at 1.25 is as it was there: {c}, was {a} (T361 part, 1.25 again)")
        check(r0 and d == r0, f"{name}: the same back at 1 is home: {d}, was {r0} (T361 part, home)")
    finally:
        finish(comp, log, probes)

    # 5. Maximized or fullscreen at the change: its saved place is its home.
    # Taken out at 1.5, it is fitted; at 1 it goes home. Kept in its mode
    # through 1.5 and back, it is taken out at home.
    for mode, on, off in (("maximized", "maximize", "unmaximize"), ("fullscreen", "fullscreen on", "fullscreen off")):
        for when in ("at 1.5", "at 1"):
            comp, ctl, cenv, log, _ = comp_at(("--scale", "1"))
            probes = []
            try:
                pr, w = open_probe(ctl, cenv, probes, "toplevel 980 640 3355aa")
                r0 = rect(moved_to(ctl, w, 150, 80))
                # A press in it: the modifier drag's quiet time refuses
                # fullscreen to a window not pressed in since (mode.rs).
                if r0:
                    q(ctl, {"cmd": "test_click", "x": r0[0] + 100, "y": r0[1] + 100})
                pr(on)
                pr("frame 500")
                scale_to(ctl, [pr], 1.5)
                mid = None
                if when == "at 1.5":
                    pr(off)
                    pr("frame 500")
                    mid = rect(byid(ctl, w["id"]) if w else None)
                    area = usable(ctl)
                    check(inside(mid, area), f"{name}: {mode} at 1 from {r0}, out at 1.5: fitted, {mid} in {area} (T361 {mode} out {when}, fitted)")
                scale_to(ctl, [pr], 1)
                if when == "at 1":
                    pr(off)
                    pr("frame 500")
                r2 = rect(byid(ctl, w["id"]) if w else None)
                check(r0 and r2 == r0, f"{name}: a window moved to {r0}, {mode} through a change to 1.5 and back, out {when}: {r2} (T361 {mode} out {when}, home)")
            finally:
                finish(comp, log, probes)

    # 6. A reserving piece that comes and goes while a home is held leaves
    # it; one that stays: the window gets its size back, in the room left.
    for stays in (False, True):
        comp, ctl, cenv, log, sh = comp_at(("--scale", "1"), shell=True)
        probes = []
        try:
            pr, w = open_probe(ctl, cenv, probes, "toplevel 980 640 3355aa within")
            r0 = rect(w)
            scale_to(ctl, [pr], 1.5)
            sh("layer bar top 0 30 cc0000 anchor=tlr exclusive=30")
            wait_for(lambda: usable(ctl)[1] == 30, 5)
            if not stays:
                sh("layer-destroy bar")
                wait_for(lambda: usable(ctl)[1] == 0, 5)
            scale_to(ctl, [pr], 1)
            r2, area = rect(byid(ctl, w["id"]) if w else None), usable(ctl)
            if stays:
                check(r2 and r2[2:] == r0[2:] and inside(r2, area),
                      f"{name}: a window fitted at 1.5, a reserving piece added meanwhile and kept, back at 1: its size again, in the room left: {r2}, was {r0}, room {area} (T361 piece stays)")
            else:
                check(r0 and r2 == r0, f"{name}: a window fitted at 1.5, a reserving piece added and gone meanwhile, back at 1: {r2}, was {r0} (T361 piece comes and goes)")
        finally:
            finish(comp, log, probes, sh)

    # 7. T956: after a change every window lies whole in the usable part of
    # the screen, or as much of it as its smallest size allows with its title
    # bar in reach, and stays so once its client chooses its size again: a
    # configure that asks for no size (the keyboard went to another window)
    # makes one of our apps keep within its bounds, its smallest size first.
    # A bar of 28 points at the top; at 2 the room is 640x372, a window's own
    # bar included. Seen first as an app's window of 600x400 that ended at 584x400,
    # 64 points of it below the screen.
    BAR = 28
    MIN, WIDE = "min=420x400", "min=700x200"

    def whole(r, area):
        """Its bar and its content inside the area."""
        return bool(r) and inside((r[0], r[1] - BAR, r[2], r[3] + BAR), area)

    def with_bar(scale="1"):
        comp, ctl, cenv, log, sh = comp_at(("--scale", scale), shell=True)
        sh(f"layer bar top 0 {BAR} cc0000 anchor=tlr exclusive={BAR}")
        wait_for(lambda: usable(ctl)[1] == BAR, 5)
        return comp, ctl, cenv, log, sh

    def chosen_again(ctl, cenv, probes, pr, w):
        """The window's size and place once its client has chosen again, and
        the configure that made it."""
        open_probe(ctl, cenv, probes, "toplevel 100 60 33aa55")
        pr("frame 500")
        said = pr("states")
        return rect(byid(ctl, w["id"]) if w else None), said

    # The window, how it was placed, and what is right at 2 (None: any place
    # where it is whole, at its own size).
    for what, size, flags, at, want in (
            ("too tall for its smallest height", (640, 400), f" {MIN}", None, (0, 2 * BAR, 640, 400)),
            ("too tall for its smallest height, moved by the person", (640, 400), f" {MIN}", (500, 300), (0, 2 * BAR, 640, 400)),
            ("too wide for its smallest width", (800, 300), f" {WIDE}", None, (0, 2 * BAR + 8, 700, 300)),
            ("as wide as the room, moved by the person", (640, 300), "", (500, 300), None),
            ("a little narrower than the screen", (636, 300), "", None, None),
            ("hung over the screen's corner by the person", (500, 300), "", (1000, 600), None)):
        comp, ctl, cenv, log, sh = with_bar()
        probes = []
        try:
            pr, w = open_probe(ctl, cenv, probes, f"toplevel {size[0]} {size[1]} 3355aa server within{flags}")
            pr("frame 500")
            if at:
                moved_to(ctl, w, *at)
            r0 = rect(byid(ctl, w["id"]) if w else None)
            scale_to(ctl, [pr], 2)
            r1, area = rect(byid(ctl, w["id"]) if w else None), usable(ctl)
            r2, said = chosen_again(ctl, cenv, probes, pr, w)
            scale_to(ctl, [pr], 1)
            r3 = rect(byid(ctl, w["id"]) if w else None)

            def right(r):
                return r == want if want else whole(r, area) and r[2:] == size
            check(r0 and r0[2:] == size and (not at or r0[:2] == at) and right(r1),
                  f"{name}: a window {what}, {r0} at 1, is at 2 {r1}, {want or 'whole, at its size'} is right, in {area} (T956 fitted)")
            check(right(r2) and said.endswith("size 0 0"),
                  f"{name}: the same window once its client has chosen its size again ({said}): {r2}, {want or 'whole, at its size'} is right, in {area} (T956 chosen again)")
            check(r0 and r3 == r0, f"{name}: the same window back at 1: {r3}, was {r0} (T956 back)")
        finally:
            finish(comp, log, probes, sh)

    # Taken out of a mode at 2, and opened at 2: the same. One that opened
    # maximized has no size of its own to go back to: two thirds of the room,
    # its smallest height, centered. One opened at 2 keeps within the room it
    # is told from its first frame, as our apps do: 8 points in on each side.
    tall, wide = ("tall for its smallest height", f"640 400 3355aa server within {MIN}"), ("wide for its smallest width", f"800 300 3355aa server within {WIDE}")
    for (too, line), how, flags, want in (
            (tall, "maximized at the change, taken out after it", "", (0, 2 * BAR, 640, 400)),
            (wide, "maximized at the change, taken out after it", "", (0, 66, 700, 300)),
            (tall, "always maximized until after it", " maximized", (107, 2 * BAR, 426, 400)),
            (wide, "always maximized until after it", " maximized", (0, 90, 700, 248)),
            (tall, "opened after it", " bounds", (8, 2 * BAR, 624, 400))):
        opened = how.startswith("opened")
        comp, ctl, cenv, log, sh = with_bar("2" if opened else "1")
        probes = []
        try:
            pr, w = open_probe(ctl, cenv, probes, f"toplevel {line}{flags}")
            pr("frame 500")
            r0 = rect(byid(ctl, w["id"]) if w else None)
            if not opened:
                if not flags:
                    pr("maximize")
                    pr("frame 500")
                scale_to(ctl, [pr], 2)
                pr("unmaximize")
                pr("frame 500")
            r1, area = rect(byid(ctl, w["id"]) if w else None), usable(ctl)
            r2, said = chosen_again(ctl, cenv, probes, pr, w)
            check(r1 == want and r2 == want,
                  f"{name}: a window too {too}, {how}: {r1}, and {r2} once its client has chosen its size again ({said}); {want} is right, in {area} (T956 {how.split()[0]})")
            if not opened and not flags:
                scale_to(ctl, [pr], 1)
                r3 = rect(byid(ctl, w["id"]) if w else None)
                check(r0 and r3 == r0, f"{name}: the same window back at 1: {r3}, was {r0} (T956 maximized, back)")
        finally:
            finish(comp, log, probes, sh)


def scale_cost(renderer, target, work):
    """T292 stage 2: what the shrink way costs, measured and not judged
    (MEASURE lines): the time to draw a whole frame with two windows, one
    framed, at 2560x1600 and 3840x2160, scale 1.5 (nudged to 1.6 on the
    first), each way; and the composed picture's size."""
    rt = os.path.join(work, renderer + "-cost")
    os.mkdir(rt, 0o700)
    tp = os.path.abspath(os.path.join(target, "examples", "test-painter"))
    env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1"}
    n = 0
    for size in ((2560, 1600), (3840, 2160)):
        for way in ("exact", "shrink"):
            n += 1
            comp, ctl, cenv, log = start(renderer, target, rt, f"{renderer}-c{n}", env,
                                         ("--no-shell-folders", "--size", f"{size[0]}x{size[1]}", "--shell", f"{tp} --set s --styled", "--scale-way", way))
            probes = []
            try:
                got = ask(ctl, {"cmd": "set_scale", "scale": 1.5, "nudge": True})
                o = got.get("output") or {}
                for line in ("toplevel 900 600 3355aa", "toplevel 600 400 aa5533 whole"):
                    pr = Probe(target, cenv)
                    probes.append(pr)
                    pr(line)
                    if "whole" not in line:
                        pr("decoration server")
                        pr("frame 500")
                time.sleep(1.0)
                ask(ctl, {"cmd": "bench", "frames": 5}, timeout=120)
                ms = sorted(ask(ctl, {"cmd": "bench", "frames": 30}, timeout=300).get("ms") or [0])
                logical = o.get("logical") or [0, 0]
                drawn = o.get("drawn_at") or 0
                inner = (round(logical[0] * drawn), round(logical[1] * drawn))
                mb = inner[0] * inner[1] * 4 / 1e6 if way == "shrink" and drawn != o.get("scale") else 0
                print(f"MEASURE {renderer}: {size[0]}x{size[1]} at {o.get('scale', 0):.4f} the {way} way: a whole frame p50 {ms[len(ms) // 2]:.1f} ms, "
                      f"p95 {ms[int(len(ms) * 0.95) - 1]:.1f} ms; composed picture {inner[0]}x{inner[1]} ({mb:.0f} MB more)" if way == "shrink" else
                      f"MEASURE {renderer}: {size[0]}x{size[1]} at {o.get('scale', 0):.4f} the {way} way: a whole frame p50 {ms[len(ms) // 2]:.1f} ms, p95 {ms[int(len(ms) * 0.95) - 1]:.1f} ms", flush=True)
            except Exception as e:
                print(f"MEASURE {renderer}: {size[0]}x{size[1]} the {way} way: not measured ({e})", flush=True)
            finally:
                for pr in probes:
                    pr.close()
                stop(comp, log)


def scale_review(renderer, target, work):
    """T292, the outside reading's findings (numbered as the coordinator's
    rulings): each check names its number. Written before the fixes and
    seen to fail at the head they were found on."""
    rt = os.path.join(work, renderer + "-scale-review")
    os.mkdir(rt, 0o700)
    tp = os.path.abspath(os.path.join(target, "examples", "test-painter"))
    probe_bin = os.path.join(target, "examples", "probe-client")
    env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1"}
    name = renderer
    seq = [0]

    def q(ctl, req, timeout=10):
        try:
            return ask(ctl, req, timeout)
        except Exception as e:
            return {"ok": False, "error": f"({e})"}

    def comp_at(size, args, shell=False, painter=False):
        seq[0] += 1
        extra = ("--no-shell-folders", "--size", f"{size[0]}x{size[1]}") + (("--shell", f"{tp} --set s --styled --line") if painter else ()) + tuple(args)
        listener = None
        if shell:
            sock = os.path.join(rt, f"probe{seq[0]}.sock")
            listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
            listener.bind(sock)
            listener.listen(4)
            extra += ("--shell", f"{probe_bin} --connect {sock}")
        comp, ctl, cenv, log = start(renderer, target, rt, f"{renderer}-r{seq[0]}", env, extra)
        sh = None
        if shell:
            try:
                sh = ShellProbe(listener)
            except OSError:
                sh = lambda line, timeout=10: "(no shell probe)"
                sh.close = lambda: None
            finally:
                listener.close()
        return comp, ctl, cenv, log, sh

    def out(ctl):
        a = q(ctl, {"cmd": "scale"})
        return (a.get("outputs") or [{}])[0] if a.get("ok") else {}

    def pic(ctl):
        a = q(ctl, {"cmd": "picture"})
        return png_rgba(a["png"])[2] if a.get("ok") else None

    def wins(ctl):
        return sorted(q(ctl, {"cmd": "windows"}).get("windows", []), key=lambda w: w["id"])

    def byid(ctl, i):
        return next((w for w in wins(ctl) if w["id"] == i), None)

    def open_probe(ctl, cenv, probes, line):
        pr = Probe(target, cenv)
        probes.append(pr)
        before = {w["id"] for w in wins(ctl)}
        pr(line)
        new = [w for w in wins(ctl) if w["id"] not in before]
        return pr, (new[0] if new else None)

    def finish(comp, log, probes):
        for pr in probes:
            pr.close()
        stop(comp, log)

    def mod_drag(ctl, x, y, dx, dy):
        q(ctl, {"cmd": "test_key", "code": 29, "state": "press"})
        q(ctl, {"cmd": "test_key", "code": 125, "state": "press"})
        q(ctl, {"cmd": "test_drag", "x": x, "y": y, "to_x": x + dx, "to_y": y + dy})
        q(ctl, {"cmd": "test_key", "code": 125, "state": "release"})
        q(ctl, {"cmd": "test_key", "code": 29, "state": "release"})

    def drawn(ctl):
        return frames(ctl) if q(ctl, {"cmd": "frames"}).get("ok") else -1

    # 1 and 2. Frame callbacks and presentation feedback at the output's
    # rate, and a commit with nothing new draws nothing, in each way.
    for way in ("exact", "shrink"):
        comp, ctl, cenv, log, _ = comp_at((1200, 900), ("--scale", "1.5", "--scale-way", way))
        probes = []
        try:
            q(ctl, {"cmd": "test_motion", "x": 790, "y": 590})
            pr, w = open_probe(ctl, cenv, probes, "toplevel 120 80 3355aa whole")
            got = pr("paced 30 4000", 10)
            parts = got.split()
            d, p, ms = (int(parts[1]), int(parts[3]), int(parts[5])) if len(parts) == 6 else (0, 0, 0)
            check(d == 30 and p >= 28 and ms < 3000,
                  f"{name}: at 1.5 the {way} way, a client paced by frame callbacks gets them at the output's rate, each frame's feedback presented: {got} (review 1, {way})")
            time.sleep(0.5)
            before = drawn(ctl)
            pr("still 20")
            time.sleep(0.6)
            after = drawn(ctl)
            check(before >= 0 and after == before,
                  f"{name}: at 1.5 the {way} way, 20 commits with nothing new draw no frame: {before} to {after} (review 2, {way})")
        finally:
            finish(comp, log, probes)

    # 3. A cursor surface not shown at the change, and a drag's icon, are
    # told the new scale.
    comp, ctl, cenv, log, _ = comp_at((1200, 900), ("--scale", "1",))
    probes = []
    try:
        pr, w = open_probe(ctl, cenv, probes, "toplevel 200 150 3355aa whole")
        cx, cy = w["x"] + 100, w["y"] + 75
        q(ctl, {"cmd": "test_motion", "x": cx, "y": cy})
        pr("cursor 00ff00")
        q(ctl, {"cmd": "test_motion", "x": 5, "y": 5})
        q(ctl, {"cmd": "set_scale", "scale": 2})
        w = byid(ctl, w["id"]) or w
        q(ctl, {"cmd": "test_motion", "x": w["x"] + 50, "y": w["y"] + 40})
        got = pr("cursor-told")
        check(got == "buffer 2", f"{name}: a cursor surface not shown at a change of scale is told the new scale when it is shown again: {got} (review 3, cursor)")
        q(ctl, {"cmd": "test_button", "x": w["x"] + 50, "y": w["y"] + 40, "state": "press"})
        pr("serial")
        pr("drag-icon")
        before = pr("icon-told")
        q(ctl, {"cmd": "set_scale", "scale": 1})
        got = pr("icon-told")
        q(ctl, {"cmd": "test_button", "x": 5, "y": 5, "state": "release"})
        check(got == "buffer 1", f"{name}: a drag's icon is told the scale at a change during the drag: {before}, then {got} (review 3, drag icon)")
    finally:
        finish(comp, log, probes)

    # 4. On a change, the scale before any configure; a maximized window
    # configured once.
    comp, ctl, cenv, log, _ = comp_at((1200, 900), ("--scale", "1",))
    probes = []
    try:
        q(ctl, {"cmd": "test_motion", "x": 5, "y": 5})
        pr, w = open_probe(ctl, cenv, probes, "toplevel 200 150 3355aa fractional")
        mx, _ = open_probe(ctl, cenv, probes, "toplevel 200 100 777777 maximized")
        pr("scale-order")
        mx("scale-order")
        n0 = mx("configures")
        q(ctl, {"cmd": "set_scale", "scale": 2})
        got = pr("scale-order").split()
        first = (got.index("scale") if "scale" in got else 99, got.index("configure") if "configure" in got else 99)
        n1 = mx("configures")
        check(first[0] < first[1], f"{name}: at a change of scale a window is told its scale before its configure: {' '.join(got)} (review 4, order)")
        c0, c1 = int(n0.split()[1]), int(n1.split()[1])
        check(c1 - c0 == 1, f"{name}: at a change of scale a maximized window is configured once: {n0}, then {n1} (review 4, one configure)")
    finally:
        finish(comp, log, probes)

    # 5. A move in flight at a change: ended before anything is moved; a
    # motion after the change moves nothing.
    comp, ctl, cenv, log, _ = comp_at((1200, 900), ("--scale", "1",))
    probes = []
    try:
        pr, w = open_probe(ctl, cenv, probes, "toplevel 200 150 3355aa whole")
        x, y = w["x"] + 100, w["y"] + 75
        q(ctl, {"cmd": "test_button", "x": x, "y": y, "state": "press"})
        pr("serial")
        pr("move")
        q(ctl, {"cmd": "test_motion", "x": x + 40, "y": y + 30})
        q(ctl, {"cmd": "set_scale", "scale": 2})
        at = byid(ctl, w["id"])
        q(ctl, {"cmd": "test_motion", "x": 100, "y": 100})
        later = byid(ctl, w["id"])
        q(ctl, {"cmd": "test_button", "x": 100, "y": 100, "state": "release"})
        check(at and later and (at["x"], at["y"]) == (later["x"], later["y"]),
              f"{name}: a move held through a change of scale ends at the change: the window at {at and (at['x'], at['y'])}, after a motion {later and (later['x'], later['y'])} (review 5)")
    finally:
        finish(comp, log, probes)

    # 6. Placement: the cascade on the output at any scale, fresh or
    # changed; a moved window stays moved through changes; the bar counted
    # as it is now.
    def inside(ws, lw, lh):
        return [(w["x"], w["y"]) for w in ws if not (w["x"] >= 0 and w["y"] >= 0 and w["x"] + w["width"] <= lw and w["y"] + w["height"] <= lh)]

    for start_at, then in ((8, None), (1, 8)):
        comp, ctl, cenv, log, _ = comp_at((1280, 800), ("--scale", str(start_at)))
        probes = []
        try:
            for i in range(6):
                open_probe(ctl, cenv, probes, "toplevel 100 80 3355aa")
            if then:
                q(ctl, {"cmd": "set_scale", "scale": then})
            ws = wins(ctl)
            bad = inside(ws, 160, 100)
            check(len(ws) == 6 and not bad, f"{name}: six windows of 100x80 on 1280x800 at 8 ({'fresh' if not then else 'changed from 1'}) are all on the output: outside {bad} (review 6, cascade {'fresh' if not then else 'changed'})")
        finally:
            finish(comp, log, probes)

    comp, ctl, cenv, log, _ = comp_at((1920, 1080), ("--scale", "2",))
    probes = []
    try:
        pr, w = open_probe(ctl, cenv, probes, "toplevel 480 270 3355aa")
        placed = (w["x"], w["y"]) if w else None
        if w:
            mod_drag(ctl, w["x"] + 10, w["y"] + 10, 80 - w["x"], 45 - w["y"])
        moved = byid(ctl, w["id"]) if w else None
        q(ctl, {"cmd": "set_scale", "scale": 1})
        mid = byid(ctl, w["id"]) if w else None
        q(ctl, {"cmd": "set_scale", "scale": 2})
        back = byid(ctl, w["id"]) if w else None
        check(moved and back and (moved["x"], moved["y"]) == (80, 45) and (back["x"], back["y"]) == (80, 45),
              f"{name}: a window placed at {placed} and moved to (80, 45) is where it was moved after 2 -> 1 -> 2: {mid and (mid['x'], mid['y'])}, then {back and (back['x'], back['y'])} (review 6, moved)")
    finally:
        finish(comp, log, probes)

    # The bar: a window decorated after it was placed, at a scale where it
    # fills the height.
    comp, ctl, cenv, log, _ = comp_at((1200, 900), ("--scale", "1",), painter=True)
    probes = []
    try:
        pr, w = open_probe(ctl, cenv, probes, "toplevel 300 296 3355aa")
        pr("decoration server")
        pr("frame 500")
        q(ctl, {"cmd": "set_scale", "scale": 3})
        now = byid(ctl, w["id"]) if w else None
        fresh = None
        c2, ctl2, cenv2, log2, _ = comp_at((1200, 900), ("--scale", "3",), painter=True)
        probes2 = []
        try:
            p2, w2 = open_probe(ctl2, cenv2, probes2, "toplevel 300 296 3355aa")
            p2("decoration server")
            p2("frame 500")
            fresh = byid(ctl2, w2["id"]) if w2 else None
        finally:
            finish(c2, log2, probes2)
        check(now and fresh and now["y"] > 0 and (now["x"], now["y"]) == (fresh["x"], fresh["y"]),
              f"{name}: a window decorated after its placement, changed to 3 where it fills the height, keeps its bar on the output, where a fresh start puts it: {now and (now['x'], now['y'])} against {fresh and (fresh['x'], fresh['y'])} (review 6, bar)")
    finally:
        finish(comp, log, probes)

    # 7. A window that overhung the edge keeps its place, kept in reach.
    comp, ctl, cenv, log, _ = comp_at((1280, 800), ("--scale", "2",))
    probes = []
    try:
        pr, w = open_probe(ctl, cenv, probes, "toplevel 639 300 3355aa")
        if w:
            mod_drag(ctl, w["x"] + 10, w["y"] + 10, 100 - w["x"], 50 - w["y"])
        moved = byid(ctl, w["id"]) if w else None
        q(ctl, {"cmd": "set_scale", "scale": 1})
        now = byid(ctl, w["id"]) if w else None
        check(moved and now and (moved["x"], moved["y"]) == (100, 50) and 0 <= now["x"] <= 1280 - 639 + 100,
              f"{name}: a 639-point window moved to {moved and (moved['x'], moved['y'])} on a 640-point output, changed from 2 to 1, is at {now and (now['x'], now['y'])}, not flung away (review 7)")
    finally:
        finish(comp, log, probes)

    # 9. The renderer's own limit: the shrink way refused over it, and, if
    # its picture cannot be made when drawing, the exact way for real.
    comp, ctl, cenv, log, _ = comp_at((1200, 900), ("--scale", "1",))
    probes = []
    try:
        lim = q(ctl, {"cmd": "test_max_texture", "size": 1000})
        got = q(ctl, {"cmd": "set_scale", "scale": 1.5, "way": "shrink"})
        o = out(ctl)
        check(lim.get("ok") and not got.get("ok") and o.get("way") == "exact" and o.get("scale") == 1,
              f"{name}: with a renderer limit of 1000 pixels, the shrink way at 1.5 (1600x1200) is refused: {got} (review 9, refused)")
        q(ctl, {"cmd": "test_max_texture", "size": 16384})
        q(ctl, {"cmd": "set_scale", "scale": 1.5, "way": "shrink"})
        pr, w = open_probe(ctl, cenv, probes, "toplevel 100 60 33aa55 fractional")
        told0 = pr("scale-told")
        q(ctl, {"cmd": "test_max_texture", "size": 1000})
        q(ctl, {"cmd": "test_motion", "x": 300, "y": 300})
        time.sleep(0.5)
        o = out(ctl)
        told = pr("scale-told")
        f0 = drawn(ctl)
        time.sleep(0.5)
        check(o.get("way") == "exact" and o.get("drawn_at") == 1.5 and bool(o.get("way_note")) and told.endswith("fractional 180"),
              f"{name}: the shrink way's picture over the renderer's limit at drawing: the way becomes exact for real ({o.get('way')}, drawn at {o.get('drawn_at')}, {o.get('way_note')}), the client told it: {told0}, then {told} (review 9, at drawing)")
    finally:
        finish(comp, log, probes)

    # 10. Started in the shrink way over the bound: what is in effect is
    # stored, and the same scale can be asked again.
    comp, ctl, cenv, log, _ = comp_at((7680, 4320), ("--scale", str(121 / 120), "--scale-way", "shrink"))
    try:
        o = out(ctl)
        got = q(ctl, {"cmd": "set_scale", "scale": 121 / 120})
        check(o.get("way") == "exact" and bool(o.get("way_note")) and got.get("ok"),
              f"{name}: started in the shrink way at 121/120 on 7680x4320 (a picture over the bound): the way in effect is {o.get('way')} ({o.get('way_note')}), and set_scale of the same scale answers {got.get('ok')} (review 10)")
    finally:
        stop(comp, log)

    # 11. Popups are dismissed at a change of scale.
    comp, ctl, cenv, log, _ = comp_at((1200, 900), ("--scale", "1",))
    probes = []
    try:
        pr, w = open_probe(ctl, cenv, probes, "toplevel 300 200 3355aa")
        pr("popup 80 60 aa0000")
        q(ctl, {"cmd": "set_scale", "scale": 2})
        got = pr("popup-done")
        check(got.startswith("done 1"), f"{name}: a popup is dismissed at a change of scale: {got} (review 11)")
    finally:
        finish(comp, log, probes)

    # 16. The pointer keeps its device pixel at the far edges.
    comp, ctl, cenv, log, _ = comp_at((1280, 800), ("--scale", "1",))
    try:
        q(ctl, {"cmd": "test_motion", "x": 1279, "y": 799})
        q(ctl, {"cmd": "set_scale", "scale": 8})
        p = out(ctl).get("pointer")
        check(p and abs(p[0] - 159.875) < 1e-6 and abs(p[1] - 99.875) < 1e-6,
              f"{name}: the pointer at device pixel (1279, 799) at 1 is at (159.875, 99.875) at 8: {p} (review 16)")
    finally:
        stop(comp, log)

    # 18. A framed window's popup, at 1.375, placed by the window's rule
    # since T352 (6 of its outside reading): its surface origin's pixel
    # plus its distance from it rounded half up, so that it meets the
    # window's parts where it does in points (before: its place in points
    # rounded once, which could leave it a pixel off its window's edge).
    comp, ctl, cenv, log, _ = comp_at((1200, 900), ("--scale", "1.375",), painter=True)
    probes = []
    try:
        pr, w = open_probe(ctl, cenv, probes, "toplevel 300 200 3355aa")
        pr("decoration server")
        pr("frame 500")
        w = byid(ctl, w["id"]) if w else None
        if w:
            mod_drag(ctl, w["x"] + 150, w["y"] + 100, 100 - w["x"], 200 - w["y"])
        w = byid(ctl, w["id"]) if w else None
        pr("popup 80 60 aa0000")
        q(ctl, {"cmd": "test_motion", "x": 860, "y": 640})
        time.sleep(0.5)
        rows = pic(ctl)
        # The probe's popup is centred on (10, 10) of the window: its 80x60
        # from (-30, -20).
        want = round_half_up(w["x"] * 1.375) + math.floor(-30 * 1.375 + 0.5) if w else 0
        row = round_half_up((w["y"] + 10) * 1.375) if w else 0
        # Red over what is under it (pixman's filter leaves the popup's
        # first column a blend: tinted, not pure).
        red = lambda c: c[0] - max(c[1], c[2]) > 40
        cols = [x for x in range(want - 4, want + 5) if rows and red(pixel(rows, x, row))]
        near = [pixel(rows, x, row) for x in (want - 1, want, want + 1)] if rows else None
        check(w and (w["x"], w["y"]) == (100, 200) and cols and cols[0] == want,
              f"{name}: at 1.375 a framed window's popup at {w and (w['x'] - 30)} points starts at pixel {want}: its first red column {cols[:1]}, around it {near} (review 18)")
    finally:
        finish(comp, log, probes)

    # The second reader's pass on the shrink path (numbered as the
    # coordinator's rulings of that pass, "p2").
    GREEN, BLACK = (0x00, 0xff, 0x40), (0, 0, 0)

    # p2-2 and p2-3. The check's timing with the picture over the
    # renderer's limit: the way becomes exact for real (not tried once a
    # frame); then set_scale of the same scale, no way asked, keeps the way
    # in effect and why.
    comp, ctl, cenv, log, _ = comp_at((1200, 900), ("--scale", "1.5", "--scale-way", "shrink"))
    probes = []
    try:
        pr, w = open_probe(ctl, cenv, probes, "toplevel 100 60 33aa55 fractional")
        time.sleep(0.5)
        q(ctl, {"cmd": "test_max_texture", "size": 1000})
        b = q(ctl, {"cmd": "bench", "frames": 3}, 60)
        o = out(ctl)
        told = pr("scale-told")
        check(not b.get("ok") and o.get("way") == "exact" and bool(o.get("way_note")) and told.endswith("fractional 180"),
              f"{name}: the check's timing over the renderer's limit: the shrink way exact for real ({b}; {o.get('way')}, {o.get('way_note')}), the client told it: {told} (p2-2, bench)")
        again = q(ctl, {"cmd": "set_scale", "scale": 1.5})
        o2 = out(ctl)
        check(again.get("ok") and o2.get("way") == "exact" and o2.get("way_note") == o.get("way_note") and bool(o2.get("way_note")),
              f"{name}: set_scale of the same scale, no way asked, keeps the way in effect and why: {o2.get('way')}, {o2.get('way_note')} (p2-3, same scale)")
    finally:
        finish(comp, log, probes)

    # p2-a. After the shrink way fails when drawing, the frame's pieces are
    # asked again at the exact scale: the bar's 1 pt line is 2 pixels of
    # its colour at 1.5, sharp (in the shrink way it would be 1.5, blended).
    comp, ctl, cenv, log, _ = comp_at((1200, 900), ("--scale", "1.5", "--scale-way", "shrink"), painter=True)
    probes = []
    try:
        pc, c = open_probe(ctl, cenv, probes, "toplevel 201 101 3355aa whole")
        pc("decoration server")
        pc("frame 500")
        q(ctl, {"cmd": "test_max_texture", "size": 1000})
        q(ctl, {"cmd": "test_motion", "x": 790, "y": 590})
        time.sleep(0.3)
        pc("frame 500")
        c = byid(ctl, c["id"]) if c else None
        n, broken, way = 0, ["no window"], out(ctl).get("way")
        if c:
            x0, y = round_half_up(c["x"] * 1.5), round_half_up(c["y"] * 1.5)
            rows = wait_for(lambda: (r := pic(ctl)) and pixel(r, x0 + 3, y - 1) == GREEN and r, 5) or pic(ctl)
            while rows and n < 10 and pixel(rows, x0 + 3, y - 1 - n) == GREEN:
                n += 1
            broken = [x for x in range(x0 + 2, x0 + 40) if pixel(rows, x, y - 1) != GREEN] if rows else ["no picture"]
        check(way == "exact" and n == 2 and not broken,
              f"{name}: after the shrink way fails when drawing, the frame is asked again at 1.5: the bar's 1 pt line {n} pixels of its colour, broken at {broken[:5]} ({way}) (p2-a)")
    finally:
        finish(comp, log, probes)

    # p2-4. A cursor surface whose subsurfaces are far apart, or whose
    # hotspot is at the end of an i32: refused before any sum (no panic in
    # the checked build, whose sums are checked), the default arrow shown.
    for what, line in (("subsurfaces 3,000,000,000 points apart", "cursor-tree 00ffff 0 0 -1500000000 0 1500000000 0"),
                       ("a hotspot at (i32::MIN, i32::MIN)", "cursor-tree 00ffff -2147483648 -2147483648 8 8")):
        comp, ctl, cenv, log, _ = comp_at((800, 600), ("--scale", "1",))
        probes = []
        try:
            pr, w = open_probe(ctl, cenv, probes, "toplevel 300 200 3355aa")
            if w:
                px, py = w["x"] + 150, w["y"] + 100
                q(ctl, {"cmd": "test_click", "x": px, "y": py})
                pr("pointer")
                pr(line)
                q(ctl, {"cmd": "test_motion", "x": px + 1, "y": py + 1})
                q(ctl, {"cmd": "test_motion", "x": px, "y": py})
                time.sleep(0.3)
                rows = pic(ctl)
                tip = pixel(rows, px, py) if rows else None
            else:
                tip = None
            up = comp.poll() is None and q(ctl, {"cmd": "info"}).get("ok")
            check(up and tip == BLACK,
                  f"{name}: a cursor with {what}: the compositor up ({up}) and the default arrow's tip drawn at the pointer: {tip} (p2-4)")
        finally:
            finish(comp, log, probes)

    # The outside review of 6a0b0542 (numbered as the coordinator's
    # rulings of that round, "p3").

    # p3-A2. A cursor of more surfaces than the bound (32): refused like an
    # oversized one, the default arrow shown; its tree is not walked past
    # the bound.
    comp, ctl, cenv, log, _ = comp_at((800, 600), ("--scale", "1",))
    probes = []
    try:
        pr, w = open_probe(ctl, cenv, probes, "toplevel 300 200 3355aa")
        tip = None
        if w:
            px, py = w["x"] + 150, w["y"] + 100
            q(ctl, {"cmd": "test_click", "x": px, "y": py})
            pr("pointer")
            pr("cursor-tree 00ffff 0 0" + " 0 0" * 100)
            q(ctl, {"cmd": "test_motion", "x": px + 1, "y": py + 1})
            q(ctl, {"cmd": "test_motion", "x": px, "y": py})
            time.sleep(0.3)
            rows = pic(ctl)
            tip = pixel(rows, px, py) if rows else None
        up = comp.poll() is None and q(ctl, {"cmd": "info"}).get("ok")
        check(up and tip == BLACK,
              f"{name}: a cursor of a hundred and one surfaces: the compositor up ({up}) and the default arrow's tip drawn at the pointer: {tip} (p3-A2)")
    finally:
        finish(comp, log, probes)

    # p3-A4. A scale that makes the output larger than 8192 points a side
    # (the renderer's limit, if lower) is refused with the reason, at the
    # start (the scale is then 1) and through set_scale; 0.5 on the same
    # screen (7680x4320 points) is taken.
    comp, ctl, cenv, log, _ = comp_at((3840, 2160), ("--scale", "0.25"))
    probes = []
    try:
        o0 = out(ctl)
        r = q(ctl, {"cmd": "set_scale", "scale": 0.25})
        o1 = out(ctl)
        r2 = q(ctl, {"cmd": "set_scale", "scale": 0.5})
        o2 = out(ctl)
        check(o0.get("scale") == 1 and not r.get("ok") and "8192" in str(r.get("error")) and o1.get("scale") == 1
              and r2.get("ok") and o2.get("scale") == 0.5 and o2.get("logical") == [7680, 4320],
              f"{name}: 0.25 on a 3840x2160 screen (15360x8640 points): at the start {o0.get('scale')}; set_scale {r}, then {o1.get('scale')}; "
              f"0.5: {r2}, {o2.get('scale')} {o2.get('logical')} (p3-A4)")
    finally:
        finish(comp, log, probes)

    # p3-B1. The shrink way's picture: admitted and drawn by one
    # calculation (2688x1512 at 1.4 with the renderer's limit at 3840: the
    # picture is 3840x2160 exactly, so it is taken and stays), shown on
    # exactly the screen's pixels, a window's edge where 1.4 puts it.
    comp, ctl, cenv, log, _ = comp_at((2688, 1512), ("--scale", "1",))
    probes = []
    try:
        pr, w = open_probe(ctl, cenv, probes, "toplevel 300 200 3355aa")
        q(ctl, {"cmd": "test_max_texture", "size": 3840})
        r = q(ctl, {"cmd": "set_scale", "scale": 1.4, "way": "shrink"})
        time.sleep(0.3)
        a = q(ctl, {"cmd": "picture"})
        size, rows = (png_rgba(a["png"])[:2], png_rgba(a["png"])[2]) if a.get("ok") else (None, None)
        o = out(ctl)
        w = w and byid(ctl, w["id"])
        edge = None
        if rows and w:
            row = int((w["y"] + 100) * 1.4)
            want = round(w["x"] * 1.4)
            cols = [x for x in range(want - 3, want + 4) if pixel(rows, x, row) == (0x33, 0x55, 0xaa)]
            edge = (want, cols[:1])
        check(r.get("ok") and o.get("way") == "shrink" and not o.get("way_note") and tuple(size or ()) == (2688, 1512)
              and edge and edge[1] and edge[1][0] - edge[0] in (0, 1),
              f"{name}: 2688x1512 at 1.4 the shrink way, limit 3840: set_scale {r}; after a frame {o.get('way')} ({o.get('way_note')}); "
              f"picture {size}; the window's left edge at pixel {edge and edge[0]}, its first full column {edge and edge[1]} (p3-B1)")
    finally:
        finish(comp, log, probes)

    # p3-B2. A change of scale while a popup grab is open: the pointer's
    # and the keyboard's grabs end at once (the client keeps its popup:
    # nothing is left to its answer to popup_done), the keyboard back on
    # the popup's window.
    comp, ctl, cenv, log, _ = comp_at((1200, 900), ("--scale", "1",))
    probes = []
    try:
        pr, w = open_probe(ctl, cenv, probes, "toplevel 300 200 3355aa")
        q(ctl, {"cmd": "test_click", "x": w["x"] + 150, "y": w["y"] + 100})
        r = pr("popup 100 60 22aa22 grab last")
        g0 = q(ctl, {"cmd": "info"}).get("grabs")
        kf0 = pr("kfocus")
        q(ctl, {"cmd": "set_scale", "scale": 2})
        g1 = q(ctl, {"cmd": "info"}).get("grabs")
        kf1 = pr("kfocus")
        check(r == "ok done 0" and g0 == {"pointer": True, "keyboard": True} and g1 == {"pointer": False, "keyboard": False} and kf1 == "kfocus main",
              f"{name}: a change of scale under a popup grab ({r}; grabs {g0}, {kf0}): the grabs after it {g1}, {kf1} (p3-B2)")
    finally:
        finish(comp, log, probes)

    # p3-B3. A change of way tells an open popup its scale (at 1.5 the
    # exact way says 1.5, the shrink way 2). Not a fault at our pin: it
    # passed before any change, as Smithay's `with_surfaces` of a window
    # and of a layer surface walks their popups; kept as a guard.
    comp, ctl, cenv, log, _ = comp_at((1200, 900), ("--scale", "1.5",))
    probes = []
    try:
        pr, w = open_probe(ctl, cenv, probes, "toplevel 300 200 3355aa fractional")
        pr("popup 100 60 22aa22 fractional")
        t0 = pr("popup-told")
        q(ctl, {"cmd": "set_scale", "scale": 1.5, "way": "shrink"})
        t1 = pr("popup-told")
        check(t0 == "fractional 180" and t1 == "fractional 240",
              f"{name}: an open popup told its scale at a change of way: {t0}, then {t1} (p3-B3)")
    finally:
        finish(comp, log, probes)

    # p3-B4. A maximized window is not marked as resized by its client at a
    # change of scale: back to its placed size, it is still untouched.
    comp, ctl, cenv, log, _ = comp_at((1200, 900), ("--scale", "1",))
    probes = []
    try:
        pa, wa = open_probe(ctl, cenv, probes, "toplevel 300 200 3355aa")
        pb, wb = open_probe(ctl, cenv, probes, "toplevel 300 200 aa5533")
        u0 = byid(ctl, wb["id"]).get("untouched")
        pb("maximize")
        pb("frame 300")
        m = byid(ctl, wb["id"])
        q(ctl, {"cmd": "set_scale", "scale": 2})
        pb("frame 300")
        pb("unmaximize")
        pb("frame 300")
        b = byid(ctl, wb["id"])
        check(u0 is True and m.get("maximized") and b and not b.get("maximized") and (b["width"], b["height"]) == (300, 200) and b.get("untouched") is True,
              f"{name}: a window maximized ({m.get('width')}x{m.get('height')}) across a change of scale, then back to {b and (b['width'], b['height'])}: untouched {u0}, then {b and b.get('untouched')} (p3-B4)")
    finally:
        finish(comp, log, probes)

    # p3-B5. A change of decoration while the first fitted size is pending
    # keeps that size as the one placed: when the client takes it, the
    # window is still untouched.
    comp, ctl, cenv, log, _ = comp_at((1200, 900), ("--scale", "1",))
    probes = []
    try:
        pr, w = open_probe(ctl, cenv, probes, "toplevel 300 1000 3355aa nobuffer")
        pr("noack on")
        pr("buffer 300 1000")
        time.sleep(0.2)
        st = pr("states")
        pr("decoration server")
        pr("noack off")
        pr("ack-last")
        pr("frame 300")
        b = byid(ctl, w["id"])
        check(b and b["height"] < 1000 and b.get("untouched") is True,
              f"{name}: a window asked for a fitted size ({st}), its decoration changed before it took it, then {b and (b['width'], b['height'])}: untouched {b and b.get('untouched')} (p3-B5)")
    finally:
        finish(comp, log, probes)

    # a. A scale that does not divide the screen (1920 at 361/120 is 638.2
    # points): the output is 639 points (Smithay's space rounds up), and the
    # shrink way's picture reaches the right and bottom edges (a fullscreen
    # window, which fills the output's size in points). A background layer
    # is laid out by Smithay's layer map on the size rounded (638): said
    # here, in both ways, not judged.
    for way in ("shrink", "exact"):
        comp, ctl, cenv, log, sh = comp_at((1920, 1080), ("--scale", str(361 / 120), "--scale-way", way), shell=True)
        probes = [sh] if sh else []
        try:
            sh("layer bg background 0 0 202020 anchor=tblr")
            q(ctl, {"cmd": "test_motion", "x": 5, "y": 5})
            time.sleep(0.5)
            rows = pic(ctl)
            o = out(ctl)
            layer = [pixel(rows, 1919, 500), pixel(rows, 900, 1079)] if rows else None
            print(f"    NOTE {name}: at 361/120 the {way} way, a background layer at the right and bottom edges: {layer}, its size {sh('layer-size')}", flush=True)
            if way == "shrink":
                pr, w = open_probe(ctl, cenv, probes, "toplevel 200 100 3355aa fullscreen")
                q(ctl, {"cmd": "test_motion", "x": 5, "y": 5})
                time.sleep(0.5)
                rows = pic(ctl)
                edge = [pixel(rows, 1919, y) for y in (0, 500, 1079)] + [pixel(rows, x, 1079) for x in (0, 900)] if rows else None
                check(edge and all(c[2] > 0x80 and not close(c, BG, 8) for c in edge) and o.get("logical") == [639, 360],
                      f"{name}: at 361/120 the shrink way (drawn at {o.get('drawn_at')}, {o.get('logical')} points), a fullscreen window reaches the right and bottom edges: {edge} (review a)")
        finally:
            finish(comp, log, probes)

def round_half_up(v):
    return int(v + 0.5)


def lesser(renderer, target, work):
    """T303: the lesser findings left from the outside readings of the
    window's mode (T263) and of the stuck state (D202). Each check names its
    finding: Astra N (the second correctness reading of T263), or the
    task's own list (state outliving its toplevel, the pointer's focus, a
    release with no press, unmaximize by a client's move)."""
    rt = os.path.join(work, renderer + "-lesser")
    os.mkdir(rt, 0o700)
    tp = os.path.abspath(os.path.join(target, "examples", "test-painter"))
    env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1"}
    extra = ("--no-shell-folders", "--shell", f"{tp} --set s --styled")
    comp, ctl, cenv, log = start(renderer, target, rt, renderer + "-lesser", env, extra)
    name = renderer
    BAR = 28
    probes = []

    def ctl_ask(req, timeout=10):
        return ask(ctl, req, timeout)

    def wins():
        try:
            return {w["id"]: w for w in ctl_ask({"cmd": "windows"})["windows"]}
        except Exception:
            return {}

    def byid(i):
        return wins().get(i) or {}

    def new(w=300, h=200, rgb="3355aa", flags=""):
        pr = Probe(target, cenv)
        probes.append(pr)
        before = set(wins())
        pr(f"toplevel {w} {h} {rgb} {flags}".strip())
        return pr, next(i for i in wins() if i not in before)

    def presses(pr):
        return int(pr("pointer").split()[3])

    def enters(pr):
        return int(pr("pointer").split()[1])

    def configures(pr):
        return int(pr("configures").split()[1])

    def close_all():
        while probes:
            probes.pop().close()
        wait_for(lambda: not wins(), 3)
        # The quiet time after a check's take-out does not reach the next.
        ctl_ask({"cmd": "test_quiet_over"})

    def held_press(pr, x, y):
        """A press delivered to the probe, still held, its serial read."""
        b0 = presses(pr)
        ctl_ask({"cmd": "test_button", "x": x, "y": y, "state": "press"})
        return wait_for(lambda: presses(pr) > b0, 2)

    try:
        # Astra 10: maximize, then a server frame, both before the first
        # commit: the configure leaves the bar room on the output.
        pr, i = new(flags="maximized")
        pr("frame 300")
        w0 = byid(i)
        y0, h0 = w0.get("y"), w0.get("height")
        close_all()
        pr, i = new(flags="maximized server")
        pr("frame 300")
        w = byid(i)
        check((w.get("y"), w.get("height")) == (y0 + BAR, h0 - BAR),
              f"{name}: maximized and then a server frame asked before the first commit: content at y {w.get('y')} height {w.get('height')}, "
              f"{(y0 + BAR, h0 - BAR)} wanted (Astra 10)")
        # Astra 11: back to its own frame, not acknowledged yet: placed by
        # what is committed (the bar still drawn); moved at the commit.
        pr("noack on")
        pr("decoration client")
        y1 = byid(i).get("y")
        pr("noack off")
        pr("ack-last")
        pr("frame 300")
        y2 = byid(i).get("y")
        check(y1 == y0 + BAR and y2 == y0,
              f"{name}: a maximized window's frame change is placed at its commit: y {y1} before (bar still drawn), {y2} after; {y0 + BAR} and {y0} wanted (Astra 11)")
        close_all()

        # Astra 12: one decoration request, one configure.
        pr, i = new(flags="maximized")
        pr("frame 300")
        r = pr("decoration server")
        check(r.startswith("configures 1 "), f"{name}: a server frame asked by a maximized window: {r}, one configure wanted (Astra 12)")
        close_all()

        # Astra 13 and state outliving its toplevel: a configure held back
        # (64 outstanding) is not sent to the window's next mapping, after
        # an unmap or after its toplevel is destroyed while shown.
        def remap_configures(how, owed):
            pr, i = new()
            if owed:
                pr("noack on")
                pr("toggle-maximize 70")
                pr("noack off")
            c0 = configures(pr)
            if how == "unmap":
                pr("unmap")
                pr("remap")
            else:
                pr("retoplevel mapped")
            time.sleep(0.3)
            n = configures(pr) - c0
            close_all()
            return n
        for how in ("unmap", "retoplevel"):
            plain, after = remap_configures(how, False), remap_configures(how, True)
            check(after == plain, f"{name}: a configure held back before {how}: {after} configures after it, {plain} without (Astra 13, the task's state list)")

        # Astra 14: a press on a fullscreen window's backdrop goes to no
        # client, and its release neither.
        pr, i = new()
        pr("noack on")
        pr("fullscreen on")
        pr("buffer 100 100")
        time.sleep(0.2)
        b0 = presses(pr)
        ctl_ask({"cmd": "test_button", "x": 50, "y": 50, "state": "press"})
        ctl_ask({"cmd": "test_motion", "x": SIZE[0] // 2, "y": SIZE[1] // 2})
        ctl_ask({"cmd": "test_button", "x": SIZE[0] // 2, "y": SIZE[1] // 2, "state": "release", "still": True})
        b1 = presses(pr)
        check(b1 == b0, f"{name}: a backdrop press released on the content: {b1 - b0} button events to the client, none wanted (Astra 14)")
        # A kept press whose release was lost: the next press, delivered,
        # gets its own release delivered.
        ctl_ask({"cmd": "test_button", "x": 50, "y": 50, "state": "press"})
        ctl_ask({"cmd": "test_motion", "x": SIZE[0] // 2, "y": SIZE[1] // 2})
        ctl_ask({"cmd": "test_button", "x": SIZE[0] // 2, "y": SIZE[1] // 2, "state": "press", "still": True})
        ctl_ask({"cmd": "test_button", "x": SIZE[0] // 2, "y": SIZE[1] // 2, "state": "release", "still": True})
        b2 = presses(pr)
        check(b2 - b1 == 2, f"{name}: a delivered press after a kept one whose release was lost: {b2 - b1} button events, its press and its release wanted (Astra 14)")
        pr("noack off")
        close_all()
        # The same for the way out's press with no window under it.
        pr, i = new()
        w = byid(i)
        ctl_ask({"cmd": "test_key", "code": 29, "state": "press"})
        ctl_ask({"cmd": "test_key", "code": 125, "state": "press"})
        b0 = presses(pr)
        ctl_ask({"cmd": "test_button", "x": 5, "y": SIZE[1] - 5, "state": "press"})
        ctl_ask({"cmd": "test_key", "code": 125, "state": "release"})
        ctl_ask({"cmd": "test_key", "code": 29, "state": "release"})
        ctl_ask({"cmd": "test_motion", "x": w["x"] + 150, "y": w["y"] + 100})
        ctl_ask({"cmd": "test_button", "x": w["x"] + 150, "y": w["y"] + 100, "state": "release", "still": True})
        b1 = presses(pr)
        check(b1 == b0, f"{name}: the way out's press on no window, released on one: {b1 - b0} button events to the client, none wanted (the task's list)")
        close_all()

        # Astra 16: a window at the top that gains a server frame while
        # fullscreen comes back with its bar on the output.
        pr, i = new()
        w = byid(i)
        seen = held_press(pr, w["x"] + 150, w["y"] + 100)
        pr("move")
        ctl_ask({"cmd": "test_motion", "x": w["x"] + 150, "y": 90})
        ctl_ask({"cmd": "test_button", "x": w["x"] + 150, "y": 90, "state": "release", "still": True})
        top = byid(i).get("y")
        pr("fullscreen on")
        pr("frame 300")
        was_full = (byid(i).get("mode") or {}).get("mode") == "fullscreen"
        pr("decoration server")
        pr("fullscreen off")
        pr("frame 300")
        w = byid(i)
        check(seen and top == 0 and was_full and w.get("y", 0) >= BAR,
              f"{name}: a window moved to the top ({top}), given a server frame while fullscreen, back at y {w.get('y')}: its bar on the output (Astra 16)")
        close_all()

        # Astra 18: a fullscreen window asked for a server frame reports none.
        pr, i = new(flags="server")
        pr("frame 300")
        r = pr("fullscreen on")
        pr("frame 300")
        w = byid(i)
        f = w.get("frame", "absent")
        check(f is None, f"{name}: a server-framed window made fullscreen reports no frame: {f}, {r}, {w.get('mode')}, {pr('states')} (Astra 18)")
        close_all()

        # Astra 19: a covered window's callback, once sent, asks for no
        # further wake-up.
        pa, ia = new(200, 150)
        pb, ib = new(760, 560, "777777")
        r = pa("frame 2500")
        time.sleep(0.1)
        f1 = ctl_ask({"cmd": "frames"})["frames"].get("overdue_wakes", 0)
        time.sleep(1.6)
        f2 = ctl_ask({"cmd": "frames"})["frames"].get("overdue_wakes", 0)
        check(r.startswith("done") and f2 == f1, f"{name}: a covered window's callback answered ({r}): {f2 - f1} wake-ups after it, none wanted (Astra 19)")
        close_all()

        # The pointer's focus: after a popup under it is destroyed, the
        # window under it has it.
        pr, i = new()
        w = byid(i)
        # The popup is centered on the window's point (10, 10): (30, 20)
        # of the window is on it.
        pr("popup 100 60 22aa22")
        ctl_ask({"cmd": "test_motion", "x": w["x"] + 30, "y": w["y"] + 20})
        on_popup = pr("pointer")
        e0 = enters(pr)
        pr("popup-destroy")
        time.sleep(0.3)
        e1 = enters(pr)
        at = [int(v) for v in pr("pointer").split()[5:7]]
        check(on_popup.endswith("at 70 40") and e1 == e0 + 1 and at == [30, 20],
              f"{name}: a popup under the pointer ({on_popup}) destroyed: the window gets the pointer ({e1 - e0} enters, at {at}) (the task's list)")
        close_all()
        # At the end of a move the client asked for.
        pr, i = new()
        w = byid(i)
        held_press(pr, w["x"] + 150, w["y"] + 100)
        pr("move")
        ctl_ask({"cmd": "test_motion", "x": w["x"] + 190, "y": w["y"] + 130})
        e0 = enters(pr)
        ctl_ask({"cmd": "test_button", "x": w["x"] + 190, "y": w["y"] + 130, "state": "release", "still": True})
        time.sleep(0.3)
        e1 = enters(pr)
        moved = byid(i)
        check((moved["x"] - w["x"], moved["y"] - w["y"]) == (40, 30) and e1 == e0 + 1,
              f"{name}: at the end of a client's move the window under the pointer gets it ({e1 - e0} enters) (the task's list)")
        close_all()

        # Unmaximize by a client's own move (its title bar dragged): taken
        # out at the first motion and moved, as by our bar.
        pr, i = new()
        pr("maximize")
        pr("frame 300")
        w = byid(i)
        held_press(pr, w["x"] + 400, w["y"] + 20)
        r = pr("move")
        ctl_ask({"cmd": "test_motion", "x": w["x"] + 460, "y": w["y"] + 80})
        ctl_ask({"cmd": "test_button", "x": w["x"] + 460, "y": w["y"] + 80, "state": "release", "still": True})
        pr("frame 300")
        m = (byid(i).get("mode") or {}).get("mode")
        st = pr("states")
        check(m == "normal" and st.startswith("states max 0"), f"{name}: a maximized window moved by its app's own bar: {m}, {st} (the task's list: unmaximize by drag)")
        close_all()
    finally:
        for pr in probes:
            pr.close()
        stop(comp, log)


def display_props(renderer, target, work):
    """T537: the control socket's `display_properties`. Headless there is
    no display device: an empty list of connectors and why, and nothing
    else changes (the output, a window's picture). What a real device adds
    (connectors, their properties, an EDID) is read on a machine."""
    rt = os.path.join(work, renderer + "-display-props")
    os.mkdir(rt, 0o700)
    comp, ctl, cenv, log = start(renderer, target, rt, renderer + "-dp")
    pr = Probe(target, cenv)
    try:
        pr("toplevel 300 200 3355aa")
        before = ask(ctl, {"cmd": "info"})["output"]
        r = ask(ctl, {"cmd": "display_properties"})
        check(r.get("ok") is True and r.get("connectors") == [] and isinstance(r.get("why"), str) and "headless" in r["why"],
              f"{renderer}: display_properties answers headless with no connector and why: {r}")
        check(set(r) == {"ok", "connectors", "why"}, f"{renderer}: display_properties's answer has its fields and no more: {sorted(r)}")
        after = ask(ctl, {"cmd": "info"})["output"]
        check(before == after, f"{renderer}: asking changes nothing of the output: {before} then {after}")
    finally:
        pr.close()
        stop(comp, log)


def control_file(renderer, target, work):
    """T303: the control socket's file. A stale one (its compositor died
    and left it) is taken over at start; the compositor's own goes at a
    clean stop and when it dies of a fatal signal."""
    rt = os.path.join(work, renderer + "-control-file")
    os.mkdir(rt, 0o700)
    name = renderer
    tag = renderer + "-cf"
    path = os.path.join(rt, tag + ".control")

    def ready():
        try:
            return ask(path, {"cmd": "info"}).get("ok")
        except Exception:
            return None

    stale = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    stale.bind(path)
    stale.close()
    comp, _, _, log = start(renderer, target, rt, tag)
    ok = wait_for(ready, 10)
    check(ok, f"{name}: a stale control socket left at the path is taken over at start (the task's list)")
    comp.send_signal(signal.SIGTERM)
    try:
        rc = comp.wait(10)
    except subprocess.TimeoutExpired:
        comp.kill()
        rc = "killed"
    log.close()
    check(rc == 0 and not os.path.exists(path), f"{name}: a clean stop removes its control socket: exit {rc}, left {os.path.exists(path)}")
    for sig in (signal.SIGSEGV, signal.SIGABRT, signal.SIGBUS):
        comp, _, _, log = start(renderer, target, rt, tag)
        wait_for(ready, 10)
        comp.send_signal(sig)
        try:
            rc = comp.wait(10)
        except subprocess.TimeoutExpired:
            comp.kill()
            rc = "killed"
        log.close()
        left = os.path.exists(path)
        check(rc == -sig and not left, f"{name}: a compositor that dies of {sig.name} removes its control socket: exit {rc}, left {left} (the task's list)")
        if left:
            os.unlink(path)


def first_click(renderer, target, work):
    """T275, C1 (D213): a press on an inactive window's own surface is
    sent to its app before the window is activated, so that the app can
    tell the activating press; the window is raised and activated at that
    button's release, at once if the app takes a popup grab or asks for a
    move with that press's serial, and never if it starts a drag with it."""
    rt = os.path.join(work, renderer + "-first-click")
    os.mkdir(rt, 0o700)
    env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1"}
    comp, ctl, cenv, log = start(renderer, target, rt, renderer + "-first-click", env)
    name = renderer
    probes = []

    def ctl_ask(req, timeout=10):
        return ask(ctl, req, timeout)

    def stack():
        """The mapped windows, bottom to top."""
        return [w for w in ctl_ask({"cmd": "windows"})["windows"] if w["mapped"]]

    def byid(i):
        return next((w for w in stack() if w["id"] == i), {})

    def top():
        s = stack()
        return s[-1]["id"] if s else None

    def presses(pr):
        return int(pr("pointer").split()[3])

    def two():
        """A, then B over it and active; a point of A that B does not cover."""
        ids = []
        for rgb in ("3355aa", "aa5533"):
            pr = Probe(target, cenv)
            probes.append(pr)
            before = {w["id"] for w in stack()}
            pr(f"toplevel 300 200 {rgb}")
            pr("frame 300")
            ids.append(next(w["id"] for w in stack() if w["id"] not in before))
        pa, pb = probes[-2], probes[-1]
        a, b = byid(ids[0]), byid(ids[1])
        # The cascade puts B below and right of A: A's top left is A's own.
        at = (a["x"] + 10, a["y"] + 10)
        check(b["focused"] and not a["focused"] and top() == ids[1] and not (b["x"] <= at[0] < b["x"] + b["width"] and b["y"] <= at[1] < b["y"] + b["height"]),
              f"{name}: two windows, the second active and on top, a point of the first uncovered (set-up)")
        pa("order")
        pb("order")
        return pa, ids[0], pb, ids[1], at

    def close_all():
        while probes:
            probes.pop().close()
        wait_for(lambda: not stack(), 3)

    def held(pr, at):
        """A press on `at`, delivered and read, still held."""
        b0 = presses(pr)
        ctl_ask({"cmd": "test_motion", "x": at[0], "y": at[1]})
        ctl_ask({"cmd": "test_button", "x": at[0], "y": at[1], "state": "press", "still": True})
        return wait_for(lambda: presses(pr) > b0, 2)

    def release(at):
        ctl_ask({"cmd": "test_button", "x": at[0], "y": at[1], "state": "release", "still": True})
        time.sleep(0.2)

    try:
        # The order: the press reaches the app while its window is still
        # inactive; the window comes forward at the release.
        pa, ia, pb, ib, at = two()
        seen = held(pa, at)
        during = (byid(ia).get("focused"), top())
        o1 = pa("order")
        release(at)
        o2 = pa("order")
        ob = pb("order")
        check(seen and o1 == "order press" and during == (False, ib),
              f"{name}: a press on an inactive window reaches its app first, the window not raised or activated while held: {o1}, focused and top {during} (C1)")
        check(o2 == "order release kenter active" and byid(ia).get("focused") and top() == ia and ob == "order kleave inactive",
              f"{name}: at the release it is raised and activated: {o2}; the other {ob} (C1)")
        # The next press on the now active window is an ordinary one.
        held(pa, at)
        release(at)
        o3 = pa("order")
        check(o3 == "order press release", f"{name}: a press on the active window: {o3}, nothing else (C1)")
        close_all()

        # A menu opened by the first click: a popup grab with the press's
        # serial activates the window at once.
        pa, ia, pb, ib, at = two()
        held(pa, at)
        r = pa("popup 100 60 22aa22 grab last")
        t = top()
        release(at)
        o = pa("order").split()
        active_first = "active" in o and "release" in o and o.index("active") < o.index("release")
        check(r == "ok done 0" and t == ia and active_first,
              f"{name}: a popup grab with the first press's serial is taken and raises and activates the window at once: {r}, top {t}, {' '.join(o)} (C1)")
        close_all()

        # A title bar the app draws: a move with the press's serial raises
        # and activates at once, and moves.
        pa, ia, pb, ib, at = two()
        a0 = byid(ia)
        held(pa, at)
        r = pa("move")
        f = (byid(ia).get("focused"), top())
        ctl_ask({"cmd": "test_motion", "x": at[0] + 40, "y": at[1] + 30})
        release((at[0] + 40, at[1] + 30))
        a1 = byid(ia)
        check(r == "ok" and f == (True, ia) and (a1["x"] - a0["x"], a1["y"] - a0["y"]) == (40, 30),
              f"{name}: a move with the first press's serial raises and activates at once, and moves: focused and top {f}, moved by {(a1['x'] - a0['x'], a1['y'] - a0['y'])} (C1)")
        close_all()

        # A drag out of an inactive window: it stays behind and inactive,
        # through the drop.
        pa, ia, pb, ib, at = two()
        held(pa, at)
        r = pa("drag")
        b = byid(ib)
        over = (b["x"] + b["width"] // 2, b["y"] + b["height"] // 2)
        ctl_ask({"cmd": "test_motion", "x": over[0], "y": over[1]})
        mid = (byid(ia).get("focused"), top())
        release(over)
        end = (byid(ia).get("focused"), top())
        check(r == "ok" and mid == (False, ib) and end == (False, ib) and byid(ib).get("focused"),
              f"{name}: a drag out of an inactive window leaves it behind and inactive: during {mid}, after the drop {end} (C1)")
        close_all()
    finally:
        for pr in probes:
            pr.close()
        stop(comp, log)


def cursor_color(name):
    """The test painter's stand-in color for a cursor (examples/test-painter.rs)."""
    h = 0x811c9dc5
    for b in name.encode():
        h = ((h ^ b) * 0x01000193) & 0xffffffff
    return (64 + (h & 0x7f), 64 + ((h >> 8) & 0x7f), 64 + ((h >> 16) & 0x7f))


def cursor_pictures(renderer, target, work):
    """T106 (D218): a client that sends a picture from our cursor theme
    (desktop/cursor-theme) gets our cursor of that kind, as if it had named
    it: at scale 1, 1.5 and 2, from a GTK 3 style commit (24 pixels at
    buffer scale 1), a Qt or SDL style one (48 at buffer scale 2) and an SDL
    style one through a viewport (the size for the scale, to 24 points); a
    busy cursor's frame turns our spinner; an older name's file is the same
    picture. Drawn as sent: one byte changed, a hot spot two points off, a
    custom cursor; a hidden pointer stays hidden; with the switch off, or no
    theme, every picture is drawn as sent and the start is not stopped.
    Against the test painter's stand-ins, as `cursors`."""
    rt = os.path.join(work, renderer + "-cursor-pictures")
    os.mkdir(rt, 0o700)
    tp = os.path.abspath(os.path.join(target, "examples", "test-painter"))
    theme = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", "cursor-theme", "rouge"))
    files = os.path.join(theme, "cursors")
    env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_LOG": "warn,rouge_compositor=info,rouge_compositor::cursor_recognize=debug"}
    WHITE = (255, 255, 255)
    BOX = {"default": (24, 24), "text": (24, 24), "pointer": (28, 28), "progress": (28, 40)}

    def near(a, b, tol=3):
        return all(abs(x - y) <= tol for x, y in zip(a[:3], b[:3]))

    def at_px(v, scale):
        return math.floor(v * scale + 0.5)

    def session(tag, scale, extra=(), more_env=None):
        args = ("--no-shell-folders", "--shell", f"{tp} --set s") + (("--scale", str(scale)) if scale != 1 else ()) + tuple(extra)
        return start(renderer, target, rt, tag, dict(env, **(more_env or {})), args)

    def run_in(ctl, cenv, scale, body):
        def pic():
            return png_rgba(ask(ctl, {"cmd": "picture"})["png"])[2]

        def move(x, y):
            ask(ctl, {"cmd": "test_motion", "x": x, "y": y})

        def shows(cursor, x, y, settle=True):
            if settle:
                time.sleep(0.25)
            rows = pic()
            px, py = at_px(x, scale), at_px(y, scale)
            bw = round(BOX.get(cursor, (24, 24))[0] * scale)
            hx = bw // 4
            c = cursor_color(cursor)
            got = [pixel(rows, px, py), pixel(rows, px + 1, py), pixel(rows, px - hx + bw - 1, py), pixel(rows, px - 1, py), pixel(rows, px - hx + bw, py)]
            ok = near(got[0], WHITE) and all(near(g, c) for g in got[1:3]) and not near(got[3], c) and not near(got[4], c)
            return ok, got

        def at_pointer(x, y):
            time.sleep(0.25)
            return pixel(pic(), at_px(x, scale), at_px(y, scale))

        pr = Probe(target, cenv)
        try:
            pr("toplevel 300 200 3355aa")
            w = window(ctl)
            mx, my = w["x"] + 150, w["y"] + 100
            move(mx, my)
            wait_for(lambda: pr("pointer").split()[1] != "0", 2)
            body(pr, pic, shows, at_pointer, mx, my)
        finally:
            pr.close()

    dark = lambda p: sum(p[:3]) < 150

    for scale in (1, 1.5, 2):
        at = f"{renderer} at {scale}x"
        styles = {1: [("b1", 24), ("vp", 24)], 1.5: [("b1", 24), ("b2", 48), ("vp", 36)], 2: [("b1", 24), ("b2", 48), ("vp", 48)]}[scale]
        comp, ctl, cenv, log = session(f"{renderer}-pictures{scale}", scale, ("--cursor-theme", theme))

        def body(pr, pic, shows, at_pointer, mx, my):
            for style, nominal in styles:
                for kind in ("text", "pointer", "progress"):
                    r = pr(f"cursor-xcursor {files}/{kind} {nominal} 0 {style}")
                    ok = r.startswith("ok") and wait_for(lambda: shows(kind, mx, my)[0], 3)
                    check(ok, f"{at}: {kind}'s {nominal}-pixel picture, {style}: our {kind} ({r}; {shows(kind, mx, my, False)[1]})")
            style, nominal = styles[-1]
            # An older name: the same file, through its link.
            r = pr(f"cursor-xcursor {files}/xterm {nominal} 0 {style}")
            ok = r.startswith("ok") and wait_for(lambda: shows("text", mx, my)[0], 3)
            check(ok, f"{at}: xterm (a link to text), {style}: our text ({r})")
            # A busy cursor's frame: our spinner, turning at the display's rate.
            r = pr(f"cursor-xcursor {files}/wait {nominal} 5 {style}")
            time.sleep(0.4)
            n0 = frames(ctl)
            time.sleep(0.5)
            n1 = frames(ctl)
            centre = at_pointer(mx, my)
            check(r.startswith("ok") and near(centre, (0x20, 0x20, 0x20)) and n1 - n0 >= 20,
                  f"{at}: wait's sixth frame, {style}: our spinner on the pointer, turning (the centre {centre}, {n1 - n0} frames in 0.5 s)")
            # One byte changed: drawn as sent (the I-beam's stem, dark, under the hot spot).
            r = pr(f"cursor-xcursor {files}/text {nominal} 0 {style} flip")
            time.sleep(0.3)
            ok, got = shows("text", mx, my)
            p = at_pointer(mx, my)
            check(r.startswith("ok") and not ok and not near(p, WHITE, 8), f"{at}: text with one byte changed, {style}: drawn as sent (at the pointer {p}, not our white hot spot; {got})")
            # The same pixels with the buffer turned (a transform other than
            # normal): drawn as sent (review finding 4).
            r = pr(f"cursor-xcursor {files}/text {nominal} 0 {style} turned")
            time.sleep(0.3)
            ok, got = shows("text", mx, my)
            p = at_pointer(mx, my)
            check(r.startswith("ok") and not ok, f"{at}: text with its buffer turned 180, {style}: drawn as sent, not our stand-in (at the pointer {p}; {got})")
            # The hot spot a point off: ours, at our hot spot; two points off: as sent.
            r = pr(f"cursor-xcursor {files}/text {nominal} 0 {style} 1 -1")
            ok = r.startswith("ok") and wait_for(lambda: shows("text", mx, my)[0], 3)
            check(ok, f"{at}: text with its hot spot a point off: ours, at our hot spot ({r}; {shows('text', mx, my, False)[1]})")
            r = pr(f"cursor-xcursor {files}/text {nominal} 0 {style} 2 0")
            time.sleep(0.3)
            ok, got = shows("text", mx, my)
            check(r.startswith("ok") and not ok, f"{at}: text with its hot spot two points off: drawn as sent ({r}; {got})")
            # Why it is drawn as sent is said when it changes, not every
            # frame (outside reading 7): ten frames drawn by moving the
            # pointer, at most one more line.
            def moved(n=10):
                for i in range(n):
                    ask(ctl, {"cmd": "test_motion", "x": mx + (i % 2), "y": my})
                    time.sleep(0.03)
                ask(ctl, {"cmd": "test_motion", "x": mx, "y": my})
                time.sleep(0.2)

            def lines(level, what):
                with open(os.path.join(rt, f"{renderer}-pictures{scale}.log"), errors="replace") as f:
                    return sum(1 for l in f if f" {level} " in l and what in l)

            n0 = lines("DEBUG", "with its hot spot at")
            moved()
            n1 = lines("DEBUG", "with its hot spot at")
            check(n0 >= 1 and n1 - n0 <= 1, f"{at}: the hot spot's miss said once, not each frame: {n0} line(s), then {n1 - n0} more over ten frames")
            # Frame callbacks and releases come the same whether recognized
            # or drawn as sent (outside reading 6).
            for label, extra in (("recognized", ""), ("drawn as sent", " flip")):
                r = pr(f"cursor-xcursor {files}/text {nominal} 0 {style}{extra}")
                d = pr("cursor-frames 500")
                n = int(d.split()[1]) if d.startswith("done") else -1
                check(n >= 10, f"{at}: text {label}, {style}: its frame callbacks come at the display's rate ({d} in 0.5 s)")
                r0, r1 = pr("cursor-again"), pr("cursor-again")
                a0 = int(r0.split()[1]) if r0.startswith("released") else -1
                a1 = int(r1.split()[1]) if r1.startswith("released") else -1
                check(a1 > a0 >= 0, f"{at}: text {label}, {style}: the buffer it replaces is released ({r0}, then {r1})")
            # The debug mark (T106): green on a picture recognized, magenta
            # on one drawn as sent; switched off, none. With it on, why a
            # picture is drawn as sent is said at info, once.
            green, magenta = (0, 204, 0), (255, 0, 255)
            for on in (True, False):
                a = ask(ctl, {"cmd": "cursor_debug", "on": on})
                pr(f"cursor-xcursor {files}/text {nominal} 0 {style}")
                p1 = at_pointer(mx + 6, my + 6)
                pr(f"cursor-xcursor {files}/text {nominal} 0 {style} flip")
                p2 = at_pointer(mx + 6, my + 6)
                if on:
                    check(a.get("cursor_debug") is True and near(p1, green, 8) and near(p2, magenta, 8),
                          f"{at}: the debug mark on, {style}: green on our text {p1}, magenta on one changed {p2}")
                    pr(f"cursor-xcursor {files}/text {nominal} 0 {style} 2 0")
                    moved()
                    n = lines("INFO", "with its hot spot at")
                    check(n == 1, f"{at}: the debug mark on: the hot spot's miss said at info once over ten frames: {n} line(s)")
                else:
                    check(not any(near(p, c, 40) for p in (p1, p2) for c in (green, magenta)), f"{at}: the debug mark off, {style}: no mark ({p1}, {p2})")
            # A custom cursor: as sent. A hidden pointer: nothing.
            pr("cursor 00ff00")
            p = at_pointer(mx + 2, my + 2)
            check(near(p, (0, 255, 0), 8), f"{at}: a custom cursor, as sent: {p}")
            # Its hot spot moved by a buffer offset (wl_surface.offset 6, 6:
            # the hot spot at -6, -6): drawn 6 points further on (T382).
            r = pr("cursor-offset 6 6")
            p1, p2 = at_pointer(mx + 2, my + 2), at_pointer(mx + 8, my + 8)
            check(r == "ok" and not near(p1, (0, 255, 0), 40) and near(p2, (0, 255, 0), 8),
                  f"{at}: a custom cursor moved by an offset of 6, 6: drawn where it asked ({r}; at 2, 2 {p1}, at 8, 8 {p2})")
            # A theme picture set with its hot spot two points off, then
            # moved back by an offset of 2: recognized at the new hot spot.
            pr(f"cursor-xcursor {files}/text {nominal} 0 {style} 2 0")
            r = pr("cursor-offset 2 0")
            ok = r == "ok" and wait_for(lambda: shows("text", mx, my)[0], 3)
            check(ok, f"{at}: text with its hot spot two points off, then an offset of 2, 0: ours ({r}; {shows('text', mx, my, False)[1]})")
            # Offsets at the integer's ends: the hot spot saturates, nothing
            # overflows, the compositor lives on.
            r = [pr("cursor-offset -2147483648 -2147483648"), pr("cursor-offset -2147483648 2147483647"), pr("cursor-offset 2147483647 -2147483648")]
            time.sleep(0.3)
            check(comp.poll() is None and ask(ctl, {"cmd": "info"}).get("ok") is True, f"{at}: offsets at the integer's ends: the compositor lives on ({r})")
            # A hot spot set at the integer's ends (set_cursor), on a theme
            # picture and on a custom cursor, with offsets on top: nothing
            # overflows, a frame is drawn, the compositor lives on.
            r = []
            for setup in (f"cursor-xcursor {files}/text {nominal} 0 {style}", "cursor 00ff00"):
                r.append(pr(setup))
                for hx, hy in ((2147483647, 2147483647), (-2147483648, -2147483648), (2147483647, -2147483648)):
                    r.append(pr(f"cursor-hot {hx} {hy}"))
                    ask(ctl, {"cmd": "test_motion", "x": mx + 1, "y": my})
                    r.append(pr("cursor-offset 1 -1"))
                    ask(ctl, {"cmd": "test_motion", "x": mx, "y": my})
                    time.sleep(0.05)
            p = at_pointer(mx, my)
            check(comp.poll() is None and ask(ctl, {"cmd": "info"}).get("ok") is True,
                  f"{at}: hot spots at the integer's ends, with offsets: the compositor lives on and draws ({sorted(set(r))}; {p})")
            pr("cursor-hide")
            p = at_pointer(mx, my)
            check(near(p, (0x33, 0x55, 0xaa), 8), f"{at}: a hidden pointer: the window under it, {p}")
            # Its pool cut before it is read: the read faults, the guard
            # takes it, and the compositor lives on (outside reading 1). The
            # probe is disconnected for it; this comes last.
            r = pr(f"cursor-xcursor {files}/text {nominal} 0 {style} cut")
            time.sleep(0.5)
            info = ask(ctl, {"cmd": "info"})
            faulted = lines("DEBUG", "a cursor picture not read")
            check(comp.poll() is None and info.get("ok") is True and faulted >= 1 and not r.startswith("dead"),
                  f"{at}: a cursor whose pool is cut before it is read: the read faulted ({faulted} line(s)) and the compositor lives on "
                  f"(alive {comp.poll() is None}); the probe said {r[:80]!r}")

        try:
            run_in(ctl, cenv, scale, body)
        finally:
            stop(comp, log)

    # The switch off, and no theme: every picture as sent; the start goes on.
    for label, extra, more_env, said in (
            ("off", ("--cursor-theme", theme), {"ROUGE_CURSOR_RECOGNITION": "off", "ROUGE_CURSOR_DEBUG": "on"}, "recognition is off"),
            ("missing", ("--cursor-theme", os.path.join(rt, "no-such-theme")), None, "recognizes nothing")):
        comp, ctl, cenv, log = session(f"{renderer}-pictures-{label}", 2, extra, more_env)

        def body(pr, pic, shows, at_pointer, mx, my):
            r = pr(f"cursor-xcursor {files}/text 48 0 b2")
            time.sleep(0.3)
            ok, got = shows("text", mx, my)
            p = at_pointer(mx, my)
            check(r.startswith("ok") and not ok and dark(p), f"{renderer}, {label}: text's picture drawn as sent ({p}; {got})")
            if label == "off":
                m = at_pointer(mx + 6, my + 6)
                check(near(m, (255, 0, 255), 8), f"{renderer}, off: the debug mark switched on at start ({'ROUGE_CURSOR_DEBUG'}): magenta {m}")

        try:
            run_in(ctl, cenv, 2, body)
        finally:
            stop(comp, log)
        with open(os.path.join(rt, f"{renderer}-pictures-{label}.log")) as f:
            text = f.read()
        check(text.count("cursor pictures:") == 1 and said in text, f"{renderer}, {label}: said once in the log ({said!r}): {text.count('cursor pictures:')} line(s)")


def cursors(renderer, target, work):
    """T312 (D83): the compositor draws our cursors, asked of the painter by
    name at the output's scale and placed by their hot spot: the arrow over
    nothing, a standard shape a client names (and the near names that share
    one of ours, and a name with none, which shows the arrow), the edge of a
    resize grab and the arrow of a move, the spinner cursors turning; and
    with no painter, still a pointer (the built-in arrow). Against the test
    painter's stand-ins: a box in the name's color, its hot spot a quarter of
    the way in, marked by one white pixel. At scale 1, 2 and 1.5 (T106)."""
    rt = os.path.join(work, renderer + "-cursors")
    os.mkdir(rt, 0o700)
    tp = os.path.abspath(os.path.join(target, "examples", "test-painter"))
    env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1"}
    name = renderer
    WHITE = (255, 255, 255)
    # Our set's boxes, in points (kit/design/cursors/ours).
    BOX = {"default": (24, 24), "text": (24, 24), "pointer": (28, 28), "ew-resize": (24, 24), "progress": (28, 40)}

    def near(a, b, tol=3):
        return all(abs(x - y) <= tol for x, y in zip(a[:3], b[:3]))

    def at_px(v, scale):
        """A point in pixels as the compositor places the cursor: rounded,
        halves up (Rust's round), not Python's round to even."""
        return math.floor(v * scale + 0.5)

    for scale in (1, 2, 1.5):
        tag = f"{renderer}-cursors{scale}"
        more = ("--no-shell-folders", "--shell", f"{tp} --set s") + (("--scale", str(scale)) if scale != 1 else ())
        comp, ctl, cenv, log = start(renderer, target, rt, tag, env, more)
        probes = []
        at = f"{name} at {scale}x"
        lw, lh = int(SIZE[0] / scale), int(SIZE[1] / scale)

        def pic():
            return png_rgba(ask(ctl, {"cmd": "picture"})["png"])[2]

        def move(x, y):
            ask(ctl, {"cmd": "test_motion", "x": x, "y": y})

        def shows(cursor, x, y, settle=True):
            """Whether the stand-in of `cursor` is drawn with its hot spot at
            the pointer (x, y), in points: the white pixel under it, its
            color beside it, nothing of it left of the pointer (the stand-in
            is clear there), and its box's right edge where its size and hot
            spot put it. Returns (ok, what was seen)."""
            if settle:
                time.sleep(0.25)
            rows = pic()
            px, py = at_px(x, scale), at_px(y, scale)
            bw = round(BOX.get(cursor, (24, 24))[0] * scale)
            hx = bw // 4
            c = cursor_color(cursor)
            got = [pixel(rows, px, py), pixel(rows, px + 1, py), pixel(rows, px - hx + bw - 1, py), pixel(rows, px - 1, py), pixel(rows, px - hx + bw, py)]
            ok = near(got[0], WHITE) and all(near(g, c) for g in got[1:3]) and not near(got[3], c) and not near(got[4], c)
            return ok, got

        try:
            # The arrow over nothing.
            move(lw // 2, lh // 2)
            ok = wait_for(lambda: shows("default", lw // 2, lh // 2)[0], 3)
            check(ok, f"{at}: over nothing, our arrow, its hot spot at the pointer: {shows('default', lw // 2, lh // 2)[1]}")
            # A client names a shape (cursor-shape-v1).
            pr = Probe(target, cenv)
            probes.append(pr)
            pr("toplevel 300 200 3355aa")
            w = window(ctl)
            mx, my = w["x"] + 150, w["y"] + 100
            move(mx, my)
            for asked, ours in (("text", "text"), ("pointer", "pointer"), ("e-resize", "ew-resize"), ("col-resize", "ew-resize"), ("zoom-in", "default")):
                r = pr(f"cursor-shape {asked}")
                ok = r == "ok" and wait_for(lambda: shows(ours, mx, my)[0], 3)
                check(ok, f"{at}: a client asks for {asked}: ours, {ours}: {shows(ours, mx, my, False)[1]}")
            # A resize grab shows its edge's shape, wherever the pointer is;
            # a move shows the arrow.
            pr("cursor-shape text")
            b0 = int(pr("pointer").split()[3])
            ask(ctl, {"cmd": "test_button", "x": mx, "y": my, "state": "press", "still": True})
            wait_for(lambda: int(pr("pointer").split()[3]) > b0, 2)
            pr("resize 8")
            move(mx + 20, my + 10)
            ok = wait_for(lambda: shows("ew-resize", mx + 20, my + 10)[0], 3)
            check(ok, f"{at}: during a resize from the right edge, its shape: {shows('ew-resize', mx + 20, my + 10, False)[1]}")
            ask(ctl, {"cmd": "test_button", "x": mx + 20, "y": my + 10, "state": "release", "still": True})
            w = window(ctl)
            mx, my = w["x"] + 100, w["y"] + 100
            move(mx, my)
            b0 = int(pr("pointer").split()[3])
            ask(ctl, {"cmd": "test_button", "x": mx, "y": my, "state": "press", "still": True})
            wait_for(lambda: int(pr("pointer").split()[3]) > b0, 2)
            pr("move")
            move(mx + 15, my + 5)
            ok = wait_for(lambda: shows("default", mx + 15, my + 5)[0], 3)
            check(ok, f"{at}: during a move, the arrow (D63): {shows('default', mx + 15, my + 5, False)[1]}")
            ask(ctl, {"cmd": "test_button", "x": mx + 15, "y": my + 5, "state": "release", "still": True})
            w = window(ctl)
            mx, my = w["x"] + 150, w["y"] + 100
            move(mx, my)
            # The spinner cursors turn, from the painter's sheet; nothing
            # turns once the cursor is another.
            pr("cursor-shape wait")
            time.sleep(0.4)
            px, py = at_px(mx, scale), at_px(my, scale)
            # Round the middle of the arc's band (the test painter's arc is
            # from a fifth of the cell's side to its edge: 5.6 to 14 points).
            ring = lambda rows: [pixel(rows, px + int(10 * scale * math.cos(k * math.tau / 24)), py + int(10 * scale * math.sin(k * math.tau / 24))) for k in range(24)]
            # Several pictures at uneven times: two taken a whole turn
            # apart (960 ms; reading a picture takes a while) look the same.
            rings = []
            for pause in (0.13, 0.21, 0.08, 0.17):
                rings.append(tuple(ring(pic())))
                time.sleep(pause)
            n0 = frames(ctl)
            time.sleep(0.5)
            n1 = frames(ctl)
            centre = pixel(pic(), px, py)
            # At the display's rate: a frame for each of the display's
            # (the headless output is 60 Hz, so 30 in half a second; two
            # thirds of that leaves room for a loaded runner). Each frame
            # takes its phase from the clock, and the sheet's 116 phases a
            # 960 ms turn are finer than a frame up to 120 Hz, so each
            # frame shows a new angle.
            check(len(set(rings)) > 1 and n1 - n0 >= 20 and near(centre, (0x20, 0x20, 0x20)),
                  f"{at}: wait: the painter's spinner centered on the pointer, turning at the display's rate ({len(set(rings))} different of 4 pictures, {n1 - n0} frames in 0.5 s at 60 Hz, at least 20 wanted; the centre {centre})")
            pr("cursor-shape progress")
            time.sleep(0.3)
            ok, got = shows("progress", mx, my, False)
            rows = pic()
            hx, hy = round(28 * scale) // 4, round(40 * scale) // 4
            disc = pixel(rows, px - hx + round(15 * scale), py - hy + round(25 * scale))
            check(ok and near(disc, (0x20, 0x20, 0x20)), f"{at}: progress: its picture, and the spinner over its disc: {got}, the disc's centre {disc}")
            pr("cursor-shape text")
            time.sleep(0.3)
            n0 = frames(ctl)
            time.sleep(0.5)
            n1 = frames(ctl)
            check(n1 - n0 <= 2, f"{at}: back to text: nothing turns ({n1 - n0} frames in 0.5 s)")
            # The client's shape is the client's: off its surface, over
            # nothing, the arrow again.
            move(lw - 30, lh - 30)
            ok = wait_for(lambda: shows("default", lw - 30, lh - 30)[0], 3)
            check(ok, f"{at}: the client asked for text; off its window, over nothing: the arrow: {shows('default', lw - 30, lh - 30, False)[1]}")
            # Our frame's edges show their resize shape before any press.
            pr("decoration server")
            pr("frame 300")
            f = wait_for(lambda: (window(ctl) or {}).get("frame"), 3) or {}
            if f:
                ex, ey = f["x"] - 3, f["y"] + f["height"] // 2
                move(ex, ey)
                ok = wait_for(lambda: shows("ew-resize", ex, ey)[0], 3)
                check(ok, f"{at}: over our frame's left edge: ew-resize: {shows('ew-resize', ex, ey, False)[1]}")
                # (2 out of the left edge and 12 up from the bottom: in the
                # corner's square, 2.9 points out of the curve.)
                cx, cy = f["x"] - 2, f["y"] + f["height"] - 12
                move(cx, cy)
                ok = wait_for(lambda: shows("nesw-resize", cx, cy)[0], 3)
                check(ok, f"{at}: over our frame's bottom-left corner: nesw-resize: {shows('nesw-resize', cx, cy, False)[1]}")
                # T448: the grips follow the rounded outline, and the cursor
                # with them: the notch, beside a corner along each edge, and
                # past the corner's reach the plain edge (all from the
                # frame's radius, FRAME_RADIUS).
                fw = f["width"]
                n, l, past = corner_cross(FRAME_RADIUS) / 2, corner_reach(FRAME_RADIUS) - 2.5, corner_reach(FRAME_RADIUS) + 4
                for px, py, want, what in ((f["x"] + n, f["y"] + n, "nwse-resize", "the top-left notch"),
                                           (f["x"] + l, f["y"] - 3, "nwse-resize", "beside the top-left corner along the top"),
                                           (f["x"] + fw - l, f["y"] - 3, "nesw-resize", "beside the top-right corner along the top"),
                                           (f["x"] - 3, f["y"] + f["height"] - l, "nesw-resize", "beside the bottom-left corner along the left"),
                                           (f["x"] + past, f["y"] - 3, "ns-resize", "past the top-left corner's reach along the top")):
                    move(px, py)
                    ok = wait_for(lambda: shows(want, px, py)[0], 3)
                    check(ok, f"{at}: over our frame, {what} ({px},{py}): {want}: {shows(want, px, py, False)[1]} (T448)")
            else:
                check(False, f"{at}: a server frame for the edges' check: {window(ctl)}")
        finally:
            for pr in probes:
                pr.close()
            stop(comp, log)

    # With no painter, a pointer all the same: the built-in arrow.
    comp, ctl, cenv, log = start(renderer, target, rt, renderer + "-cursors-none", env)
    try:
        ask(ctl, {"cmd": "test_motion", "x": 400, "y": 300})
        time.sleep(0.25)
        rows = png_rgba(ask(ctl, {"cmd": "picture"})["png"])[2]
        around = [pixel(rows, 400 + dx, 300 + dy) for dx in range(0, 8) for dy in range(0, 12)]
        check(any(not close(p, BG, 8) for p in around), f"{name}: with no painter, the pointer is still drawn (the built-in arrow)")
    finally:
        stop(comp, log)


def shadow_reach(renderer, target, work):
    """T329: the design's window shadow is accepted, and a shadow refused or
    missing still leaves one. The test painter answers a band reaching
    `--shadow-reach` points (black, clear inside); at scale 1 and 2:
    - the design's largest reach (59 points, the active window's token, T155)
      is accepted and drawn all the way;
    - a reach over the compositor's limit is refused (a "could not paint"
      line), and the window has the shadow made in code all the same;
    - with no painter, the shadow made in code; it reaches no further than
      its own reach.

    T1021: the shadow made in code is not seen through a see-through window:
    beside each side and in each corner, inside, it is as light as its body.

    T795: the pieces of the shadow meet with no step. With a shadow as the
    design states it, over one light color, at 1.25, 1.5 and 1.75 (and at 1
    and 2, where it was so before): 4 pixels out of each side of a window,
    from past a corner to the side's middle, no pixel differs from the next
    by more than 2 of 255, and the side is one color between the corners."""
    global SIZE
    rt = os.path.join(work, renderer + "-shadow-reach")
    os.mkdir(rt, 0o700)
    tp = os.path.abspath(os.path.join(target, "examples", "test-painter"))
    env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1"}
    BACK, BLACK, R = (40, 46, 58), (0, 0, 0), 12

    def case(name, scale, shell, body):
        args = ("--no-shell-folders",) + (("--shell", shell) if shell else ()) + (("--scale", str(scale)) if scale != 1 else ())
        comp, ctl, cenv, log = start(renderer, target, rt, f"{renderer}-shadow-{name}-{scale}", env, args)
        pr = Probe(target, cenv)
        try:
            pr("toplevel 120 80 3355aa")
            w = window(ctl)
            ask(ctl, {"cmd": "test_click", "x": w["x"] + 60, "y": w["y"] + 40})
            ask(ctl, {"cmd": "test_radius", "id": w["id"], "radius": R})
            w = window(ctl)
            lw = SIZE[0] // scale
            # Toward the side with room for the reach.
            left = w["x"] >= lw - (w["x"] + w["width"])
            edge = w["x"] if left else w["x"] + w["width"] - 1
            out = (lambda d: edge - d) if left else (lambda d: edge + d)
            my = w["y"] + w["height"] // 2

            def at(d, rows=None):
                rows = rows or png_rgba(ask(ctl, {"cmd": "picture"})["png"])[2]
                return pixel(rows, int(out(d) * scale), int(my * scale))
            body(f"{renderer} at {scale}x", at, log)
        finally:
            pr.close()
            stop(comp, log)

    def text(log):
        log.flush()
        return open(log.name, errors="replace").read()

    def accepted(what, at, log):
        ok = wait_for(lambda: close(at(55), BLACK), 5)
        got = (at(55), at(61))
        check(ok and close(got[1], BACK) and "could not paint" not in text(log),
              f"{what}: the design's shadow reach (59 points) is accepted and drawn: 55 points out {got[0]}, 61 out {got[1]} (T329, T155)")

    def made_in_code(why):
        def body(what, at, log):
            dark = lambda c: sum(c) < sum(BACK) - 15
            ok = wait_for(lambda: dark(at(3)), 5)
            got = (at(3), at(40))
            refused = "could not paint" in text(log)
            check(ok and close(got[1], BACK) and (refused or why == "no painter"),
                  f"{what}: {why}: the window has the shadow made in code: 3 points out {got[0]}, 40 out {got[1]}{', refused in the log' if refused else ''} (T329)")
        return body

    def made_dark(scale):
        # The shadow made in code follows the window's appearance, and its line with it: just
        # outside the edge, a dark window's is nearly black, a light one's a shade of the ground.
        comp, ctl, cenv, log = start(renderer, target, rt, f"{renderer}-shadow-dark-{scale}", env,
                                     ("--no-shell-folders",) + (("--scale", str(scale)) if scale != 1 else ()))
        pr = Probe(target, cenv)
        try:
            pr("toplevel 120 80 3355aa")
            for c in (f"shape radius {R}", "shape commit"):
                pr(c)
            w = window(ctl)

            def line():
                rows = png_rgba(ask(ctl, {"cmd": "picture"})["png"])[2]
                return pixel(rows, int(w["x"] * scale) - 1, int((w["y"] + 40) * scale))
            wait_for(lambda: sum(line()) < 0.8 * sum(BACK), 5)
            light = line()
            pr("shape appearance 1")
            pr("shape commit")
            ok = wait_for(lambda: sum(line()) < 0.2 * sum(BACK), 5)
            check(ok and 0.35 * sum(BACK) < sum(light) < 0.8 * sum(BACK),
                  f"{renderer} at {scale}x: with no painter, the line outside the edge of a light window {light}, of a dark one {line()}, over {BACK} (T622, T812)")
        finally:
            pr.close()
            stop(comp, log)

    def under(scale):
        # A see-through window over one color, with no painter (T1021).
        comp, ctl, cenv, log = start(renderer, target, rt, f"{renderer}-shadow-under-{scale}", env,
                                     ("--no-shell-folders",) + (("--scale", str(scale)) if scale != 1 else ()))
        pr = Probe(target, cenv)
        try:
            pr("toplevel 240 160 80ffffff")
            for c in (f"shape radius {R}", "shape commit"):
                pr(c)
            w = window(ctl)
            px = lambda v: math.floor(v * scale + 0.5)
            x0, y0, x1, y1 = px(w["x"]), px(w["y"]), px(w["x"] + 240), px(w["y"] + 160)
            pic = lambda: png_rgba(ask(ctl, {"cmd": "picture"})["png"])[2]
            # Its shadow is there, beside it.
            there = wait_for(lambda: sum(pixel(pic(), x0 - px(3), (y0 + y1) // 2)) < sum(BACK) - 15, 5)
            rows = pic()
            # Beside the pointer, which stands in the middle.
            body = pixel(rows, x0 + px(60), y0 + px(50))
            c, m = px(6), px(40)
            inside = {"left": (x0, y0 + m), "top": (x0 + m, y0), "right": (x1 - 1, y0 + m), "bottom": (x0 + m, y1 - 1),
                      "top left": (x0 + c, y0 + c), "top right": (x1 - 1 - c, y0 + c), "bottom left": (x0 + c, y1 - 1 - c), "bottom right": (x1 - 1 - c, y1 - 1 - c)}
            off = {k: pixel(rows, *p) for k, p in inside.items() if not close(pixel(rows, *p), body, 1)}
            check(there and close(body, over("80ffffff", BACK), 2) and not off,
                  f"{renderer} at {scale}x: with no painter, a see-through window is as light at its sides and corners as in its body, {body}: {off or 'all eight'} (T1021)")
        finally:
            pr.close()
            stop(comp, log)

    for scale in (1, 1.5, 2):
        under(scale)
    for scale in (1, 2):
        case("design", scale, f"{tp} --set a --shadow-reach 59", accepted)
        case("refused", scale, f"{tp} --set a --shadow-reach 140", made_in_code("a shadow refused"))
        case("none", scale, None, made_in_code("no painter"))
        made_dark(scale)

    size0 = SIZE
    for scale in (1, 1.25, 1.5, 1.75, 2):
        SIZE = (round(640 * scale), round(420 * scale))
        probes = []
        args = ("--no-shell-folders", "--shell", f"{tp} --set s --design-shadow", "--scale", str(scale))
        comp, ctl, cenv, log = start(renderer, target, rt, f"{renderer}-seams-{scale}", env, args)
        try:
            for line in ("toplevel 620 400 f0f0f0", "toplevel 300 200 2b2b30"):
                probes.append(Probe(target, cenv))
                probes[-1](line)
            probes[-1]("shape radius 18")
            probes[-1]("shape commit")
            ask(ctl, {"cmd": "test_motion", "x": 636, "y": 416})
            pic = lambda: png_rgba(ask(ctl, {"cmd": "picture"})["png"])[2]
            wide = next(w for w in ask(ctl, {"cmd": "windows"})["windows"] if w["width"] == 620)
            w = next(w for w in ask(ctl, {"cmd": "windows"})["windows"] if w["width"] == 300)
            px = lambda v: math.floor(v * scale + 0.5)
            x0, y0, x1, y1 = px(w["x"]), px(w["y"]), px(w["x"] + 300), px(w["y"] + 200)
            # The painter's shadow reaches further than the one made in code.
            below = (px(w["x"] + 150), min(px(w["y"] + 225), SIZE[1] - 1))
            there = wait_for(lambda: pixel(pic(), *below)[0] < 0xf0 - 2, 8, 0.1)
            time.sleep(0.2)
            rows = pic()
            light = lambda x, y: (px(wide["x"]) < x < min(SIZE[0], px(wide["x"] + 620)) - 1 and px(wide["y"]) < y < min(SIZE[1], px(wide["y"] + 400)) - 1)
            # The picture's corners run 24 points along a side (`corner_run`, and half its middle).
            past, run = round(10 * scale), px(24) + 1
            worst, uneven, read = (0, None), (0, None), 0
            for side, cross, (a, b) in (("left", x0 - 4, (y0, y1)), ("right", x1 + 3, (y0, y1)), ("top", y0 - 4, (x0, x1)), ("bottom", y1 + 3, (x0, x1))):
                line = [(k, (cross, k) if side in ("left", "right") else (k, cross)) for k in range(a - past, b + past)]
                line = [(k, pixel(rows, *at)[1]) for k, at in line if light(*at)]
                read += len(line)
                for (k, p), (_, q) in zip(line, line[1:]):
                    worst = max(worst, (abs(p - q), f"{side}, {(k - a) / scale:.1f} points along"), key=lambda v: v[0])
                along = [v for k, v in line if a + run <= k < b - run]
                if along:
                    uneven = max(uneven, (max(along) - min(along), side), key=lambda v: v[0])
            name = f"{renderer} at {scale:g}"
            print(f"MEASURE {name}: the shadow 4 pixels out of the window's sides: its largest step {worst}, a side's darkest and lightest apart {uneven}, {read} pixels read (T795)", flush=True)
            check(there and read > 900 * scale and worst[0] <= 2 and uneven[0] <= 1,
                  f"{name}: the shadow's pieces meet with no step: the largest {worst[0]} of 255 (2 allowed) at {worst[1]}, "
                  f"one color along a side but for {uneven[0]} (1 allowed); the painter's shadow there {bool(there)} (T795)")
        finally:
            for pr in probes:
                pr.close()
            stop(comp, log)
            SIZE = size0


def sd_continuous(p, half, r):
    """The design's continuous corner (examples/test-painter.rs, the
    compositor's shader): the signed distance from `p` (from the box's
    center) to a box of half-size `half` with nominal radius `r`."""
    m = min(half)
    r = min(r, m)
    pill = r >= m
    e = m if pill else min(1.25 * r, m)
    n = 2 ** 1.1 if pill else 2 ** 1.5
    q = (half[0] - abs(p[0]), half[1] - abs(p[1]))
    v = (e - q[0], e - q[1])
    if v[0] <= 0 or v[1] <= 0 or e <= 0:
        return max(-q[0], -q[1])
    a = (v[0] / e, v[1] / e)
    f = (a[0] ** n + a[1] ** n) ** (1 / n)
    g = ((a[0] / f) ** (n - 1), (a[1] / f) ** (n - 1))
    return e * (f - 1) / max(math.hypot(*g), 1e-6)


def saturate(c):
    l = 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
    return tuple(min(255.0, max(0.0, l + (v - l) * 2.4)) for v in c)


def over(tint, c):
    # The probe's pixels: premultiplied, as it fills them (probe-client.rs).
    a = int(tint[:2], 16)
    t = [int(tint[k:k + 2], 16) * a // 255 for k in (2, 4, 6)]
    return tuple(round(t[k] + c[k] * (255 - a) / 255) for k in range(3))


def cut_error(rows, w, scale, which, seen, r, back):
    """The largest difference, over the square at a corner (`which`: tl, tr,
    bl, br) of a window (`w`, its listed geometry), between the picture and
    the color `seen` cut by the design's curve of radius `r` (points) over
    the color `back`: the window's edges and the curve at the output's own
    pixels."""
    px = lambda v: math.floor(v * scale + 0.5)
    x0, y0, ww, hh = px(w["x"]), px(w["y"]), px(w["width"]), px(w["height"])
    half = (ww / 2, hh / 2)
    side = math.ceil(1.25 * r * scale) + 1
    worst = 0
    for j in range(side):
        for i in range(side):
            x = x0 + i if which in ("tl", "bl") else x0 + ww - 1 - i
            y = y0 + j if which in ("tl", "tr") else y0 + hh - 1 - j
            c = max(0.0, min(1.0, 0.5 - sd_continuous((x + 0.5 - x0 - half[0], y + 0.5 - y0 - half[1]), half, r * scale)))
            want = [c * a + (1 - c) * b for a, b in zip(seen, back)]
            worst = max(worst, max(abs(p - q) for p, q in zip(pixel(rows, x, y), want)))
    return round(worst)


def buffer_format(renderer, target, work):
    """T796: a window whose next buffer, of the same size and through shared
    memory, has transparency where the last had none, or the reverse, is
    drawn as its new buffer says.

    What a see-through window looks like is read from a window that is
    see-through from its first buffer. The opaque buffers' unused byte is 0:
    read as an opacity, it would show what is behind them. A plain window
    declares itself opaque as a whole, so that shows only where a rounded
    window's corners are cut: there nothing is declared opaque."""
    rt = os.path.join(work, renderer + "-buffer-format")
    os.mkdir(rt, 0o700)
    comp, ctl, cenv, log = start(renderer, target, rt, renderer + "-format", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"})
    BLUE, SEEN = (0x33, 0x55, 0xaa), over("80ffffff", BG)
    OPAQUE, THROUGH = "repaint xrgb 003355aa", "repaint argb 80808080"
    probes = []

    def opened(rgb, radius):
        pr = Probe(target, cenv)
        probes.append(pr)
        pr(f"toplevel 200 140 {rgb}")
        if radius:
            pr(f"shape radius {radius}")
            pr("shape commit")
        pr("frame 500")
        return pr

    def shown():
        """A point in the body of the window, beside the pointer's arrow (the
        window opens around it), and one inside its corner's square."""
        w = window(ctl)
        rows = png_rgba(ask(ctl, {"cmd": "picture"})["png"])[2]
        return pixel(rows, w["x"] + 50, w["y"] + 100), pixel(rows, w["x"] + 6, w["y"] + 6)

    def judge(what, want):
        wait_for(lambda: all(close(a, b) for a, b in zip(shown(), want)), 2, 0.1)
        got = shown()
        check(all(close(a, b) for a, b in zip(got, want)), f"{what}: its body and corner are {got}, want {want} (T796)")

    try:
        for radius, kind in ((0, "a plain window"), (12, "a rounded window")):
            name = f"{renderer}: {kind}"
            pr = opened("80ffffff", radius)
            wait_for(lambda: close(shown()[0], SEEN), 2, 0.1)
            through = shown()
            check(close(through[0], SEEN) and not any(close(c, BLUE, 20) for c in through), f"{name}, see-through from its first buffer: {through}, its body {SEEN} (T796 control)")
            pr(OPAQUE)
            judge(f"{name}, see-through, then opaque", (BLUE, BLUE))
            pr.close()
            wait_for(lambda: not ask(ctl, {"cmd": "windows"})["windows"], 3)
            pr = opened("3355aa", radius)
            judge(f"{name}, opaque from its first buffer", (BLUE, BLUE))
            pr(THROUGH)
            judge(f"{name}, opaque, then see-through", through)
            pr(OPAQUE)
            judge(f"{name}, then opaque again", (BLUE, BLUE))
            pr.close()
            wait_for(lambda: not ask(ctl, {"cmd": "windows"})["windows"], 3)
    finally:
        for p in probes:
            p.close()
        stop(comp, log)


def corners_any(renderer, target, work):
    """T377, T563: a window with a declared radius has the design's round
    corners whatever its buffer and the scale, on both painters: every pixel
    of a corner's square is the window's color times the curve's coverage at
    the output's own pixels, over what is behind, within 4 of 255 (`cut_error`).

    At 1, 1.25, 1.5, 1.75 and 2, on one compositor each:
    - a window whose buffer goes through a viewport, as our own apps' do at
      every scale but 1 (it was square on pixman: T563). It also stands in
      for a dmabuf, which the headless backend cannot be given. At 1 the
      buffer is twice the size, shrunk;
    - the same half off the output's left edge: its two corners on it;
    - a window with a plain buffer at the next whole scale (its corners were
      resampled pieces on pixman at a fractional scale: T563);
    - a window whose whole surface is the material, and an opaque window with
      its top-left corner over it;
    - from 2 to 1.5 while the window is shown (the one output's scale; the
      compositor has no second).
    `radius_drawn` is the radius each time, and the shadow is drawn.

    On OpenGL ES, again at 1.5 and 2 without its rounding program
    (`ROUGE_COMPOSITOR_TEST_NO_ROUND_PROGRAM`), as if it did not compile: the
    same corners, cut as pixman's are."""
    rt = os.path.join(work, renderer + "-corners-any")
    os.mkdir(rt, 0o700)
    tp = os.path.abspath(os.path.join(target, "examples", "test-painter"))
    BLACK, C1, C2, R = (0, 0, 0), (0x33, 0x55, 0xaa), (0xaa, 0x55, 0x33), 16
    ALL = ("tl", "tr", "bl", "br")

    def session(scale, without):
        name = f"{renderer} at {scale}" + (" without its program" if without else "")
        env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1", **({"ROUGE_COMPOSITOR_TEST_NO_ROUND_PROGRAM": "1"} if without else {})}
        args = ("--no-shell-folders", "--shell", f"{tp} --set a") + (("--scale", str(scale)) if scale != 1 else ())
        comp, ctl, cenv, log = start(renderer, target, rt, f"{renderer}-ca{scale}{'-w' if without else ''}", env, args)
        probes = []
        pic = lambda: png_rgba(ask(ctl, {"cmd": "picture"})["png"])[2]

        def byid(i):
            return next((w for w in ask(ctl, {"cmd": "windows"})["windows"] if w["id"] == i), {})

        def opened(w, h, rgb, at, view=True, material=False):
            """A window of `w`x`h` points at `at`, its buffer through a
            viewport or plain, round, and its material set."""
            pr = Probe(target, cenv)
            probes.append(pr)
            before = {v["id"] for v in ask(ctl, {"cmd": "windows"})["windows"]}
            pr(f"toplevel {w} {h} {rgb}" + (" fractional" if view else ""))
            i = next(v["id"] for v in ask(ctl, {"cmd": "windows"})["windows"] if v["id"] not in before)
            for line in (f"shape radius {R}", f"shape drag 0 0 {w} 40", "shape commit"):
                pr(line)
            k = 2 if scale == 1 else scale
            bw, bh = round(w * k), round(h * k)
            pr(f"view 0 0 {bw} {bh} {w} {h} {bw} {bh}" if view else f"rescale {math.ceil(scale)}")
            if material:
                pr(f"material win rects 0 0 {w} {h} 0")
                pr("material win commit")
            move(i, at)
            return pr, i

        def move(i, at):
            w = byid(i)
            # By a point that is on the output before and after.
            gx = w["width"] - 40
            ask(ctl, {"cmd": "test_drag", "x": w["x"] + gx, "y": w["y"] + 20, "to_x": at[0] + gx, "to_y": at[1] + 20})
            ask(ctl, {"cmd": "test_motion", "x": SIZE[0] / scale - 3, "y": SIZE[1] / scale - 3})
            wait_for(lambda: (byid(i)["x"], byid(i)["y"]) == at, 3)

        def judge(i, what, seen, back=BG, corners=ALL, at_scale=scale, allowed=4):
            """Waits for the corners (a few frames), then judges them."""
            got = {}

            def right():
                w, rows = byid(i), pic()
                got.clear()
                got.update({c: cut_error(rows, w, at_scale, c, seen, R, back) for c in corners})
                return max(got.values()) <= allowed
            wait_for(right, 3, 0.1)
            w = byid(i)
            drawn = (w.get("shape") or {}).get("radius_drawn")
            check(max(got.values()) <= allowed and drawn == R,
                  f"{name}: {what}, at {w['x']},{w['y']}: the corners are the design's curve, largest difference {got} of 255 ({allowed} allowed), radius_drawn {drawn} (T563)")

        try:
            pr, i = opened(300, 200, "3355aa", (48, 40))
            judge(i, "through a viewport", C1)
            w = byid(i)
            mid = (int((w["x"] - 3) * scale), int((w["y"] + 100) * scale))
            ok = wait_for(lambda: close(pixel(pic(), *mid), BLACK), 5)
            check(ok, f"{name}: through a viewport: its shadow is drawn ({pixel(pic(), *mid)} 3 points out of its left edge) (T377)")
            move(i, (-148, 40))
            judge(i, "half off the output's left edge", C1, corners=("tr", "br"))
            if scale == 2:
                move(i, (48, 40))
                ask(ctl, {"cmd": "set_scale", "scale": 1.5})
                judge(i, "from 2 to 1.5 while shown", C1, at_scale=1.5)
                ask(ctl, {"cmd": "set_scale", "scale": 2})
            pr.close()
            pr, i = opened(300, 200, "3355aa", (48, 40), view=False)
            judge(i, "a plain buffer", C1)
            pr.close()
            pr, i = opened(240, 160, "ccffffff", (20, 40), material=True)
            w = byid(i)
            at = (int((w["x"] + 120) * scale), int((w["y"] + 80) * scale))
            # The tint over the background's blur, saturated, once drawn.
            want = over("ccffffff", saturate(BG))
            wait_for(lambda: close(pixel(pic(), *at), want, 4), 3, 0.1)
            seen = pixel(pic(), *at)
            check(close(seen, want, 4), f"{name}: the material's middle is the tint over the saturated blur: {seen}, want {want}")
            # The blur and the tint are each cut, one over the other: at
            # half coverage that is a fifth of what the saturation changed
            # (3 of 255 here) from one cut of both.
            judge(i, f"the material {seen}", seen, allowed=6)
            pr2, i2 = opened(200, 120, "aa5533", (140, 120))
            judge(i2, "opaque, its top-left corner over the material", C2, back=pixel(pic(), *at), corners=("tl",))
            text = open(log.name, errors="replace").read()
            check(("no rounding program (test)" in text) == without and "could not be cut" not in text,
                  f"{name}: the way asked, and no corner that could not be cut in the log (T563)")
        finally:
            for pr in probes:
                pr.close()
            stop(comp, log)

    for scale in (1, 1.25, 1.5, 1.75, 2):
        session(scale, False)
    if renderer == "gles":
        for scale in (1.5, 2):
            session(scale, True)


def outermost(renderer, target, work):
    """T904: the outermost pixels of an enlarged picture are wholly its own.
    On pixman they were read partly outside it, where it is clear: 215, 198
    and 187 for 240 at 1.25, 1.5 and 1.75.

    Along the four sides of a window, each pixel its color to within 1 of 255:
    - at 1.25, 1.5 and 1.75, one that draws at 1 whatever it is told; then
      with round corners, its sides between them;
    - at 1, one that enlarges its buffer by a viewport, by 1.65;
    - at 2, one that draws at 1, over such a window: that one has the whole
      pass smoothed."""
    global SIZE
    rt = os.path.join(work, renderer + "-outermost")
    os.mkdir(rt, 0o700)
    size0 = SIZE

    def sides(ctl, s, skip=0):
        """The least and the most of blue on each side of the window in front, `skip` points
        from its ends on (the probe's pattern has its color in blue)."""
        time.sleep(0.3)
        w = next(w for w in ask(ctl, {"cmd": "windows"})["windows"] if w["focused"])
        rows = png_rgba(ask(ctl, {"cmd": "picture"})["png"])[2]
        px = lambda v: math.floor(v * s + 0.5)
        x0, y0, n = px(w["x"]), px(w["y"]), px(skip)
        x1, y1 = x0 + px(w["width"]) - 1, y0 + px(w["height"]) - 1
        across, down = range(x0 + n, x1 + 1 - n), range(y0 + n, y1 + 1 - n)
        seen = {"left": [pixel(rows, x0, y)[2] for y in down], "right": [pixel(rows, x1, y)[2] for y in down],
                "top": [pixel(rows, x, y0)[2] for x in across], "bottom": [pixel(rows, x, y1)[2] for x in across]}
        return {k: (min(v), max(v)) for k, v in seen.items()}, (w["width"], w["height"])

    def right(seen):
        return all(abs(v - 240) <= 1 for ends in seen[0].values() for v in ends)

    for s in (1, 1.25, 1.5, 1.75, 2):
        SIZE = (round(480 * s), round(360 * s))
        comp, ctl, cenv, log = start(renderer, target, rt, f"{renderer}-outermost-{s}", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"},
                                     ("--no-shell-folders", "--scale", str(s)))
        probes = []
        try:
            ask(ctl, {"cmd": "test_motion", "x": 478, "y": 358})
            if s in (1, 2):
                probes.append(Probe(target, cenv))
                probes[-1]("toplevel 200 150 f0f0f0 fractional")
                probes[-1]("viewport 330 250")
                if s == 1:
                    seen = sides(ctl, s)
                    check(right(seen) and seen[1] == (330, 250), f"{renderer}: a picture enlarged by a viewport, {seen[1]}, at 1: its outermost pixels, least and most, "
                          f"{seen[0]} (240 is meant, 1 off allowed) (T904)")
                    continue
            probes.append(Probe(target, cenv))
            probes[-1](f"toplevel {'101 81' if s == 2 else '301 201'} f0f0f0")
            seen = sides(ctl, s)
            check(right(seen) and seen[1] == ((101, 81) if s == 2 else (301, 201)), f"{renderer}: a window that draws at 1, {seen[1]}, at {s}: its outermost pixels, least and most, "
                  f"{seen[0]} (240 is meant, 1 off allowed) (T904)")
            if s != 2:
                probes[-1]("shape radius 18")
                probes[-1]("shape commit")
                seen = sides(ctl, s, skip=25)
                check(right(seen), f"{renderer}: the same with round corners, between them: {seen[0]} (T904)")
        finally:
            for p in probes:
                p.close()
            stop(comp, log)
            SIZE = size0


def crowds(renderer, target, work):
    """The lists an app's surfaces send are bounded together (damage.rs), with
    many surfaces, of one window and of a hundred, each sending as much damage
    and as large an opaque region as a surface may, or one damage and no
    region:
    - the picture is the same;
    - a frame with their lists takes no longer than twice one without, and
      5 ms, nor does one with a single small opaque rectangle of each (not
      judged where the frames without, before and after, differ). So with
      windows that are opaque by their buffer, and by a region of two
      rectangles: they hide what is behind them whatever their children
      send."""
    rt = os.path.join(work, renderer + "-crowds")
    os.mkdir(rt, 0o700)
    for k, (what, windows, each, own) in enumerate((("300 surfaces of a window", 1, 300, ""), ("10 surfaces of each of 100 windows", 100, 10, ""),
                                                  ("10 surfaces of each of 100 windows opaque in two halves", 100, 10, "2"))):
        name = f"{renderer}: {what}"
        comp, ctl, cenv, log = start(renderer, target, rt, f"{renderer}-crowd{k}", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"}, ("--no-shell-folders",))
        pr = Probe(target, cenv)
        try:
            pr("toplevel 760 560 3355aa")
            if windows > 1:
                pr(f"extra {windows - 1} 300 200 {'ff' if own else ''}aa5533", timeout=60)
            made = pr(f"crowd {each} 128 {20 if windows == 1 else 30} {own}", timeout=60)
            pics, said = [], []
            for damages, opaque, color in ((1, 0, "336699"), (64, 64, "996633"), (1, 0, "996633"), (64, 64, "336699")):
                said.append(pr(f"crowd-frame {damages} {opaque} {color} 3", timeout=60))
                time.sleep(0.3)
                pics.append(png_rgba(ask(ctl, {"cmd": "picture"}, timeout=60)["png"])[2])
            same = (pics[0] == pics[3], pics[1] == pics[2])
            check(made == f"ok {windows * each}" and all(v.startswith("ok") for v in said) and all(same) and pics[0] != pics[1],
                  f"{name}: made {made}, drawn {said}: the picture is the same with their lists and without, in two colors: {same}, "
                  f"and another in the other color: {pics[0] != pics[1]}")

            def cost(damages, opaque):
                """The longer of two medians, in ms: of the frames drawn as they draw, and of whole
                ones while they are still."""
                if not pr(f"crowd-frame {damages} {opaque} 336699 12", timeout=60).startswith("ok"):
                    return math.inf
                drawn = sorted(f[1] / 1000 for f in ask(ctl, {"cmd": "frames"}, timeout=60)["frames"]["recent"][-10:])
                whole = sorted(ask(ctl, {"cmd": "bench", "frames": 5}, timeout=60)["ms"])
                return max(drawn[len(drawn) // 2], whole[len(whole) // 2])

            before, lists, small, after = cost(1, 0), cost(64, 64), cost(1, 1), cost(1, 0)
            without = max(before, after)
            limit = 2 * without + 5
            seen = (f"{name}: a frame takes {lists:.1f} ms with their lists, {small:.1f} with one small opaque rectangle of each, "
                    f"{before:.1f} and {after:.1f} without, before and after: at most {limit:.1f}")
            # Without them it takes the same before and after, unless the machine was not quiet.
            if max(lists, small) > limit and without < math.inf and without > 1.25 * min(before, after) + 1:
                print(f"UNJUDGED {seen}: the machine is not quiet", flush=True)
            else:
                check(max(lists, small) <= limit and without < math.inf, seen)
        finally:
            pr.close()
            stop(comp, log)


def corners_review(renderer, target, work):
    """T377, the outside readings' points, each a check (seen failing on the
    first pushed head where it was a fault):
    - overlap: in a corner, only the surface that is seen is cut (an opaque
      subsurface over the root's corner, the dark layer of a window that
      stopped answering): each corner pixel is the coverage of the design's
      curve times what is seen, over what is behind, as for one surface
      (the largest difference printed);
    - a change of the window's geometry with no new buffer (grown, shrunk
      over a subsurface, grown over an opaque subsurface) leaves no stale
      corner;
    - many small surfaces over a corner cost at most twice the same in the
      middle, plus 1 ms;
    - damage: a radius flip and a resize step damage the corners' squares
      and what moved, not the whole output (printed);
    - with no painter the corners are round all the same (T563);
    - an ARGB buffer through a viewport is cut as an XRGB one is;
    - wp_single_pixel_buffer is not offered (its buffers are drawn as
      solids, which the shader does not cut).
    On both painters since T563 (before it pixman had a way of its own, with
    square corners under a subsurface and with no painter)."""
    rt = os.path.join(work, renderer + "-corners-review")
    os.mkdir(rt, 0o700)
    tp = os.path.abspath(os.path.join(target, "examples", "test-painter"))
    BACK, C1, SUB, R = (41, 46, 59), (0x33, 0x55, 0xaa), (0x77, 0x77, 0x77), 16
    seq = [0]
    now = {}

    def comp_at(scale=1, painter=True, env=None):
        seq[0] += 1
        now.update(scale=scale, painter=painter)
        args = ("--no-shell-folders",) + (("--shell", f"{tp} --set a") if painter else ()) + (("--scale", str(scale)) if scale != 1 else ())
        return start(renderer, target, rt, f"{renderer}-cr{seq[0]}", {"ROUGE_COMPOSITOR_TEST_INPUT": "1", **(env or {})}, args)

    def byid(ctl, i):
        return next((w for w in ask(ctl, {"cmd": "windows"})["windows"] if w["id"] == i), {})

    def opened(ctl, cenv, line, probes, click=True):
        pr = Probe(target, cenv)
        probes.append(pr)
        before = {w["id"] for w in ask(ctl, {"cmd": "windows"})["windows"]}
        pr(line)
        i = next(w["id"] for w in ask(ctl, {"cmd": "windows"})["windows"] if w["id"] not in before)
        w = byid(ctl, i)
        if click:
            ask(ctl, {"cmd": "test_click", "x": w["x"] + 100, "y": w["y"] + 100})
        pr(f"shape radius {R}")
        pr("shape commit")
        # Until the painter's shadow is there the compositor draws its own,
        # which darkens what is behind a corner (by up to 16 of 255 here). The
        # painter's is one color beside the window, and clear at its corners.
        if now["painter"]:
            at = (int((w["x"] - 3) * now["scale"]), int((w["y"] + w["height"] / 2) * now["scale"]))
            if not wait_for(lambda: pixel(pic(ctl), *at) in ((0, 0, 0), (0x60,) * 3), 8, 0.1):
                print(f"    NOTE {renderer}: no shadow of the painter's after 8 s, 3 points out of the window's left edge {pixel(pic(ctl), *at)}", flush=True)
        return pr, i

    def pic(ctl):
        return png_rgba(ask(ctl, {"cmd": "picture"})["png"])[2]

    def settled(ctl):
        time.sleep(0.4)
        return pic(ctl)

    def drawn(ctl, i):
        return ((byid(ctl, i).get("shape") or {}).get("radius_drawn"))

    def corner_error(rows, w, scale, which, seen):
        return cut_error(rows, w, scale, which, seen, R, BACK)

    def finish(comp, log, probes):
        for pr in probes:
            pr.close()
        stop(comp, log)

    # Overlap: an opaque subsurface over the top-left corner.
    for scale in (1, 2):
        comp, ctl, cenv, log = comp_at(scale)
        probes = []
        try:
            pr, i = opened(ctl, cenv, "toplevel 300 200 3355aa", probes)
            pr("subsurface 0 0 40 40")
            rows = settled(ctl)
            w = byid(ctl, i)
            lone, under = corner_error(rows, w, scale, "tr", C1), corner_error(rows, w, scale, "tl", SUB)
            print(f"MEASURE {renderer} at {scale}: a corner against the curve over the background, largest difference: alone {lone}, "
                  f"an opaque subsurface over the root {under} (T377 overlap)", flush=True)
            check(lone <= 4 and under <= 4,
                  f"{renderer} at {scale}: in a corner only the surface seen is cut, once: alone {lone}, a subsurface over the root {under} of 255 (4 allowed) (T377 overlap)")
        finally:
            finish(comp, log, probes)
    # Overlap: the dark layer of a window that stopped answering.
    comp, ctl, cenv, log = comp_at(1, env={"ROUGE_COMPOSITOR_TEST_PING_MS": "600"})
    probes = []
    try:
        # (Not pressed before: a press pings at most once a while.)
        pr, i = opened(ctl, cenv, "toplevel 300 200 3355aa", probes, click=False)
        pr("frame 500")
        pr("freeze")
        w = byid(ctl, i)
        ask(ctl, {"cmd": "test_click", "x": w["x"] + 150, "y": w["y"] + 100})
        ask(ctl, {"cmd": "test_motion", "x": SIZE[0] - 5, "y": SIZE[1] - 5})
        stuck = wait_for(lambda: byid(ctl, i).get("answering") is False, 3)
        dark = tuple(round(v * (1 - 0.35)) for v in C1)
        # The dark layer comes with the frame after the mark.
        stuck = stuck and wait_for(lambda: close(pixel(pic(ctl), w["x"] + 150, w["y"] + 40), dark), 3)
        rows = settled(ctl)
        err = corner_error(rows, byid(ctl, i), 1, "tr", dark)
        print(f"MEASURE {renderer}: a stopped window's corner against the curve over the background, largest difference {err} (T377 overlap, dark layer)", flush=True)
        w = byid(ctl, i)
        check(stuck and err <= 4, f"{renderer}: a stopped window's dark layer is cut with it, once: largest difference {err} of 255 (4 allowed); "
              f"marked and dark {stuck}, inside {pixel(rows, w['x'] + 150, w['y'] + 40)}, near the corner {pixel(rows, w['x'] + w['width'] - 3, w['y'] + 3)} (T377 overlap)")
        pr("thaw")
    finally:
        finish(comp, log, probes)

    # A change of geometry with no new buffer.
    comp, ctl, cenv, log = comp_at(1)
    probes = []
    try:
        pr, i = opened(ctl, cenv, "toplevel 200 100 3355aa", probes)
        pr("geometry 0 0 100 100")
        settled(ctl)
        pr("geometry 0 0 200 100")
        rows = settled(ctl)
        w = byid(ctl, i)
        got = (pixel(rows, w["x"] + 98, w["y"] + 1), pixel(rows, w["x"] + 198, w["y"] + 1))
        check(close(got[0], C1) and close(got[1], BACK),
              f"{renderer}: grown from 100 to 200 points wide with no new buffer, the old corner is the window's {got[0]}, the new one cut {got[1]} (T377 geometry)")
    finally:
        finish(comp, log, probes)
    for name, first, then, at, want in (("shrunk over a subsurface", "0 0 300 200", "0 0 200 200", 198, BACK),
                                         ("grown over an opaque subsurface", "0 0 200 200", "0 0 300 200", 198, SUB)):
        comp, ctl, cenv, log = comp_at(1)
        probes = []
        try:
            pr, i = opened(ctl, cenv, "toplevel 300 200 3355aa", probes)
            pr("subsurface 150 0 50 50")
            pr(f"geometry {first}")
            settled(ctl)
            pr(f"geometry {then}")
            rows = settled(ctl)
            w = byid(ctl, i)
            got = pixel(rows, w["x"] + at, w["y"] + 1)
            check(close(got, want), f"{renderer}: {name} ({first} to {then}), the pixel at {at}, 1 is {got}, {want} wanted (T377 geometry)")
        finally:
            finish(comp, log, probes)

    # A surface wholly behind an opaque one of its own window is left out of
    # the scene (T563). It is still sent its frame callbacks, at the pace of
    # any covered one (one a second), and is there in the next frame when what
    # hid it goes. And what a client says of a surface that is not opaque
    # changes nothing outside its own window: not beside it, nor in the
    # corner past the curve.
    comp, ctl, cenv, log = comp_at(1)
    probes = []
    try:
        opened(ctl, cenv, "toplevel 420 320 aa5533", probes)
        pr, i = opened(ctl, cenv, "toplevel 300 200 3355aa", probes)
        made = [pr("subsurfaces 1 0 0 12 12 22aa22"), pr("subsurfaces 1 0 0 40 40 aa2222")]
        settled(ctl)
        w = byid(ctl, i)
        at = (w["x"] + 9, w["y"] + 9)
        top = pixel(settled(ctl), *at)
        slow = pr("child-frames 0 3200")
        f0 = frames(ctl)
        pr("child-hide 1")
        wait_for(lambda: frames(ctl) > f0, 3)
        under = pixel(png_rgba(ask(ctl, {"cmd": "picture"})["png"])[2], *at)
        drew = frames(ctl) - f0
        fast = pr("child-frames 0 1000")
        n_slow, n_fast = int(slow.split()[1]), int(fast.split()[1])
        check(made == ["ok 1", "ok 2"] and close(top, (0xaa, 0x22, 0x22)) and 2 <= n_slow <= 5 and close(under, (0x22, 0xaa, 0x22)) and drew == 1 and n_fast >= 10,
              f"{renderer}: a surface behind an opaque one at a corner: {top} seen, {n_slow} callbacks in 3.2 s (one a second); the other gone, {under} after {drew} frame(s) (want 1), "
              f"then {n_fast} callbacks in 1 s (T563 left out)")
        pr("subsurfaces 1 0 0 40 40 60ffffff")
        true = settled(ctl)
        pr("child-claim 2 40 40 60ffffff")
        false = settled(ctl)
        w = byid(ctl, i)
        x0, y0, x1, y1 = w["x"], w["y"], w["x"] + 300, w["y"] + 200
        out = [(x, y) for y in range(len(true)) for x in range(len(true[0]) // 4)
               if not (x0 <= x < x1 and y0 <= y < y1) or (x, y) == (x0, y0)]
        off = [p for p in out if pixel(true, *p) != pixel(false, *p)]
        inside = pixel(true, *at) != pixel(false, *at)
        check(not off and inside, f"{renderer}: a surface that says it is opaque and is not: {len(off)} pixels outside its window changed (want 0) {off[:3]}, "
                                  f"its own window's changed: {inside} (T563 false claim)")
    finally:
        finish(comp, log, probes)

    # A client's lever (the coordinator's reading): many opaque
    # subsurfaces stacked over one corner cost no more than the same
    # stacked in the middle of the window, nor do larger ones that reach
    # past it. The medians are taken in the same step, one after the
    # other; on the remote build machine (OpenGL ES) the middle one was 4.23
    # to 4.32 ms over three runs, and the corner one 17.34 before the bound
    # and 5.50 after; on a hosted runner (pixman) 6.43 and 15.76 before a
    # surface wholly behind an opaque one of its window was left out of
    # the scene (T563). Judged only when no measure ran on
    # a loaded machine (fewer than one free core, or waiting for a
    # processor more than a tenth of the time); otherwise UNJUDGED,
    # which is not a pass. Not by `frame_verdict`: load on the first
    # measure would make the second look good.
    N = 6000
    times, load = {}, []
    for where, x, y, side in (("in the middle", 146, 96, 8), ("over a corner", 0, 0, 8), ("past a corner", 0, 0, 40)):
        comp, ctl, cenv, log = comp_at(1)
        probes = []
        try:
            pr, i = opened(ctl, cenv, "toplevel 300 200 3355aa", probes)
            made = pr(f"subsurfaces {N} {x} {y} {side} {side}")
            settled(ctl)
            ask(ctl, {"cmd": "bench", "frames": 5}, timeout=120)
            a = cpu_sample(comp.pid)
            ms = sorted(ask(ctl, {"cmd": "bench", "frames": 30}, timeout=120)["ms"])
            b = cpu_sample(comp.pid)
            span = b[0] - a[0]
            load.append((os.cpu_count() - ((b[1] - a[1]) - (b[2] - a[2])) / span, (b[3] - a[3]) / span))
            times[where] = (made, ms[len(ms) // 2])
        finally:
            finish(comp, log, probes)
    (mm, mid), (mc, cor), (mp, past) = (times[w] for w in ("in the middle", "over a corner", "past a corner"))
    seen = (f"{N} opaque 8x8 subsurfaces stacked in the middle of a window ({mm}): a frame drawn whole {mid:.2f} ms (median of 30); "
            f"over its corner ({mc}): {cor:.2f} ms; 40x40 ones over it and past it ({mp}): {past:.2f} ms; free cores and time waited, in that order: "
            + ", ".join(f"{free:.1f} and {100 * waited:.0f}%" for free, waited in load))
    print(f"MEASURE {renderer}: {seen} (T377 overlap bound)", flush=True)
    check(mm == mc == mp == f"ok {N}", f"{renderer}: {N} subsurfaces made each time: {mm}, {mc}, {mp} (T377 overlap bound)")
    if any(free < 1.0 or waited > 0.1 for free, waited in load):
        print(f"UNJUDGED {renderer}: not judged, the machine is loaded: {seen} (T377 overlap bound)", flush=True)
    else:
        check(max(cor, past) <= 2 * mid + 1, f"{renderer}: opaque subsurfaces over a corner draw within twice the time of the same in the middle, plus 1 ms: {seen} (T377 overlap bound)")

    # Damage: a radius flip, and a resize step.
    comp, ctl, cenv, log = comp_at(1)
    probes = []
    try:
        pr, i = opened(ctl, cenv, "toplevel 300 200 3355aa", probes)
        settled(ctl)
        dmg = lambda: ask(ctl, {"cmd": "frames"})["frames"].get("damaged_px", -1)
        seen = {}
        for what, lines in (("a radius flip (16 to 17)", ("shape radius 17", "shape commit")), ("a resize step (geometry 300 to 299 wide)", ("geometry 0 0 299 200",))):
            d0 = dmg()
            for line in lines:
                pr(line)
            time.sleep(0.5)
            seen[what] = dmg() - d0
        out = SIZE[0] * SIZE[1]
        print(f"MEASURE {renderer}: damage, " + "; ".join(f"{k}: {v} pixels" for k, v in seen.items()) + f" (the output is {out}) (T377 damage)", flush=True)
        check(all(0 < v < out // 2 for v in seen.values()),
              f"{renderer}: a radius flip and a resize step damage less than half the output: {seen} (T377 damage)")
    finally:
        finish(comp, log, probes)

    # ARGB through a viewport, at 1.5.
    comp, ctl, cenv, log = comp_at(1.5)
    probes = []
    try:
        pr, i = opened(ctl, cenv, "toplevel 300 200 ff3355aa fractional", probes)
        pr("view 0 0 450 300 300 200 450 300")
        rows = settled(ctl)
        err = corner_error(rows, byid(ctl, i), 1.5, "tl", C1)
        check(err <= 4, f"{renderer} at 1.5: an ARGB buffer through a viewport is cut: largest difference {err} of 255 (T377 ARGB)")
        has = pr("has wp_single_pixel_buffer_manager_v1")
        check(has == "no", f"{renderer}: wp_single_pixel_buffer is not offered: {has} (T377 single pixel)")
    finally:
        finish(comp, log, probes)

    # No painter: nothing to wait for, the corners are round.
    comp, ctl, cenv, log = comp_at(1, painter=False)
    probes = []
    try:
        pr, i = opened(ctl, cenv, "toplevel 300 200 3355aa", probes)
        rows = settled(ctl)
        w = byid(ctl, i)
        # (The shadow made in code lies under the corner: only the curve's
        # outside is looked at, 2 pixels in.)
        got = pixel(rows, w["x"] + 2, w["y"] + 2)
        check(not close(got, C1, 40) and close(pixel(rows, w["x"] + 12, w["y"] + 12), C1) and drawn(ctl, i) == R,
              f"{renderer}: with no painter the corners are round: {got} 2 pixels in, radius_drawn {drawn(ctl, i)} (T563)")
    finally:
        finish(comp, log, probes)


def stuck(renderer, target, work):
    """D202 point 2: a window whose app is not answering is darkened, with a
    spinner, and moves from anywhere in it (not fullscreen); with the styled
    test painter, without a painter, and with reduced motion. Each check
    names its point."""
    rt = os.path.join(work, renderer + "-stuck")
    os.mkdir(rt, 0o700)
    comp_pid = [0]
    run_cenv = [None]
    run_log = [None]
    tp = os.path.abspath(os.path.join(target, "examples", "test-painter"))
    BAR, BACK, C1, ACTIVE = 28, (40, 46, 58), (0x33, 0x55, 0xaa), (0x33, 0x66, 0xcc)
    DARK = tuple(round(c * 0.65) for c in C1)

    def run_one(name, body, painter=True, extra_env=None):
        # The popup grab's debug lines (T357): what S1 is judged on, printed when it fails.
        env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_PING_MS": "600",
               "ROUGE_COMPOSITOR_LOG": "warn,rouge_compositor=info,rouge_compositor::popup_grab=debug", **(extra_env or {})}
        extra = ("--no-shell-folders",) + (("--shell", f"{tp} --set s --styled") if painter else ())
        comp, ctl, cenv, log = start(renderer, target, rt, name, env, extra)
        comp_pid[0] = comp.pid
        run_cenv[0] = cenv
        run_log[0] = os.path.join(rt, name + ".log")
        probes = []

        def new(mode=None, rgb="3355aa"):
            pr = Probe(target, cenv)
            probes.append(pr)
            before = {w["id"] for w in ask(ctl, {"cmd": "windows"})["windows"]}
            pr(f"toplevel 300 200 {rgb}")
            i = next(w["id"] for w in ask(ctl, {"cmd": "windows"})["windows"] if w["id"] not in before)
            if mode == "server":
                pr("decoration server")
            pr("frame 500")
            return pr, i

        try:
            body(ctl, new)
        finally:
            for pr in probes:
                pr.close()
            stop(comp, log)

    def pic(ctl):
        return png_rgba(ask(ctl, {"cmd": "picture"})["png"])[2]

    def byid(ctl, i):
        return next(w for w in ask(ctl, {"cmd": "windows"})["windows"] if w["id"] == i)

    def near(a, b, tol=4):
        return all(abs(x - y) <= tol for x, y in zip(a[:3], b[:3]))

    def ring(rows, cx, cy, r=10):
        """The pixels on a circle round the spinner's centre, for comparing phases."""
        return [pixel(rows, int(cx + r * math.cos(k * math.tau / 24)), int(cy + r * math.sin(k * math.tau / 24))) for k in range(24)]

    def park(ctl):
        """The pointer out of the pictures' way (it is drawn)."""
        ask(ctl, {"cmd": "test_motion", "x": 795, "y": 5})

    def stop_answering(ctl, pr, i):
        """The probe stops reading; a press pings it; marked within the delay."""
        pr("freeze")
        w = byid(ctl, i)
        ask(ctl, {"cmd": "test_click", "x": w["x"] + 150, "y": w["y"] + 100})
        park(ctl)
        return wait_for(lambda: byid(ctl, i).get("answering") is False, 3)

    def main(ctl, new):
        name = renderer
        # A window that draws itself: darkened whole, with a turning spinner.
        p1, i1 = new()
        b0 = int(p1("pointer").split()[3])
        w = byid(ctl, i1)
        x, y = w["x"], w["y"]
        cx, cy = x + 150, y + 100
        marked = stop_answering(ctl, p1, i1)
        ok = wait_for(lambda: near(pixel(pic(ctl), x + 20, y + 20), DARK), 2)
        rows = pic(ctl)
        spin = [p for p in ring(rows, cx, cy) if not near(p, DARK)]
        check(marked and ok and len(spin) >= 6,
              f"{name}: a window whose app stops answering is darkened ({pixel(rows, x + 20, y + 20)}, {DARK} wanted) and has a spinner at its centre "
              f"({len(spin)} of 24 points round it not the layer) (D202 2, look)")
        # The painter's sheet, once it has come (the still ring until then).
        wait_for(lambda: any(p[0] > 0xf0 for p in ring(pic(ctl), cx, cy)), 3)
        r1 = ring(pic(ctl), cx, cy)
        time.sleep(0.2)
        r2 = ring(pic(ctl), cx, cy)
        check(r1 != r2, f"{name}: the spinner turns: two pictures 200 ms apart differ round it (D202 2, spinner)")
        # Keys still go to the app and queue; a press and a drag anywhere in
        # it move it, and the app sees no button.
        for c in (30, 31, 32):
            ask(ctl, {"cmd": "test_key", "code": c})
        ask(ctl, {"cmd": "test_drag", "x": x + 40, "y": y + 150, "to_x": x + 140, "to_y": y + 200})
        park(ctl)
        moved = byid(ctl, i1)
        check((moved["x"], moved["y"]) == (x + 100, y + 50),
              f"{name}: a drag from anywhere in it moves it: {(x, y)} -> {(moved['x'], moved['y'])} (D202 2, move)")
        p1("thaw")
        back = wait_for(lambda: byid(ctl, i1).get("answering") is True, 2)
        mx, my = moved["x"], moved["y"]
        clear = wait_for(lambda: near(pixel(pic(ctl), mx + 20, my + 20), C1) and near(pixel(pic(ctl), mx + 150, my + 100), C1), 1.5)
        b1 = int(p1("pointer").split()[3])
        keys = p1("keys")
        check(back and clear, f"{name}: when it reads again the layer and the spinner are gone within a second (D202 2, back)")
        check(b1 - b0 == 2 and keys.startswith("keys 3 "),
              f"{name}: the app got only the press that pinged it (buttons {b1 - b0}, 2 wanted), and the three keys typed meanwhile ({keys}) (D202 2, input)")
        p1.close()
        time.sleep(0.2)
        # A server-framed window: the content darkened, the bar not.
        p2, i2 = new("server")
        marked = stop_answering(ctl, p2, i2)
        w = byid(ctl, i2)
        x, y = w["x"], w["y"]
        ok = wait_for(lambda: near(pixel(pic(ctl), x + 20, y + 20), DARK), 2)
        rows = pic(ctl)
        bar = pixel(rows, x + w["width"] - 4, y - BAR // 2)
        check(marked and ok and near(bar, ACTIVE), f"{name}: a server-framed window: its content darkened, its bar live ({bar}) (D202 2, look)")
        # The bar still moves it, as before.
        ask(ctl, {"cmd": "test_drag", "x": x + 100, "y": y - 14, "to_x": x + 60, "to_y": y + 16})
        park(ctl)
        check((byid(ctl, i2)["x"], byid(ctl, i2)["y"]) == (x - 40, y + 30), f"{name}: and its bar moves it (D202 2, move)")
        p2("thaw")
        wait_for(lambda: byid(ctl, i2).get("answering") is True, 2)
        p2.close()
        time.sleep(0.2)
        # A rounded window: its corners darkened as the rest.
        p3, i3 = new()
        ask(ctl, {"cmd": "test_radius", "id": i3, "radius": 12})
        p3("frame 500")
        marked = stop_answering(ctl, p3, i3)
        w = byid(ctl, i3)
        x, y = w["x"], w["y"]
        ok = wait_for(lambda: near(pixel(pic(ctl), x + 20, y + 20), DARK), 2)
        corner = pixel(pic(ctl), x + 6, y + 6)
        check(marked and ok and near(corner, DARK), f"{name}: a rounded window's corners are darkened as the rest: {corner} (D202 2, look)")
        p3("thaw")
        wait_for(lambda: byid(ctl, i3).get("answering") is True, 2)
        p3.close()
        time.sleep(0.2)
        # A translucent rounded window: its corners darkened as its body
        # (the layer over them, its opacity included; D202 reading, Astra 8).
        p3, i3 = new(rgb="80ffffff")
        ask(ctl, {"cmd": "test_radius", "id": i3, "radius": 12})
        p3("frame 500")
        marked = stop_answering(ctl, p3, i3)
        w = byid(ctl, i3)
        x, y = w["x"], w["y"]
        time.sleep(0.3)
        rows = pic(ctl)
        corner, body = pixel(rows, x + 6, y + 6), pixel(rows, x + 20, y + 20)
        check(marked and near(corner, body), f"{name}: a translucent rounded window's corners darkened as its body: corner {corner}, body {body} (D202 reading, Astra 8)")
        p3("thaw")
        wait_for(lambda: byid(ctl, i3).get("answering") is True, 2)
        p3.close()
        time.sleep(0.2)
        # Maximized: the drag takes it out at its first motion; fullscreen:
        # nothing moves.
        p4, i4 = new()
        p4("maximize")
        p4("frame 500")
        marked = stop_answering(ctl, p4, i4)
        ask(ctl, {"cmd": "test_drag", "x": 400, "y": 300, "to_x": 450, "to_y": 330})
        m = (byid(ctl, i4).get("mode") or {}).get("mode")
        check(marked and m == "normal", f"{name}: a maximized window whose app is not answering is taken out by a drag in it: {m} (D202 2, maximized)")
        p4("thaw")
        wait_for(lambda: byid(ctl, i4).get("answering") is True, 2)
        p4.close()
        time.sleep(0.2)
        p5, i5 = new()
        p5("fullscreen on")
        p5("frame 500")
        marked = stop_answering(ctl, p5, i5)
        w0 = byid(ctl, i5)
        ask(ctl, {"cmd": "test_drag", "x": 400, "y": 300, "to_x": 450, "to_y": 330})
        w1 = byid(ctl, i5)
        check(marked and (w1.get("mode") or {}).get("mode") == "fullscreen" and (w0["x"], w0["y"]) == (w1["x"], w1["y"]),
              f"{name}: a fullscreen one: nothing moves: {(w1.get('mode') or {}).get('mode')} (D202 2, fullscreen)")
        p5("thaw")
        wait_for(lambda: byid(ctl, i5).get("answering") is True, 2)

    run_one(renderer + "-stuck", main)

    def fallback(ctl, new):
        name = renderer
        p1, i1 = new()
        marked = stop_answering(ctl, p1, i1)
        w = byid(ctl, i1)
        x, y = w["x"], w["y"]
        cx, cy = x + 150, y + 100
        ok = wait_for(lambda: near(pixel(pic(ctl), x + 20, y + 20), DARK), 2)
        rows = pic(ctl)
        r1 = ring(rows, cx, cy, 9)
        time.sleep(0.2)
        r2 = ring(pic(ctl), cx, cy, 9)
        light = [p for p in r1 if p[0] > 0x90]
        check(marked and ok and len(light) >= 20 and r1 == r2,
              f"{name}: with no painter, the darkening, and a still ring drawn in code ({len(light)} of 24 light) (D202 2, fallback)")
        p1("thaw")

    run_one(renderer + "-stuck-np", fallback, painter=False)

    def reduced(ctl, new):
        name = renderer
        p1, i1 = new()
        marked = stop_answering(ctl, p1, i1)
        w = byid(ctl, i1)
        x, y = w["x"], w["y"]
        cx, cy = x + 150, y + 100
        wait_for(lambda: near(pixel(pic(ctl), x + 20, y + 20), DARK), 2)
        # The painter's sheet, once it has come.
        wait_for(lambda: any(p[0] > 0xf0 for p in ring(pic(ctl), cx, cy)), 3)
        r1 = ring(pic(ctl), cx, cy)
        time.sleep(0.2)
        r2 = ring(pic(ctl), cx, cy)
        check(marked and r1 == r2 and any(p[0] > 0xf0 for p in r1), f"{name}: with reduced motion the spinner holds one phase (D202 2, reduced motion)")
        p1("thaw")

    run_one(renderer + "-stuck-rm", reduced, extra_env={"ROUGE_REDUCED_MOTION": "1"})

    def many(ctl, new):
        # One client with two hundred windows that stops answering (S4):
        # all marked; one copy of the spinner a frame, whatever their
        # number; the frame time within the usual bound; all unmarked at
        # its pong.
        name = renderer
        p1, i1 = new()
        r = p1("extra 199 120 90 5533aa", timeout=90)
        ws = ask(ctl, {"cmd": "windows"})["windows"]
        marked = stop_answering(ctl, p1, i1)
        ok = wait_for(lambda: all(w.get("answering") is False for w in ask(ctl, {"cmd": "windows"})["windows"]), 3)
        check(r == "extras 199" and len(ws) == 200 and marked and ok,
              f"{name}: one client's two hundred windows are all marked when it stops answering: {r}, {len(ws)} windows (D202 2, S4)")
        time.sleep(0.3)
        f0 = ask(ctl, {"cmd": "frames"})["frames"]
        time.sleep(0.5)
        f1 = ask(ctl, {"cmd": "frames"})["frames"]
        # Frames prepared: drawn, or found with nothing to draw.
        drawn = (f1["drawn"] + f1["empty"]) - (f0["drawn"] + f0["empty"])
        copies = f1.get("spinner_copies", 0) - f0.get("spinner_copies", 0)
        check(drawn > 0 and copies <= drawn,
              f"{name}: one copy of the spinner a frame at most, whatever the number of windows: {copies} copies in {drawn} frames (D202 2, S4)")
        ask(ctl, {"cmd": "bench", "frames": 10}, timeout=60)
        a = cpu_sample(comp_pid[0])
        ms = sorted(ask(ctl, {"cmd": "bench", "frames": 100}, timeout=60)["ms"])
        b = cpu_sample(comp_pid[0])
        judge_frames(name, FRAME_P95_BOUND_MS[renderer], "two hundred stuck windows", ms, a, b, "D202 2, S4")
        p1("thaw")
        back = wait_for(lambda: all(w.get("answering") is not False for w in ask(ctl, {"cmd": "windows"})["windows"]), 3)
        check(back, f"{name}: and all two hundred unmarked at its pong (D202 2, S4)")

    run_one(renderer + "-stuck-many", many)

    def review(ctl, new):
        # The outside reading's points on the stuck state (S1 to S8).
        name = renderer
        # Frames prepared (drawn, or with nothing to draw): what the
        # spinner's timer costs.
        frames_now = lambda: (lambda f: f["drawn"] + f["empty"])(ask(ctl, {"cmd": "frames"})["frames"])  # noqa: E731

        # S1, a grab held when it becomes stuck: a popup grabbed after a
        # click; the client stops answering (a key pings it): its popup is
        # dismissed, the grab ends, and a drag moves the window.
        p1, i1 = new()
        w = byid(ctl, i1)
        x, y = w["x"], w["y"]
        ask(ctl, {"cmd": "test_click", "x": x + 150, "y": y + 100})
        log_at = os.path.getsize(run_log[0])
        r = p1("popup 100 60 22aa22 grab last")
        if r != "ok done 0":
            with open(run_log[0], errors="replace") as f:
                f.seek(log_at)
                print("    S1, the compositor's log as the popup opened:\n      " + "\n      ".join(f.read().splitlines()[-20:]), flush=True)
        d0 = p1("popup-done").split()[1]
        p1("nopong on")
        time.sleep(1.1)
        ask(ctl, {"cmd": "test_key", "code": 30})
        marked = wait_for(lambda: byid(ctl, i1).get("answering") is False, 3)
        d1 = p1("popup-done").split()[1]
        kf = p1("kfocus")
        check(marked and kf == "kfocus main", f"{name}: the popup grab ended, the keyboard is back on the popup's toplevel: {kf} (pass 2, fault 8)")
        # The very first press after the timeout, with no motion between,
        # is the frame's: it moves the window.
        ask(ctl, {"cmd": "test_button", "x": x + 150, "y": y + 100, "state": "press", "still": True})
        ask(ctl, {"cmd": "test_motion", "x": x + 210, "y": y + 130})
        ask(ctl, {"cmd": "test_button", "x": x + 210, "y": y + 130, "state": "release", "still": True})
        m = byid(ctl, i1)
        check(r == "ok done 0" and marked and d1 == str(int(d0) + 1) and (m["x"] - x, m["y"] - y) == (60, 30),
              f"{name}: a client holding a popup grab that stops answering: its popup dismissed ({r}, done {d0} -> {d1}) and the first press, with no motion before it, moves its window by {(m['x'] - x, m['y'] - y)} (S1, pass 2 fault 1)")
        # S1, a grab asked while stuck, with the serial of a key it was sent.
        p1("popup-destroy")
        ask(ctl, {"cmd": "test_key", "code": 30})
        refused = lambda: sum(1 for l in open(run_log[0], errors="replace") if "popup grab refused: its client is not answering" in l)  # noqa: E731
        n0 = refused()
        r2 = p1("popup 100 60 22aa22 grab last")
        n1 = refused()
        check(r2.startswith("ok done ") and int(r2.split()[2]) >= 1 and n1 == n0 + 1, f"{name}: a stuck client is refused a popup grab: {r2}, refusals logged {n1 - n0} (S1)")
        # A popup made while stuck, with no grab: dismissed at once.
        p1("popup-destroy")
        d0 = int(p1("popup-done").split()[1])
        r3 = p1("popup 100 60 22aa22")
        wait_for(lambda: int(p1("popup-done").split()[1]) > d0, 1)
        d1 = int(p1("popup-done").split()[1])
        check(r3 == "ok" and d1 == d0 + 1, f"{name}: a popup a stuck client makes is dismissed at once: {r3}, done {d0} -> {d1} (pass 2, fault 6)")
        p1.close()
        wait_for(lambda: not ask(ctl, {"cmd": "windows"})["windows"], 3)

        # S1 and pass 2 fault 1, a drag and drop: a client that started
        # one, the button held, stops answering: the drag is cancelled, and
        # the first press after the release, with no motion, moves its window.
        pd, i_d = new()
        w = byid(ctl, i_d)
        x, y = w["x"], w["y"]
        pd("nopong on")
        b0 = int(pd("pointer").split()[3])
        ask(ctl, {"cmd": "test_button", "x": x + 150, "y": y + 100, "state": "press"})
        # The press's serial read by the probe before it starts the drag.
        wait_for(lambda: int(pd("pointer").split()[3]) > b0, 2)
        r = pd("drag")
        marked = wait_for(lambda: byid(ctl, i_d).get("answering") is False, 4)
        c = pd("drag-cancelled")
        ask(ctl, {"cmd": "test_button", "x": x + 150, "y": y + 100, "state": "release", "still": True})
        ask(ctl, {"cmd": "test_button", "x": x + 150, "y": y + 100, "state": "press", "still": True})
        ask(ctl, {"cmd": "test_motion", "x": x + 190, "y": y + 120})
        ask(ctl, {"cmd": "test_button", "x": x + 190, "y": y + 120, "state": "release", "still": True})
        m = byid(ctl, i_d)
        check(r == "ok" and marked and c == "cancelled 1" and (m["x"] - x, m["y"] - y) == (40, 20),
              f"{name}: a client that started a drag and drop stops answering: the drag cancelled ({c}) and the first press moves its window by {(m['x'] - x, m['y'] - y)} (S1, pass 2 fault 1)")
        pd.close()
        wait_for(lambda: not ask(ctl, {"cmd": "windows"})["windows"], 3)

        # Pass 2, fault 6: a move asked while stuck, with a press held since
        # before, is refused.
        pm, im = new()
        w = byid(ctl, im)
        x, y = w["x"], w["y"]
        pm("nopong on")
        b0 = int(pm("pointer").split()[3])
        ask(ctl, {"cmd": "test_button", "x": x + 150, "y": y + 100, "state": "press"})
        seen = wait_for(lambda: int(pm("pointer").split()[3]) > b0, 2)
        marked = wait_for(lambda: byid(ctl, im).get("answering") is False, 4)
        r = pm("move")
        ask(ctl, {"cmd": "test_motion", "x": x + 190, "y": y + 130})
        ask(ctl, {"cmd": "test_button", "x": x + 190, "y": y + 130, "state": "release", "still": True})
        m = byid(ctl, im)
        check(seen and marked and (m["x"], m["y"]) == (x, y), f"{name}: a move a stuck client asks with a press held since before is refused: moved by {(m['x'] - x, m['y'] - y)} (pass 2, fault 6)")
        pm.close()
        wait_for(lambda: not ask(ctl, {"cmd": "windows"})["windows"], 3)

        # Pass 2, fault 3: a client's move ended at the stuck moment leaves
        # nothing behind: when its window unmaps later, another client's
        # grab (a press held on it) is kept.
        pa, ia = new()
        w = byid(ctl, ia)
        x, y = w["x"], w["y"]
        pa("nopong on")
        b0 = int(pa("pointer").split()[3])
        ask(ctl, {"cmd": "test_button", "x": x + 150, "y": y + 100, "state": "press"})
        wait_for(lambda: int(pa("pointer").split()[3]) > b0, 2)
        r = pa("move")
        marked = wait_for(lambda: byid(ctl, ia).get("answering") is False, 4)
        ask(ctl, {"cmd": "test_button", "x": x + 150, "y": y + 100, "state": "release", "still": True})
        pz = Probe(target, run_cenv[0])
        probes_extra.append(pz)
        pz("toplevel 700 500 777777")
        pz("frame 300")
        wz = ask(ctl, {"cmd": "windows"})["windows"][-1]
        ask(ctl, {"cmd": "test_button", "x": wz["x"] + 20, "y": wz["y"] + 20, "state": "press"})
        pa("unmap")
        time.sleep(0.2)
        ask(ctl, {"cmd": "test_motion", "x": SIZE[0] - 5, "y": SIZE[1] - 5})
        at = [int(v) for v in pz("pointer").split()[5:7]]
        ask(ctl, {"cmd": "test_button", "x": SIZE[0] - 5, "y": SIZE[1] - 5, "state": "release", "still": True})
        check(r == "ok" and marked and at[0] > wz["width"] and at[1] > wz["height"],
              f"{name}: a stuck client's move ended, its window unmapped later: another client's held press keeps its grab (motion outside reaches it at {at}) (pass 2, fault 3)")
        pz.close()
        pa.close()
        wait_for(lambda: not ask(ctl, {"cmd": "windows"})["windows"], 3)

        # Pass 2, fault 2: the bind a ping went through destroyed: the next
        # act on the connection's other window pings it through its own,
        # and it answers.
        pb, ib = new()
        r = pb("extra 1 200 120 aa5533 newbind")
        wb = byid(ctl, ib)
        other = next(w for w in ask(ctl, {"cmd": "windows"})["windows"] if w["id"] != ib)
        pb("nopong on")
        # Its top left corner: the other window, newer, is over its middle.
        # The click's ping reaches the probe when the compositor next
        # flushes: it is waited for (to a bound) before its bind is
        # destroyed, and so is the second ping (T355).
        pings_b = lambda: int(pb("pings").split()[1])  # noqa: E731
        before = pings_b()
        ask(ctl, {"cmd": "test_click", "x": wb["x"] + 10, "y": wb["y"] + 10})
        wait_for(lambda: pings_b() > before, 3)
        n0 = pings_b()
        d = pb("drop-main")
        pb("nopong off")
        time.sleep(1.1)
        other = byid(ctl, other["id"])
        ask(ctl, {"cmd": "test_click", "x": other["x"] + 100, "y": other["y"] + 60})
        time.sleep(0.3)
        wait_for(lambda: pings_b() > n0, 3)
        n1 = pings_b()
        time.sleep(3.2)
        ans = byid(ctl, other["id"]).get("answering")
        check(r == "extras 1" and d == "ok" and n1 == n0 + 1 and ans is not False,
              f"{name}: the bind of a ping destroyed: the other window is pinged through its own ({n0} -> {n1}) and answers ({ans}) (pass 2, fault 2)")
        pb.close()
        wait_for(lambda: not ask(ctl, {"cmd": "windows"})["windows"], 3)

        # Pass 2, fault 7: a client gone before its ping's timeout: nothing
        # is said.
        said = lambda: sum(1 for l in open(run_log[0], errors="replace") if "did not answer a ping" in l)  # noqa: E731
        pg, ig = new()
        wg = byid(ctl, ig)
        pg("nopong on")
        n0 = said()
        ask(ctl, {"cmd": "test_click", "x": wg["x"] + 150, "y": wg["y"] + 100})
        pg.close()
        time.sleep(3.6)
        n1 = said()
        check(n1 == n0, f"{name}: a client gone before its ping's timeout: nothing said ({n1 - n0} lines) (pass 2, fault 7)")
        wait_for(lambda: not ask(ctl, {"cmd": "windows"})["windows"], 3)

        # S2: a move request with a serial of nothing sends no ping.
        p9, i9 = new()
        n0 = int(p9("pings").split()[1])
        p9("move-serial 0")
        time.sleep(0.2)
        n1 = int(p9("pings").split()[1])
        check(n1 == n0, f"{name}: a move request with a serial of no press sends no ping: pings {n0} -> {n1} (S2)")
        p9.close()
        wait_for(lambda: not ask(ctl, {"cmd": "windows"})["windows"], 3)

        # S3: two binds of xdg_wm_base on one connection are one client:
        # stuck together.
        p2, i2 = new()
        r = p2("extra 1 200 120 aa5533 newbind")
        other = [w["id"] for w in ask(ctl, {"cmd": "windows"})["windows"] if w["id"] != i2]
        marked = stop_answering(ctl, p2, i2)
        both = wait_for(lambda: all(byid(ctl, k).get("answering") is False for k in other), 2)
        check(r == "extras 1" and marked and len(other) == 1 and both,
              f"{name}: a window on a second xdg_wm_base of the same connection is marked with the first: {r}, {[(k, byid(ctl, k).get('answering')) for k in other]} (S3)")
        p2("thaw")
        p2("frame 300")
        p2.close()
        wait_for(lambda: not ask(ctl, {"cmd": "windows"})["windows"], 3)

        # S5: a stuck window under another window still turns its spinner:
        # frames keep being drawn.
        p3, i3 = new()
        marked = stop_answering(ctl, p3, i3)
        p4 = Probe(target, run_cenv[0])
        probes_extra.append(p4)
        p4("toplevel 700 500 777777")
        p4("frame 300")
        park(ctl)
        time.sleep(0.3)
        n0 = frames_now()
        time.sleep(0.5)
        n1 = frames_now()
        check(marked and n1 - n0 >= 10, f"{name}: a stuck window covered by another keeps its spinner turning: {n1 - n0} frames in 0.5 s (S5)")
        p4.close()
        p3("thaw")
        p3("frame 300")
        p3.close()
        wait_for(lambda: not ask(ctl, {"cmd": "windows"})["windows"], 3)

        # S6: a popup the stuck client put over its bar does not take the
        # press meant for the close button.
        p5, i5 = new("server")
        w = byid(ctl, i5)
        x, y = w["x"], w["y"]
        marked = stop_answering(ctl, p5, i5)
        p5("nopong on")
        p5("thaw")
        r = p5(f"popup-at 5 -24 120 {BAR} 22aa22")
        cx, cy = x + 15, y - BAR // 2
        ask(ctl, {"cmd": "test_click", "x": cx, "y": cy})
        m = byid(ctl, i5)
        logged = wait_for(lambda: any("not answering" in l and "close" in l for l in open(run_log[0], errors="replace")), 2)
        check(marked and r == "ok" and logged and (m["x"], m["y"]) == (x, y),
              f"{name}: a press on the close button of a stuck window with its popup over the bar is the button's (close only logged: {logged}; moved by {(m['x'] - x, m['y'] - y)}) (S6)")
        p5.close()
        wait_for(lambda: not ask(ctl, {"cmd": "windows"})["windows"], 3)
        # The same for a shaped window's own controls (pass 2, fault 4).
        ps, i_s = new()
        ps("shape controls 10 20")
        ps("shape commit")
        w = byid(ctl, i_s)
        x, y = w["x"], w["y"]
        marked = stop_answering(ctl, ps, i_s)
        ps("nopong on")
        ps("thaw")
        r = ps("popup-at 0 0 120 40 22aa22")
        n0 = sum(1 for l in open(run_log[0], errors="replace") if "not answering" in l and "close" in l)
        ask(ctl, {"cmd": "test_click", "x": x + 16, "y": y + 26})
        m = byid(ctl, i_s)
        logged = wait_for(lambda: sum(1 for l in open(run_log[0], errors="replace") if "not answering" in l and "close" in l) > n0, 2)
        check(marked and r == "ok" and logged and (m["x"], m["y"]) == (x, y),
              f"{name}: a press on a stuck shaped window's close with its popup over the controls is the button's (close logged: {logged}; moved by {(m['x'] - x, m['y'] - y)}) (pass 2, fault 4)")
        ps.close()
        wait_for(lambda: not ask(ctl, {"cmd": "windows"})["windows"], 3)

        # S7: the spinner clipped to a small window, none on a tiny one and
        # no frames for it.
        p6 = Probe(target, run_cenv[0])
        probes_extra.append(p6)
        p6("toplevel 24 24 3355aa")
        p6("frame 300")
        w6 = ask(ctl, {"cmd": "windows"})["windows"][-1]
        p6("freeze")
        ask(ctl, {"cmd": "test_click", "x": w6["x"] + 12, "y": w6["y"] + 12})
        park(ctl)
        marked = wait_for(lambda: byid(ctl, w6["id"]).get("answering") is False, 3)
        time.sleep(0.3)
        rows = pic(ctl)
        outside = [pixel(rows, w6["x"] - 3, w6["y"] + 12), pixel(rows, w6["x"] + 27, w6["y"] + 12), pixel(rows, w6["x"] + 12, w6["y"] - 3)]
        check(marked and all(near(p, BACK) for p in outside),
              f"{name}: the spinner of a 24-point window stays inside it: around it {outside} (S7)")
        p6.close()
        wait_for(lambda: not ask(ctl, {"cmd": "windows"})["windows"], 3)
        p7 = Probe(target, run_cenv[0])
        probes_extra.append(p7)
        p7("toplevel 12 12 3355aa")
        p7("frame 300")
        w7 = ask(ctl, {"cmd": "windows"})["windows"][-1]
        p7("freeze")
        ask(ctl, {"cmd": "test_click", "x": w7["x"] + 6, "y": w7["y"] + 6})
        park(ctl)
        marked = wait_for(lambda: byid(ctl, w7["id"]).get("answering") is False, 3)
        time.sleep(0.3)
        rows = pic(ctl)
        n0 = frames_now()
        time.sleep(0.5)
        n1 = frames_now()
        around = [pixel(rows, w7["x"] - 3, w7["y"] + 6), pixel(rows, w7["x"] + 15, w7["y"] + 6)]
        check(marked and all(near(p, BACK) for p in around) and n1 - n0 <= 2,
              f"{name}: a 12-point window gets no spinner and asks no frames: around it {around}, {n1 - n0} frames in 0.5 s (S7)")
        p7.close()
        wait_for(lambda: not ask(ctl, {"cmd": "windows"})["windows"], 3)
        # A rounded window smaller than the spinner: none (it would reach
        # into the cut corners), and no frames for it (D202 reading, F8).
        p7 = Probe(target, run_cenv[0])
        probes_extra.append(p7)
        p7("toplevel 24 24 3355aa")
        w7 = ask(ctl, {"cmd": "windows"})["windows"][-1]
        ask(ctl, {"cmd": "test_radius", "id": w7["id"], "radius": 12})
        p7("frame 300")
        p7("freeze")
        ask(ctl, {"cmd": "test_click", "x": w7["x"] + 12, "y": w7["y"] + 12})
        park(ctl)
        marked = wait_for(lambda: byid(ctl, w7["id"]).get("answering") is False, 3)
        time.sleep(0.3)
        n0 = frames_now()
        time.sleep(0.5)
        n1 = frames_now()
        check(marked and n1 - n0 <= 2, f"{name}: a rounded window smaller than the spinner gets none: {n1 - n0} frames in 0.5 s (D202 reading, F8)")
        p7.close()
        wait_for(lambda: not ask(ctl, {"cmd": "windows"})["windows"], 3)

        # S8: with another button held (on a frame part that takes no
        # grab: a minimize button), a press on a stuck window's content
        # moves neither a self-framed nor a server-framed window.
        p0, i0 = new("server")
        w0 = byid(ctl, i0)
        for mode in (None, "server"):
            p8, i8 = new(mode)
            w = byid(ctl, i8)
            x, y = w["x"], w["y"]
            marked = stop_answering(ctl, p8, i8)
            ask(ctl, {"cmd": "test_button", "x": w0["x"] + 35, "y": w0["y"] - 14, "state": "press", "button": 0x111})
            px, py = x + w["width"] - 10, y + w["height"] - 10
            ask(ctl, {"cmd": "test_button", "x": px, "y": py, "state": "press"})
            ask(ctl, {"cmd": "test_motion", "x": px + 40, "y": py + 30})
            ask(ctl, {"cmd": "test_button", "x": px + 40, "y": py + 30, "state": "release"})
            ask(ctl, {"cmd": "test_button", "x": px + 40, "y": py + 30, "state": "release", "button": 0x111})
            m = byid(ctl, i8)
            check(marked and (m["x"], m["y"]) == (x, y),
                  f"{name}: with another button held, a press on a stuck {'server-framed' if mode else 'self-framed'} window moves it by {(m['x'] - x, m['y'] - y)} (S8: neither)")
            p8("thaw")
            p8("frame 300")
            p8.close()
            wait_for(lambda: len(ask(ctl, {"cmd": "windows"})["windows"]) == 1, 3)

    probes_extra = []
    try:
        run_one(renderer + "-stuck-review", review)
    finally:
        for p in probes_extra:
            p.close()


def first_place(renderer, target, work):
    """A new window's first place (T299, found on the first image), never
    held back: a window that fits is placed with its whole frame, bar
    included, inside the usable area and never resized; one that does not
    is shown at once at the area's top left (8 points in where there is
    room) and sent one configure for the fitted size, each side on its
    own. Bounds are told at the first configure, the bar counted."""
    rt = os.path.join(work, renderer + "-place")
    os.mkdir(rt, 0o700)
    name = renderer
    sock = os.path.join(rt, "shell.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(sock)
    listener.listen(2)
    probe = os.path.join(target, "examples", "probe-client")
    env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1"}
    comp, ctl, cenv, log = start(renderer, target, rt, renderer + "-place", env, ("--no-shell-folders", "--shell", f"{probe} --connect {sock}"))
    probes = []
    BAR, STRIP, M = 28, 60, 8
    UH = SIZE[1] - STRIP

    def wins():
        # Shown windows only.
        return [w for w in ask(ctl, {"cmd": "windows"})["windows"] if w.get("mapped")]

    def top(w):
        return w["y"] - (BAR if w.get("decorated") else 0)

    def inside(w, h=UH):
        return w["x"] >= 0 and top(w) >= 0 and w["x"] + w["width"] <= SIZE[0] and w["y"] + w["height"] <= h

    def new(w, h, flags=""):
        pr = Probe(target, cenv)
        probes.append(pr)
        before = {x["id"] for x in wins()}
        pr(f"toplevel {w} {h} 3355aa {flags}".strip())
        return pr, before

    def newest(before):
        return next((x for x in wins() if x["id"] not in before), None)

    def rect(w):
        return w and (w["x"], top(w), w["width"], w["height"])

    def close_all():
        for p in probes:
            p.close()
        probes.clear()
        wait_for(lambda: not wins(), 3)

    try:
        sh = ShellProbe(listener)
        r = sh(f"layer dock bottom 0 {STRIP} 00aa00 anchor=blr exclusive={STRIP}")
        check(r == f"configured {SIZE[0]} {STRIP}", f"{name}: a bottom strip with an exclusive zone: {r} (place)")

        # Windows that fit: never resized, their frames inside the area,
        # however far the cascade has gone.
        fit = []
        for k in range(4):
            pr, before = new(300, 480)
            fit.append(newest(before))
        pr, before = new(300, 440, "server")
        pr("frame 500")
        fit.append(newest(before))
        check(all(w and (w["width"], w["height"]) == (300, 480) for w in fit[:4]) and fit[4] and (fit[4]["width"], fit[4]["height"]) == (300, 440),
              f"{name}: a window that fits is not resized: {[(w['width'], w['height']) if w else None for w in fit]} (place)")
        check(all(w and inside(w) for w in fit),
              f"{name}: each new window's whole frame, bar included, is inside the usable area (0,0 {SIZE[0]}x{UH}) as the cascade goes on: "
              f"{[rect(w) for w in fit]} (place)")
        close_all()

        # Too tall: shown at once at the area's top left, 8 points in, and
        # asked once for the fitted height; it shrinks when it obeys.
        pr, before = new(300, 700)
        first = newest(before)
        st = pr("states")
        check(first is not None and rect(first) == (M, M, 300, 700) and st.endswith(f"size 300 {UH - 2 * M}"),
              f"{name}: a window taller than the usable area is shown at once at its top left, {M} points in: {rect(first)}; and asked for the fitted size: {st} (place)")
        pr("frame 500")
        w = newest(before)
        check(w is not None and rect(w) == (M, M, 300, UH - 2 * M) and inside(w),
              f"{name}: when it obeys it is inside the area: {rect(w)} (place)")
        # The size asked does not stick: a later configure (another window
        # takes the focus) asks none.
        pr2, before2 = new(200, 100)
        time.sleep(0.2)
        st = pr("states")
        check(st.endswith("size 0 0"), f"{name}: the fitted size does not stick to later configures: {st} (place, N9)")
        close_all()
        # The fitted size stays pending until a configure carrying it is
        # acknowledged: one sent meanwhile for another reason carries it;
        # once acknowledged, later ones do not.
        pr, before = new(300, 700, "nobuffer")
        pr("noack on")
        pr("buffer 300 700")
        time.sleep(0.2)
        pr2, _ = new(200, 100)
        time.sleep(0.2)
        st = pr("states")
        check(st.endswith(f"size 300 {UH - 2 * M}"), f"{name}: a configure sent before the fitted one is acknowledged carries it: {st} (place, pass 2 fault 5)")
        pr("noack off")
        pr("ack-last")
        pr2.close()
        time.sleep(0.3)
        st = pr("states")
        check(st.endswith("size 0 0"), f"{name}: once acknowledged, later configures do not carry it: {st} (place, pass 2 fault 5)")
        close_all()
        # Configures held back: the one that goes out carries the fitted size.
        pr, before = new(300, 700, "nobuffer")
        pr("noack on")
        held = pr("decoration-toggle 70")
        pr("buffer 300 700")
        time.sleep(0.2)
        out = pr("ack-last")
        st = pr("states")
        check(st.endswith(f"size 300 {UH - 2 * M}"), f"{name}: with configures held back, the one that goes out carries the fitted size: {held}, {out}, {st} (place, pass 2 fault 5)")
        pr("noack off")
        close_all()
        # With a server frame the bar counts; a side that fits is not changed.
        pr, before = new(300, 700, "server")
        st = pr("states")
        pr("frame 500")
        w = newest(before)
        check(w is not None and rect(w) == (M, M, 300, UH - 2 * M - BAR) and inside(w),
              f"{name}: with a server frame the bar counts: {rect(w)}, asked {st} (place)")
        close_all()
        pr, before = new(900, 300)
        st = pr("states")
        pr("frame 500")
        w = newest(before)
        check(w is not None and (w["width"], w["height"]) == (SIZE[0] - 2 * M, 300) and (w["x"], w["y"]) == (M, M) and inside(w),
              f"{name}: too wide only: its width fitted, its height kept: {rect(w)}, asked {st} (place)")
        close_all()
        # An app that does not draw the size asked stays as placed.
        pr, before = new(300, 700, "server")
        time.sleep(1.2)
        w = newest(before)
        check(w is not None and rect(w) == (M, M, 300, 700),
              f"{name}: an app that does not draw the size asked stays as placed: {rect(w)} (place)")
        close_all()

        # Bounds: told at the first configure, the usable area less the
        # margin at each end and the bar; an app that keeps within them opens
        # fitted at its first frame, clear of the area's edges (T668).
        pr, before = new(300, 700, "server bounds")
        w = newest(before)
        check(w is not None and w["height"] == UH - 2 * M - BAR and inside(w),
              f"{name}: a client that keeps within its bounds opens fitted at its first frame: {rect(w)} (place, bounds)")
        close_all()
        pr, before = new(900, 700, "bounds")
        w = newest(before)
        check(w is not None and rect(w) == (M, M, SIZE[0] - 2 * M, UH - 2 * M),
              f"{name}: one too big on both sides opens {M} points in from each end of the area: {rect(w)} (place, bounds, both sides)")
        close_all()

        # A geometry of a huge height with a server bar: no overflow.
        pr, before = new(100, 100, "server nobuffer")
        g = pr("geometry 0 0 100 2147483647")
        b = pr("buffer 100 100")
        alive = ask(ctl, {"cmd": "windows"}).get("ok")
        check(alive and g == "ok", f"{name}: a window geometry near i32::MAX with a server bar is placed without overflow: {g}, {b}, alive {alive} (place, N3)")
        close_all()

        # A usable area shorter than the bar: placed on the output.
        sh(f"layer tall top 0 {UH - 10} aa0000 anchor=tlr exclusive={UH - 10}")
        pr, before = new(300, 200, "server")
        w = newest(before)
        check(w is not None and inside(w, SIZE[1]) and w["height"] == 200,
              f"{name}: with a usable area shorter than the bar, a new window is placed on the output: {rect(w)} (place, N8 C)")
        sh("layer-destroy tall")
    finally:
        for p in probes:
            p.close()
        stop(comp, log)
        listener.close()


def own_size(renderer, target, work):
    """T983: a size a client gives its own window lasts, also once a person
    has resized the window or it was taken out of maximized. The size it was
    given then stays in its configures only while it has it: a configure sent
    for another reason (the keyboard comes or goes) does not take it back."""
    rt = os.path.join(work, renderer + "-own-size")
    os.mkdir(rt, 0o700)
    name = renderer
    comp, ctl, cenv, log = start(renderer, target, rt, renderer + "-own", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"}, ("--no-shell-folders",))
    probes = []

    def win(i):
        w = next((w for w in ask(ctl, {"cmd": "windows"})["windows"] if w["id"] == i), None)
        return w and (w["x"], w["y"], w["width"], w["height"])

    def opened(line):
        before = {w["id"] for w in ask(ctl, {"cmd": "windows"})["windows"]}
        pr = Probe(target, cenv)
        probes.append(pr)
        pr(line)
        return pr, next(w["id"] for w in ask(ctl, {"cmd": "windows"})["windows"] if w["id"] not in before)

    try:
        for how, given in (("resized by the person", (360, 240)), ("taken out of maximized", (300, 200))):
            pr, i = opened("toplevel 300 200 3355aa")
            x, y, _, _ = win(i)
            if given == (360, 240):
                ask(ctl, {"cmd": "test_button", "x": x + 100, "y": y + 100, "state": "press"})
                pr("serial")
                pr("resize 10")
                ask(ctl, {"cmd": "test_motion", "x": x + 160, "y": y + 140})
                pr("frame 500")
                ask(ctl, {"cmd": "test_button", "x": x + 160, "y": y + 140, "state": "release"})
            else:
                pr("maximize")
                pr("frame 500")
                pr("unmaximize")
            pr("frame 500")
            # The keyboard goes to another window: the size it was given.
            other, _ = opened("toplevel 60 60 aa5533")
            pr("frame 500")
            r = win(i)
            check(r and r[2:] == given, f"{name}: a window {how} is as it was given, {given}, once the keyboard has left it: {r} (T983 given)")
            # Its client's own size, then the keyboard comes back.
            pr("buffer 240 160")
            other.close()
            probes.remove(other)
            wait_for(lambda: any(w["id"] == i and w["focused"] for w in ask(ctl, {"cmd": "windows"})["windows"]), 3)
            pr("frame 500")
            said, r = pr("states"), win(i)
            check(r and r[2:] == (240, 160) and said.endswith("size 0 0"),
                  f"{name}: a window {how}, then given 240x160 by its own client, keeps that when the keyboard comes back: {r}, the configure {said} (T983 own size)")
            pr.close()
            probes.remove(pr)
            wait_for(lambda: not ask(ctl, {"cmd": "windows"})["windows"], 3)
    finally:
        for p in probes:
            p.close()
        stop(comp, log)


def toolkits(renderer, target, work):
    """T755 (D222): a client's toolkit is known from the files its process has
    mapped, whatever their folder, before its first window's first
    configure, and a finger's scroll is divided by that toolkit's factor
    (docs/toolkits.md), so that every app's content moves as far. A wheel's
    click and a continuous source's scroll are not, and a client that maps
    none of them gets the plain values. A process whose list cannot be read
    in time is unknown: its window waits 100 ms and no more, and nobody else
    waits for it."""
    rt = os.path.join(work, renderer + "-toolkits")
    os.mkdir(rt, 0o700)
    name = f"{renderer}: toolkits"
    clock = [5_000_000_000]
    probes = []

    def app(cenv, *files):
        # Each in a folder of its own, none where a system has it.
        maps = []
        for f in files:
            at = os.path.join(rt, f"some where {len(probes)}", f)
            os.makedirs(os.path.dirname(at), exist_ok=True)
            with open(at, "wb") as out:
                out.write(b"x" * 4096)
            maps.append(at)
        p = Probe(target, dict(cenv, PROBE_MAPS=":".join(maps)) if maps else cenv)
        probes.append(p)
        return p

    def stroke(ctl, dy, n, dx=0.0):
        clock[0] += 1_000_000
        for i, v in enumerate([(dx, dy)] * n + [(0, 0)]):
            clock[0] += 8_000 if i < n else 400_000  # (at rest before they lift: no glide)
            ask(ctl, dict({"cmd": "test_scroll", "source": "finger", "dy": v[1], "time_us": clock[0]}, **({"dx": v[0]} if dx else {})))

    def got(p):
        r = p("scrolled").split()
        p("scrolled-reset")
        return {"h": float(r[1]), "v": float(r[2]), "stops": int(r[4]), "sources": r[9]}

    comp, ctl, cenv, log = start(renderer, target, rt, f"{renderer}-toolkits", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"})
    try:
        ask(ctl, {"cmd": "set_scrolling", "gain": 1, "v_half": 0, "top": 1})
        for files, toolkit, factor in (((), "unknown", 1), (("libgtk-4.so.1",), "gtk4", 2.5), (("libgtk-3.so.0.2404.1",), "gtk3", 300 ** (2 / 3) / 10),
                                       (("libQt6Widgets.so.6",), "qt-widgets", 6), (("libQt6Quick.so.6",), "qt-quick", 1),
                                       (("libgtk-3.so.0", "libxul.so"), "firefox", 4), (("libgtk-3.so.0", "chrome_100_percent.pak"), "chromium", 12),
                                       (("libQt6Quick.so.6", "libQt6Widgets.so.6"), "unknown", 1), (("chrome_100_percent.pak", "libcef.so"), "unknown", 1)):
            p = app(cenv, *files)
            p("toplevel 300 300 3355aa")
            w = window(ctl)
            check(w.get("toolkit") == toolkit, f"{name}: a client that maps {files or 'none of them'} is {w.get('toolkit')} (want {toolkit})")
            ask(ctl, {"cmd": "test_motion", "x": w["x"] + 150, "y": w["y"] + 100})
            p("scrolled-reset")
            stroke(ctl, 6, 10)
            g = got(p)
            # A slow one as well: 200 steps of 0.1, where a step of the
            # protocol (1/256) is a large part of what is sent.
            stroke(ctl, 0.1, 200, dx=0.05)
            s = got(p)
            # (With nothing divided each step is cut to the protocol's, as before T755.)
            down, across = (20, 10) if factor != 1 else (200 * int(0.1 * 256) / 256, 200 * int(0.05 * 256) / 256)
            check(abs(g["v"] * factor - 60) < 0.06 and g["stops"] == 1 and abs(s["v"] * factor - down) < 0.1 and abs(s["h"] * factor - across) < 0.1,
                  f"{name}: {toolkit}: 60 points of a finger move its content by {g['v'] * factor:.2f}, 20 slow ones by {s['v'] * factor:.2f} "
                  f"and 10 across by {s['h'] * factor:.2f}: {g} {s}")
            ask(ctl, {"cmd": "test_scroll", "source": "wheel", "dy": 15, "v120_y": 120})
            wheel = got(p)
            ask(ctl, {"cmd": "test_scroll", "source": "continuous", "dy": 6})
            cont = got(p)
            check(abs(wheel["v"] - 15) < 0.02 and abs(cont["v"] - 6) < 0.02, f"{name}: {toolkit}: a wheel's click and a continuous source untouched: {wheel} {cont}")
            p.close()
            wait_for(lambda: not ask(ctl, {"cmd": "windows"})["windows"], 3)
    finally:
        for p in probes:
            p.close()
        stop(comp, log)

    # Each read a second longer, as one that its process holds.
    probes.clear()
    comp, ctl, cenv, log = start(renderer, target, rt, f"{renderer}-toolkits-slow", {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_TOOLKIT_MS": "1000"})
    try:
        p = app(cenv, "libgtk-4.so.1")
        # (Connected, and the compositor's own start over.)
        p("scrolled")
        wait_for(lambda: ask(ctl, {"cmd": "frames"})["frames"]["drawn"] >= 1, 2.0)
        p.p.stdin.write("toplevel 300 300 3355aa\n")
        p.p.stdin.flush()
        slowest = 0.0
        t0 = time.monotonic()
        while time.monotonic() - t0 < 0.08:
            t = time.monotonic()
            ask(ctl, {"cmd": "info"})
            slowest = max(slowest, time.monotonic() - t)
        p.p.stdout.readline()
        waited = float(p("first-configure"))
        time.sleep(1.2)
        w = window(ctl)
        check(90 <= waited <= 400 and slowest < 0.06 and w.get("toolkit") == "unknown",
              f"{name}: a process that is not read in time: its window waits {waited:.0f} ms (100 at most, and a loaded machine), "
              f"everyone else {slowest * 1000:.0f} ms at most, and it is {w.get('toolkit')} for good, also once the answer is in")
        p("extra 1 200 150 aa5533")
        check(all(x.get("toolkit") == "unknown" for x in ask(ctl, {"cmd": "windows"})["windows"]), f"{name}: its next window does not wait again")
        # More than may be read at once: none is left without its configure.
        many = [app(cenv, "libgtk-4.so.1") for _ in range(40)]
        for m in many:
            m.p.stdin.write("toplevel 60 40 3355aa\n")
            m.p.stdin.flush()
        opened = sum(m.p.stdout.readline().strip() == "ok" for m in many)
        check(opened == 40, f"{name}: 40 clients at once whose processes are not read in time: {opened} get their window")
    finally:
        for p in probes:
            p.close()
        stop(comp, log)


def glides(renderer, target, work):
    """T755 (D222, glide.rs): after a flick in a window of a toolkit we know,
    the compositor goes on scrolling it along our apps' own curve
    (kit/docs/scrolling.md: 681.5 points from 3000 a second), and holds the
    stop back until that is over. What the app gets is read from the probe's
    log, each event with its own time. An app of no known toolkit gets its
    stop at the lift and nothing more. Then what ends a glide: two fingers
    put down (the stop, then the hold), a pinch, a key, a button, a wheel's
    click, the pointer leaving, the window going away; what does not, as in our own apps:
    one finger that rests and then moves the pointer over the window, three
    fingers, a mouse; fingers that scroll on; and a lift too slow to glide."""
    rt = os.path.join(work, renderer + "-glides")
    os.mkdir(rt, 0o700)
    name = f"{renderer}: glides"
    probes, logs = [], [0]
    comp, ctl, cenv, log = start(renderer, target, rt, f"{renderer}-glides", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"})

    def app(mark, colour="3355aa"):
        env = cenv
        if mark:
            at = os.path.join(rt, f"files{len(probes)}", mark)
            os.makedirs(os.path.dirname(at))
            with open(at, "wb") as f:
                f.write(b"x" * 4096)
            env = dict(cenv, PROBE_MAPS=at)
        p = Probe(target, env)
        probes.append(p)
        p(f"toplevel 300 300 {colour}")
        p("hold")
        w = window(ctl)
        point(w)
        return p, w

    def point(w, dx=150, dy=100):
        ask(ctl, {"cmd": "test_motion", "x": w["x"] + dx, "y": w["y"] + dy})

    def stroke(dy=24.0, n=10):
        """The fingers move `n` times, 8 ms apart, and lift 8 ms after the
        last; when they did, in microseconds."""
        t = int(time.monotonic() * 1e6)
        for i in range(n + 1):
            time.sleep(max(0.0, (t + i * 8000) / 1e6 - time.monotonic()))
            ask(ctl, {"cmd": "test_scroll", "source": "finger", "dy": dy if i < n else 0, "time_us": t + i * 8000})
        return t + n * 8000

    def rec(p, what, wait=1.5):
        """What `p` gets of a stroke and what `what(lift)` does after it."""
        logs[0] += 1
        path = os.path.join(rt, f"log{logs[0]}")
        p(f"log {path}")
        lift = stroke()
        what(lift)
        time.sleep(max(0.0, lift / 1e6 + wait - time.monotonic()))
        p("log-stop")
        with open(path) as f:
            return lift, [json.loads(l) for l in f][1:]

    def after(events, lift):
        """The glide of a log: its steps (seconds after the lift, content's
        points so far) and the times of its stops."""
        steps, stops, y = [], [], 0.0
        for e in events:
            if e["k"] != "scroll" or e["t"] < lift - 1000:
                continue
            if "stop" in e:
                stops.append((e["t"] - lift) / 1e6)
            elif e.get("dy"):
                y += e["dy"]
                steps.append(((e["t"] - lift) / 1e6, y))
        return steps, stops

    def curve(s, v0=3000.0):
        t = 0.063 * v0 ** (1 / 3)
        return v0 * t / 4 * (1 - max(0.0, 1 - s / t) ** 4)

    def until(lift, s):
        time.sleep(max(0.0, lift / 1e6 + s - time.monotonic()))

    kinds = lambda events, t: [e["k"] + ("-" + e["phase"] if e["k"] != "move" else "") for e in events if e["t"] >= t]
    try:
        ask(ctl, {"cmd": "set_scrolling", "gain": 1, "v_half": 0, "top": 1})
        for mark, factor, rests in ((None, 1, True), ("libgtk-4.so.1", 2.5, True), ("libgtk-3.so.0", 300 ** (2 / 3) / 10, False),
                                    ("libxul.so", 4, False), ("chrome_100_percent.pak", 12, True)):
            p, w = app(mark)
            who = w["toolkit"]
            lift, ev = rec(p, lambda lift: None)
            steps, stops = after(ev, lift)
            if not mark:
                check(steps == [] and len(stops) == 1 and stops[0] <= 0.002, f"{name}: {who}: its stop at the lift and nothing after it: {steps[:3]} {stops}")
                p.close()
                continue
            far = steps[-1][1] * factor if steps else 0.0
            off = max((abs(y * factor - curve(s)) for s, y in steps), default=1e9)
            check(abs(far - curve(9)) < 2 and off < 5 and len(steps) >= 20,
                  f"{name}: {who}: glides {far:.1f} points in {len(steps)} steps, ours {curve(9):.1f}, never {off:.1f} off our curve")
            last = steps[-1][0] if steps else 0.0
            wait = stops[0] - last if stops else -1.0
            check(len(stops) == 1 and (0 <= wait < 0.25 if rests else 0.299 <= wait < 0.45),
                  f"{name}: {who}: one stop, {wait * 1000:.0f} ms after the last movement (want {'at once' if rests else '300'})")

            # Two fingers put down, 0.2 s into it.
            def touch(lift):
                until(lift, 0.2)
                ask(ctl, {"cmd": "test_hold", "phase": "begin", "fingers": 2})
                until(lift, 0.8)
                ask(ctl, {"cmd": "test_hold", "phase": "end"})
            lift, ev = rec(p, touch)
            steps, stops = after(ev, lift)
            hold = next(((e["t"] - lift) / 1e6 for e in ev if e["k"] == "hold"), 9.0)
            far = steps[-1][1] * factor
            order = [k for k in kinds(ev, lift) if k != "scroll-change"]
            wait = stops[0] - steps[-1][0] if stops else -1.0
            check(steps[-1][0] <= hold + 0.001 and abs(far - curve(steps[-1][0])) < 5 and len(stops) == 1
                  and (order[:2] == ["scroll-end", "hold-begin"] and wait < 0.1 if rests else order[0] == "hold-begin" and 0.299 <= wait < 0.45),
                  f"{name}: {who}: fingers put down at {hold * 1000:.0f} ms: it stands from {steps[-1][0] * 1000:.0f} ms at {far:.0f} points, the stop {wait * 1000:.0f} ms after: {order}")
            if mark == "libgtk-3.so.0":
                # A stop at once would set it gliding, and it is not told that
                # a finger rests: once the pointer left, it gets neither.
                lift, ev = rec(p, lambda lift: (until(lift, 0.2), point(w, -40, 100)))
                steps, stops = after(ev, lift)
                check(steps[-1][0] < 0.35 and stops == [] and not any(e["k"] == "hold" for e in ev),
                      f"{name}: {who}: the pointer leaves the window: it stands from {steps[-1][0] * 1000:.0f} ms, stops {stops}")
                point(w)
            p.close()
            wait_for(lambda: not ask(ctl, {"cmd": "windows"})["windows"], 3)

        p, w = app("libgtk-4.so.1")
        # What ends it with the stop held back.
        for what, req in (("a key", {"cmd": "test_key", "code": 29}), ("a wheel's click", {"cmd": "test_scroll", "source": "wheel", "dy": 15, "v120_y": 120}),
                          ("a pinch no hold came before", {"cmd": "test_pinch", "phase": "begin", "fingers": 2}),
                          ("a button", {"cmd": "test_button", "x": w["x"] + 150, "y": w["y"] + 100, "state": "press"})):
            did = []

            def end(lift):
                until(lift, 0.2)
                ask(ctl, req)
                did.append((int(time.monotonic() * 1e6) - lift) / 1e6)
            lift, ev = rec(p, end)
            steps, stops = after([e for e in ev if e.get("source") != "wheel"], lift)
            wait = stops[0] - steps[-1][0] if stops else -1.0
            check(steps[-1][0] <= did[0] and len(stops) == 1 and 0.299 <= wait < 0.45,
                  f"{name}: {what} at {did[0] * 1000:.0f} ms ends it: the last step at {steps[-1][0] * 1000:.0f} ms, one stop {wait * 1000:.0f} ms later")
        ask(ctl, {"cmd": "test_pinch", "phase": "end"})
        ask(ctl, {"cmd": "test_button", "x": w["x"] + 150, "y": w["y"] + 100, "state": "release"})

        # Over the same window it glides on: under a mouse, under one finger
        # that rests (the app is told) and then moves the pointer, and under
        # three that rest (it is not).
        def move(lift, fingers=0):
            until(lift, 0.1)
            if fingers:
                ask(ctl, {"cmd": "test_hold", "phase": "begin", "fingers": fingers})
                until(lift, 0.2)
                ask(ctl, {"cmd": "test_hold", "phase": "end", "cancelled": True})
            for i in range(10):
                until(lift, 0.2 + i * 0.03)
                point(w, 150 + i, 100)
        for what, fingers, holds in (("a mouse that moves", 0, 0), ("one finger that rests and moves the pointer", 1, 2), ("three fingers that rest", 3, 0)):
            lift, ev = rec(p, lambda lift: move(lift, fingers))
            steps, stops = after(ev, lift)
            told = sum(e["k"] == "hold" for e in ev)
            check(abs(steps[-1][1] * 2.5 - curve(9)) < 2 and len(stops) == 1 and stops[0] > 0.8 and told == holds and sum(e["k"] == "move" for e in ev) == 10,
                  f"{name}: {what} over the window: it glides on, {steps[-1][1] * 2.5:.1f} points, stops {stops}, {told} hold events (want {holds})")

        # The pointer leaves it.
        left = p("leaves")
        lift, ev = rec(p, lambda lift: (until(lift, 0.2), point(w, -40, 100)))
        steps, stops = after(ev, lift)
        order = [k for k in kinds(ev, lift) if k != "scroll-change"]
        check(steps[-1][0] < 0.35 and order[:2] == ["scroll-end", "hold-begin"] and order.count("hold-end") == len(stops) == 1,
              f"{name}: the pointer leaves the window: the stop, then a finger that rests a moment: {order} ({left}, {p('leaves')})")
        point(w)

        # The fingers scroll on, in a glide and in the wait after a slow lift:
        # one scroll, with one stop.
        def again(lift):
            until(lift, 0.15)
            stroke()
        lift, ev = rec(p, again, wait=1.8)
        steps, stops = after(ev, lift)
        check(len(stops) == 1 and stops[0] > 1.0, f"{name}: a second flick in the first's glide: one stop, at the end: {stops}")
        logs[0] += 1
        path = os.path.join(rt, f"log{logs[0]}")
        p(f"log {path}")
        lift = stroke(dy=0.4)
        time.sleep(0.6)
        p("log-stop")
        with open(path) as f:
            steps, stops = after([json.loads(l) for l in f][1:], lift)
        check(steps == [] and len(stops) == 1 and 0.28 <= stops[0] < 0.45, f"{name}: a lift at 50 points a second does not glide: {steps[:2]}, its stop {stops} s later")

        # Nothing is drawn for it once it is over.
        time.sleep(0.2)
        f0 = ask(ctl, {"cmd": "frames"})["frames"]
        time.sleep(0.5)
        f1 = ask(ctl, {"cmd": "frames"})["frames"]
        passes = f1["drawn"] + f1["empty"] - f0["drawn"] - f0["empty"]
        check(passes <= 1, f"{name}: at rest again, the screen is not drawn: {passes} passes in half a second")

        # A window opens over it: it is left, as when the pointer moves off.
        lift, ev = rec(p, lambda lift: (until(lift, 0.15), probes.append(Probe(target, cenv)), probes[-1]("toplevel 300 300 55aa33")))
        steps, stops = after(ev, lift)
        order = [k for k in kinds(ev, lift) if k != "scroll-change"]
        over = window(ctl)
        check(steps[-1][0] < 1.0 and order[:2] == ["scroll-end", "hold-begin"] and len(stops) == 1,
              f"{name}: a window opens over it in the glide: {order}, from {steps[-1][0] * 1000:.0f} ms ({over['x']}, {over['y']}; {w['x']}, {w['y']})")
        probes[-1].close()
        time.sleep(0.2)
        point(w)

        # Its window goes away under it, another's behind it.
        below = p
        q, wq = app("libgtk-4.so.1", "aa5533")
        logs[0] += 1
        path = os.path.join(rt, f"log{logs[0]}")
        below(f"log {path}")
        lift = stroke()
        until(lift, 0.15)
        q.close()
        time.sleep(1.2)
        below("log-stop")
        with open(path) as f:
            got = [e for e in map(json.loads, f) if e["k"] in ("scroll", "hold")]
        check(got == [] and below("frame 1000") == "done 1", f"{name}: its window closed in the glide: the one behind gets none of it: {got[:3]}")
    finally:
        for p in probes:
            p.close()
        stop(comp, log)


def scrolling(renderer, target, work):
    """T369 (D200): a finger's scroll reaches the client as the feel makes it,
    and a wheel's or a continuous source's as it came. The feel is read and
    set through the control socket (`scrolling`, `set_scrolling`): by default
    T404's curve (gain 1, v_half 130, top 2.5, v_grow 5000), so a stroke of
    6 units every 8 ms (750 a second) arrives as 0.8804 of them, one of 2
    units (250 a second) as 0.6604 and one of 40 (5000 a second) as 1.7057;
    linear when set so, the points sent; at gain 0.5 and v_half 750, a stroke of 6 units
    every 8 ms (750 a second) gets a quarter of them and one of 2 units every
    8 ms (250 a second) an eighth; with top 2 and v_grow 750 (T404) the
    first grows to 1.5 times and the second to 1.1, a wheel's click
    untouched; values out of bounds are refused and change nothing;
    "default" puts the defaults back. Events carry their own
    times (`time_us`), so a stroke's speed is exact.

    Then fingers resting on the touchpad (T449, `test_hold`): a client that
    took a pointer-gestures hold gets its begin with the finger count and
    its end with the cancelled flag, as the input library gives them (one
    finger as well as two), while the pointer is over its surface, and
    nothing while it is elsewhere; a malformed hold is refused."""
    rt = os.path.join(work, renderer + "-scrolling")
    os.mkdir(rt, 0o700)
    name = f"{renderer}: scrolling"
    comp, ctl, cenv, log = start(renderer, target, rt, f"{renderer}-scrolling", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"})
    pr = Probe(target, cenv)
    clock = [5_000_000_000]

    def stroke(dy, n, step_us=8_000, source="finger"):
        clock[0] += 1_000_000
        for _ in range(n):
            clock[0] += step_us
            ask(ctl, {"cmd": "test_scroll", "source": source, "dy": dy, "time_us": clock[0]})
        if source == "finger":
            clock[0] += step_us
            ask(ctl, {"cmd": "test_scroll", "source": source, "dy": 0, "time_us": clock[0]})

    def got():
        r = pr("scrolled").split()
        pr("scrolled-reset")
        return {"v": float(r[2]), "h": float(r[1]), "stops": int(r[4]), "discrete": int(r[7]), "sources": r[9]}

    try:
        pr("toplevel 300 200 3355aa")
        w = window(ctl)
        ask(ctl, {"cmd": "test_motion", "x": w["x"] + 150, "y": w["y"] + 100})
        pr("scrolled-reset")
        feel = ask(ctl, {"cmd": "scrolling"}).get("scrolling", {})
        default = {"gain": 1.0, "v_half": 130.0, "top": 2.5, "v_grow": 5000.0}
        check(all(feel.get(k) == v for k, v in default.items()) and feel.get("default") == default,
              f"{name}: the feel read back, by default T404's curve: {feel}")

        # By default, f(N) = N * v / (v + 130) * (1 + 1.5 v² / (v² + 5000²)).
        stroke(6, 10)
        g = got()
        check(abs(g["v"] - 60 * 0.88040) < 0.05 and g["h"] == 0 and g["stops"] == 1 and g["sources"] == "finger",
              f"{name}: by default a finger's 10 x 6 units at 750 a second arrive as 52.82 points, then its stop: {g}")
        stroke(2, 10)
        g = got()
        check(abs(g["v"] - 20 * 0.66036) < 0.05, f"{name}: by default 10 x 2 units at 250 a second are damped to 13.21 points: {g}")
        stroke(40, 10)
        g = got()
        check(abs(g["v"] - 400 * 1.70565) < 0.3, f"{name}: by default 10 x 40 units at 5000 a second grow to 682.26 points: {g}")
        ask(ctl, {"cmd": "test_scroll", "source": "wheel", "dy": 15, "v120_y": 120})
        g = got()
        check(abs(g["v"] - 15) < 0.02 and g["discrete"] == 1, f"{name}: by default a wheel's click is untouched: {g}")

        r = ask(ctl, {"cmd": "set_scrolling", "gain": 1, "v_half": 0, "top": 1})
        check(r.get("ok"), f"{name}: set linear (gain 1, v_half 0, top 1): {r}")
        stroke(6, 10)
        g = got()
        check(abs(g["v"] - 60) < 0.02 and g["stops"] == 1, f"{name}: linear, a finger's 10 x 6 units arrive as 60 points: {g}")

        r = ask(ctl, {"cmd": "set_scrolling", "gain": 0.5, "v_half": 750})
        check(r.get("ok") and r["scrolling"]["gain"] == 0.5 and r["scrolling"]["v_half"] == 750,
              f"{name}: set_scrolling gain 0.5 v_half 750 taken and read back: {r}")
        stroke(6, 10)
        g = got()
        check(abs(g["v"] - 15) < 0.02 and g["stops"] == 1, f"{name}: 10 x 6 units at 750 a second arrive as a quarter, 15 points: {g}")
        stroke(2, 10)
        g = got()
        check(abs(g["v"] - 2.5) < 0.02, f"{name}: 10 x 2 units at 250 a second arrive as an eighth, 2.5 points: {g}")

        # Growth above one with speed (T404): linear, then top 2 with half of
        # its growth at 750 a second: a stroke at 750 gets 1.5 times its
        # units, one at 250 1 + 250²/(250² + 750²) = 1.1 times.
        r = ask(ctl, {"cmd": "set_scrolling", "gain": 1, "v_half": 0, "top": 2, "v_grow": 750})
        check(r.get("ok") and r["scrolling"]["top"] == 2 and r["scrolling"]["v_grow"] == 750 and r["scrolling"]["gain"] == 1,
              f"{name}: set_scrolling top 2 v_grow 750 taken and read back: {r}")
        stroke(6, 10)
        g = got()
        check(abs(g["v"] - 90) < 0.05 and g["stops"] == 1, f"{name}: 10 x 6 units at 750 a second grow to 1.5 times, 90 points: {g}")
        stroke(2, 10)
        g = got()
        check(abs(g["v"] - 22) < 0.05, f"{name}: 10 x 2 units at 250 a second grow to 1.1 times, 22 points: {g}")
        ask(ctl, {"cmd": "test_scroll", "source": "wheel", "dy": 15, "v120_y": 120})
        g = got()
        check(abs(g["v"] - 15) < 0.02 and g["discrete"] == 1, f"{name}: a wheel's click is untouched by the growth: {g}")
        r = ask(ctl, {"cmd": "set_scrolling", "gain": 0.5, "v_half": 750, "top": 1})
        check(r.get("ok"), f"{name}: back to gain 0.5 v_half 750 without growth: {r}")

        ask(ctl, {"cmd": "test_scroll", "source": "wheel", "dy": 15, "v120_y": 120})
        g = got()
        check(abs(g["v"] - 15) < 0.02 and g["discrete"] == 1 and g["sources"] == "wheel",
              f"{name}: a wheel's click arrives as it came, 15 points and one step, whatever the feel: {g}")
        stroke(6, 3, source="continuous")
        g = got()
        check(abs(g["v"] - 18) < 0.02 and g["sources"] == "continuous", f"{name}: a continuous source's 3 x 6 units arrive as 18 points: {g}")

        for bad in ({"gain": 0}, {"gain": 11}, {"v_half": -1}, {"gain": "fast"}, {"gain": "default", "v_half": 5}, {},
                    {"top": 0.5}, {"top": 6}, {"v_grow": 0}, {"gain": "default", "top": 2}):
            r = ask(ctl, dict({"cmd": "set_scrolling"}, **bad))
            check(r.get("ok") is False and r.get("error"), f"{name}: set_scrolling {bad} refused: {r}")
        feel = ask(ctl, {"cmd": "scrolling"})["scrolling"]
        check(feel["gain"] == 0.5 and feel["v_half"] == 750, f"{name}: a refused set changes nothing: {feel}")
        r = ask(ctl, {"cmd": "set_scrolling", "v_half": 0})
        check(r.get("ok") and r["scrolling"]["gain"] == 0.5 and r["scrolling"]["v_half"] == 0, f"{name}: v_half alone set, the gain kept: {r}")
        r = ask(ctl, {"cmd": "set_scrolling", "gain": "default"})
        check(r.get("ok") and all(r["scrolling"].get(k) == v for k, v in default.items()),
              f"{name}: \"default\" puts the defaults back: {r}")
        stroke(6, 10)
        g = got()
        check(abs(g["v"] - 60 * 0.88040) < 0.05, f"{name}: and a finger's 60 units arrive as 52.82 points again: {g}")

        # Fingers resting on the touchpad (T449).
        r = pr("hold")
        check(r == "ok", f"{name}: the pointer-gestures protocol is offered at version 3, with its hold: {r}")
        hold = lambda **h: ask(ctl, dict({"cmd": "test_hold"}, **h))
        hold(phase="begin", fingers=2)
        hold(phase="end", cancelled=False)
        r = pr("held")
        check(r == "begins 1 ends 1 cancelled 0 fingers 2 open 0 wrong 0", f"{name}: a two-finger hold's begin and end reach the surface under the pointer: {r}")
        hold(phase="begin", fingers=1)
        hold(phase="end", cancelled=True)
        r = pr("held")
        check(r == "begins 2 ends 2 cancelled 1 fingers 1 open 0 wrong 0",
              f"{name}: a one-finger hold, then its cancel, are forwarded as they came (the client decides): {r}")
        check(w["x"] > 20 and w["y"] > 20, f"{name}: the window leaves room beside it for the pointer: {w}")
        ask(ctl, {"cmd": "test_motion", "x": 5, "y": 5})
        hold(phase="begin", fingers=2)
        hold(phase="end", cancelled=False)
        r = pr("held")
        check(r == "begins 2 ends 2 cancelled 1 fingers 1 open 0 wrong 0", f"{name}: no hold reaches a surface the pointer is not over: {r}")
        for bad in ({"phase": "begin"}, {"phase": "begin", "fingers": 0}, {"phase": "begin", "fingers": 6},
                    {"phase": "end", "fingers": 2}, {"phase": "begin", "fingers": 2, "cancelled": True}, {"phase": "rest"}):
            r = hold(**bad)
            check(r.get("ok") is False and r.get("error"), f"{name}: test_hold {bad} refused: {r}")
    finally:
        pr.close()
        stop(comp, log)


def holds(renderer, target, work):
    """T449: a touchpad's hold never leaves a client with a begin that has no end, never gives one
    an end with no begin, and reaches no other client. With `test_hold` (each from one of the
    check's touchpads, `device`), probes holding a pointer-gestures hold object, each counting what
    it gets ("open": a begin with no end yet; "wrong": a begin while one is open, or an end with none
    open). The cases: two begins in a row (the latest wins) and an end with none in progress; a
    hold whose pointer focus leaves by motion and comes back before the end; one begun over no
    surface, a window mapped under the pointer before its end; one whose surface a window mapped on
    top takes; one whose surface is destroyed; one when a move grab and a popup grab start (the
    cancel read before the touchpad's end); one begun while a client's menu, opened from the
    keyboard, keeps the pointer's focus on another client; two touchpads' holds overlapping (the
    latest wins); three and four fingers (not forwarded); a time of 2^64 - 1 microseconds. A pause
    of the session cannot be made headless: it is unit-checked (scroll.rs)."""
    rt = os.path.join(work, renderer + "-holds")
    os.mkdir(rt, 0o700)
    name = f"{renderer}: holds"
    comp, ctl, cenv, log = start(renderer, target, rt, f"{renderer}-holds", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"})
    probes = []

    def probe(*lines):
        p = Probe(target, cenv)
        probes.append(p)
        for l in lines:
            p(l)
        return p

    def held(p):
        r = p("held").split()
        return {r[i]: int(r[i + 1]) for i in range(0, len(r) - 1, 2)}

    def gained(before, after):
        return {k: after[k] - before[k] for k in ("begins", "ends", "cancelled")} | {"open": after["open"], "wrong": after["wrong"]}

    def hold(**h):
        return ask(ctl, dict({"cmd": "test_hold"}, **h))

    def at(x, y):
        ask(ctl, {"cmd": "test_motion", "x": x, "y": y})

    mid = lambda w: (w["x"] + w["width"] / 2, w["y"] + w["height"] / 2)
    # The windows by id: the list is in stacking order, not in the order they came.
    wins = lambda: [w for w in ask(ctl, {"cmd": "windows"})["windows"] if w.get("mapped")]
    by_id = lambda i: next((w for w in wins() if w["id"] == i), None)
    newest = lambda old: next((w for w in wins() if w["id"] not in old), None)
    closed = lambda g: g["open"] == 0 and g["wrong"] == 0
    nothing = lambda g: g["begins"] == 0 and g["ends"] == 0 and g["wrong"] == 0
    try:
        a = probe("toplevel 300 200 3355aa")
        check(a("hold") == "ok" and a("hold") == "ok", f"{name}: a hold object, asked for twice, is one")
        wa = window(ctl)
        a_id = wa["id"]
        at(*mid(wa))

        h0 = held(a)
        hold(phase="begin", fingers=2)
        hold(phase="begin", fingers=2)
        hold(phase="end")
        hold(phase="end")
        g = gained(h0, held(a))
        check(g == {"begins": 2, "ends": 2, "cancelled": 1, "open": 0, "wrong": 0},
              f"{name}: two begins in a row, then two ends: the first is cancelled at the second, the second ends, the last end is dropped: {g}")

        h0 = held(a)
        hold(phase="begin", fingers=2)
        at(2, 2)
        g1 = gained(h0, held(a))
        at(*mid(wa))
        hold(phase="end")
        g = gained(h0, held(a))
        check(g1["begins"] == 1 and g1["ends"] == 1 and g1["cancelled"] == 1 and closed(g) and g["ends"] == 1,
              f"{name}: the pointer leaves mid-hold: its surface gets a cancel then, and nothing at the end after it is back: {g1} then {g}")

        h0 = held(a)
        at(2, 2)
        hold(phase="begin", fingers=2)
        b = probe("toplevel 800 600 aa5533 maximized", "hold")
        wb = newest({a_id})
        hold(phase="end")
        gb = held(b)
        g = gained(h0, held(a))
        check(wb is not None and nothing(g) and nothing(gb),
              f"{name}: a hold begun over no surface, a window mapped under the pointer before its end: neither gets anything: {g}, the new one {gb}")
        b.close()
        probes.remove(b)
        wait_for(lambda: len(wins()) == 1, 3)

        at(*mid(wa))
        h0 = held(a)
        hold(phase="begin", fingers=2)
        b = probe("toplevel 800 600 aa5533 maximized", "hold")
        hold(phase="end")
        gb = held(b)
        g = gained(h0, held(a))
        check(g["begins"] == 1 and closed(g) and nothing(gb),
              f"{name}: a window mapped on top mid-hold: the first gets its end or a cancel, the new one nothing: {g}, the new one {gb}")
        b.close()
        probes.remove(b)
        wait_for(lambda: len(wins()) == 1, 3)

        d = probe("toplevel 200 150 33aa55", "hold")
        wd = newest({a_id})
        at(*mid(wd))
        h0, d0 = held(a), held(d)
        hold(phase="begin", fingers=2)
        d("drop-main")
        gd1 = gained(d0, held(d))
        hold(phase="end")
        g, gd = gained(h0, held(a)), gained(d0, held(d))
        check(gd1 == {"begins": 1, "ends": 1, "cancelled": 1, "open": 0, "wrong": 0} and gd == gd1 and nothing(g),
              f"{name}: its surface destroyed mid-hold: that client gets a cancel then, nothing at the end, and the window under it nothing: "
              f"{gd1} then {gd}, under it {g}")
        d.close()
        probes.remove(d)
        wait_for(lambda: len(wins()) == 1, 3)

        for grab in ("move", "popup"):
            at(*mid(wa))
            ask(ctl, {"cmd": "test_button", "x": 0, "y": 0, "still": True, "state": "press"})
            h0 = held(a)
            hold(phase="begin", fingers=2)
            if grab == "move":
                r = a("move-serial " + a("serial").split()[1])
                # The grab is on: the window follows the pointer.
                x0 = by_id(a_id)["x"]
                at(mid(wa)[0] + 30, mid(wa)[1])
                started = by_id(a_id)["x"] == x0 + 30
            else:
                r = a("popup 60 40 22aa22 grab last")
                started = r == "ok done 0"
            g1 = gained(h0, held(a))
            hold(phase="end")
            g = gained(h0, held(a))
            if grab == "popup":
                a("popup-destroy")
            ask(ctl, {"cmd": "test_button", "x": 0, "y": 0, "still": True, "state": "release"})
            check(started and g1 == {"begins": 1, "ends": 1, "cancelled": 1, "open": 0, "wrong": 0} and g == g1,
                  f"{name}: a {grab} grab started mid-hold ({r}, started {started}): the holder gets a cancel as it starts, and nothing at the "
                  f"touchpad's end: {g1} then {g}")
            wa = by_id(a_id)

        at(*mid(wa))
        wait_for(lambda: by_id(a_id) is not None, 3)
        h0 = held(a)
        hold(phase="begin", fingers=2, device=0)
        hold(phase="begin", fingers=2, device=1)
        hold(phase="end", cancelled=False, device=0)
        g1 = gained(h0, held(a))
        hold(phase="end", cancelled=False, device=1)
        g = gained(h0, held(a))
        check(g1 == {"begins": 2, "ends": 1, "cancelled": 1, "open": 1, "wrong": 0}
              and g == {"begins": 2, "ends": 2, "cancelled": 1, "open": 0, "wrong": 0},
              f"{name}: two touchpads' holds overlapping (A begins, B begins, A ends, B ends): A's is cancelled at B's begin, A's end is dropped, "
              f"B's ends it: {g1} then {g}")

        # A menu opened from the keyboard while the pointer rests on another client's window.
        b = probe("toplevel 200 150 aa5533", "hold")
        wb = newest({a_id})
        # The keyboard on the first window (a click where the second does not cover it), the pointer then on the second.
        inside = lambda w, x, y: w["x"] <= x < w["x"] + w["width"] and w["y"] <= y < w["y"] + w["height"]
        spot = next(((x, y) for x in range(wa["x"] + 5, wa["x"] + wa["width"], 10) for y in range(wa["y"] + 5, wa["y"] + wa["height"], 10)
                     if not inside(wb, x, y)), None)
        ask(ctl, {"cmd": "test_click", "x": (spot or mid(wa))[0], "y": (spot or mid(wa))[1]})
        wa, wb = by_id(a_id), by_id(wb["id"])
        on_b = next(((x, y) for x in range(wb["x"] + 5, wb["x"] + wb["width"], 10) for y in range(wb["y"] + 5, wb["y"] + wb["height"], 10)
                     if not inside(wa, x, y)), None)
        at(*(on_b or mid(wb)))
        ask(ctl, {"cmd": "test_key", "code": 30})
        r = a("popup 60 40 22aa22 grab last")
        h0, b0 = held(a), held(b)
        hold(phase="begin", fingers=2)
        hold(phase="end")
        g, gb = gained(h0, held(a)), gained(b0, held(b))
        kf = a("kfocus")
        a("popup-destroy")
        check(spot is not None and on_b is not None and r == "ok done 0" and nothing(g) and nothing(gb),
              f"{name}: a menu opened from the keyboard, the pointer resting on another client's window ({on_b}, menu {r}, {kf}): "
              f"a hold then reaches neither: the menu's client {g}, the other {gb}")
        # The pointer's focus comes back at its next move (Smithay's, after a grab).
        at(on_b[0] + 1, on_b[1])
        h0, b0 = held(a), held(b)
        hold(phase="begin", fingers=2)
        hold(phase="end")
        gb = gained(b0, held(b))
        check(gb == {"begins": 1, "ends": 1, "cancelled": 0, "open": 0, "wrong": 0},
              f"{name}: once the menu is gone and the pointer has moved, that window gets its holds again: {gb}")
        b.close()
        probes.remove(b)
        wait_for(lambda: len(wins()) == 1, 3)
        at(*mid(wa))

        h0 = held(a)
        hold(phase="begin", fingers=3)
        hold(phase="end")
        hold(phase="begin", fingers=4)
        hold(phase="end", cancelled=True)
        g = gained(h0, held(a))
        check(nothing(g) and g["open"] == 0, f"{name}: three and four fingers are not forwarded (the desktop's own, later): {g}")

        h0 = held(a)
        r1 = hold(phase="begin", fingers=1, time_us=2**64 - 1)
        r2 = hold(phase="end", time_us=2**64 - 1)
        g = gained(h0, held(a))
        check(r1.get("ok") and r2.get("ok") and g["begins"] == 1 and closed(g) and comp.poll() is None,
              f"{name}: a time of 2^64 - 1 microseconds is taken without harm: {r1} {r2} {g}")
    finally:
        for p in probes:
            p.close()
        stop(comp, log)


def pinches(renderer, target, work):
    """T1025: a pinch of two fingers reaches the app under the pointer, whole, and no other. With
    `test_pinch`, probes holding a pointer-gestures pinch object, each counting what it gets
    ("open": a begin with no end yet; "wrong": a begin while one is open, a change or an end with
    none open). The cases: a pinch's scale, turn, travel and end, as they were given; the hold that
    comes before it, cancelled at its begin; three and four fingers (not forwarded); a pointer that
    goes to another window in mid-pinch and comes back; a window mapped on top; the surface
    destroyed; its client gone; a move grab and a popup grab; two touchpads, and a hold from one in
    the other's pinch (the latest wins); requests that are refused. What a menu opened from the
    keyboard keeps from the other clients is `holds`' (the same rule); a pause of the session
    cannot be made headless: both are unit-checked (scroll.rs)."""
    rt = os.path.join(work, renderer + "-pinches")
    os.mkdir(rt, 0o700)
    name = f"{renderer}: pinches"
    comp, ctl, cenv, log = start(renderer, target, rt, f"{renderer}-pinches", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"})
    probes = []

    def probe(*lines):
        p = Probe(target, cenv)
        probes.append(p)
        for l in lines:
            p(l)
        return p

    def gone(p, left):
        p.close()
        probes.remove(p)
        wait_for(lambda: len(wins()) == left, 3)

    def got(p, before=None):
        """What `p` counted since `before` (another answer of this)."""
        r = p("pinched").split()
        i = r.index("travel")
        out = {r[k]: float(r[k + 1]) for k in range(0, i, 2)}
        out |= {"travel": (float(r[i + 1]), float(r[i + 2])), "open": float(r[i + 4]), "wrong": float(r[i + 6])}
        return out if before is None else out | {k: out[k] - before[k] for k in COUNTS}

    def pinch(phase, **h):
        return ask(ctl, dict({"cmd": "test_pinch", "phase": phase}, **h))

    def at(x, y):
        ask(ctl, {"cmd": "test_motion", "x": x, "y": y})

    COUNTS = ("begins", "changes", "ends", "cancelled")
    counts = lambda g: tuple(int(g[k]) for k in COUNTS + ("open", "wrong"))
    NOTHING = (0, 0, 0, 0, 0, 0)
    mid = lambda w: (w["x"] + w["width"] / 2, w["y"] + w["height"] / 2)
    wins = lambda: [w for w in ask(ctl, {"cmd": "windows"})["windows"] if w.get("mapped")]
    by_id = lambda i: next((w for w in wins() if w["id"] == i), None)
    newest = lambda old: next((w for w in wins() if w["id"] not in old), None)
    try:
        a = probe("toplevel 300 200 3355aa", "hold")
        check(a("pinch") == "ok" and a("pinch") == "ok", f"{name}: a pinch object, asked for twice, is one")
        wa = window(ctl)
        a_id = wa["id"]
        at(*mid(wa))

        # As the input library gives it: the fingers rest, then they spread.
        a0, h0 = got(a), a("held")
        ask(ctl, {"cmd": "test_hold", "phase": "begin", "fingers": 2})
        ask(ctl, {"cmd": "test_hold", "phase": "end", "cancelled": True})
        rs = [pinch("begin", fingers=2), pinch("change", scale=1.25, turn=2.5, dx=1.0, dy=-0.5),
              pinch("change", scale=0.75, turn=-4.0), pinch("change", scale=1.5, turn=0.5, dy=2.0)]
        g1 = got(a, a0)
        rs.append(pinch("end"))
        g = got(a, a0)
        check(all(r.get("ok") for r in rs) and counts(g1) == (1, 3, 0, 0, 1, 0) and counts(g) == (1, 3, 1, 0, 0, 0)
              and (g["fingers"], g["scale"], g["turn"], g["travel"]) == (2, 1.5, -1.0, (1.0, 1.5)),
              f"{name}: a pinch of two fingers reaches the app under the pointer, its scale since the begin, its turns, its travel and its end: {g} {rs}")
        held = a("held")
        check(h0.startswith("begins 0 ") and held == "begins 1 ends 1 cancelled 1 fingers 2 open 0 wrong 0",
              f"{name}: the hold before it had its begin and its cancelled end: {held}")

        a0 = got(a)
        pinch("change", scale=2.0)
        pinch("end")
        pinch("begin", fingers=2)
        pinch("end", cancelled=True)
        g = got(a, a0)
        check(counts(g) == (1, 0, 1, 1, 0, 0), f"{name}: a change and an end with no pinch on are dropped; one that the library cancels ends so: {g}")

        for fingers in (3, 4):
            a0 = got(a)
            rs = [pinch("begin", fingers=fingers), pinch("change", scale=1.5), pinch("end")]
            g = got(a, a0)
            check(all(r.get("ok") for r in rs) and counts(g) == NOTHING, f"{name}: a pinch of {fingers} fingers reaches no app: {g} {rs}")

        # To another window and back, in mid-pinch.
        b = probe("toplevel 200 150 aa5533", "pinch")
        wb = newest({a_id})
        inside = lambda w, x, y: w["x"] <= x < w["x"] + w["width"] and w["y"] <= y < w["y"] + w["height"]
        on_a = next(((x, y) for x in range(wa["x"] + 5, wa["x"] + wa["width"], 10) for y in range(wa["y"] + 5, wa["y"] + wa["height"], 10)
                     if not inside(wb, x, y)), None)
        check(on_a is not None, f"{name}: a place of the first window beside the second: {on_a} ({wa}, {wb})")
        at(*(on_a or mid(wa)))
        a0, b0 = got(a), got(b)
        pinch("begin", fingers=2)
        pinch("change", scale=1.25)
        at(*mid(wb))
        pinch("change", scale=1.5)
        g1, gb1 = got(a, a0), got(b, b0)
        at(*(on_a or mid(wa)))
        pinch("change", scale=1.75)
        pinch("end")
        g, gb = got(a, a0), got(b, b0)
        check(counts(g1) == (1, 1, 1, 1, 0, 0) and counts(g) == counts(g1) and g["scale"] == 1.25 and counts(gb1) == counts(gb) == NOTHING,
              f"{name}: the pointer goes to another window in mid-pinch and back: the first gets a cancel then and nothing more, the other nothing: "
              f"{g1} then {g}, the other {gb}")
        # A pinch over the second is the second's.
        at(*mid(wb))
        a0, b0 = got(a), got(b)
        pinch("begin", fingers=2)
        pinch("change", scale=1.25)
        pinch("end")
        g, gb = got(a, a0), got(b, b0)
        check(counts(g) == NOTHING and counts(gb) == (1, 1, 1, 0, 0, 0), f"{name}: the next one over the other window is that one's: {gb}, the first {g}")
        gone(b, 1)

        at(*mid(wa))
        a0 = got(a)
        pinch("begin", fingers=2)
        b = probe("toplevel 800 600 aa5533 maximized", "pinch")
        pinch("change", scale=1.5)
        pinch("end")
        g, gb = got(a, a0), got(b)
        check(g["begins"] == 1 and g["ends"] == 1 and g["open"] == 0 and g["wrong"] == 0 and counts(gb) == NOTHING,
              f"{name}: a window mapped on top in mid-pinch: the first gets one end, the new one nothing: {g}, the new one {gb}")
        gone(b, 1)

        for how in ("destroyed", "gone with its client"):
            d = probe("toplevel 200 150 33aa55", "pinch")
            at(*mid(newest({a_id})))
            a0, d0 = got(a), got(d)
            pinch("begin", fingers=2)
            pinch("change", scale=1.25)
            on = got(d, d0)
            if how == "destroyed":
                d("drop-main")
                g1 = got(d, d0)
            else:
                gone(d, 1)
            pinch("change", scale=1.5)
            pinch("end")
            g = got(a, a0)
            if how == "destroyed":
                gd = got(d, d0)
                check(counts(on) == (1, 1, 0, 0, 1, 0) and counts(g1) == counts(gd) == (1, 1, 1, 1, 0, 0) and counts(g) == NOTHING,
                      f"{name}: its surface destroyed in mid-pinch: that client gets a cancel then and nothing more, the window under it nothing: "
                      f"{g1} then {gd}, under it {g}")
                gone(d, 1)
            else:
                check(counts(on) == (1, 1, 0, 0, 1, 0) and counts(g) == NOTHING and comp.poll() is None,
                      f"{name}: its client gone in mid-pinch: the window under it gets nothing of it: {g}")

        for grab in ("move", "popup"):
            at(*mid(wa))
            ask(ctl, {"cmd": "test_button", "x": 0, "y": 0, "still": True, "state": "press"})
            a0 = got(a)
            pinch("begin", fingers=2)
            pinch("change", scale=1.25)
            if grab == "move":
                r = a("move-serial " + a("serial").split()[1])
                x0 = by_id(a_id)["x"]
                at(mid(wa)[0] + 30, mid(wa)[1])
                started = by_id(a_id)["x"] == x0 + 30
            else:
                r = a("popup 60 40 22aa22 grab last")
                started = r == "ok done 0"
            g1 = got(a, a0)
            pinch("change", scale=1.5)
            pinch("end")
            g = got(a, a0)
            if grab == "popup":
                a("popup-destroy")
            ask(ctl, {"cmd": "test_button", "x": 0, "y": 0, "still": True, "state": "release"})
            check(started and counts(g1) == counts(g) == (1, 1, 1, 1, 0, 0),
                  f"{name}: a {grab} grab started in mid-pinch ({r}, started {started}): a cancel as it starts and nothing more: {g1} then {g}")
            wa = by_id(a_id)

        at(*mid(wa))
        a0 = got(a)
        pinch("begin", fingers=2, device=0)
        pinch("begin", fingers=2, device=1)
        pinch("change", scale=3.0, device=0)
        pinch("end", device=0)
        g1 = got(a, a0)
        pinch("change", scale=1.25, device=1)
        ask(ctl, {"cmd": "test_hold", "phase": "begin", "fingers": 2, "device": 0})
        pinch("end", device=1)
        g = got(a, a0)
        ask(ctl, {"cmd": "test_hold", "phase": "end", "device": 0})
        held = a("held")
        check(counts(g1) == (2, 0, 1, 1, 1, 0) and counts(g) == (2, 1, 2, 2, 0, 0) and g["scale"] == 1.25 and held.endswith("open 0 wrong 0"),
              f"{name}: two touchpads: the second's begin ends the first's pinch, a hold from the first ends the second's: {g1} then {g}, holds {held}")

        a0 = got(a)
        for bad in ({"phase": "begin"}, {"phase": "begin", "fingers": 1}, {"phase": "begin", "fingers": 6}, {"phase": "begin", "fingers": 2, "scale": 1.0},
                    {"phase": "change"}, {"phase": "change", "scale": 0}, {"phase": "change", "scale": -1.0}, {"phase": "change", "turn": 1e9},
                    {"phase": "change", "scale": 1.5, "fingers": 2}, {"phase": "end", "scale": 1.0}, {"phase": "stop"}):
            r = ask(ctl, dict({"cmd": "test_pinch"}, **bad))
            check(r.get("ok") is False and r.get("error"), f"{name}: test_pinch {bad} is refused: {r}")
        rs = [pinch("begin", fingers=2, time_us=2**64 - 1), pinch("change", scale=1e4, turn=-1e4, time_us=2**64 - 1), pinch("end", time_us=2**64 - 1)]
        g = got(a, a0)
        check(all(r.get("ok") for r in rs) and counts(g) == (1, 1, 1, 0, 0, 0) and comp.poll() is None,
              f"{name}: the largest amounts and a time of 2^64 - 1 microseconds are taken without harm, and nothing of the refused: {g} {rs}")
    finally:
        for p in probes:
            p.close()
        stop(comp, log)


def touchpad(renderer, target, work):
    """T370 (D200): the touchpads' settings are read and set through the
    control socket (`touchpad`, `set_touchpad`): the defaults read back
    (tap to click, natural scrolling and disable while typing on, tap and
    drag off: T370), one set alone keeps the others, wrong values are refused and
    change nothing, and `default` puts the defaults back. The headless
    backend has no device, so none is listed; what each setting does on a
    device is the unit tests' (touchpad.rs)."""
    rt = os.path.join(work, renderer + "-touchpad")
    os.mkdir(rt, 0o700)
    name = f"{renderer}: touchpad"
    comp, ctl, cenv, log = start(renderer, target, rt, f"{renderer}-touchpad")
    names = ("tap_to_click", "tap_and_drag", "natural_scrolling", "disable_while_typing")
    on = dict({n: True for n in names}, tap_and_drag=False)
    try:
        t = ask(ctl, {"cmd": "touchpad"}).get("touchpad", {})
        check(t.get("settings") == on and t.get("default") == on and t.get("devices") == [],
              f"{name}: the settings read back, the defaults (tap and drag off, the rest on), no device headless: {t}")
        r = ask(ctl, {"cmd": "set_touchpad", "tap_and_drag": True})
        check(r.get("ok") and r["touchpad"]["settings"] == dict(on, tap_and_drag=True),
              f"{name}: tap_and_drag set on alone, the others kept: {r}")
        r = ask(ctl, {"cmd": "set_touchpad", "tap_and_drag": False, "tap_to_click": False})
        check(r.get("ok") and r["touchpad"]["settings"] == dict(on, tap_to_click=False),
              f"{name}: tap_and_drag back off and tap_to_click off: {r}")
        r = ask(ctl, {"cmd": "set_touchpad", "natural_scrolling": False, "disable_while_typing": False})
        check(r.get("ok") and r["touchpad"]["settings"] == dict(on, tap_to_click=False, natural_scrolling=False, disable_while_typing=False),
              f"{name}: two set at once: {r}")
        for bad in ({"tap_to_click": 1}, {"tap_to_click": "on"}, {"default": False}, {"default": True, "tap_to_click": True}, {}, {"speed": True}):
            r = ask(ctl, dict({"cmd": "set_touchpad"}, **bad))
            check(r.get("ok") is False and r.get("error"), f"{name}: set_touchpad {bad} refused: {r}")
        t = ask(ctl, {"cmd": "touchpad"})["touchpad"]
        check(t["settings"] == dict(on, tap_to_click=False, natural_scrolling=False, disable_while_typing=False),
              f"{name}: a refused set changes nothing: {t['settings']}")
        r = ask(ctl, {"cmd": "set_touchpad", "default": True})
        check(r.get("ok") and r["touchpad"]["settings"] == on, f"{name}: default puts the defaults back: {r}")
        # This compositor runs without the check's test input: a hold (T449) cannot be made through the socket.
        r = ask(ctl, {"cmd": "test_hold", "phase": "begin", "fingers": 2})
        check(r.get("ok") is False and r.get("error") == "test input is off", f"{name}: test_hold refused without the test input: {r}")
        # Nor a raw axis frame (T479's toolkit check).
        r = ask(ctl, {"cmd": "test_axis", "source": "finger", "dy": 10.0})
        check(r.get("ok") is False and r.get("error") == "test input is off", f"{name}: test_axis refused without the test input: {r}")
    finally:
        stop(comp, log)


def corner_coverage(rect, radius, corners, x, y):
    """corners.rs's `coverage` (the shader's sd_continuous): how much of the
    pixel centred at (x, y) the rounded rectangle (x, y, w, h) covers."""
    rx, ry, rw, rh = rect
    hx, hy = rw / 2, rh / 2
    cx, cy = x - rx - hx, y - ry - hy
    on = corners[0 if cx < 0 and cy < 0 else 1 if cy < 0 else 2 if cx >= 0 else 3]
    qx, qy = hx - abs(cx), hy - abs(cy)
    if on:
        r = min(radius, hx, hy)
        m = min(hx, hy)
        pill = r >= m
        e = m if pill else min(1.25 * r, m)
        n = 2.14354693 if pill else 2.82842712
        vx, vy = e - qx, e - qy
        if vx <= 0 or vy <= 0 or e <= 0:
            d = max(-qx, -qy)
        else:
            ax, ay = vx / e, vy / e
            f = (ax ** n + ay ** n) ** (1 / n)
            gx, gy = (ax / f) ** (n - 1), (ay / f) ** (n - 1)
            d = e * (f - 1) / max((gx * gx + gy * gy) ** 0.5, 1e-6)
    else:
        d = max(-qx, -qy)
    return min(max(0.5 - d, 0.0), 1.0)


def wallpaper(renderer, target, work):
    """T810: the wallpaper, drawn by the compositor with no program. At 1, at
    1.75 and at 1.75 the shrink way, on both renderers:
    - with nothing asked, every pixel looked at is the gradient's own formula
      (kit's three colors to the bottom right, mixed in sRGB), its color is
      the mean of the picture in light, and one picture was made of the pass's
      size;
    - at rest nothing is drawn, and windows that come, move and go make no
      other picture: what they leave is the gradient again;
    - the background program of an older image, its layer over the whole
      display, covers it and leaves it whole when it goes;
    - a window over the whole display hides it, and so does the black of one
      that has not followed yet; it is back after;
    - another scale the exact way keeps the picture, the shrink way makes one
      of its own size, and coming back one of the display's;
    - `--wallpaper none` is the plain color, with no picture and no color."""
    rt = os.path.join(work, renderer + "-wallpaper")
    os.mkdir(rt, 0o700)
    probe = os.path.join(target, "examples", "probe-client")
    env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1"}
    COLORS = ((0x3d, 0x4a, 0x5c), (0x5b, 0x4a, 0x6b), (0x8a, 0x6a, 0x52))
    WIN, OLD = (0x33, 0x55, 0xaa), (0x20, 0x20, 0x20)
    CTRL, LOGO = 29, 125
    W, H = SIZE

    def want(x, y):
        t = (x + 0.5) / W + (y + 0.5) / H
        i = 0 if t < 1 else 1
        return tuple(a + (b - a) * (t - i) for a, b in zip(COLORS[i], COLORS[i + 1]))

    def comp_with(n, *args):
        sock = os.path.join(rt, f"probe{n}.sock")
        listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        listener.bind(sock)
        listener.listen(4)
        comp, ctl, cenv, log = start(renderer, target, rt, f"wayland-wall{n}", env, ("--shell", f"{probe} --connect {sock}", *args), plain=False)
        sh = ShellProbe(listener)
        listener.close()
        return comp, ctl, cenv, log, sh

    def rows(ctl):
        return png_rgba(ask(ctl, {"cmd": "picture"})["png"])[2]

    def wall(ctl):
        return ask(ctl, {"cmd": "wallpaper"}).get("wallpaper") or {}

    def park(ctl, scale=1):
        """The pointer, which a picture has in it, to where `off` does not look."""
        ask(ctl, {"cmd": "test_motion", "x": (W - 60) / scale, "y": 40 / scale})

    def off(ctl, skip=None):
        """The largest difference from the gradient over the display, a pixel
        in 7 each way and its edges, leaving out the parked pointer and the
        rectangle `skip`."""
        got, worst = rows(ctl), (0, None)
        for y in [*range(0, H, 7), H - 1]:
            for x in [*range(0, W, 7), W - 1]:
                if (x >= W - 64 and 36 <= y < 100) or (skip and skip[0] <= x < skip[2] and skip[1] <= y < skip[3]):
                    continue
                e = max(abs(a - b) for a, b in zip(pixel(got, x, y), want(x, y)))
                worst = max(worst, (round(e, 2), (x, y)), key=lambda v: v[0])
        return worst

    # The program it replaces, while it is in the tree: the same colors.
    src = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "kit", "apps", "shell-background", "src", "main.tsx")).read()
    kits = [tuple(bytes.fromhex(m[1])) if (m := re.search(rf"\b{k}-\[#([0-9a-f]{{6}})\]", src)) else None for k in ("from", "via", "to")]
    check(kits == list(COLORS) and "bg-linear-to-br" in src, f"{renderer}: the gradient's colors are those of kit's background program: {kits} (T810)")

    linear = lambda v: v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4
    encoded = lambda v: v * 12.92 if v <= 0.0031308 else 1.055 * v ** (1 / 2.4) - 0.055
    seen = [want(x, y) for y in range(0, H, 5) for x in range(0, W, 5)]
    mean = tuple(round(encoded(sum(linear(c[k] / 255) for c in seen) / len(seen)) * 255) for k in range(3))

    for n, (scale, way) in enumerate(((1, None), (1.75, None), (1.75, "shrink"))):
        name = f"{renderer} at {scale}{' (shrink)' if way else ''}"
        # The shrink way smooths a larger picture down: half a level more.
        near = 1.6 if way else 1.1
        comp, ctl, cenv, log, sh = comp_with(n, *(("--scale", str(scale)) if scale != 1 else ()), *(("--scale-way", way) if way else ()))
        pr = None
        try:
            wait_for(lambda: ask(ctl, {"cmd": "frames"})["frames"]["drawn"] >= 1)
            park(ctl, scale)
            time.sleep(0.3)  # a picture is the last frame drawn
            e, w = off(ctl), wall(ctl)
            check(e[0] <= near, f"{name}: with nothing asked, the display shows the gradient: largest difference {e} (T810)")
            color = tuple(bytes.fromhex((w.get("color") or "#000000")[1:]))
            check(w.get("shows") == "gradient" and close(color, mean, 1), f"{name}: its color is the picture's mean in light, {mean}: {w} (T810)")
            size = w.get("size") or [0, 0]
            large = size == [W, H] if not way else size[0] > W and size[1] > H
            check(w.get("makes") == 1 and large, f"{name}: one picture, of the pass's size: {size}, {w.get('makes')} (T810)")
            print(f"MEASURE {name}: the wallpaper's picture made in {w.get('made_ms', 0):.1f} ms (T810)", flush=True)
            time.sleep(0.3)
            f0 = ask(ctl, {"cmd": "frames"})["frames"]["drawn"]
            time.sleep(0.5)
            f1 = ask(ctl, {"cmd": "frames"})["frames"]["drawn"]
            check(f1 == f0, f"{name}: at rest nothing is drawn: {f1 - f0} frames in half a second (T810)")

            # A window that comes, moves and goes.
            pr = Probe(target, cenv)
            pr(f"toplevel 240 160 {'%02x%02x%02x' % WIN}")
            win = wait_for(lambda: window(ctl))
            mid = lambda v: (round((v["x"] + 120) * scale), round((v["y"] + 80) * scale))
            box = lambda v: tuple(round(k * scale) for k in (v["x"] - 60, v["y"] - 60, v["x"] + v["width"] + 60, v["y"] + v["height"] + 60))
            over = wait_for(lambda: close(pixel(rows(ctl), *mid(win)), WIN))
            e = off(ctl, box(win))
            check(over and e[0] <= near, f"{name}: a window is over it, the rest is the gradient: {pixel(rows(ctl), *mid(win))}, {e} (T810)")
            # The desktop's own move: Ctrl+Logo and a drag anywhere in it.
            keys = lambda state, *codes: [ask(ctl, {"cmd": "test_key", "code": c, "state": state}) for c in codes]
            keys("press", CTRL, LOGO)
            ask(ctl, {"cmd": "test_drag", "x": win["x"] + 120, "y": win["y"] + 80, "to_x": win["x"] + 220, "to_y": win["y"] + 150})
            keys("release", LOGO, CTRL)
            park(ctl, scale)
            time.sleep(0.3)
            now = window(ctl)
            e = off(ctl, box(now))
            check((now["x"], now["y"]) != (win["x"], win["y"]) and e[0] <= near,
                  f"{name}: where a window was, the gradient is back: from {win['x'], win['y']} to {now['x'], now['y']}, {e} (T810)")
            # The move above took the window out of what it may ask for
            # (mode.rs, `take_out`): a press in it gives that back.
            for state in ("press", "release"):
                ask(ctl, {"cmd": "test_button", "x": now["x"] + 120, "y": now["y"] + 80, "state": state})
            park(ctl, scale)
            whole = lambda: [pixel(rows(ctl), x, y) for x, y in ((3, 3), (W // 2, 3), (W - 4, H - 4), (W // 2, H // 2))]
            pr("fullscreen on")
            time.sleep(0.2)
            got = whole()
            check(all(close(p, (0, 0, 0)) for p in got[:3]) and close(got[3], WIN),
                  f"{name}: a full-screen window that has not followed yet is on its black, not on the gradient: {got} (T810)")
            pr("frame 500")
            full = wait_for(lambda: all(close(p, WIN) for p in whole()))
            check(full, f"{name}: a window over the whole display hides it: {whole()} (T810)")
            pr("fullscreen off")
            pr("frame 500")
            wait_for(lambda: window(ctl)["width"] == now["width"])
            time.sleep(0.3)
            e = off(ctl, box(window(ctl)))
            check(e[0] <= near, f"{name}: out of full screen, the gradient is back: {e} (T810)")
            pr.close()
            pr = None
            wait_for(lambda: window(ctl) is None)
            time.sleep(0.2)
            e, w = off(ctl), wall(ctl)
            check(e[0] <= near and w.get("makes") == 1, f"{name}: the window gone, the gradient is whole, and still the one picture: {e}, {w.get('makes')} (T810)")

            # An older image's background program, over ours.
            sh(f"layer bg background 0 0 {'%02x%02x%02x' % OLD} anchor=tblr")
            time.sleep(0.3)
            got = rows(ctl)
            # The shrink way smooths the last column and row with what is past
            # them, and so does pixman a buffer drawn larger (this layer's at 1.75).
            i = 2 if scale != 1 else 0
            pts = [pixel(got, x, y) for x, y in ((i, i), (W - 1 - i, i), (W // 2, H // 2), (i, H - 1 - i), (W - 1 - i, H - 1 - i))]
            check(all(close(p, OLD) for p in pts), f"{name}: a background layer covers it whole: {pts} (T810)")
            sh("layer-destroy bg")
            time.sleep(0.3)
            e = off(ctl)
            check(e[0] <= near, f"{name}: the background layer gone, ours shows: {e} (T810)")
            if scale != 1:
                continue
            # A picture for each size of pass, and none for an exact scale.
            ask(ctl, {"cmd": "set_scale", "scale": 2})
            park(ctl, 2)
            time.sleep(0.3)
            e, w = off(ctl), wall(ctl)
            check(e[0] <= near and w.get("makes") == 1, f"{name}: another scale the exact way keeps its picture: {e}, {w.get('makes')} (T810)")
            ask(ctl, {"cmd": "set_scale", "scale": 1.75, "way": "shrink"})
            park(ctl, 1.75)
            time.sleep(0.4)
            e, w = off(ctl), wall(ctl)
            check(e[0] <= 1.6 and w.get("makes") == 2 and w["size"][0] > W, f"{name}: the shrink way makes one of its own size: {e}, {w} (T810)")
            ask(ctl, {"cmd": "set_scale", "scale": 1, "way": "exact"})
            park(ctl)
            time.sleep(0.4)
            e, w = off(ctl), wall(ctl)
            check(e[0] <= near and w.get("makes") == 3 and w["size"] == [W, H], f"{name}: back at 1, one of the display's size: {e}, {w} (T810)")
        finally:
            if pr:
                pr.close()
            sh.close()
            stop(comp, log)

    comp, ctl, cenv, log, sh = comp_with(9, "--wallpaper", "none")
    try:
        wait_for(lambda: ask(ctl, {"cmd": "frames"})["frames"]["drawn"] >= 1)
        park(ctl)
        time.sleep(0.3)
        got, w = rows(ctl), wall(ctl)
        pts = [pixel(got, x, y) for x, y in ((0, 0), (W - 1, 0), (W // 2, H // 2), (W - 1, H - 1))]
        check(all(close(p, BG) for p in pts) and w.get("shows") == "none" and w.get("color") is None and w.get("makes") == 0,
              f"{renderer}: --wallpaper none is the plain color, with no picture: {pts}, {w} (T810)")
    finally:
        sh.close()
        stop(comp, log)


def desktop_corners(renderer, target, work):
    """T431: the desktop's rounded corners. Black outside a rounded
    rectangle, the output less what is reserved at its top edge, with the
    design's continuous curve, above the background, the windows and the top
    layer's other surfaces, under the bar (a top-layer surface that reserves
    the top edge), the overlays and the pointer. On both renderers, at 1,
    1.75 and 2, and at 1.75 the shrink way:
    - off (the default, and set back to 0) is the picture before, byte for
      byte;
    - on, every pixel of each corner's square is what is under it times the
      curve's coverage (a Python copy of corners.rs's, which a unit check
      holds to the shader's), and every pixel outside the squares is the
      picture with them off; the bar is whole, a strip at the bottom is cut;
    - "top" rounds the top two only;
    - a full-screen window is whole, and `drawn` says false;
    - a maximized window under a corner is cut, and a press there reaches it;
    - with them on, a frame is not drawn whole (the pointer moved); the frame drawn in full costs at
      most a millisecond and a fifth more with them on (bench, MEASURE);
    - bad values are refused and change nothing."""
    rt = os.path.join(work, renderer + "-desktop-corners")
    os.mkdir(rt, 0o700)
    probe = os.path.join(target, "examples", "probe-client")
    env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1"}
    BG, BAR, STRIP, WIN = (0x80, 0xc0, 0xff), (0xff, 0x00, 0x00), (0x00, 0xaa, 0x00), (0x33, 0x55, 0xaa)
    BAR_H, STRIP_H, R = 24, 30, 16
    seq = [0]

    def comp_at(scale, way=None):
        seq[0] += 1
        sock = os.path.join(rt, f"probe{seq[0]}.sock")
        listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        listener.bind(sock)
        listener.listen(4)
        args = ("--shell", f"{probe} --connect {sock}") + (("--scale", str(scale)) if scale != 1 else ()) + (("--scale-way", way) if way else ())
        comp, ctl, cenv, log = start(renderer, target, rt, f"wayland-dc{seq[0]}", env, args)
        sh = ShellProbe(listener)
        listener.close()
        return comp, ctl, cenv, log, sh

    def pic(ctl):
        w, h, rows = png_rgba(ask(ctl, {"cmd": "picture"})["png"])
        return w, h, rows

    def raw(ctl):
        return ask(ctl, {"cmd": "picture"})["png"]

    def setc(ctl, **kw):
        r = ask(ctl, dict(cmd="set_desktop_corners", **kw))
        time.sleep(0.2)
        return r

    for scale, way in ((1, None), (1.75, None), (2, None), (1.75, "shrink")):
        name = f"{renderer} at {scale}{' (shrink)' if way else ''}"
        comp, ctl, cenv, log, sh = comp_at(scale, way)
        probes = []
        try:
            sh(f"layer bg background 0 0 {'%02x%02x%02x' % BG} anchor=tblr")
            sh(f"layer bar top 0 {BAR_H} {'%02x%02x%02x' % BAR} anchor=tlr exclusive={BAR_H}")
            sh(f"layer strip top 0 {STRIP_H} {'%02x%02x%02x' % STRIP} anchor=blr")
            time.sleep(0.3)
            d0 = ask(ctl, {"cmd": "desktop_corners"})
            dc = d0.get("desktop_corners") or {}
            check(d0.get("ok") and dc.get("radius") == 0 and dc.get("drawn") is False,
                  f"{name}: the desktop's corners are off by default: {d0} (T431)")
            check(dc.get("area", {}).get("y") == BAR_H, f"{name}: their area starts under the bar's {BAR_H} points: {dc.get('area')} (T431)")
            before = raw(ctl)
            pw, ph, off = pic(ctl)
            r = setc(ctl, radius=R)
            dc = r.get("desktop_corners") or {}
            check(r.get("ok") and dc.get("radius") == R and dc.get("corners") == "all" and dc.get("drawn") is True,
                  f"{name}: set to {R} points, all four: {r} (T431)")
            w_, h_, on = pic(ctl)
            # The area in the picture's pixels, as the compositor rounds it.
            top = round(BAR_H * scale)
            rect = (0, top, pw, ph - top)
            if way:
                # The shrink way rounds the area in its picture's pixels, at
                # the next whole scale, whose screen's edge is not a whole
                # pixel there: the area as the screen shows it.
                at = math.ceil(scale)
                k = scale / at
                shown = (round(pw * at / scale), round(ph * at / scale))
                top = round(round(BAR_H * at) * k)
                rect = (0, round(BAR_H * at) * k, shown[0] * k, (shown[1] - round(BAR_H * at)) * k)
            rad = R * scale
            side = dc.get("square_px", 0)
            squares = [(0, top), (pw - side, top), (pw - side, ph - side), (0, ph - side)]
            worst, at, outside_diff = 0, None, 0
            ins = lambda x, y: any(sx <= x < sx + side and sy <= y < sy + side for sx, sy in squares)
            # In the shrink way the screen's last column and row show the
            # picture's edge beyond what its surfaces cover, smoothed in (the
            # same with the corners off): left out there. And on pixman the
            # picture's right and bottom edges land up to a pixel and a half
            # off where gles puts them (seen here, its own question, not
            # this step's): only the top-left corner, at the mapping's
            # origin, is judged there; the others are measured.
            edge = 2 if way else 0
            judged = squares[:1] if way and renderer == "pixman" else squares
            others = 0
            for sx, sy in squares:
                for y in range(sy, min(sy + side, ph - edge)):
                    for x in range(sx, min(sx + side, pw - edge)):
                        c = corner_coverage(rect, rad, (True,) * 4, x + 0.5, y + 0.5)
                        want = tuple(round(v * c) for v in pixel(off, x, y))
                        got = pixel(on, x, y)
                        e = max(abs(a - b) for a, b in zip(got, want))
                        if (sx, sy) not in judged:
                            others = max(others, e)
                        elif e > worst:
                            worst, at = e, (x, y, got, want)
            for y in range(0, ph, 3):
                for x in range(0, pw, 3):
                    if not ins(x, y) and pixel(on, x, y) != pixel(off, x, y):
                        outside_diff += 1
            print(f"MEASURE {name}: the corners against the curve, largest difference {worst} of 255{f' at {at}' if at else ''}, "
                  f"squares of {side} pixels{f'; the three not judged {others}' if len(judged) < 4 else ''} (T431)", flush=True)
            # The shrink way smooths its picture down to the screen: the
            # curve is where it should be, within that smoothing.
            check(side > 0 and worst <= (64 if way else 3), f"{name}: each corner's square is what is under it times the curve: largest difference {worst} (T431)")
            check(outside_diff == 0, f"{name}: outside the squares the picture is the one with the corners off: {outside_diff} pixels differ (T431)")
            check(close(pixel(on, 0, top), (0, 0, 0)) and close(pixel(on, 0, ph - 1), (0, 0, 0)),
                  f"{name}: the area's corner pixels are black, the strip's cut too: {pixel(on, 0, top)}, {pixel(on, 0, ph - 1)} (T431)")
            bar_rows = [pixel(on, x, y) for y in range(top) for x in (0, 1, pw // 2, pw - 1)]
            check(bar_rows == [pixel(off, x, y) for y in range(top) for x in (0, 1, pw // 2, pw - 1)] and close(pixel(on, pw // 2, top // 2), BAR),
                  f"{name}: the bar is whole, above the corners: {pixel(on, 0, top - 1)}, {pixel(on, pw - 1, 0)} (T431)")
            r = setc(ctl, corners="top")
            _, _, tp = pic(ctl)
            check(r.get("ok") and close(pixel(tp, 0, top), (0, 0, 0)) and pixel(tp, 0, ph - 1) == pixel(off, 0, ph - 1) and pixel(tp, pw - 1, ph - 1) == pixel(off, pw - 1, ph - 1),
                  f"{name}: \"top\" rounds the top two only: {pixel(tp, 0, top)}, {pixel(tp, 0, ph - 1)} (T431)")
            for bad in ({"radius": R + 49}, {"radius": -1}, {"radius": 2.5}, {"corners": "left"}, {"radius": "big"}):
                rb = ask(ctl, dict(cmd="set_desktop_corners", **bad))
                check(rb.get("ok") is False and ask(ctl, {"cmd": "desktop_corners"})["desktop_corners"]["corners"] == "top",
                      f"{name}: {bad} is refused and changes nothing: {rb} (T431)")
            setc(ctl, corners="all")
            r = setc(ctl, radius=0)
            check(r.get("ok") and raw(ctl) == before, f"{name}: set back to 0, the picture is the one before, byte for byte (T431)")
            r = setc(ctl, radius=R)
            r = setc(ctl, radius="default")
            check(r.get("ok") and r["desktop_corners"]["radius"] == 0 and raw(ctl) == before, f"{name}: \"default\" is off, the picture before (T431)")
            if scale != 1:
                continue
            # A maximized window under a corner: cut; a press there reaches it.
            setc(ctl, radius=R)
            pr = Probe(target, cenv)
            probes.append(pr)
            pr(f"toplevel 300 200 {'%02x%02x%02x' % WIN} maximized")
            time.sleep(0.4)
            _, _, mx = pic(ctl)
            check(close(pixel(mx, 0, top), (0, 0, 0)) and close(pixel(mx, R, top + R), WIN),
                  f"{name}: a maximized window is cut by the corner: {pixel(mx, 0, top)}, inside {pixel(mx, R, top + R)} (T431)")
            ask(ctl, {"cmd": "test_click", "x": 1, "y": top + 1})
            got = pr("pointer")
            check(re.search(r"buttons [1-9]", got or "") is not None, f"{name}: a press in the corner's black reaches the window under it: {got} (T431)")
            # Damage.
            dmg = lambda: ask(ctl, {"cmd": "frames"})["frames"].get("damaged_px", -1)
            setc(ctl, radius=0)
            a = dmg()
            setc(ctl, radius=R)
            turned = dmg() - a
            # A frame after that is not a whole one: the pointer moved.
            a = dmg()
            ask(ctl, {"cmd": "test_motion", "x": pw // 2, "y": ph // 2})
            time.sleep(0.2)
            ask(ctl, {"cmd": "test_motion", "x": pw // 2 + 20, "y": ph // 2 + 10})
            time.sleep(0.2)
            moved = dmg() - a
            print(f"MEASURE {name}: damage, turning them on {turned} pixels (4 squares are {4 * side * side}; the output is {pw * ph}), "
                  f"then the pointer moved twice {moved} (T431)", flush=True)
            check(0 < moved < pw * ph // 4, f"{name}: with the corners on, a frame is not drawn whole: the pointer moved, {moved} pixels damaged (T431)")
            # Cost: the scene drawn in full, on and off.
            bench = lambda: sorted(ask(ctl, {"cmd": "bench", "frames": 60}, timeout=60)["ms"])
            ask(ctl, {"cmd": "bench", "frames": 10}, timeout=60)
            on_ms = bench()
            setc(ctl, radius=0)
            off_ms = bench()
            med = lambda v: v[len(v) // 2]
            seen = f"median on {med(on_ms):.2f} ms, off {med(off_ms):.2f} ms"
            print(f"MEASURE {name}: the frame drawn in full, {seen} (T431)", flush=True)
            check(med(on_ms) <= med(off_ms) + 1.2, f"{name}: the corners cost at most 1.2 ms a frame drawn in full: {seen} (T431)")
            # A full-screen window is whole.
            setc(ctl, radius=R)
            pr("fullscreen on")
            pr(f"buffer {pw} {ph}")
            time.sleep(0.4)
            dc = ask(ctl, {"cmd": "desktop_corners"})["desktop_corners"]
            _, _, fs = pic(ctl)
            got = [pixel(fs, x, y) for x, y in ((0, 0), (pw - 1, 0), (pw - 1, ph - 1), (0, ph - 1), (0, top), (1, top + 1))]
            check(dc.get("drawn") is False and all(close(g, WIN) for g in got),
                  f"{name}: a full-screen window is whole: drawn {dc.get('drawn')}, its corner pixels {got} (T431)")
            pr("fullscreen off")
            time.sleep(0.4)
            check(ask(ctl, {"cmd": "desktop_corners"})["desktop_corners"].get("drawn") is True, f"{name}: out of full screen, the corners are back (T431)")
        finally:
            for pr in probes:
                pr.close()
            sh.close()
            stop(comp, log)


def focus_after_menu(renderer, target, work):
    """T441: when an app goes, or its window is unmapped, with one of its
    menus open (a popup grab), the keyboard goes to the window left on top;
    a layer surface that holds the keyboard keeps it. Two windows, B on
    screen throughout; each case ends with a key that reaches B."""
    rt = os.path.join(work, renderer + "-focus-menu")
    os.mkdir(rt, 0o700)
    sock = os.path.join(rt, "probe.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(sock)
    listener.listen(4)
    probe = os.path.join(target, "examples", "probe-client")
    comp, ctl, cenv, log = start(renderer, target, rt, "wayland-focus-menu", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"},
                                 ("--shell", f"{probe} --connect {sock}"))
    probes, sh = [], None
    focused = lambda: [w["id"] for w in ask(ctl, {"cmd": "windows"})["windows"] if w["focused"]]
    count = lambda p: int(p("keys").split()[1])
    try:
        sh = ShellProbe(listener)
        b = Probe(target, cenv)
        probes.append(b)
        b("toplevel 500 60 aa5533")
        wb = [w for w in ask(ctl, {"cmd": "windows"})["windows"] if w["mapped"]][-1]

        def opened():
            """A, focused by a click, with a menu open; the keyboard on it."""
            a = Probe(target, cenv)
            probes.append(a)
            a("toplevel 300 200 3355aa")
            wa = [w for w in ask(ctl, {"cmd": "windows"})["windows"] if w["mapped"] and w["id"] != wb["id"]][-1]
            inside = lambda w, x, y: w["x"] <= x < w["x"] + w["width"] and w["y"] <= y < w["y"] + w["height"]
            pt = next((x, y) for y in range(wa["y"] + 2, wa["y"] + wa["height"], 4)
                      for x in range(wa["x"] + 2, wa["x"] + wa["width"], 4) if not inside(wb, x, y))
            ask(ctl, {"cmd": "test_click", "x": pt[0], "y": pt[1]})
            r = a(f"popup 40 40 ff0000 grab {a('serial').split()[-1]}")
            return a, r

        def gone(a):
            a.close()
            probes.remove(a)
            time.sleep(0.2)

        def reaches_b(what):
            k0 = count(b)
            ask(ctl, {"cmd": "test_key", "code": 30})
            k1 = count(b)
            check(focused() == [wb["id"]] and k1 == k0 + 1,
                  f"{renderer}: {what}: the keyboard is on B and a key reaches it: focused {focused()}, B's keys {k0}->{k1} (T441)")

        # 1. Unmapped with its menu open, then the menu ends, then it closes.
        a, r = opened()
        check(r == "ok done 0", f"{renderer}: A's menu has the grab: {r} (T441)")
        a("unmap")
        a("popup-destroy")
        time.sleep(0.2)
        reaches_b("A unmapped with its menu open, the menu ended")
        gone(a)
        reaches_b("then A closed")

        # 2. The app goes with its menu open.
        a, r = opened()
        gone(a)
        reaches_b("A's app went with its menu open")

        # 3. The same with a submenu open (a popup of the popup, grabbing).
        a, r = opened()
        r2 = a("submenu 30 30 00ff00 grab last")
        check(r2 == "ok done 0", f"{renderer}: A's submenu has the grab: {r2} (T441)")
        gone(a)
        reaches_b("A's app went with a submenu open")
        a, r = opened()
        a("submenu 30 30 00ff00 grab last")
        a("unmap")
        time.sleep(0.2)
        reaches_b("A unmapped with a submenu open")
        gone(a)

        # 4. A menu open when an exclusive layer surface takes the keyboard:
        # A going leaves the keyboard on the layer; when the layer goes, B.
        a, r = opened()
        sh("layer kb overlay 100 100 00ff00 keyboard=exclusive")
        s0 = int(sh("keys").split()[1])
        gone(a)
        ask(ctl, {"cmd": "test_key", "code": 30})
        s1 = int(sh("keys").split()[1])
        check(s1 == s0 + 1 and focused() == [], f"{renderer}: A's app gone under an exclusive layer surface: the key still goes to the layer: {s0}->{s1}, focused {focused()} (T441)")
        sh("layer-destroy kb")
        time.sleep(0.2)
        reaches_b("the layer gone")
        a, r = opened()
        sh("layer kb overlay 100 100 00ff00 keyboard=exclusive")
        s0 = int(sh("keys").split()[1])
        a("unmap")
        time.sleep(0.2)
        ask(ctl, {"cmd": "test_key", "code": 30})
        s1 = int(sh("keys").split()[1])
        check(s1 == s0 + 1 and focused() == [], f"{renderer}: A unmapped under an exclusive layer surface: the key still goes to the layer: {s0}->{s1}, focused {focused()} (T441)")
        sh("layer-destroy kb")
        time.sleep(0.2)
        reaches_b("the layer gone, A unmapped")
        gone(a)
    finally:
        for pr in probes:
            pr.close()
        if sh:
            sh.close()
        stop(comp, log)
        listener.close()


def popup_keyboard(renderer, target, work):
    """T583: when a popup that holds the keyboard (a menu's grab) goes, the
    keyboard goes in the same turn to what is under it, the menu below it or
    its window, with no input needed, and the pointer's grab ends with it:
    a key and a click right after a menu closes reach the window. Smithay's
    grabs look only at their next event, so the window stayed without the
    keyboard until then (an app showed itself inactive), and a pointer that
    had been over the menu lost its next click. Then the app gone with its
    menu open: the keyboard is on no dead surface. T683: a menu hidden as
    Chromium and GTK 4 hide theirs, and shown again on the same surface."""
    rt = os.path.join(work, renderer + "-popup-keyboard")
    os.mkdir(rt, 0o700)
    sock = os.path.join(rt, "shell.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(sock)
    listener.listen(4)
    shell = os.path.join(target, "examples", "probe-client")
    comp, ctl, cenv, log = start(renderer, target, rt, "wayland-popup-keyboard",
                                 {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_LOG": "warn,rouge_compositor=info,rouge_compositor::popup_grab=debug"},
                                 ("--shell", f"{shell} --connect {sock}"))
    probes, sh = [], None
    grabs = lambda: ask(ctl, {"cmd": "info"}).get("grabs")  # noqa: E731
    mapped = lambda: [w for w in ask(ctl, {"cmd": "windows"})["windows"] if w["mapped"]]  # noqa: E731
    focused = lambda: [w["id"] for w in mapped() if w["focused"]]  # noqa: E731
    free = {"pointer": False, "keyboard": False}
    try:
        # A bar, a shell piece that never takes the keyboard: another
        # client's surface for a press outside a menu.
        sh = ShellProbe(listener)
        sh("layer bar top 0 28 222222 anchor=tlr exclusive=28 keyboard=none")
        inside = lambda w, x, y, m=0: w["x"] - m <= x < w["x"] + w["width"] + m and w["y"] - m <= y < w["y"] + w["height"] + m  # noqa: E731
        by_id = lambda i: next((w for w in mapped() if w["id"] == i), {})  # noqa: E731
        top = lambda: mapped()[-1]["id"]  # noqa: E731

        def place(i, x, y):
            """Window `i` moved to (x, y) by the compositor's own drag (the
            Control and Command keys held), wherever it was placed."""
            w = by_id(i)
            for code in (29, 125):
                ask(ctl, {"cmd": "test_key", "code": code, "state": "press"})
            ask(ctl, {"cmd": "test_drag", "x": w["x"] + 20, "y": w["y"] + 20, "to_x": x + 20, "to_y": y + 20})
            for code in (125, 29):
                ask(ctl, {"cmd": "test_key", "code": code, "state": "release"})
            return by_id(i)

        def clear_at(at_, owner, what):
            """`at_` on `owner`'s window (None: on no window), 24 points
            clear of every other: else a FAIL line with the windows'
            rectangles, and the step goes no further."""
            others = [w for w in mapped() if not owner or w["id"] != owner["id"]]
            ok = (not owner or inside(owner, *at_)) and not any(inside(w, *at_, 24) for w in others)
            if not ok:
                rects = [(w["id"], w["x"], w["y"], w["width"], w["height"]) for w in mapped()]
                check(False, f"{renderer}: {what} at {at_} is clear of the other windows: windows (id, x, y, w, h) {rects} (T583)")
            return ok

        # Two apps placed by the check, apart: B (500x300) at the bottom
        # right, A (300x200) at the top left, under a bar 28 points tall.
        b = Probe(target, cenv)
        probes.append(b)
        b("toplevel 500 300 aa5533")
        wb = place(mapped()[-1]["id"], 280, 280)
        a = Probe(target, cenv)
        probes.append(a)
        a("toplevel 300 200 3355aa")
        wa = place(mapped()[-1]["id"], 40, 60)
        # A point of A's away from its menu (100x60, centred on the window's
        # point 10, 10, as the probe's positioner asks; or slid inside it)
        # and the submenu; one on the menu wherever it is slid.
        pt = (wa["x"] + 250, wa["y"] + 150)
        on_menu = (wa["x"] + 5, wa["y"] + 5)
        on_b = (wb["x"] + 250, wb["y"] + 150)
        on_nothing = (600, 100)
        if not (clear_at(pt, wa, "A's point") and clear_at(on_b, wb, "B's point") and clear_at(on_nothing, None, "a point on nothing")):
            return
        for p_ in (a, b):  # the keys of the drags read and dropped
            p_("keys-on")
            p_("kevents")

        def opened(sub=None):
            """A focused by a click, its menu open with a grab, and with
            `sub` its submenu grabbing with the click's serial ("hover", as a
            submenu opened by hovering has) or a key's ("key"); what A was
            told so far read and dropped. With a submenu: the answers and the
            keyboard's enters and leaves as the submenu opened."""
            ask(ctl, {"cmd": "test_click", "x": pt[0], "y": pt[1]})
            r = a("popup 100 60 22aa22 grab last")
            ev = None
            if sub:
                if sub == "key":
                    ask(ctl, {"cmd": "test_key", "code": 30})
                a("kevents")
                r = (r, a("submenu 30 30 00ff00 grab last"))
                ev = a("kevents")
            a("order")
            a("keys-on")
            a("kevents")
            return (r, ev) if sub else r

        # 1. The menu destroyed by its app, no input after it.
        r = opened()
        g0, kf0 = grabs(), a("kfocus")
        a("popup-destroy")
        kf1, g1, o = a("kfocus"), grabs(), a("order")
        check(r == "ok done 0" and kf0 == "kfocus popup" and g0 == {"pointer": True, "keyboard": True}
              and kf1 == "kfocus main" and "kenter" in o.split() and g1 == free,
              f"{renderer}: a menu destroyed by its app, no input after it: the keyboard back on the window at once "
              f"({r}; {kf0}, grabs {g0}; then {kf1}, {o}, grabs {g1}) (T583)")

        # 2. Escape to the menu, the app closes it, then a letter: no pointer
        # event between.
        r = opened()
        ask(ctl, {"cmd": "test_key", "code": 1})
        a("popup-destroy")
        ask(ctl, {"cmd": "test_key", "code": 30})
        k = a("keys-on")
        check(r == "ok done 0" and k == "keys-on other,main",
              f"{renderer}: Escape closes a menu, then a letter with no pointer event between: Escape on the menu (gone since), "
              f"the letter on the window: {k} (T583)")

        # 3. The pointer over the menu, Escape, then one right click where
        # the pointer stands, nothing between (no motion): the window gets
        # the press and the release once, and its keyboard enter came before
        # them, with no leave after it (an app's focus true, then no false).
        r = opened()
        ask(ctl, {"cmd": "test_motion", "x": on_menu[0], "y": on_menu[1]})
        ask(ctl, {"cmd": "test_key", "code": 1})
        a("popup-destroy")
        n0 = a("pointer").split()
        a("order")
        for st in ("press", "release"):
            ask(ctl, {"cmd": "test_button", "x": 0, "y": 0, "state": st, "button": 0x111, "still": True})
        n1, o = a("pointer").split(), a("order")
        got = int(n1[3]) - int(n0[3]) if len(n0) > 3 and len(n1) > 3 else None
        check(r == "ok done 0" and got == 2 and o == "order press release" and grabs() == free,
              f"{renderer}: the pointer over a menu closed with Escape, then one right click where it stands: the window gets "
              f"{got} button events of 2 ({' '.join(n0)} -> {' '.join(n1)}), and after the menu went: {o} (T583)")

        # 4. Nested, the submenu grabbing with its menu's serial (hover) and
        # with a key's: the keyboard goes from the menu to the submenu with
        # no leave or enter of the window, and the grab holds (a key reaches
        # the submenu); Escape in the submenu, the keyboard on the menu at
        # once; Escape in the menu, the window.
        for sub in ("hover", "key"):
            log_at = os.path.getsize(log.name)
            r, ev = opened(sub)
            kf0, g0 = a("kfocus"), grabs()
            ask(ctl, {"cmd": "test_key", "code": 30})
            k0 = a("keys-on")
            check(r == ("ok done 0", "ok done 0") and ev == "kevents leave:popup,enter:submenu" and kf0 == "kfocus submenu"
                  and g0 == {"pointer": True, "keyboard": True} and k0 == "keys-on submenu",
                  f"{renderer}: a submenu grabbing with {'its menu' if sub == 'hover' else 'a key'}'s serial: the keyboard from the menu to it "
                  f"with nothing told to the window ({r}; {ev}), {kf0}, grabs {g0}, a key on it: {k0} (T583)")
            if kf0 != "kfocus submenu":
                log.flush()
                with open(log.name, errors="replace") as f:
                    f.seek(log_at)
                    print("    the compositor's log as the menu and its submenu opened:\n      " + "\n      ".join(f.read().splitlines()[-30:]), flush=True)
            ask(ctl, {"cmd": "test_key", "code": 1})
            a("submenu-destroy")
            kf1, g1 = a("kfocus"), grabs()
            ask(ctl, {"cmd": "test_key", "code": 30})
            k1 = a("keys-on")
            check(kf1 == "kfocus popup" and g1 == {"pointer": True, "keyboard": True} and k1 == "keys-on other,popup",
                  f"{renderer}: ({sub}) Escape in the submenu, which its app closes: the keyboard on the menu at once ({kf1}), "
                  f"the grab held ({g1}), the next letter on the menu: {k1} (T583)")
            ask(ctl, {"cmd": "test_key", "code": 1})
            a("popup-destroy")
            kf2, g2 = a("kfocus"), grabs()
            ask(ctl, {"cmd": "test_key", "code": 30})
            k2 = a("keys-on")
            check(kf2 == "kfocus main" and g2 == free and k2 == "keys-on other,main",
                  f"{renderer}: ({sub}) then Escape in the menu: the keyboard on the window at once ({kf2}, grabs {g2}), "
                  f"the next letter there: {k2} (T583)")

        # 5. A press outside the menus while the submenu is open (D63, the
        # classic rule), on another app's window, on the bar (a shell piece:
        # another client) or on nothing: it dismisses the whole chain and is
        # consumed. No client gets it or its release; it activates and
        # raises nothing; the keyboard is on the menus' window at the press,
        # which stays the active one and on top. The app then destroys its
        # menus, as on popup_done; the first click on its window after that
        # is its window's, and the window keeps the keyboard.
        on_bar = (SIZE[0] - 20, 10)
        for where, at_, other in (("another app's window", on_b, b), ("the bar", on_bar, sh), ("nothing", on_nothing, None)):
            r, ev = opened("hover")
            o0 = other("pointer").split() if other else []
            if other:
                other("kevents")
            d0 = int(a("popup-done").split()[1])
            ask(ctl, {"cmd": "test_button", "x": at_[0], "y": at_[1], "state": "press"})
            g, kf, d1 = grabs(), a("kfocus"), int(a("popup-done").split()[1])
            ask(ctl, {"cmd": "test_button", "x": at_[0], "y": at_[1], "state": "release"})
            o1, kb = (other("pointer").split(), other("kevents")) if other else ([], "kevents -")
            f, t = focused(), top()
            a("popup-destroy")
            got = int(o1[3]) - int(o0[3]) if len(o0) > 3 and len(o1) > 3 else (0 if not other else None)
            check(at_ is not None and r == ("ok done 0", "ok done 0") and g == free and kf == "kfocus main" and d1 - d0 == 2,
                  f"{renderer}: a press on {where} {at_} with a submenu open: at the press, the whole chain dismissed ({d1 - d0} of 2), "
                  f"the grabs {g}, A's keyboard {kf} (T583)")
            check(got == 0 and kb == "kevents -",
                  f"{renderer}: ({where}) the press and its release consumed: {where}'s client got {got} button events and no keyboard ({kb}) (T583)")
            check(f == [wa["id"]] and t == wa["id"],
                  f"{renderer}: ({where}) nothing activated or raised: focused {f}, on top {t} (A is {wa['id']}) (T583)")
            o0 = a("order")
            ask(ctl, {"cmd": "test_click", "x": pt[0], "y": pt[1]})
            kfa, f2, o = a("kfocus"), focused(), a("order")
            check(kfa == "kfocus main" and f2 == [wa["id"]] and "kleave" not in o.split(),
                  f"{renderer}: ({where}) then the first click on A's window: A's keyboard {kfa}, focused {f2}, A told since the menus went "
                  f"{o0}, at the click {o} (T583)")

        # A press on the menus' own app, on its window outside the menus,
        # goes through the grab as before: to the window, and the menus stay
        # (the app decides).
        r, ev = opened("hover")
        p0, d0 = a("pointer").split(), int(a("popup-done").split()[1])
        ask(ctl, {"cmd": "test_button", "x": pt[0], "y": pt[1], "state": "press"})
        ask(ctl, {"cmd": "test_button", "x": pt[0], "y": pt[1], "state": "release"})
        p1, d1, g = a("pointer").split(), int(a("popup-done").split()[1]), grabs()
        a("popup-destroy")
        n = int(p1[3]) - int(p0[3]) if len(p0) > 3 and len(p1) > 3 else None
        check(n == 2 and d1 == d0 and g == {"pointer": True, "keyboard": True},
              f"{renderer}: a press on the menus' own window outside them goes to it through the grab ({n} of 2 button events), "
              f"the menus stay ({d1 - d0} dismissed, grabs {g}) (T583)")

        # A wheel turn over another app's window with a menu open (as it is,
        # README): the grab gives it to no client there, and the menus stay.
        r, ev = opened("hover")
        s0 = b("scrolled")
        ask(ctl, {"cmd": "test_motion", "x": on_b[0], "y": on_b[1]})
        ask(ctl, {"cmd": "test_scroll", "source": "wheel", "dy": 15, "v120_y": 120})
        s1, g = b("scrolled"), grabs()
        a("popup-destroy")
        check(s1 == s0 and g == {"pointer": True, "keyboard": True},
              f"{renderer}: a wheel turn over another app's window with a menu open reaches no client ({s0} -> {s1}) and the menus stay "
              f"(grabs {g}) (T583)")
        ask(ctl, {"cmd": "test_click", "x": pt[0], "y": pt[1]})

        # 5b. T683: a menu hidden as Chromium and GTK 4 do (its xdg_popup
        # destroyed, then a commit of the bare surface with no buffer), then
        # shown again on the same surface. The compositor holds nothing of
        # the hidden one: no picture, no grab. The one shown again is a menu
        # like any other: drawn, and dismissed by a press outside. Shown
        # again both after the hide was answered and in one batch with it.
        green, menu_px = (0x22, 0xaa, 0x22), (wa["x"] + 30, wa["y"] + 20)
        seen = lambda: close(pixel(png_rgba(ask(ctl, {"cmd": "picture"})["png"])[2], *menu_px), green)  # noqa: E731
        log.flush()
        log_at = os.path.getsize(log.name)
        r = opened()
        drawn = wait_for(seen, 3)
        h = a("popup-hide")
        kf, g = a("kfocus"), grabs()
        left = wait_for(lambda: not seen(), 3)
        check(r == "ok done 0" and drawn and h == "ok" and kf == "kfocus main" and g == free and left,
              f"{renderer}: a menu hidden by its app, its bare surface committed after: the app goes on ({h}), the keyboard on the window "
              f"({kf}), grabs {g}, drawn before {bool(drawn)}, gone after {bool(left)} (T683)")
        for how in ("after the hide", "in one batch with the hide"):
            ask(ctl, {"cmd": "test_click", "x": pt[0], "y": pt[1]})
            r = a("popup-over 100 60 22aa22 grab last")
            kf0, g0, drawn = a("kfocus"), grabs(), wait_for(seen, 3)
            check(r == "ok done 0" and kf0 == "kfocus popup" and g0 == {"pointer": True, "keyboard": True} and drawn,
                  f"{renderer}: the menu shown again on the same surface, {how}: {r}, {kf0}, grabs {g0}, drawn {bool(drawn)} (T683)")
            if how == "after the hide":
                continue
            d0 = int(a("popup-done").split()[1])
            for st in ("press", "release"):
                ask(ctl, {"cmd": "test_button", "x": on_nothing[0], "y": on_nothing[1], "state": st})
            d1, kf1, g1 = int(a("popup-done").split()[1]), a("kfocus"), grabs()
            left = wait_for(lambda: not seen(), 3)
            check(d1 - d0 == 1 and kf1 == "kfocus main" and g1 == free and left,
                  f"{renderer}: a press outside that menu dismisses it ({d1 - d0} of 1): {kf1}, grabs {g1}, gone {bool(left)} (T683)")
        a("popup-hide")
        # What the compositor logged meanwhile: nothing above information
        # but the event loop's line for a source taken out in the same turn as
        # its event came: that event is dropped, which is what is wanted (hosted
        # run 51341671554 had it here). It comes from the frame callbacks'
        # timer; branch kit/t683-removed-source has that timer end by itself.
        # When it is on main, this allowance goes: such a line is then news.
        log.flush()
        with open(log.name, errors="replace") as f:
            f.seek(log_at)
            loud = [ln.strip() for ln in f if " ERROR " in ln or " WARN " in ln]
        other = [ln for ln in loud if "calloop::loop_logic: Received an event for non-existent source" not in ln]
        check(not other, f"{renderer}: nothing else is logged as an error or a warning by it: {other} (T683)")

        # 6. The app gone with its menu open (no destroy request: the
        # connection closed), a menu shown again on a hidden one's surface
        # (T683): no input needed for the keyboard to leave its dead
        # surfaces for the window left on top.
        opened()
        a("popup-hide")
        ask(ctl, {"cmd": "test_click", "x": pt[0], "y": pt[1]})
        r = a("popup-over 100 60 22aa22 grab last")
        a.p.kill()
        a.p.wait()
        probes.remove(a)
        for f in (a.p.stdin, a.p.stdout):
            try:
                f.close()
            except OSError:
                pass
        gone = wait_for(lambda: len(mapped()) == 1, 3)
        kf, g, f = b("kfocus"), grabs(), focused()
        check(r == "ok done 0" and gone and kf == "kfocus main" and g == free and f == [wb["id"]],
              f"{renderer}: the app gone with its menu open: the keyboard on the window left ({kf}, focused {f}), "
              f"the grabs {g}, no input needed (T583)")
        ask(ctl, {"cmd": "test_key", "code": 30})
        k = b("keys-on")
        check(k == "keys-on main", f"{renderer}: then a letter reaches that window: {k} (T583)")

        # 7. After a consumed press the pointer is simply over the other
        # app's window; the next press there is any first press on it: the
        # press goes to it, and its window comes forward at the release
        # (D213). A new app on top, with a menu open; B under it.
        a2 = Probe(target, cenv)
        probes.append(a2)
        a2("toplevel 300 200 3355aa")
        w2 = place(mapped()[-1]["id"], 40, 60)
        if not (clear_at(pt, w2, "the new app's point") and clear_at(on_b, by_id(wb["id"]), "B's point")):
            return
        ask(ctl, {"cmd": "test_click", "x": pt[0], "y": pt[1]})
        r = a2("popup 100 60 22aa22 grab last")
        ask(ctl, {"cmd": "test_button", "x": on_b[0], "y": on_b[1], "state": "press"})
        ask(ctl, {"cmd": "test_button", "x": on_b[0], "y": on_b[1], "state": "release"})
        a2("popup-destroy")
        f0, p0 = focused(), b("pointer").split()
        ask(ctl, {"cmd": "test_button", "x": on_b[0], "y": on_b[1], "state": "press", "still": True})
        p1, f1 = b("pointer").split(), focused()
        ask(ctl, {"cmd": "test_button", "x": on_b[0], "y": on_b[1], "state": "release", "still": True})
        p2, f2, t2, kb = b("pointer").split(), focused(), top(), b("kfocus")
        n1 = int(p1[3]) - int(p0[3]) if len(p0) > 3 and len(p1) > 3 else None
        n2 = int(p2[3]) - int(p0[3]) if len(p0) > 3 and len(p2) > 3 else None
        check(r == "ok done 0" and f0 == [w2["id"]] and n1 == 1 and f1 == [w2["id"]] and n2 == 2 and f2 == [wb["id"]] and t2 == wb["id"]
              and kb == "kfocus main",
              f"{renderer}: the next press on the other app's window, after the consumed one ({r}; focused {f0}), is a first press: the press "
              f"to it ({n1} of 1) with the menu's app still focused ({f1}), then at the release {n2} of 2, focused {f2}, on top {t2}, "
              f"its keyboard {kb} (B is {wb['id']}) (T583)")
    finally:
        for pr in probes:
            pr.close()
        if sh:
            sh.close()
        stop(comp, log)
        listener.close()


def bar_menus(renderer, target, work):
    """T879: a menu out of a bar, a layer surface that never takes the
    keyboard. While it is open the keyboard is in it, by its grab, and the
    active window stays active and the feed's focus. When it ends, however it
    ends, the keyboard is back on the active window in the same turn: closed
    by its app, by a press outside (consumed: it activates nothing), by a
    change of scale, by the bar destroyed or made again with the menu open, by
    the bar's process gone. With no window active (after a press on the
    desktop), none becomes so by a menu opened and closed. From one title to
    the next, the second menu opens with the first one's press."""
    rt = os.path.join(work, renderer + "-bar-menus")
    os.mkdir(rt, 0o700)
    folder = os.path.join(rt, "shell.d")
    os.mkdir(folder)
    sock = os.path.join(rt, "bar.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(sock)
    listener.listen(4)
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    with open(os.path.join(folder, "bar.shell"), "w") as f:
        f.write(f"command = {probe} --connect {sock}\norder = 10\nfeed = yes\n")
    comp, ctl, cenv, log = start(renderer, target, rt, "wayland-bar-menus",
                                 {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_LOG": "warn,rouge_compositor=info,rouge_compositor::popup_grab=debug"},
                                 ("--shell-folders", folder))
    probes, bar = [], None
    free, held = {"pointer": False, "keyboard": False}, {"pointer": True, "keyboard": True}
    BAR = "layer bar top 0 28 222222 anchor=tlr exclusive=28 keyboard=none"
    MENU, W, H, GREEN = SIZE[0] - 160, 100, 60, (0x22, 0xAA, 0x22)
    grabs = lambda: ask(ctl, {"cmd": "info"}).get("grabs")  # noqa: E731
    stack = lambda: [w for w in ask(ctl, {"cmd": "windows"})["windows"] if w["mapped"]]  # noqa: E731
    focused = lambda: [w["id"] for w in stack() if w["focused"]]  # noqa: E731
    dones = lambda: int((bar("popup-done").split() + ["", "-1"])[1])  # noqa: E731
    drawn = lambda: close(pixel(png_rgba(ask(ctl, {"cmd": "picture"})["png"])[2], MENU + 20, 28 + 20), GREEN)  # noqa: E731

    heard = [0]

    def said():
        """The focus the feed gave since the last time asked, line by line
        (the probe answers with every line since its start)."""
        r = bar("feed")
        lines = [json.loads(ln) for ln in json.loads(r)["lines"]] if r.startswith("{") else [r]
        new, heard[0] = lines[heard[0]:], len(lines)
        return [ln["focus"] and ln["focus"]["title"] if isinstance(ln, dict) and "focus" in ln else ln for ln in new]

    def button(at_, *states):
        for st in states or ("press", "release"):
            ask(ctl, {"cmd": "test_button", "x": at_[0], "y": at_[1], "state": st})

    def letter():
        ask(ctl, {"cmd": "test_key", "code": 30})

    def opened():
        """The bar pressed, its menu open with that press's grab; what the
        clients were told so far read and dropped."""
        for p_ in (pa, pb):
            for c in ("order", "keys-on"):
                p_(c)
        bar("keys-on")
        said()
        button((MENU + 10, 10))
        return bar(f"popup-of bar {MENU} {W} {H} 22aa22 grab last")

    try:
        try:
            bar = ShellProbe(listener)
        except OSError as e:
            check(False, f"{renderer}: the bar piece started and connected: {e!r} (T879)")
            return
        r = bar(BAR)
        ids = []
        for rgb, title in (("3355aa", "a"), ("aa5533", "b")):
            pr = Probe(target, cenv)
            probes.append(pr)
            before = {w["id"] for w in stack()}
            pr(f"toplevel 300 200 {rgb}")
            pr(f"title {title}")
            pr("frame 300")
            ids.append(next(w["id"] for w in stack() if w["id"] not in before))
        pa, pb = probes
        ia, ib = ids
        a, b = (next(w for w in stack() if w["id"] == i) for i in ids)
        hit = lambda w, x, y: w["x"] <= x < w["x"] + w["width"] and w["y"] <= y < w["y"] + w["height"]  # noqa: E731
        on_a, on_b, desk = (a["x"] + 10, a["y"] + 10), (b["x"] + 150, b["y"] + 150), (SIZE[0] - 10, SIZE[1] - 10)
        clear = (hit(a, *on_a) and not hit(b, *on_a) and hit(b, *on_b) and not hit(a, *desk) and not hit(b, *desk)
                 and not any(w["x"] + w["width"] > MENU and w["y"] < 28 + H for w in (a, b)))
        check(r.startswith("configured") and focused() == [ib] and clear,
              f"{renderer}: two windows, the second active, a bar along the top, the menu's place and the points pressed clear "
              f"(set-up: {r}, focused {focused()}, a {a}, b {b}) (T879)")
        if not clear:
            return

        # 1. Open: the menu under the bar, the keyboard in it, the window
        # still active and still the feed's. Then closed by its app.
        r = opened()
        letter()
        kf, k, g, seen, o, f = bar("kfocus"), bar("keys-on"), grabs(), wait_for(drawn, 3), pb("order"), said()
        check(r == "ok done 0" and kf == "kfocus popup" and k == "keys-on popup" and g == held and seen,
              f"{renderer}: a menu out of a bar that takes no keyboard: {r}, drawn {bool(seen)}, the keyboard in it ({kf}, a letter: {k}), grabs {g} (T879)")
        check(o == "order kleave" and f == [],
              f"{renderer}: meanwhile the active window stays active ({o}) and the feed says nothing new ({f}) (T879)")
        n0 = bar("pointer").split()
        button((MENU + 20, 28 + 20))
        n1 = bar("pointer").split()
        got = int(n1[3]) - int(n0[3]) if len(n0) > 3 and len(n1) > 3 else None
        bar("popup-destroy")
        kf, g = pb("kfocus"), grabs()
        letter()
        k, f = pb("keys-on"), said()
        check(got == 2 and kf == "kfocus main" and g == free and k == "keys-on main" and f == [] and focused() == [ib],
              f"{renderer}: a press in the menu reaches it ({got} of 2 button events); closed by its app, the keyboard is back on the active window "
              f"({kf}, a letter: {k}), grabs {g}, the feed says nothing ({f}) (T879)")

        # 2. A press outside it: on the active window, on the other, on the
        # desktop. The menu dismissed, the press consumed, nothing activated,
        # the keyboard back on the active window at the press.
        for where, at_ in (("the active window", on_b), ("the other window", on_a), ("the desktop", desk)):
            r, d0, pa0, pb0 = opened(), dones(), pa("pointer").split(), pb("pointer").split()
            button(at_, "press")
            kf, kbar, g, d = pb("kfocus"), bar("kfocus"), grabs(), dones() - d0
            button(at_, "release")
            letter()
            k, f, o = pb("keys-on"), said(), pa("order")
            got = [int(n1[3]) - int(n0[3]) for n0, n1 in ((pa0, pa("pointer").split()), (pb0, pb("pointer").split()))]
            bar("popup-destroy")
            check(r == "ok done 0" and d == 1 and g == free and kf == "kfocus main" and kbar == "kfocus none" and k == "keys-on main",
                  f"{renderer}: a press on {where} with the bar's menu open: dismissed ({d} of 1), grabs {g}, the keyboard back on the active window "
                  f"at the press ({kf}, the bar {kbar}, then a letter: {k}) (T879)")
            check(got == [0, 0] and o == "order -" and focused() == [ib] and stack()[-1]["id"] == ib and f == [],
                  f"{renderer}: ({where}) the press consumed and nothing activated: {got} button events to the windows, the other told {o}, "
                  f"focused {focused()}, the feed {f} (T879)")

        # 3. From one title to the next: the first menu destroyed and the
        # second asked for with the same press, in one batch, then apart.
        for how in ("in one batch", "apart"):
            r, d0 = opened(), dones()
            if how == "apart":
                bar("popup-destroy")
            r2 = bar(f"popup-of bar {MENU - 60} {W} {H} 22aa22 grab last")
            letter()
            kf, k, g = bar("kfocus"), bar("keys-on"), grabs()
            bar("popup-destroy")
            check((r, r2) == ("ok done 0", "ok done 0") and kf == "kfocus popup" and k == "keys-on popup" and g == held and pb("kfocus") == "kfocus main",
                  f"{renderer}: the next title's menu, with the first one's press, {how}: {r2}, {kf}, a letter: {k}, grabs {g}; closed, the active window "
                  f"{pb('kfocus')} (T879)")

        # 4. The scale changed with the menu open: it is dismissed.
        r, d0 = opened(), dones()
        s = ask(ctl, {"cmd": "set_scale", "scale": 1.25})
        d, kf, g = dones() - d0, pb("kfocus"), grabs()
        bar("popup-destroy")
        ask(ctl, {"cmd": "set_scale", "scale": 1})
        b = next(w for w in stack() if w["id"] == ib)
        on_b = (b["x"] + 150, b["y"] + 150)
        # (It is told so twice, by its grab's end and with every other popup.)
        check(r == "ok done 0" and s.get("ok") and d >= 1 and kf == "kfocus main" and g == free,
              f"{renderer}: the scale changed with the bar's menu open: dismissed (told {d} times), {kf}, grabs {g} (T879)")

        # 5. The bar destroyed with its menu open, the menu first, as our
        # renderer does; and the menu left, as one that does not. The bar made
        # again after each, and its menu opens.
        for how in ("menu", ""):
            what = "its menu first" if how else "its menu left"
            r = opened()
            r1 = bar(f"layer-destroy bar {how}".strip())
            kf, g = pb("kfocus"), grabs()
            letter()
            k = pb("keys-on")
            gone = wait_for(lambda: not drawn(), 3)
            bar("popup-destroy")
            r2 = bar(BAR)
            r3 = opened()
            kf3 = bar("kfocus")
            bar("popup-destroy")
            check(r == "ok done 0" and r1 == "ok" and kf == "kfocus main" and k == "keys-on main" and g == free and gone and focused() == [ib],
                  f"{renderer}: the bar destroyed with its menu open, {what}: {r1}, the keyboard on the active window ({kf}, a letter: {k}), "
                  f"grabs {g}, the menu gone {bool(gone)} (T879)")
            check(r2.startswith("configured") and r3 == "ok done 0" and kf3 == "kfocus popup",
                  f"{renderer}: ({what}) the bar made again ({r2}): its menu opens ({r3}, {kf3}) (T879)")

        # 6. No window active, after a press on the desktop: a menu opened and
        # closed makes none so, closed by its app or by a press outside.
        button(desk)
        none0 = focused()
        for how in ("its app", "a press on the desktop", "a press on a window"):
            r = opened()
            if how == "its app":
                bar("popup-destroy")
            else:
                button(desk if "desktop" in how else on_b)
                bar("popup-destroy")
            o, f, kf, g = pb("order"), said(), pb("kfocus"), grabs()
            check(none0 == [] and r == "ok done 0" and focused() == [] and o == "order -" and f == [] and kf == "kfocus none" and g == free,
                  f"{renderer}: no window active, the bar's menu opened and closed by {how}: none becomes active (focused {focused()}, {o}, the feed {f}, "
                  f"{kf}), grabs {g} (T879)")

        # 7. The active window gone while the menu is open: the menu closed,
        # the next window has the keyboard.
        button(on_b)
        r = opened()
        pb("unmap")
        kf0 = bar("kfocus")
        bar("popup-destroy")
        kf, f = pa("kfocus"), focused()
        pb("remap")
        wait_for(lambda: len(stack()) == 2, 3)
        b = next(w for w in stack() if w["id"] == ib)
        on_b = (b["x"] + 150, b["y"] + 150)
        check(r == "ok done 0" and kf0 == "kfocus popup" and kf == "kfocus main" and f == [ia],
              f"{renderer}: the active window gone with the bar's menu open: the menu keeps the keyboard ({kf0}); closed, the next window has it "
              f"({kf}, focused {f}) (T879)")

        # 8. The bar's process gone with its menu open.
        button(on_b)
        r = opened()
        pid = int((bar("pid").split() + ["", "0"])[1])
        if pid > 0:
            os.kill(pid, signal.SIGKILL)
        back = wait_for(lambda: grabs() == free, 3)
        kf = pb("kfocus")
        letter()
        k = pb("keys-on")
        check(r == "ok done 0" and pid > 0 and back and kf == "kfocus main" and k == "keys-on main" and focused() == [ib],
              f"{renderer}: the bar's process gone with its menu open: the keyboard on the active window ({kf}, a letter: {k}), grabs {grabs()} (T879)")
    finally:
        for pr in probes:
            pr.close()
        if bar:
            bar.close()
        stop(comp, log)
        listener.close()


def desktop_press(renderer, target, work):
    """T560: a press on the desktop, where no window, frame or shell piece
    is, or on the background piece, takes the keyboard from the windows and
    shows them inactive, as a click on the desktop does on the Mac: the
    focused window's app gets a keyboard leave and a configure without
    `activated`, the feed says no focus (a bar shows no app's name), and
    nothing is raised. A press on a shell piece that never takes the
    keyboard (a bar) leaves the focus where it is. From no focus, a press on
    a window gives it back by the first click (D213), and the compositor's
    own modifier press still moves a window, which it activates."""
    rt = os.path.join(work, renderer + "-desktop-press")
    os.mkdir(rt, 0o700)
    folder = os.path.join(rt, "shell.d")
    os.mkdir(folder)
    sock = os.path.join(rt, "bar.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(sock)
    listener.listen(4)
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    with open(os.path.join(folder, "bar.shell"), "w") as f:
        f.write(f"command = {probe} --connect {sock}\norder = 10\nfeed = yes\n")
    comp, ctl, cenv, log = start(renderer, target, rt, "wayland-desktop-press", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"}, ("--shell-folders", folder))
    probes = []
    APP = "org.rouge.CompositorProbe"

    def stack():
        """The mapped windows, bottom to top."""
        return [w for w in ask(ctl, {"cmd": "windows"})["windows"] if w["mapped"]]

    def byid(i):
        return next((w for w in stack() if w["id"] == i), {})

    def click(x, y):
        ask(ctl, {"cmd": "test_click", "x": x, "y": y})
        time.sleep(0.2)

    def last(bar):
        r = bar("feed")
        lines = json.loads(r)["lines"] if r.startswith("{") else []
        return json.loads(lines[-1]) if lines else None

    def focus(title):
        return {"focus": {"app_id": APP, "title": title}}

    def covered(x, y):
        return any(w["x"] <= x < w["x"] + w["width"] and w["y"] <= y < w["y"] + w["height"] for w in stack())

    try:
        try:
            bar = ShellProbe(listener)
        except OSError as e:
            check(False, f"{renderer}: the bar piece started and connected: {e!r} (T560)")
            return
        r = bar("layer bar top 0 28 222222 anchor=tlr exclusive=28 keyboard=none")
        ids = []
        for rgb, title in (("3355aa", "a"), ("aa5533", "b")):
            pr = Probe(target, cenv)
            probes.append(pr)
            before = {w["id"] for w in stack()}
            pr(f"toplevel 300 200 {rgb}")
            pr(f"title {title}")
            pr("frame 300")
            ids.append(next(w["id"] for w in stack() if w["id"] not in before))
        pa, pb = probes
        ia, ib = ids
        a = byid(ia)
        at_a = (a["x"] + 10, a["y"] + 10)
        desk = (SIZE[0] - 10, SIZE[1] - 10)
        check(r.startswith("configured") and byid(ib).get("focused") and not covered(*desk) and wait_for(lambda: last(bar) == focus("b"), 3),
              f"{renderer}: two windows, the second focused, a bar along the top, the screen's bottom right corner bare (set-up: {r}, feed {last(bar)}) (T560)")
        pa("order")
        pb("order")
        order = [w["id"] for w in stack()]

        # A press on the desktop.
        click(*desk)
        ob, oa = pb("order"), pa("order")
        kb = pb("kfocus")
        check(kb == "kfocus none" and ob == "order kleave inactive",
              f"{renderer}: a press on the desktop: the focused window's app has a keyboard leave and is no longer activated ({kb}; {ob}) (T560)")
        check(oa == "order -" and not any(w["focused"] for w in stack()) and [w["id"] for w in stack()] == order,
              f"{renderer}: no window has the focus, the other got nothing ({oa}) and nothing was raised ({[w['id'] for w in stack()]}, before {order}) (T560)")
        check(wait_for(lambda: last(bar) == {"focus": None}, 3), f"{renderer}: the feed says no focus: {last(bar)} (T560)")

        # From no focus, a press on a window gives it back (the first click).
        click(*at_a)
        oa = pa("order")
        check(oa == "order press release kenter active" and byid(ia).get("focused") and stack()[-1]["id"] == ia and wait_for(lambda: last(bar) == focus("a"), 3),
              f"{renderer}: then a press on a window: its app has the press, then the keyboard and the activation, and it comes forward: {oa}, feed {last(bar)} (T560)")

        # A press on a shell piece that never takes the keyboard leaves it.
        pb("order")
        click(SIZE[0] // 2, 10)
        oa, ob = pa("order"), pb("order")
        check(oa == "order -" and ob == "order -" and byid(ia).get("focused") and last(bar) == focus("a"),
              f"{renderer}: a press on the bar leaves the focus where it is: {oa}, the other {ob}, feed {last(bar)} (T560)")

        # The background piece is the desktop.
        r = bar("layer desk background 0 0 334455 anchor=tblr keyboard=none")
        click(*desk)
        oa, kb = pa("order"), pa("kfocus")
        check(r.startswith("configured") and oa == "order kleave inactive" and kb == "kfocus none" and wait_for(lambda: last(bar) == {"focus": None}, 3),
              f"{renderer}: a press on the background piece is a press on the desktop: {oa}, {kb}, feed {last(bar)} (T560)")

        # From no focus, the compositor's own modifier press moves a window
        # and activates it.
        b = byid(ib)
        pb("order")
        ask(ctl, {"cmd": "test_key", "code": 29, "state": "press"})
        ask(ctl, {"cmd": "test_key", "code": 125, "state": "press"})
        # A point of the window behind that the one in front does not cover.
        a = byid(ia)
        px, py = b["x"] + b["width"] - 10, b["y"] + b["height"] - 10
        bare = not (a["x"] <= px < a["x"] + a["width"] and a["y"] <= py < a["y"] + a["height"])
        ask(ctl, {"cmd": "test_drag", "x": px, "y": py, "to_x": px + 20, "to_y": py + 10})
        ask(ctl, {"cmd": "test_key", "code": 125, "state": "release"})
        ask(ctl, {"cmd": "test_key", "code": 29, "state": "release"})
        pb("frame 300")
        b2 = byid(ib)
        ob = pb("order")
        check(bare and (b2.get("x"), b2.get("y")) == (b["x"] + 20, b["y"] + 10) and b2.get("focused") and "kenter" in ob and "active" in ob.split(),
              f"{renderer}: from no focus, Ctrl and the logo key held and a drag move a window and activate it: {(b['x'], b['y'])} to {(b2.get('x'), b2.get('y'))}, {ob} (T560)")
    finally:
        for pr in probes:
            pr.close()
        listener.close()
        stop(comp, log)


def activation(renderer, target, work):
    """T511: activation tokens (xdg-activation-v1; docs/activation.md). A
    token stands for the person's last press, and is good while that press is
    still the last one, once, for a while (3 s here). Used on an app's open
    window it brings it forward with the keyboard; any other token moves
    nothing and marks the window as asking for attention.

    A (behind), D and B (in front, with the keyboard) are apps; the strip is a
    piece of the shell along the top that never takes the keyboard."""
    rt = os.path.join(work, renderer + "-activation")
    os.mkdir(rt, 0o700)
    folder = os.path.join(rt, "shell.d")
    os.mkdir(folder)
    sock = os.path.join(rt, "strip.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(sock)
    listener.listen(4)
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    with open(os.path.join(folder, "strip.shell"), "w") as f:
        f.write(f"command = {probe} --connect {sock}\norder = 10\nfeed = yes\n")
    comp, ctl, asked, log = start(renderer, target, rt, "wayland-activation",
                                 {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_PRESS_MS": "3000",
                                  "ROUGE_COMPOSITOR_TEST_PING_MS": "400", "ROUGE_COMPOSITOR_LOG": "trace"},
                                 ("--shell-folders", folder))
    # The windows of the set-up are asked for; the others only by what a case says.
    cenv = {k: v for k, v in asked.items() if k != "PROBE_CONTROL"}
    probes, given = [], []
    SHIFT, CTRL, LOGO, KEY_A, RETURN = 42, 29, 125, 30, 28
    programs = os.path.join(rt, "programs.sock")
    started = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    started.bind(programs)
    started.listen(4)

    def stack():
        """The mapped windows, bottom to top."""
        return [w for w in ask(ctl, {"cmd": "windows"})["windows"] if w["mapped"]]

    def byid(i):
        return next((w for w in stack() if w["id"] == i), {})

    def marked(i):
        """Whether the window has the mark, shown or not."""
        return next(w["attention"] for w in ask(ctl, {"cmd": "windows"})["windows"] if w["id"] == i)

    def state():
        """(the focused windows, the order, bottom to top)"""
        s = stack()
        return [w["id"] for w in s if w["focused"]], [w["id"] for w in s]

    def key(code, state=None):
        ask(ctl, dict({"cmd": "test_key", "code": code}, **({"state": state} if state else {})))

    def click(at):
        ask(ctl, {"cmd": "test_click", "x": at[0], "y": at[1]})

    def button(at, what):
        ask(ctl, {"cmd": "test_button", "x": at[0], "y": at[1], "state": what})

    def token(p, which="last"):
        p("pointer")  # what was sent to it is read first
        t = p(f"token {which}").split()[-1]
        given.append(t)
        return t

    def opened(size="300 200", flags="", rgb="3355aa", env=asked):
        p = Probe(target, env)
        probes.append(p)
        before = {w["id"] for w in ask(ctl, {"cmd": "windows"})["windows"]}
        p(f"toplevel {size} {rgb} {flags}".strip())
        return p, next(w["id"] for w in ask(ctl, {"cmd": "windows"})["windows"] if w["id"] not in before)

    try:
        try:
            strip = ShellProbe(listener)
        except OSError as e:
            check(False, f"{renderer}: the strip started and connected: {e!r} (T511)")
            return
        strip("layer strip top 0 28 222222 anchor=tlr exclusive=28 keyboard=none")
        (a, ia), (d, id_), (b, ib) = opened(), opened(rgb="55aa33"), opened(rgb="aa5533")
        on_strip = (SIZE[0] // 2, 10)
        # The cascade goes down and right: A's top left and B's bottom right
        # are their own in any order; the screen's bottom left is bare.
        wa, wb = byid(ia), byid(ib)
        on_a = (wa["x"] + 8, wa["y"] + 8)
        on_b = (wb["x"] + wb["width"] - 8, wb["y"] + wb["height"] - 8)
        desk = (10, SIZE[1] - 10)
        covers = lambda at: {w["id"] for w in stack() if w["x"] <= at[0] < w["x"] + w["width"] and w["y"] <= at[1] < w["y"] + w["height"]}
        check(covers(on_a) == {ia} and covers(on_b) == {ib} and not covers(desk) and a("has xdg_activation_v1") == "yes",
              f"{renderer}: three windows, a point of the first's and the last's own, a bare one, the protocol offered to an app (set-up) (T511)")

        def reset():
            """D, A, B from the back; B has the keyboard; no mark on A."""
            click(on_a)
            click(on_b)
            if state() != ([ib], [id_, ia, ib]) or byid(ia)["attention"]:
                check(False, f"{renderer}: the windows are back in their order: {state()} (set-up) (T511)")

        def strip_token(which="last"):
            click(on_strip)
            return token(strip, which)

        def works(what, t, p=a, i=ia):
            p(f"activate {t}")
            ok = wait_for(lambda: state()[0] == [i], 2)
            s = state()
            check(ok and s[1][-1] == i and not byid(i)["attention"], f"{renderer}: a good token, {what}: the window comes forward with the keyboard: {s} (T511)")

        def refused(what, t, p=a, i=ia, mark=True):
            before = state()
            p(f"activate {t}")
            time.sleep(0.1)
            after, m = state(), byid(i)["attention"]
            check(before == after and i not in before[0] and m == mark,
                  f"{renderer}: a token that opens nothing, {what}: the keyboard and the order stay ({before}, then {after}), {'marked' if mark else 'not marked'} ({m}) (T511)")

        # Tokens that work.
        reset()
        n = [int(x("keys").split()[1]) for x in (a, b)]
        works("from a press on the strip", strip_token())
        key(KEY_A)
        m = [int(x("keys").split()[1]) for x in (a, b)]
        check(m == [n[0] + 1, n[1]], f"{renderer}: the next key reaches the window brought forward, and only it: {n}, then {m} (T511)")
        reset()
        works("named by the press's release", strip_token("release"))
        reset()
        key(KEY_A)
        works("from a key", token(b))
        reset()
        key(KEY_A, "press")
        t = token(b)
        key(KEY_A, "press")  # held already: no client is sent it
        works("from a key pressed again while it is held", t)
        key(KEY_A, "release")
        reset()
        click(on_b)
        n = b("serial release").split()[-1]
        for _ in range(12):
            key(SHIFT)
        works("named by the release, twelve modifiers later", token(b, n))
        reset()
        t = strip_token()
        key(SHIFT)
        ask(ctl, {"cmd": "test_motion", "x": on_b[0], "y": on_b[1]})
        ask(ctl, {"cmd": "test_scroll", "source": "wheel", "dy": 15.0, "v120_y": 120.0})
        works("after a modifier alone, a movement and a scroll", t)

        def newest():
            return next(i for i in state()[1] if i not in (ia, ib, id_))

        # A window not yet shown.
        reset()
        t = strip_token()
        c = Probe(target, cenv)
        probes.append(c)
        c("toplevel 100 80 888888 nobuffer")
        c(f"activate {t}")
        c("buffer 100 80")
        s = state()
        ic, alone = s[1][-1], len(s[1]) == 4  # judged again from the log, at the end
        check(s[0] == [s[1][-1]] and s[0][0] not in (ia, ib, id_), f"{renderer}: a good token for a window not yet shown: it opens in front with the keyboard: {s} (T511)")
        c.close()
        probes.remove(c)
        wait_for(lambda: len(stack()) == 3, 3)

        # Shown while a menu has the input, it waits under the menu's window,
        # with no mark, until the menu ends.
        reset()
        click(on_b)
        t = token(b)
        b("popup 60 40 22aa22 grab last")
        c = Probe(target, cenv)
        probes.append(c)
        c("toplevel 100 80 888888 nobuffer")
        c(f"activate {t}")
        c("buffer 100 80")
        c(f"activate {token(strip, 'none')}")
        time.sleep(0.1)
        during, i = state(), newest()
        m = byid(i)["attention"]
        b("popup-destroy")
        ok = wait_for(lambda: state() == ([i], [id_, ia, ib, i]), 2)
        check(during == ([], [id_, ia, i, ib]) and not m and ok,
              f"{renderer}: a good token for a window shown while a menu is open: under its window ({during}), not marked ({m}), nor by one that opens nothing used after it, then in front with the keyboard: {state()} (T511)")

        # A good token is for the window it named, not for the next one on
        # the same surface.
        click(on_b)
        t = token(b)
        b("popup 60 40 22aa22 grab last")
        c(f"activate {t}")
        c("retoplevel")
        time.sleep(0.1)
        b("popup-destroy")
        time.sleep(0.1)
        s = state()
        check(len(s[1]) == 4 and s[0] == [ib], f"{renderer}: a window that goes while its token waits: the next one on its surface does not get the keyboard for it: {s} (T511)")
        c.close()
        probes.remove(c)
        wait_for(lambda: len(stack()) == 3, 3)

        # While a menu has the input: when it ends.
        reset()
        click(on_b)
        t = token(b)
        r = b("popup 60 40 22aa22 grab last")
        a(f"activate {t}")
        time.sleep(0.1)
        during = state()[1]
        b("popup-destroy")
        ok = wait_for(lambda: state() == ([ia], [id_, ib, ia]), 2)
        check(r == "ok done 0" and during == [id_, ia, ib] and ok, f"{renderer}: a good token used while a menu is open: nothing moves ({during}) until it ends, then {state()} (T511)")

        # The same, and a key pressed in the menu: the token is over at once.
        reset()
        click(on_b)
        t = token(b)
        b("popup 60 40 22aa22 grab last")
        a(f"activate {t}")
        waits = byid(ia)["attention"]
        key(KEY_A)
        over = wait_for(lambda: byid(ia)["attention"], 2)
        during = state()[1]
        b("popup-destroy")
        time.sleep(0.1)
        s = state()
        check(not waits and over and during == [id_, ia, ib] and s == ([ib], [id_, ia, ib]) and byid(ia)["attention"],
              f"{renderer}: a good token that waits for a menu to end, and a key is pressed in the menu: marked at the key ({waits}, then {over}), and behind when the menu is gone: {s} (T511)")

        # While a layer surface holds the keyboard (a launcher).
        reset()
        strip("layer launcher overlay 200 60 444444 keyboard=exclusive")
        key(KEY_A)
        t = token(strip)
        a(f"activate {t}")
        time.sleep(0.1)
        during = state()
        strip("layer-destroy launcher")
        ok = wait_for(lambda: state() == ([ia], [id_, ib, ia]), 2)
        check(during == ([], [id_, ib, ia]) and ok, f"{renderer}: a good token used while the launcher holds the keyboard: raised ({during}), and the keyboard once the launcher is gone: {state()} (T511)")

        # From a press on a window behind, still held: the window pressed
        # comes forward at the release, the one it asked for over it.
        reset()
        button(on_a, "press")
        t = token(a)
        d(f"activate {t}")
        time.sleep(0.1)
        during = state()
        button(on_a, "release")
        ok = wait_for(lambda: state() == ([id_], [ib, ia, id_]), 2)
        check(during == ([ib], [id_, ia, ib]) and ok, f"{renderer}: a good token from a press on a window behind: nothing while the button is held ({during}), then the asked one over the pressed one: {state()} (T511)")

        # A held button counts also when nothing grabs the pointer any more:
        # the launcher ends the menu under it.
        reset()
        button(on_b, "press")
        r = b("popup 60 40 22aa22 grab last")
        strip("layer launcher overlay 200 60 444444 keyboard=exclusive")
        grabs = ask(ctl, {"cmd": "info"})["grabs"]
        key(KEY_A)
        a(f"activate {token(strip)}")
        time.sleep(0.1)
        during = state()[1]
        button(on_b, "release")
        ok = wait_for(lambda: state()[1] == [id_, ib, ia], 2)
        strip("layer-destroy launcher")
        check(r == "ok done 0" and not any(grabs.values()) and during == [id_, ia, ib] and ok,
              f"{renderer}: a good token while a button is held and no menu is left ({r}, grabs {grabs}): nothing moves ({during}), then {state()[1]} (T511)")

        # The one who asked may be gone when a good one is used.
        reset()
        e, _ = opened("100 80", rgb="999999")
        key(KEY_A)
        t = token(e)
        e.close()
        probes.remove(e)
        wait_for(lambda: len(stack()) == 3, 3)
        works("whose maker is gone", t)

        # Tokens that must be refused.
        reset()
        click(on_strip)
        none = token(strip, "none")
        refused("asked with no serial", none)
        reset()
        click(on_strip)
        refused("asked with a made-up serial", token(strip, "4000000000"))
        reset()
        key(KEY_A)
        refused("asked with another client's serial", token(strip, b("serial").split()[-1]))
        reset()
        refused("asked with the serial of a pointer enter", token(b, "enter"))
        reset()
        key(CTRL, "press")
        key(LOGO, "press")
        click(desk)
        key(LOGO, "release")
        key(CTRL, "release")
        refused("asked with a release after the way out", token(b, "release"))
        reset()
        t, u = strip_token(), token(strip)
        works("the first of two from one press", t)
        refused("the same one again", t, b, ib)
        click(on_b)
        reset()
        t, u = strip_token(), token(strip)
        works("the first of two from one press, again", t)
        refused("the second of the same press", u, b, ib)
        reset()
        t = strip_token()
        key(KEY_A)
        refused("after a key in another window", t)
        reset()
        key(KEY_A)
        t = token(b)
        key(KEY_A)
        refused("after another key in the window that asked", t)
        reset()
        t = strip_token()
        click(on_b)
        refused("after a press on another window", t)
        reset()
        t = strip_token()
        click(desk)
        refused("after a press on the desktop", t)
        f, if_ = opened("200 100", "server", "777777")
        reset_f = byid(if_)["frame"]
        t = strip_token()
        click((reset_f["x"] + reset_f["width"] // 2, reset_f["y"] + 10))
        refused("after a press on a window's frame", t)
        f.close()
        probes.remove(f)
        wait_for(lambda: len(stack()) == 3, 3)
        reset()
        t = strip_token()
        time.sleep(3.2)
        refused("3.2 s after the press, where a press counts for 3", t)
        reset()
        refused("a text the compositor never gave", "x" * 32, mark=False)
        good = strip_token()
        check(all(re.fullmatch("[A-Za-z0-9]{32}", x) for x in (good, none)) and good != none,
              f"{renderer}: a good token and one that opens nothing have the same form (T511)")

        # Started by another app (launched.rs): B is the terminal, and what it
        # starts asks for the token, with no serial, for a window that is open.
        def program(p=b, how=""):
            r = p(f"start {programs} {how}".strip())
            probes.append(ShellProbe(started))
            check(r.startswith("started "), f"{renderer}: a program started by an app (set-up): {r} (T511)")
            return probes[-1]

        for what, how, name in (("started since Return in a terminal", "", "none"),
                                ("the same, naming the serial 0 as GTK does", "", "0"),
                                ("left behind by the shell it was typed in", "left", "none")):
            reset()
            key(RETURN)
            works(f"asked by a program {what}", token(program(how=how), name))
        reset()
        for k in (KEY_A, KEY_A, RETURN):
            key(k)
        p, q = program(), program()
        works("asked by a program started since the Return after a word", token(p, "none"))
        refused("asked by the second program of the same Return", token(q, "none"), b, ib)
        reset()
        key(KEY_A)
        ask(ctl, {"cmd": "test_key", "code": 29, "state": "press"})
        key(KEY_A)
        ask(ctl, {"cmd": "test_key", "code": 29, "state": "release"})
        works("asked by a program started since a shortcut right after a letter", token(program(), "none"))

        reset()
        key(RETURN)
        refused("asked by a program in a session of its own that its parent left", token(program(how="apart"), "none"))
        reset()
        key(RETURN)
        refused("asked by a program that another app started since Return in the terminal", token(program(d), "none"))
        reset()
        p = program()
        key(RETURN)
        refused("asked by a program started before the press", token(p, "none"))
        reset()
        key(RETURN)
        p = program()
        t = token(p, "none")
        key(KEY_A)
        refused("asked by a program started since Return, after another key", t)
        reset()
        refused("asked by it after that key", token(p, "none"))
        reset()
        key(RETURN)
        p = program()
        time.sleep(3.2)
        refused("asked by a program 3.2 s after its press, where a press counts for 3", token(p, "none"))
        reset()
        key(KEY_A)
        key(KEY_A)
        refused("asked by a program started while the person types in the terminal", token(program(), "none"))

        # It is not known yet who started a program: the loop goes on, and the
        # token used meanwhile is judged when the answer is there.
        def held(hold):
            check(ask(ctl, {"cmd": "test_launched_hold", "hold": hold}).get("ok"), f"{renderer}: the answers on who started a program held: {hold} (set-up) (T511)")
        for what, by, then, comes in (("the terminal", b, None, True), ("the terminal, and a key came first", b, KEY_A, False), ("another app", d, None, False)):
            reset()
            held(True)
            enters = lambda: int(a("keys").split()[3])
            n = enters()
            key(RETURN)
            t = token(program(by), "none")
            before = state()
            a(f"activate {t}")
            time.sleep(0.1)
            meanwhile, m = state(), byid(ia)["attention"]
            if then:
                key(then)
            else:
                held(False)
            if comes:
                # Seen by its client, with nothing asked of the compositor. That
                # the answer itself wakes the loop is a unit test's: here a
                # timer of its own would, a little later.
                woke = wait_for(lambda: enters() > n, 5)
                check(woke, f"{renderer}: the window's client is told of the keyboard once it is known who started the program (T511)")
            wait_for(lambda: state()[0] == [ia] or byid(ia)["attention"], 5)
            now = state()
            check(meanwhile == before and not m and (now[0] == [ia]) == comes and byid(ia)["attention"] != comes,
                  f"{renderer}: a token used before it is known who started its program, {what}: nothing moves ({before}, then {meanwhile}, marked: {m}), "
                  f"and then {'the window comes forward' if comes else 'it is marked'}: {now} (T511)")
            if then:
                held(False)
        # Two programs ask for the same window before it is known who started
        # them: the second, that another app started, takes nothing from the
        # first.
        reset()
        held(True)
        key(RETURN)
        others, ours = token(program(d), "none"), token(program(b), "none")
        a(f"activate {ours}")
        a(f"activate {others}")
        held(False)
        wait_for(lambda: state()[0] == [ia], 5)
        now = state()
        check(now[0] == [ia] and not byid(ia)["attention"],
              f"{renderer}: two programs ask for one window before it is known who started them, and only the first was started from the terminal: "
              f"it comes forward: {now}, marked: {byid(ia)['attention']} (T511)")

        # A new window that came with no token (T511's second part).
        def asking():
            """The apps the feed's last state line says ask for attention; None: no such line yet."""
            said = [x for x in map(json.loads, json.loads(strip("feed")).get("lines") or []) if "focus" in x]
            return [x["app_id"] for x in said[-1].get("attention", [])] if said else None

        def gone(p):
            p.close()
            probes.remove(p)
            wait_for(lambda: len(stack()) == 3, 3)

        APP = "org.rouge.CompositorProbe"

        def behind(what, p, i, focus=None):
            """Window `i` has just opened: directly under B, which keeps the keyboard."""
            s, m = state(), byid(i)["attention"]
            n = int(b("keys").split()[1])
            key(KEY_A)
            typed = int(b("keys").split()[1]) - n
            told = wait_for(lambda: asking() == [APP], 2)
            check(s == ([ib], [id_, ia, i, ib]) and m and typed == 1 and told,
                  f"{renderer}: a new window, {what}: under the window that has the keyboard, which keeps it ({s}, {typed} key of 1), marked ({m}), and the shell is told: {asking()} (T511)")
            gone(p)
            check(wait_for(lambda: asking() == [], 2) is not None, f"{renderer}: the shell is told that it no longer asks, when it is gone: {asking()} (T511)")

        def in_front(what, i):
            ok = wait_for(lambda: state()[0] == [i], 2)
            s = state()
            check(ok and s[1][-1] == i and not byid(i)["attention"], f"{renderer}: a new window, {what}: in front, with the keyboard: {s} (T511)")

        reset()
        check(asking() == [], f"{renderer}: no window asks for attention: {asking()} (set-up) (T511)")
        behind("that nobody asked for", *opened("120 80", env=cenv))
        reset()
        click(on_strip)
        behind("after a press that says nothing of it", *opened("120 80", env=cenv))
        reset()
        b("asked off")
        click(on_strip)
        b("extra 1 120 80 884422")
        i = newest()
        in_front("of the app that has the keyboard, the last press elsewhere", i)
        # That app's other window has the keyboard: B's own is behind now.
        click(on_a)
        b("extra 1 100 60 448822 child")
        s = state()
        n = next(w["id"] for w in stack() if w["id"] not in (ia, ib, id_, i))
        check(s[0] == [ia] and s[1].index(n) == s[1].index(ib) + 1 and byid(n)["attention"],
              f"{renderer}: a dialog of an app that does not have the keyboard: directly over its parent, marked: {s} (T511)")
        b.close()
        probes.remove(b)
        wait_for(lambda: len(stack()) == 2, 3)
        b, ib = opened(rgb="aa5533")
        wb = byid(ib)
        on_b = (wb["x"] + wb["width"] - 8, wb["y"] + wb["height"] - 8)
        reset()

        for what, how in (("a program started since Return in a terminal", ""), ("one left behind by the shell it was typed in", "left")):
            reset()
            key(RETURN)
            p = program(b, how)
            p("toplevel 120 80 226688")
            in_front(f"of {what}, that asks for no token", newest())
            gone(p)
        for what, by, first, then in (("a program that another app started", d, True, False), ("a program started before the press", b, False, False),
                                      ("a program started since Return, after another key", b, True, True)):
            reset()
            if first:
                key(RETURN)
            p = program(by)
            p("has xdg_wm_base")
            if not first:
                key(RETURN)
            if then:
                key(KEY_A)
            p("toplevel 120 80 226688")
            behind(f"of {what}", p, newest())
        for comes in (True, False):
            reset()
            held(True)
            key(RETURN)
            p = program(b if comes else d)
            p("toplevel 120 80 226688")
            i = newest()
            m = [byid(i)["attention"]]
            p(f"activate {token(strip, 'none')}")
            before = state()
            m.append(byid(i)["attention"])
            held(False)
            wait_for(lambda: state()[0] == [i] or byid(i)["attention"], 5)
            s = state()
            check(before == ([ib], [id_, ia, i, ib]) and not any(m) and (s[0] == [i]) == comes and byid(i)["attention"] != comes,
                  f"{renderer}: a new window before it is known who started its program: under the other, not marked, nor after a token that opens nothing ({before}, {m}), "
                  f"and then {'in front' if comes else 'marked'}: {s} (T511)")
            gone(p)

        # Its own program was started for the press; the token it was handed
        # is of one not judged yet, which was not: one good reason is enough.
        reset()
        key(RETURN)
        p, r = program(b), program(d)
        p("toplevel 120 80 226688 nobuffer")
        # They are judged in turn: once the second is known, by A's mark, so
        # is the first.
        a(f"activate {token(r, 'none')}")
        known = wait_for(lambda: marked(ia), 5)
        held(True)
        q = program(d)
        p(f"activate {token(q, 'none')}")
        p("buffer 120 80")
        s = state()
        i = s[1][-1]
        held(False)
        time.sleep(0.2)
        after = state()
        check(known and s == ([i], [id_, ia, ib, i]) and i not in (ia, ib, id_) and after == s and not byid(i)["attention"],
              f"{renderer}: a new window of a program started since Return, with a token of one that is not known yet: in front, with the keyboard: {s}, "
              f"and still when that one is known not to be: {after}, marked: {byid(i)['attention']} (T511)")
        for x in (q, r):
            x.close()
            probes.remove(x)
        gone(p)

        # The person is in a dialog: the new window goes under the dialog's
        # own window too, and does not get the keyboard when the dialog goes,
        # nor when that window goes.
        reset()
        b("extra 1 100 60 448822 child")
        dialog = newest()
        p, i = opened("120 80", env=cenv)
        during = state()
        b("extra-gone")
        after = state()
        b("unmap")
        last = state()
        check(during == ([dialog], [id_, ia, i, ib, dialog]) and after == ([ib], [id_, ia, i, ib]) and last == ([ia], [id_, i, ia]) and byid(i)["attention"],
              f"{renderer}: a new window that nobody asked for, while a dialog has the keyboard: under the dialog's window too: {during}; "
              f"the dialog goes: {after}; that window goes: {last}; still marked: {byid(i)['attention']} (T511)")
        a("unmap")
        d("unmap")
        check(state() == ([i], [i]) and not byid(i)["attention"], f"{renderer}: it gets the keyboard when there is no other window: {state()} (T511)")
        for x in (a, d, b):  # as they were opened: each has its place again
            x("remap")
        gone(p)

        # An app pressed in a window behind opens one: after the button's
        # release, which brings that window forward first.
        reset()
        c, ic = opened(rgb="8855aa")
        c("asked off")
        wc = byid(ic)
        on_c, b_corner = (wc["x"] + wc["width"] - 8, wc["y"] + wc["height"] - 8), (wb["x"] + 8, wb["y"] + 8)
        for what, since in (("whose window behind was pressed", False), ("the same, a key pressed since", True)):
            click(b_corner)
            order = state()
            button(on_c, "press")
            if since:
                key(KEY_A)
            c("extra 2 120 80 448822")
            during = state()
            i, second = [i for i in during[1] if i not in order[1]]
            m = [byid(x)["attention"] for x in (i, second)]
            button(on_c, "release")
            ok = wait_for(lambda: state()[0] == [ic if since else i], 2)
            s = state()
            check(order[0] == [ib] and during == ([ib], order[1][:-1] + [i, second, ib]) and m == [since, True] and ok and s[1][-1] == s[0][0]
                  and byid(i)["attention"] == since and byid(second)["attention"],
                  f"{renderer}: two new windows of an app {what}: under the other while the button is held ({during}, marked: {m}), "
                  f"then {'both still behind' if since else 'the first in front'}: {s} (T511)")
        gone(c)

        # A press that was typing counts only while its app has the keyboard.
        reset()
        b("asked off")
        c, ic = opened(rgb="8855aa")
        wc = byid(ic)
        on_c = (wc["x"] + wc["width"] - 8, wc["y"] + wc["height"] - 8)
        click(b_corner)
        button(on_c, "press")
        for _ in range(2):
            key(KEY_A)
        button(on_c, "release")
        wait_for(lambda: state()[0] == [ic], 2)
        before = state()
        b("extra 1 120 80 448822")
        s = state()
        i = next(i for i in s[1] if i not in before[1])
        check(before == ([ic], [id_, ia, ib, ic]) and s == ([ic], [id_, ia, ib, i, ic]) and byid(i)["attention"],
              f"{renderer}: a new window of the app that was typed in, once a click has brought another forward: behind that one: {before}, then {s}, marked: {byid(i)['attention']} (T511)")
        b("extra-gone")
        gone(c)

        # One window closes, the app's next one opens (a splash screen).
        for what, how in (("whose window with the keyboard has just closed", ""), ("the same, a key pressed since", "key"),
                          ("whose window closed without the keyboard", "behind"), ("that is not the one whose window has just closed", "other")):
            reset()
            c, ic = opened(rgb="8855aa")
            c("asked off")
            if how == "behind":
                click(b_corner)
            c("unmap")
            between = state()
            if how == "key":
                key(KEY_A)
            if how == "other":
                p, i = opened("120 80", env=cenv)
            else:
                i = ic
                c("remap")
            s, m = state(), byid(i)["attention"]
            want = ([i], [id_, ia, ib, i]) if not how else ([ib], [id_, ia, i, ib])
            check(between == ([ib], [id_, ia, ib]) and s == want and m == bool(how),
                  f"{renderer}: a new window of an app {what}: {between}, then {s}, marked: {m} (T511)")
            if how == "other":
                gone(p)
            if not how:
                c("unmap")
                c("remap")
                s, m = state(), byid(i)["attention"]
                check(s == ([ib], [id_, ia, i, ib]) and m, f"{renderer}: that one closed too, with nothing pressed: the next opens behind: {s}, marked: {m} (T511)")
            gone(c)

        # One that opens while a button is held (on the strip, so that the
        # press is no reason of its own) is shown on top as before, with no
        # keyboard and no mark, and another may still follow.
        reset()
        c, ic = opened(rgb="8855aa")
        c("asked off")
        button(on_strip, "press")
        c("unmap")
        c("remap")
        during, m = state(), byid(ic)["attention"]
        button(on_strip, "release")
        c("unmap")
        c("remap")
        s = state()
        check(during == ([ib], [id_, ia, ib, ic]) and not m and s == ([ic], [id_, ia, ib, ic]) and not byid(ic)["attention"],
              f"{renderer}: a new window of an app whose window has just closed, while a button is held: {during}, marked: {m}; and its next, after the release: {s} (T511)")
        gone(c)

        # A menu, a launcher, and nothing at all have the keyboard.
        reset()
        click(on_b)
        b("popup 60 40 22aa22 grab last")
        p, i = opened("120 80", env=cenv)
        during, m = state()[1], byid(i)["attention"]
        b("popup-destroy")
        ok = wait_for(lambda: state()[0] == [ib], 2)
        check(during == [id_, ia, i, ib] and m and ok, f"{renderer}: a new window that nobody asked for, while a menu is open: under its window ({during}), marked ({m}), and the keyboard goes back: {state()} (T511)")
        gone(p)
        reset()
        strip("layer launcher overlay 200 60 444444 keyboard=exclusive")
        p, i = opened("120 80", env=cenv)
        during, m = state(), byid(i)["attention"]
        strip("layer-destroy launcher")
        ok = wait_for(lambda: state()[0] == [ib], 2)
        check(during[1] == [id_, ia, i, ib] and m and ok, f"{renderer}: the same while a layer surface has the keyboard: {during}, marked ({m}), and the keyboard goes back: {state()} (T511)")
        gone(p)
        reset()
        b("asked off")
        click(on_strip)
        strip("layer launcher overlay 200 60 444444 keyboard=exclusive")
        b("extra 1 120 80 448822")
        i = newest()
        m = byid(i)["attention"]
        strip("layer-destroy launcher")
        in_front(f"of the app that gets the keyboard back from a layer surface (marked meanwhile: {m})", i)
        b("extra-gone")
        for what, layer in (("a layer surface that no window waits for", "exclusive"), ("a panel that was pressed", "ondemand")):
            reset()
            if layer == "exclusive":
                click(desk)
            strip(f"layer launcher overlay 200 60 444444 anchor=tl margin=4,0,0,4 keyboard={layer}")
            if layer == "ondemand":
                click((40, 60))  # the strip's space ends at 28: the panel is at 32 to 92
            n = int(strip("keys").split()[1])
            p, i = opened("120 80", env=cenv)
            key(KEY_A)
            typed = int(strip("keys").split()[1]) - n
            during, m = state(), byid(i)["attention"]
            check(during == ([], [id_, ia, i, ib]) and m and typed == 1,
                  f"{renderer}: the same while {what} has the keyboard, which keeps it: under the topmost window: {during}, marked ({m}), {typed} key of 1 (T511)")
            strip("layer-destroy launcher")
            gone(p)
        reset()
        click(desk)
        nobody = state()[0]
        p, i = opened("120 80", env=cenv)
        if not nobody:
            in_front("when nothing has the keyboard", i)
        else:
            check(False, f"{renderer}: a press on the desktop leaves the keyboard with nobody: {nobody} (set-up) (T511)")
        gone(p)

        # The mark ends with the keyboard, and with the window's picture. (A
        # was mapped again above, which reset its app id, as the protocol has it.)
        reset()
        name = byid(ia)["app_id"]
        refused("to see the mark end", token(strip, "none"))
        told = [wait_for(lambda: asking() == [name], 2)]
        click(on_a)
        told.append(wait_for(lambda: asking() == [], 2))
        check(byid(ia)["focused"] and not byid(ia)["attention"] and all(told), f"{renderer}: a window that gets the keyboard loses the mark, and the shell is told of both {told}, by the name {name!r} (T511)")
        reset()
        refused("to see the mark end again", token(strip, "none"))
        told = [wait_for(lambda: asking() == [name], 2)]
        a("unmap")
        mark = marked(ia)
        told.append(wait_for(lambda: asking() == [], 2))
        a("remap")
        check(not mark and not marked(ia) and all(told), f"{renderer}: a window no longer shown has no mark, nor when it is shown again, and the shell is told {told} (T511)")

        # Limits: 16 a client; another's good token stays.
        click(on_b)
        n0 = ask(ctl, {"cmd": "test_tokens"})["tokens"]
        t, other = strip_token(), token(strip, "none")
        first, last = d("tokens 1000").split()[1:]
        given.extend((first, last))
        n1 = ask(ctl, {"cmd": "test_tokens"})["tokens"]
        works("with 1,000 asked by another client since", t)
        click(on_b)
        refused("the first of those 1,000, forgotten", first, d, id_, mark=False)
        refused("the last of them", last, d, id_)
        refused("another client's, from before them", other)
        check(n1 <= n0 + 17, f"{renderer}: 1,000 tokens of one client: {n0} remembered before, {n1} after (T511)")
        reset()
        t = strip_token()
        for _ in range(17):
            none = token(strip, "none")
        works("with 17 that open nothing asked by its own maker since", t)

        # An app in a sandbox asks as any other, and is one maker with all
        # its sandboxes (T609's key).
        boxes = [Sandbox(rt, n, os.path.join(rt, "wayland-activation"), engine="org.example.Sandbox", app="org.example.App", instance=n)
                 for n in ("one", "two")]
        apps = [Probe(target, dict(asked, WAYLAND_DISPLAY=x.path)) for x in boxes]
        probes.extend(apps)
        n0 = ask(ctl, {"cmd": "test_tokens"})["tokens"]
        firsts, lasts = zip(*(p("tokens 16").split()[1:] for p in apps))
        given.extend(firsts + lasts)
        n1 = ask(ctl, {"cmd": "test_tokens"})["tokens"]
        reset()
        refused("of an app that asked for sixteen more in another sandbox", lasts[0], mark=False)
        refused("the last of those", lasts[1])
        check(all(x.taken for x in boxes) and n1 <= n0 + 16, f"{renderer}: two sandboxes of one app, 16 tokens each: {n0} remembered before, {n1} after (T511)")
        apps[0]("toplevel 120 80 999999")
        key(KEY_A)
        works("from a key in an app in a sandbox", token(apps[0]))
        for x in apps + boxes:
            x.close()
        for p in apps:
            probes.remove(p)
        wait_for(lambda: len(stack()) == 3, 3)

        # A client that goes takes its own that open nothing with it.
        e = Probe(target, cenv)
        probes.append(e)
        first, last = e("tokens 100").split()[1:]
        given.extend((first, last))
        n0 = ask(ctl, {"cmd": "test_tokens"})["tokens"]
        e.close()
        probes.remove(e)
        reset()
        refused("whose maker is gone", last, mark=False)
        token(strip, "none")
        n1 = ask(ctl, {"cmd": "test_tokens"})["tokens"]
        check(n1 <= n0 - 15, f"{renderer}: the tokens of a client that is gone: {n0} remembered before, {n1} after (T511)")

        # In all, filled by 64 processes: one more that opens nothing is not
        # remembered, a good one takes the place of one that opens nothing.
        remembered = lambda: ask(ctl, {"cmd": "test_tokens"})["tokens"]
        crowd = [Probe(target, cenv) for _ in range(65)]
        probes.extend(crowd)
        for c in crowd[:64]:
            given.extend(c("tokens 16").split()[1:])
        n = [remembered()]
        reset()
        refused("asked with 1,024 remembered", token(crowd[64], "none"), mark=False)
        key(KEY_A)
        t = token(b)
        n.append(remembered())
        works("asked with 1,024 remembered", t)
        again = token(b)
        n.append(remembered())
        reset()
        refused("asked for a press already used, with 1,024 remembered", again, mark=False)
        check(n == [1024] * 3, f"{renderer}: never more than 1,024 tokens, whoever asks: {n} (T511)")
        for c in crowd:
            c.close()
            probes.remove(c)

        # A client that does not answer.
        e, ie = opened("120 80", "", "999999")
        e("nopong on")
        key(KEY_A)
        wait_for(lambda: not byid(ie)["answering"], 3)
        t = token(e)
        check(not byid(ie)["answering"], f"{renderer}: a client that does not answer (set-up) (T511)")
        refused("asked by a client that does not answer", t)
    finally:
        for p in probes:
            p.close()
        listener.close()
        stop(comp, log)
    with open(os.path.join(rt, "wayland-activation.log")) as f:
        text = f.read()
    check(alone and text.count(f"window {ic}: comes forward, asked for by") == 1,
          f"{renderer}: a window shown with the keyboard has used its token: it does not come forward a second time (T511)")
    check("a token for the person's press" in text and len(given) > 20 and not [t for t in given if t in text],
          f"{renderer}: the log at its most detailed ({len(text)} characters) says when a token is given, and holds none of the {len(given)} given (T511)")


def dialogs(renderer, target, work):
    """T664: a dialog that belongs to another app's window, by that window's
    handle (xdg-foreign, foreign.rs), and the hold of a modal one (xdg-dialog,
    dialogs.rs; docs/proposals/foreign-dialogs.md).

    A is the app that asks; F shows the dialogs, as Files does; B is another
    app; the strip is a piece of the shell along the top. None of F's windows
    is asked for by a press, as those of the file portal are not."""
    rt = os.path.join(work, renderer + "-dialogs")
    os.mkdir(rt, 0o700)
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    KEY_A, KEY_B, RETURN, CTRL, LOGO, RIGHT = 30, 48, 28, 29, 125, 0x111
    TAB, SPACE, SHIFT = 15, 57, 42
    TOP = 28  # the strip's
    given = []  # every handle of the step

    def expect(ok, what):
        return check(ok, f"{renderer}: {what} (T664)")

    class Desk:
        """A compositor with the strip, and what a check does on it."""

        def __init__(self, name, scale=1):
            self.name = "wayland-" + name
            self.size = [int(n / scale) for n in SIZE]
            self.log_path = os.path.join(rt, self.name + ".log")
            folder, sock = os.path.join(rt, name + ".d"), os.path.join(rt, name + ".sock")
            os.mkdir(folder)
            listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
            listener.bind(sock)
            listener.listen(4)
            with open(os.path.join(folder, "strip.shell"), "w") as f:
                f.write(f"command = {probe} --connect {sock}\norder = 10\n")
            self.comp, self.ctl, self.asked, self.log = start(
                renderer, target, rt, self.name,
                {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_PING_MS": "500", "ROUGE_COMPOSITOR_LOG": "trace"},
                ("--shell-folders", folder) + (("--scale", str(scale)) if scale != 1 else ()))
            self.plain = {k: v for k, v in self.asked.items() if k != "PROBE_CONTROL"}
            self.probes = []
            self.strip = ShellProbe(listener)
            self.strip(f"layer strip top 0 {TOP} 222222 anchor=tlr exclusive={TOP} keyboard=none")

        def __enter__(self):
            return self

        def __exit__(self, *_):
            for p in self.probes:
                p.close()
            self.strip.close()
            stop(self.comp, self.log)

        def client(self, asked=False, **env):
            p = Probe(target, dict(self.asked if asked else self.plain, **env))
            self.probes.append(p)
            return p

        def app(self, size="400 300", rgb="3355aa", flags="", **env):
            """A client with a window that a press asked for, and its id."""
            p = self.client(True, **env)
            before = {w["id"] for w in self.all()}
            p(f"toplevel {size} {rgb} {flags}".strip())
            return p, next(w["id"] for w in self.all() if w["id"] not in before)

        def files(self):
            """F, with none of its windows shown."""
            return self.client()

        def gone(self, p):
            p.close()
            self.probes.remove(p)

        def all(self):
            return ask(self.ctl, {"cmd": "windows"})["windows"]

        def order(self):
            """The shown windows, bottom to top: a number, or a dialog's name."""
            return [w["title"] if w["title"] not in ("probe", "") else w["id"] for w in self.all() if w["mapped"]]

        def win(self, which):
            return next((w for w in self.all() if which in (w["id"], w["title"])), None)

        def keyboard(self):
            return next((w["title"] if w["title"] not in ("probe", "") else w["id"] for w in self.all() if w["focused"]), None)

        def held_by(self, which):
            """The title of the dialog that holds a window, or None."""
            by = self.win(which)["dialog"]["held_by"]
            return by and next(w["title"] or w["id"] for w in self.all() if w["id"] == by)

        def at(self, which):
            w = self.win(which)
            return (w["x"], w["y"])

        def mid(self, which):
            w = self.win(which)
            return (w["x"] + w["width"] // 2, w["y"] + w["height"] // 2)

        def corner(self, which):
            """A point of a window that its dialogs, over its middle, do not cover."""
            w = self.win(which)
            return (w["x"] + 12, w["y"] + w["height"] - 12)

        def click(self, at):
            ask(self.ctl, {"cmd": "test_click", "x": at[0], "y": at[1]})

        def button(self, at, state, **more):
            ask(self.ctl, {"cmd": "test_button", "x": at[0], "y": at[1], "state": state, **more})

        def move(self, at):
            return ask(self.ctl, {"cmd": "test_motion", "x": at[0], "y": at[1]})

        def key(self, code, state=None):
            ask(self.ctl, dict({"cmd": "test_key", "code": code}, **({"state": state} if state else {})))

        def drag(self, a, b, mods=True):
            """A window moved from anywhere in it, with the modifiers."""
            for k in (CTRL, LOGO) if mods else ():
                self.key(k, "press")
            ask(self.ctl, {"cmd": "test_drag", "x": a[0], "y": a[1], "to_x": b[0], "to_y": b[1]})
            for k in (LOGO, CTRL) if mods else ():
                self.key(k, "release")

        def path(self, which, by):
            """From where to where the pointer moves a window by so much, held where there is the room for it."""
            w = self.win(which)
            far = [min(w[p] + w[s], whole) - 12 for p, s, whole in zip(("x", "y"), ("width", "height"), self.size)]
            x, y = (f if b < 0 else w[p] + 12 for f, b, p in zip(far, by, ("x", "y")))
            return (x, y), (x + by[0], y + by[1])

        def shift(self, which, by):
            self.drag(*self.path(which, by))

        def pull(self, which, by):
            """The same, the button still down; where that is."""
            a, b = self.path(which, by)
            for c in (CTRL, LOGO):
                self.key(c, "press")
            self.button(a, "press")
            self.move(((a[0] + b[0]) // 2, (a[1] + b[1]) // 2))
            self.move(b)
            return b

        def let_go(self, at):
            self.button(at, "release")
            for c in (LOGO, CTRL):
                self.key(c, "release")

        def inside(self, which):
            """Whether a window with no bar of ours is whole below the strip."""
            w = self.win(which)
            return w["x"] >= 0 and w["y"] >= TOP and w["x"] + w["width"] <= self.size[0] and w["y"] + w["height"] <= self.size[1]

        def between(self, a, b):
            """How far apart the middles of two windows are, in half points."""
            a, b = self.win(a), self.win(b)
            return max(abs(2 * a[p] + a[s] - 2 * b[p] - b[s]) for p, s in (("x", "width"), ("y", "height")))

        def counts(self):
            a = ask(self.ctl, {"cmd": "test_handles"})
            return a["given"], a["uses"]

        def picture(self):
            return png_rgba(ask(self.ctl, {"cmd": "picture"})["png"])[2]

    def number(p, what):
        """How many presses and releases, or keys, a client was sent in all."""
        return int(p("pointer").split()[3] if what == "buttons" else p("keys").split()[1])

    def token(p):
        """For the last press, once the client has read of it."""
        p("pointer")
        return p("token last").split()[-1]

    def export(p, name="main", n=1):
        hs = p(f"d export {name} {n}").split()[1:]
        given.extend(hs)
        return hs[0] if n == 1 else hs

    def dialog(p, name, handle=None, size="200 120", flags="modal", rgb="aa5533"):
        """A client shows a dialog over the window a handle is of."""
        if handle:
            p(f"d import {name} {handle}")
        return p(f"d open {name} {size} {rgb} {flags}" + (f" via={name}" if handle else ""))

    # -- 1. The place, with each painter.
    for scale in (1, 1.5):
        with Desk(f"place{scale}", scale) as k:
            out = ask(k.ctl, {"cmd": "info"})
            wide, high = round(SIZE[0] / scale), round(SIZE[1] / scale)
            size = "260 180"
            a, ia = k.app(size)
            f = k.files()
            h = export(a)
            f(f"d import i {h}")
            area = (0, TOP, wide, high)

            def opened(size="160 100", name="ask", more="modal"):
                f(f"d open {name} {size} aa5533 via=i {more}")
                w, d = k.win(ia), k.win(name)
                return w, d
            inside = lambda d: d["x"] >= area[0] and d["y"] >= area[1] and d["x"] + d["width"] <= area[2] and d["y"] + d["height"] <= area[3]
            w, d = opened()
            mid = [abs(2 * (d[p] - w[p]) + d[s] - w[s]) for p, s in (("x", "width"), ("y", "height"))]
            w2, d2 = opened(name="next")
            expect(max(mid) <= 1 and (d2["x"] - d["x"], d2["y"] - d["y"]) == (32, 32), f"at {scale}: over the middle of its window ({mid}), a second one 32 points down and to the right: {d2['x'] - d['x']}, {d2['y'] - d['y']}")
            f("d close next")
            _, small = opened("90 60", name="small")
            apart = (2 * (small["x"] - d["x"]) + 90 - 160, 2 * (small["y"] - d["y"]) + 60 - 100)
            expect(max(abs(n - 64) for n in apart) <= 1, f"at {scale}: a smaller second one the same, so that the first does not hide it: {apart} half points from middle to middle")
            f("d close small")
            f("d close ask")
            got, home = {}, k.at(ia)
            for edge, to in (("left", (-200, None)), ("right", (wide - 60, None)), ("bottom", (None, high - 60)), ("top", (None, TOP))):
                now = k.at(ia)
                goal = tuple(n if t is None else t for n, t in zip(home, to))
                k.shift(ia, (goal[0] - now[0], goal[1] - now[1]))
                w, d = opened()
                got[edge] = (inside(d), (w["x"], w["y"]), (d["x"], d["y"]))
                f("d close ask")
            now = k.at(ia)
            k.shift(ia, (home[0] - now[0], home[1] - now[1]))
            expect(all(g[0] for g in got.values()) and got["left"][1][0] < 0 and got["bottom"][1][1] > high - 100, f"at {scale}: whole on the screen, with its window half off each side: {got}")
            opened(f"{wide + 200} {high + 200}")
            f("d fit ask")
            d = k.win("ask")
            f("d close ask")
            expect(inside(d), f"at {scale}: one larger than the screen is fitted: {[d[p] for p in ('x', 'y', 'width', 'height')]} in {area}")

            # Moves.
            w, d = opened()
            f("d open loose 60 40 33aaaa via=i")
            loose = k.at("loose")
            p, q = k.at(ia), k.at("ask")
            k.shift(ia, (-23, 17))
            p1, q1 = k.at(ia), k.at("ask")
            k.drag((q1[0] + 8, q1[1] + 8), (q1[0] + 48, q1[1] + 8))
            p2, q2 = k.at(ia), k.at("ask")
            expect((p1[0] - p[0], p1[1] - p[1]) == (q1[0] - q[0], q1[1] - q[1]) == (-23, 17) and p2 == p1 and q2 == (q1[0] + 40, q1[1]) and k.at("loose") == loose,
                   f"at {scale}: the dialog moves along with its window, and alone when it is moved itself; one that is not modal stays: {p}, {q}; {p1}, {q1}; {p2}, {q2}")
            k.shift(ia, (wide - 40 - p2[0], 0))
            w, d = k.win(ia), k.win("ask")
            whole = d["x"] + d["width"] == wide and d["y"] == q2[1]
            expect(w["x"] == wide - 40 and whole, f"at {scale}: the window moved until the dialog is off the screen: it comes back by as little as needed, the window stays: {w['x']}, {d['x']} + {d['width']}")
            f("d close loose")
            f("d close ask")
            now = k.at(ia)
            k.shift(ia, (home[0] - now[0], home[1] - now[1]))

            # One put beside its window, which is moved toward it by more than
            # is between them; a pointer of any speed is held by a line meanwhile.
            k.shift(ia, (-40, -31))
            w, d = opened("100 100")
            k.shift("ask", (w["x"] + w["width"] + 5 - d["x"], 0))
            was = ask(k.ctl, {"cmd": "alignment"})["alignment"]
            ask(k.ctl, {"cmd": "set_alignment", "pass_speed": 0})
            p, e = k.at(ia), k.at("ask")
            k.shift(ia, (12, 9))
            q = k.at(ia)
            ask(k.ctl, {"cmd": "set_alignment", "pass_speed": was["pass_speed"]})
            f("d close ask")
            expect(e[0] == p[0] + w["width"] + 5 and (q[0] - p[0], q[1] - p[1]) == (12, 9), f"at {scale}: the window does not line up with the dialog that moves along with it: {p}, {e}, {q}")

            # Fullscreen: the bar does not come back.
            # (A press in it first: the modifiers' drag is the way out of
            # fullscreen, which is then refused.)
            k.click(k.corner(ia))
            a("fullscreen on")
            a("frame 500")
            before = pixel(k.picture(), int(wide * scale) // 2, 6)
            w, d = opened()
            rows = k.picture()
            during = pixel(rows, int(wide * scale) // 2, 6)
            shown = pixel(rows, int((d["x"] + 8) * scale), int((d["y"] + 8) * scale))
            mid = max(abs(2 * d["x"] + d["width"] - wide), abs(2 * d["y"] + d["height"] - high))
            f("d close ask")
            expect(close(before, (0x33, 0x55, 0xaa)) and during == before and close(shown, (0xaa, 0x55, 0x33)) and mid <= 2,
                   f"at {scale}: over a fullscreen window: that stays above the bar ({before}, {during}), the dialog is over its middle and seen: {shown}, {mid}")

    # The rest is no painter's.
    if renderer != "pixman":
        return

    # -- 2. Handles.
    with Desk("handles") as k:
        a, ia = k.app()
        f = k.files()
        k.click(k.corner(ia))
        h = export(a)
        dialog(f, "ask", h)
        w, held = k.win("ask"), k.held_by(ia)
        expect(re.fullmatch(r"[A-Za-z0-9]{32}", h) and w["dialog"] == {"parent": ia, "modal": True, "held_by": None} and held == "ask"
               and k.order() == [ia, "ask"] and k.keyboard() == "ask" and f("d ended").startswith("ended 0 of 1"),
               f"a window's handle ({len(h)} letters and digits), used by another client: its dialog is above it, holds it and has the keyboard: {w['dialog']}, {held}, {k.order()}, {k.keyboard()}")
        f("d close ask")
        f("d unimport ask")
        other = ("A" if h[0] != "A" else "B") + h[1:]
        wrong = {"another": other, "cut": h[:-1], "longer": h + "A", "very_long": "A" * 3000, "case": h.swapcase()}
        for name, text in wrong.items():
            f(f"d import {name} {text}")
        dialog(f, "lost", flags="modal via=another")
        ended, lost = f("d ended"), k.win("lost")
        expect(ended.startswith(f"ended {len(wrong)} of {len(wrong)}") and lost["dialog"]["parent"] is None and k.held_by(ia) is None,
               f"a handle that nobody gave out, one too short, too long, of 3,000 letters, in other letters: told at once that it has ended, and it puts nothing above: {ended}, {lost['dialog']}")
        f("d close lost")
        for name in wrong:
            f(f"d unimport {name}")

        # Withdrawn, with two clients that use it.
        g = k.files()
        dialog(f, "one", h)
        dialog(g, "two", h)
        before = [k.win(n)["dialog"]["parent"] for n in ("one", "two")]
        a(f"d unexport {h}")
        after = [k.win(n)["dialog"]["parent"] for n in ("one", "two")]
        told = [p("d ended") for p in (f, g)]
        expect(before == [ia, ia] and after == [None, None] and told == ["ended 1 of 1: one", "ended 1 of 1: two"] and k.held_by(ia) is None and k.counts() == (0, 0),
               f"a handle withdrawn: both clients that use it are told, both dialogs are let go, the window is free: {before}, {after}, {told}")
        f("d import late " + h)
        expect(f("d ended").startswith("ended 2 of 2"), "and the handle opens nothing any more")
        k.gone(g)
        for n in ("one", "late"):
            f(f"d unimport {n}")
        f("d close one")

        # A use of it ended by its user; the window that was put there is let go.
        h = export(a)
        dialog(f, "used", h)
        f("d unimport used")
        expect(k.win("used")["dialog"]["parent"] is None and k.held_by(ia) is None and k.counts() == (1, 0), f"the use of a handle given up: the dialog is let go: {k.win('used')['dialog']}")
        f("d close used")

        # Its window hidden, then gone; its app gone.
        c, ic = k.app("300 200", "55aa33")
        hc = export(c)
        dialog(f, "hid", hc)
        c("unmap")
        hid = k.win("hid")["dialog"]["parent"]
        c("remap")
        back = k.win("hid")["dialog"]["parent"]
        f("d via hid hid")
        again = k.win("hid")["dialog"]["parent"]
        expect((hid, back, again) == (None, None, ic) and f("d ended").startswith("ended 0"),
               f"its window hidden: the dialog is let go, and not given back when the window is shown again; the handle still works: {hid}, {back}, {again}")
        c("d open second 100 80 777777")
        hs = export(c, "second")
        dialog(f, "of_second", hs)
        c("d close second")
        expect(f("d ended") == "ended 1 of 2: of_second" and k.win("of_second")["dialog"]["parent"] is None and k.win("hid")["dialog"]["parent"] == ic,
               f"the window of a handle closes: that handle ends, and the app's other one does not: {f('d ended')}")
        c.p.kill()
        gone = wait_for(lambda: f("d ended").startswith("ended 2 of 2"), 3)
        expect(gone and k.win("hid")["dialog"]["parent"] is None, f"the app killed: its handles end: {f('d ended')}")
        for n in ("hid", "of_second"):
            f(f"d close {n}")
            f(f"d unimport {n}")

        # Limits: each app its own.
        a("d unexport all")
        many = export(a, n=65)
        b, ib = k.app("300 200", "aa3355")
        hb = export(b)
        full = k.counts()
        f(f"d import last {many[63]}")
        f(f"d import past {many[64]}")
        f(f"d import others {hb}")
        ended = f("d ended")
        expect(len(set(many)) == 65 and full == (65, 0) and ended == "ended 1 of 3: past",
               f"an app that gives out 65 handles: the first 64 open, the 65th opens nothing, and another app's still does: {full}, {ended}")
        a(f"d unexport {many[0]}")
        fresh = export(a)
        f(f"d import fresh {fresh}")
        expect(f("d ended") == "ended 1 of 4: past", "and one withdrawn makes room for one more")
        for n in ("last", "past", "others", "fresh"):
            f(f"d unimport {n}")
        f(f"d import use {hb} 65")
        g = k.files()
        g(f"d import its {hb}")
        ended, its = f("d ended"), g("d ended")
        expect(ended == "ended 1 of 65: use64" and its.startswith("ended 0 of 1") and k.counts()[1] == 65,
               f"a client that uses handles 65 times: 64 work, the next is told that it ended, and another client's works: {ended}, {its}")
        k.gone(g)
        k.gone(f)
        expect(wait_for(lambda: k.counts()[1] == 0, 3), "the uses of a client that has gone are given up")

        # What is no window.
        for what in ("export", "import"):
            p = k.files()
            p(f"d import x {hb}")
            r = p(f"d wrong {what} x")
            expect(r == "the connection ended" and k.comp.poll() is None, f"a surface that is no window, {what}ed: an error of the protocol: {r}")
            k.gone(p)
        a("d unexport all")
        b("d unexport all")
        time.sleep(0.1)
        expect(k.counts() == (0, 0), f"nothing is left of any of them: {k.counts()}")
        said = open(k.log_path, errors="replace").read()
        leaks = [x for x in given if x in said]
        expect(len(given) > 70 and not leaks and "windows' handles" in said, f"none of the {len(given)} handles is in the log, at its finest level, which says who reached the limit")

    # -- 3. Several dialogs, and what a held window gets.
    with Desk("hold") as k:
        a, ia = k.app()
        b, ib = k.app("120 90", "55aa33")
        k.drag(k.mid(ib), (90, 540))
        k.click(k.corner(ia))
        f, g = k.files(), k.files()
        h, h2 = export(a), export(a)
        dialog(f, "one", h)
        f("d open two 160 100 8855aa modal via=one")
        dialog(g, "three", h2, "120 80")
        s = (k.order(), k.held_by(ia), k.keyboard())
        expect(s == ([ib, ia, "two", "three", "one"], "one", "one"), f"two dialogs through one handle and one through another: all above, the first keeps the keyboard and holds the window: {s}")
        steps = {k.at(n) for n in ("one", "two", "three")}
        expect(len(steps) == 3, f"each where it can be seen: {sorted(steps)}")
        k.click(k.mid(ib))
        k.click(k.corner(ia))
        s = (k.order(), k.keyboard())
        expect(s == ([ib, ia, "two", "three", "one"], "one"), f"a press on the window from another app: the whole group comes forward, the topmost dialog with the keyboard: {s}")
        k.click(k.corner("two"))
        s = (k.order(), k.held_by(ia), k.keyboard())
        expect(s == ([ib, ia, "three", "one", "two"], "two", "two"), f"a press on the lowest dialog: over the others: {s}")
        g("d close three")
        two = k.held_by(ia)
        f("d close two")
        one = (k.held_by(ia), k.keyboard())
        a(f"d unexport {h}")
        free = (k.held_by(ia), k.win("one")["dialog"]["parent"])
        expect(two == "two" and one == ("one", "one") and free == (None, None), f"one closes, then the next, then the handle ends: held until the last: {two}, {one}, {free}")
        f("d close one")
        k.click(k.corner(ia))
        expect(k.keyboard() == ia, "and the window takes presses again")

        # Input.
        a("scrolled-reset")
        a("clipboard")
        b("clipboard")
        k.move(k.corner(ia))
        n0 = (number(a, "buttons"), a("pfocus"))
        dialog(f, "ask", h2)
        hover = a("pfocus")
        k.move((k.corner(ia)[0] + 3, k.corner(ia)[1]))
        over = a("pfocus")
        k.click(k.corner(ia))
        k.button(k.corner(ia), "press", button=RIGHT)
        k.button(k.corner(ia), "release", button=RIGHT)
        ask(k.ctl, {"cmd": "test_scroll", "source": "wheel", "dy": 15, "v120_y": 120})
        n1 = (number(a, "buttons"), a("pfocus"))
        scrolled = a("scrolled")
        keys = number(a, "keys")
        k.key(KEY_A)
        got = (number(a, "keys") - keys, f("keys-on"))
        expect(n0[1] == "pfocus main" and hover == over == "pfocus none" and n1 == (n0[0], "pfocus none") and scrolled.startswith("axis 0 0") and got == (0, "keys-on ask"),
               f"a held window: the pointer leaves it as the dialog appears ({n0[1]}, {hover}, {over}), presses with two buttons {n1[0] - n0[0]}, {scrolled}, keys {got}")
        k.click(k.mid(ib))
        a(f"activate {token(b)}")
        s = (k.order(), k.keyboard())
        expect(s == ([ib, ia, "ask"], "ask"), f"a good token for the held window: the dialog comes forward with it: {s}")

        # A drop.
        def drop(on):
            seen = [int(v) for v in a("dragged").split()[1::2]] + [int(v) for v in b("dragged").split()[1::2]]
            at = k.mid(ib)
            k.button(at, "press")
            b("serial")
            b("drag")
            k.move(on)
            k.button(on, "release")
            now = [int(v) for v in a("dragged").split()[1::2]] + [int(v) for v in b("dragged").split()[1::2]]
            return [y - x for x, y in zip(seen, now)]
        held = drop(k.corner(ia))
        f("d close ask")
        free = drop(k.corner(ia))
        expect(held[:2] == [0, 0] and free[0] == 1, f"something dragged from another app over the held window: it is not told of it ({held}); once free, it is ({free})")

        # The app's other window, the strip, the desktop.
        a("d open mine 100 80 cccc33")
        k.drag(k.mid("mine"), (730, 540))
        dialog(f, "ask", h2)
        k.click(k.mid("mine"))
        mine = (k.keyboard(), a("pfocus"))
        n = number(k.strip, "buttons")
        k.click((400, 10))
        on_strip = number(k.strip, "buttons") - n
        k.click((400, 590))
        desk = k.keyboard()
        expect(mine == ("mine", "pfocus mine") and on_strip == 2 and k.held_by(ia) == "ask",
               f"the app's other window, the bar and the desktop are free: {mine}, {on_strip}, {desk}")
        a("d close mine")
        f("d close ask")

        # A window that is shown already is put above; a drag region of the held one.
        f("d open plain 90 60 8855aa")
        was = k.order()
        k.click(k.corner(ia))
        under = k.order()
        f("d mark plain modal")
        f("d via plain ask")
        s = (k.order(), k.held_by(ia))
        a("shape drag 0 0 400 40")
        a("shape commit")
        p = (k.at(ia), k.at("plain"))
        n = number(a, "buttons")
        k.drag((p[0][0] + 20, p[0][1] + 10), (p[0][0] + 45, p[0][1] + 16), mods=False)
        q = (k.at(ia), k.at("plain"))
        n = number(a, "buttons") - n
        p2 = k.at(ia)
        for state, at in (("press", (p2[0] + 20, p2[1] + 10)), ("release", (p2[0] + 60, p2[1] + 30))):
            k.button(at, state, button=RIGHT)
        right = (p2, k.at(ia))
        a("shape drag-none")
        a("shape commit")
        k.shift(ia, (-25, -6))
        f("d close plain")
        expect(under.index("plain") < under.index(ia) and s == ([x for x in under if x != "plain"] + ["plain"], "plain"),
               f"a window that is on the screen already, under it, is put above it by its handle, and holds it: {was}, {under}, {s}")
        expect(all((y[0] - x[0], y[1] - x[1]) == (25, 6) for x, y in zip(p, q)) and n == 0 and k.keyboard() == ia,
               f"a held window that draws its own bar is still moved by it, the region it gave the compositor: {p}, {q}, {n}")
        expect(right[0] == right[1], f"by the first button alone, as while it is not held: {right}")

        # A dialog that is not modal; the app's own dialogs (T820).
        dialog(f, "loose", h2, flags="")
        k.click(k.corner(ia))
        s = (k.order(), k.keyboard(), k.held_by(ia))
        expect(s == ([ib, ia, "loose"], ia, None), f"a dialog that is not modal: above its window, which takes the press and the keyboard: {s}")
        f("d close loose")
        a("d open own 200 120 aa5533 modal over=main")
        s = (k.held_by(ia), k.keyboard())
        k.click(k.corner(ia))
        k.key(KEY_A)
        own = (a("keys-on"), a("pfocus"), k.keyboard())
        a("d open owns 100 60 33aaaa modal over=own")
        k.click(k.corner(ia))
        deep = (k.order(), k.keyboard(), k.held_by("own"))
        expect(s == ("own", "own") and own[0].endswith("own") and own[1:] == ("pfocus none", "own") and deep == ([ib, ia, "own", "owns"], "owns", "owns"),
               f"an app's own modal dialog holds its window the same, and a dialog of the dialog holds that: {s}, {own}, {deep}")
        a("d close owns")
        a("d close own")

        # What was begun before the hold ends as it began.
        k.click(k.corner(ia))
        a("order")
        n = number(a, "buttons")
        a("scrolled-reset")
        k.button(k.corner(ia), "press")
        finger = lambda dy: ask(k.ctl, {"cmd": "test_scroll", "source": "finger", "dy": dy})
        finger(5)
        before = a("scrolled")
        dialog(f, "ask", h2)
        k.button(k.corner(ia), "press", button=RIGHT)
        k.button(k.corner(ia), "release", button=RIGHT)
        finger(5)
        during = a("scrolled")
        finger(0)
        stopped = a("scrolled")
        ask(k.ctl, {"cmd": "test_scroll", "source": "wheel", "dy": 15, "v120_y": 120})
        k.move((k.corner(ia)[0] + 40, k.corner(ia)[1]))
        k.button((k.corner(ia)[0] + 40, k.corner(ia)[1]), "release")
        n1, rest = number(a, "buttons"), a("pfocus")
        k.click(k.corner(ia))
        s = (a("pfocus"), number(a, "buttons"), a("scrolled"), k.keyboard())
        expect(n1 - n == 2 and s[:2] == ("pfocus none", n1) and s[2] == stopped and s[3] == "ask",
               f"a button that is down as the dialog appears: the window gets its release, not a second button, a wheel or the next press: {n1 - n}, {s}")
        expect(rest == "pfocus none", f"and the pointer leaves it at that release, with no movement: {rest}")
        expect(not before.startswith("axis 0 0 ") and " stops 0 " in before and during == before and stopped == before.replace(" stops 0 ", " stops 1 "),
               f"of a scroll that the fingers had begun there, only its end: {before}; {during}; {stopped}")
        f("d close ask")
        k.click(k.corner(ia))
        seen = b("dragged")
        k.button(k.corner(ia), "press")
        a("serial")
        a("drag")
        dialog(f, "ask", h2)
        k.move(k.mid(ib))
        k.button(k.mid(ib), "release")
        now = b("dragged")
        expect(int(now.split()[1]) > int(seen.split()[1]), f"a drag from the window that is on its way as the dialog appears goes on, to another app's window: {seen}, {now}")
        f("d close ask")
        k.click(k.corner(ia))
        a("kevents")
        k.key(KEY_A, "press")
        dialog(f, "ask", h2)
        ev = a("kevents")
        k.key(KEY_A, "release")
        k.key(KEY_B)
        expect(ev == "kevents leave:main" and k.keyboard() == "ask" and f("keys-on").endswith("ask"), f"a key held down as the dialog takes the keyboard: the window is told that the keyboard has left: {ev}")
        f("d close ask")
        k.click(k.corner(ia))
        a("hold")
        ask(k.ctl, {"cmd": "test_hold", "phase": "begin", "fingers": 2})
        began = a("held")
        dialog(f, "ask", h2)
        ended = a("held")
        ask(k.ctl, {"cmd": "test_hold", "phase": "end"})
        last = a("held")
        expect("open 1" in began and "cancelled 1" in ended and "open 0" in ended and last == ended,
               f"fingers that rest on the window as the dialog appears: their end comes, cancelled, once: {began}; {ended}; {last}")
        f("d close ask")

        # A menu it had open.
        k.click(k.corner(ia))
        a("serial")
        r = a("popup 60 40 22aa22 grab last")
        a("kevents")
        dialog(f, "ask", h2)
        done, grabs, ev = a("popup-done"), ask(k.ctl, {"cmd": "info"})["grabs"], a("kevents")
        a("popup-destroy")
        s = (k.keyboard(), a("kfocus"))
        expect(r == "ok done 0" and done.endswith("1") and not any(grabs.values()) and s == ("ask", "kfocus none"),
               f"a menu that the window has open closes, and the dialog has the keyboard: {r}, {done}, {grabs}, {s}")
        expect(ev == "kevents leave:popup", f"which does not go by the window: {ev}")
        f("d close ask")

        # A button that is down then: the one that opened the menu, and one in the menu.
        k.click(k.corner(ia))
        n, m = number(a, "buttons"), number(f, "buttons")
        k.button(k.corner(ia), "press")
        a("serial")
        r = a("popup 60 40 22aa22 grab last")
        dialog(f, "ask", h2)
        now = number(a, "buttons") - n
        k.button(k.mid("ask"), "release")
        then = (number(a, "buttons") - n, number(f, "buttons") - m)
        a("popup-destroy")
        k.click(k.mid("ask"))
        last = number(f, "buttons") - m
        expect((r, now, then, last) == ("ok done 0", 2, (2, 0), 2), f"the button that opened the menu is still down: its window gets the release with the menu's end, and nobody the one that comes later: {r}, {now}, {then}, {last}")
        f("d close ask")
        k.click(k.corner(ia))
        a("serial")
        a("popup 60 40 22aa22 grab last")
        n, m = number(a, "buttons"), number(f, "buttons")
        at = (k.at(ia)[0] + 20, k.at(ia)[1] + 15)
        k.button(at, "press", button=RIGHT)
        on = a("pfocus")
        dialog(f, "ask", h2)
        k.button(at, "release", button=RIGHT)
        now = (number(a, "buttons") - n, number(f, "buttons") - m)
        a("popup-destroy")
        k.click(k.mid("ask"))
        k.move(k.mid(ib))
        s = (number(f, "buttons") - m, b("pfocus"))
        expect(on == "pfocus popup" and now == (1, 0) and s == (2, "pfocus main"), f"one that was pressed in the menu: no release, which could choose from it, and the next buttons work: {on}, {now}, {s}")
        f("d close ask")
        k.click(k.corner(ia))
        a("popup 60 40 22aa22")
        done = [a("popup-done")]
        dialog(f, "ask", h2)
        done.append(a("popup-done"))
        a("popup-destroy")
        expect(int(done[1].split()[1]) == int(done[0].split()[1]) + 1, f"so does a popup of it that holds nothing (a tooltip): {done}")

    # -- 4. The hold's end.
    with Desk("end") as k:
        a, ia = k.app()
        f = k.files()
        h = export(a)
        k.click(k.corner(ia))

        def presses():
            n = number(a, "buttons")
            k.click(k.corner(ia))
            return number(a, "buttons") - n
        got = {}
        dialog(f, "ask", h)
        got["held"] = presses()
        f("d mark ask none")
        still = a("pfocus")
        got["the mark taken off while it is shown"] = presses()
        f("d mark ask modal")
        got["held, marked again"] = presses()
        f("d unmark ask")
        got["its xdg_dialog object destroyed"] = presses()
        f("d mark ask modal")
        got["held, with a new one"] = presses()
        f("d over ask none")
        got["it has no parent any more"] = presses()
        f("d via ask ask")
        got["held, put there again"] = presses()
        f("d hide ask")
        got["it is hidden"] = presses()
        f("d close ask")
        dialog(f, "ask", None, flags="modal via=ask")
        got["held, by a new one"] = presses()
        f("d close ask")
        got["it closes"] = presses()
        dialog(f, "ask", None, flags="modal via=ask")
        got["held, by the last"] = presses()
        f.p.kill()
        wait_for(lambda: k.win("ask") is None, 3)
        got["its app is killed"] = presses()
        wrong = {w: n for w, n in got.items() if n != (0 if w.startswith("held") else 2)}
        expect(not wrong and len(got) == 12 and still == "pfocus main", f"the window is held, or free once {', '.join(w for w in got if not w.startswith('held'))}: wrong {wrong}; the pointer that rests on it is there again at once: {still}")

        # Its app does not answer: found by a press on the *held* window.
        f = k.files()
        dialog(f, "ask", h)
        time.sleep(1.1)  # (An app is asked at most once a second.)
        f("freeze")
        first = presses()
        free = wait_for(lambda: k.held_by(ia) is None, 3)
        then = (presses(), k.keyboard(), k.order())
        a("popup 60 40 22aa22")
        tip = [a("popup-done").split()[1]]
        f("thaw")
        back = wait_for(lambda: k.held_by(ia) == "ask", 3)
        tip.append(a("popup-done").split()[1])
        a("popup-destroy")
        kept = (k.keyboard(), a("pfocus"))
        again = (presses(), k.keyboard())
        expect(first == 0 and free and then == (2, ia, [ia, "ask"]) and back and kept == ("ask", "pfocus none") and again == (0, "ask"),
               f"the dialog's app stops answering: a press on the window finds it out and the window is free; it answers again: held, the pointer off it, the keyboard in the dialog: {first}, {then}, {kept}, {again}")
        expect(int(tip[1]) == int(tip[0]) + 1, f"a popup that the window opened meanwhile closes then: {tip}")

        # One of two that hold one another, asked by a press on the first window.
        g = k.files()
        dialog(g, "over", export(f, "ask"), "100 60")
        time.sleep(1.1)  # (At most once a second.)
        f("nopong on")
        s = (k.held_by(ia), k.held_by("ask"))
        k.click(k.corner(ia))
        t = k.keyboard()
        free = wait_for(lambda: k.held_by(ia) is None, 3)
        expect(s == ("ask", "over") and t == "over" and free and k.held_by("ask") == "over", f"a dialog that another one holds stops answering: a press on the window finds that out too: {s}, {t}, {free}")
        k.gone(g)
        k.gone(f)
        # One that hangs as it appears.
        f = k.files()
        f("nopong on")
        dialog(f, "ask", h)
        s = k.held_by(ia)
        free = wait_for(lambda: k.held_by(ia) is None, 3)
        expect(s == "ask" and free, f"a dialog whose app hangs as it appears: found out with no press: {s}, {free}")
        k.gone(f)

    # -- 5. The frame of a held window.
    with Desk("frame") as k:
        a, ia = k.app(flags="server")
        a("frame 500")
        f = k.files()
        h = export(a)
        dialog(f, "ask", h)
        w = k.win(ia)
        bar = lambda dx: (k.win(ia)["x"] + dx, k.win(ia)["y"] - 14)
        k.click(k.mid("ask"))
        k.click(bar(15))
        shut = (a("pings").split()[-1], k.keyboard(), k.order())
        at = (k.at(ia), k.at("ask"))
        k.drag(bar(200), (bar(200)[0] + 30, bar(200)[1] + 20), mods=False)
        now = (k.at(ia), k.at("ask"))
        expect(shut == ("0", "ask", [ia, "ask"]) and all((q[0] - p[0], q[1] - p[1]) == (30, 20) for p, q in zip(at, now)),
               f"a held window: its close button closes nothing, and the dialog comes forward ({shut}); its bar moves it, with the dialog: {at}, {now}")
        k.button(bar(15), "press")
        f("d close ask")
        free = k.held_by(ia)
        k.button(bar(15), "release")
        n = a("pings").split()[-1]
        expect(free is None and n == "0", f"nor does the release of a press on its close button once the dialog has closed: {free}, {n}")
        dialog(f, "ask", None, flags="modal via=ask")
        w = k.win(ia)
        edge = (w["x"] + w["width"] + 2, w["y"] + 150)
        k.drag(edge, (edge[0] + 30, edge[1]), mods=False)
        a("frame 500")
        wide = wait_for(lambda: k.win(ia)["width"] == w["width"] + 30, 2)
        k.click(bar(55))
        a("frame 500")
        zoomed = wait_for(lambda: k.win(ia)["maximized"], 2)
        d = k.win("ask")
        middle = (d["x"] + d["width"] / 2, d["y"] + d["height"] / 2)
        want = (SIZE[0] / 2, TOP + (SIZE[1] - TOP) / 2)
        expect(wide and zoomed and max(abs(middle[0] - want[0]), abs(middle[1] - want[1])) <= 1 and k.keyboard() == "ask",
               f"its edge resizes it and its zoom button zooms it, and the dialog is over its middle again: {middle}, {want} wanted")
        k.click((k.win(ia)["x"] + 55, k.win(ia)["y"] - 14))
        d = k.win("ask")
        a("frame 500")
        wait_for(lambda: not k.win(ia)["maximized"], 2)
        now = (k.win(ia), k.win("ask"))
        w = now[0]
        apart = [abs(2 * d["x"] + d["width"] - 2 * w["x"] - w["width"]), abs(2 * d["y"] + d["height"] - 2 * w["y"] - w["height"] + 28)]
        expect(max(apart) <= 1 and (d["x"], d["y"]) == (now[1]["x"], now[1]["y"]), f"and back: over the middle of the size it goes back to, before its app has drawn it: {apart} half points")
        f("freeze")
        # (An app is asked at most once a second whether it is there.)
        wait_for(lambda: k.held_by(ia) is None or k.click(k.corner(ia)), 4, 0.3)
        k.click(bar(15))
        n = a("pings").split()[-1]
        f("thaw")
        expect(n == "1", f"once the dialog's app does not answer, the close button asks the app to close: {n}")

    # -- 6. Who.
    with Desk("who") as k:
        box = Sandbox(rt, "app", os.path.join(rt, k.name), engine="org.example.Sandbox", app="org.example.App")
        try:
            a, ia = k.app(WAYLAND_DISPLAY=box.path)
            f = k.files()
            offered = [tuple(p(f"has {n}") for n in ("zxdg_exporter_v2", "zxdg_importer_v2", "xdg_wm_dialog_v1")) for p in (a, f)]
            h = export(a)
            k.click(k.corner(ia))
            dialog(f, "ask", h)
            s = (k.win(ia)["sandbox"]["app"], k.order(), k.held_by(ia), k.keyboard())
            expect(offered == [("yes", "no", "yes"), ("yes", "yes", "yes")] and s == ("org.example.App", [ia, "ask"], "ask", "ask"),
                   f"an app in a sandbox gives its handle out and is not offered the use of one: {offered}; a program outside puts its dialog there, which holds: {s}")
            f("d close ask")
            a("d open own 100 80 aa5533 modal over=main")
            expect(k.held_by(ia) == "own", "its own dialogs hold its windows")
        finally:
            box.close()

    # -- 7. The keyboard.
    with Desk("keyboard") as k:
        a, ia = k.app()
        b, ib = k.app("120 90", "55aa33")
        k.drag(k.mid(ib), (90, 540))
        f = k.files()
        h = export(a)
        f(f"d import i {h}")
        opens = "d open ask 200 120 aa5533 modal via=i"
        k.click(k.corner(ia))
        k.key(RETURN)
        f(opens)
        s = k.keyboard()
        k.key(KEY_A)
        f("d close ask")
        back = (k.keyboard(), a("kfocus"))
        expect(s == "ask" and back == (ia, "kfocus main"), f"asked for with Return: the dialog has the keyboard, and gives it back to its window: {s}, {back}")

        k.click(k.corner(ia))
        for c in (KEY_A, KEY_B):
            k.key(c)
        f(opens)
        s = (k.keyboard(), k.order(), k.win("ask")["attention"], k.held_by(ia))
        n = number(a, "keys")
        k.key(KEY_A)
        n = number(a, "keys") - n
        menu = (a("popup 60 40 22aa22 grab last"), k.keyboard())
        a("popup-destroy")
        k.click(k.corner(ia))
        t = k.keyboard()
        f("d close ask")
        expect(menu == ("ok done 1", ia), f"a held window that still has the keys opens no menu with one of them: {menu}")
        expect(s == (ia, [ib, ia, "ask"], True, "ask") and n == 1 and t == "ask",
               f"the person types in the window: the dialog opens above it without the keyboard, and asks for attention: {s}; the keys go on to the window ({n}) until the next press: {t}")

        # A button gone to with Tab and pressed with Space, as fast as one can.
        got = {}
        for what, codes in (("Tab, Space", (TAB, SPACE)), ("words, Tab, Tab, Space", (KEY_A, KEY_B, TAB, TAB, SPACE)),
                            ("Shift+Tab, Space", (SHIFT, TAB, SPACE)), ("a letter, Space", (KEY_A, SPACE)), ("Tab, a letter, Space", (TAB, KEY_A, SPACE)), ("Tab, Tab", (TAB, TAB))):
            k.click(k.corner(ia))
            if SHIFT in codes:
                k.key(SHIFT, "press")
                k.key(TAB)
                k.key(SHIFT, "release")
            for c in codes[2:] if SHIFT in codes else codes:
                k.key(c)
            f(opens)
            got[what] = k.keyboard()
            f("d close ask")
        expect(list(got.values()) == ["ask", "ask", "ask", ia, ia, ia], f"a Space right after a Tab presses a button: the dialog has the keyboard; after a letter it is typing: {got}")

        k.click(k.mid(ib))
        f(opens)
        s = (k.keyboard(), k.order(), k.win("ask")["attention"])
        f("d close ask")
        t = (k.keyboard(), k.order())
        expect(s == (ib, [ia, "ask", ib], True) and t == (ib, [ia, ib]), f"the person is in another app: the dialog opens over its window, behind that app, and its end moves nothing: {s}, {t}")

        # F has a window of its own.
        f("d open files 100 80 cccc33 later")
        f(f"d activate files {ask(k.ctl, {'cmd': 'test_token'})['token']}")
        f("d show files")
        k.drag(k.mid("files"), (730, 540))
        k.click(k.mid("files"))
        f(opens)
        s = (k.keyboard(), k.win("ask")["attention"])
        k.click(k.corner(ia))
        t = k.keyboard()
        f("d close ask")
        u = k.keyboard()
        expect(s == ("files", True) and (t, u) == ("ask", ia), f"the person is in a window of the dialog's own app: the same; and the keyboard goes back to the window that the dialog was of: {s}, {t}, {u}")
        f("d close files")

        # While a menu of the window has the keys.
        k.click(k.corner(ia))
        a("serial")
        a("popup 60 40 22aa22 grab last")
        for c in (KEY_A, KEY_B):
            k.key(c)
        f(opens)
        s = (k.keyboard(), a("kfocus"), k.win("ask")["attention"])
        a("popup-destroy")
        f("d close ask")
        expect(s == (ia, "kfocus main", True), f"the person types in a menu of the window, which closes: the window keeps the keyboard: {s}")

        # A program that the person's press in another app has started.
        path = os.path.join(rt, "programs.sock")
        started = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        started.bind(path)
        started.listen(4)
        k.click(k.mid(ib))
        k.key(RETURN)
        b(f"start {path}")
        p = ShellProbe(started)
        p(f"d import i {h}")
        p(opens)
        wait_for(lambda: k.keyboard() == "ask", 0.5)
        s = (k.keyboard(), k.order(), k.win("ask")["attention"])
        p("d open plain 60 40 777777")
        comes = wait_for(lambda: k.keyboard() == "plain", 5)
        expect(s == (ib, [ia, "ask", ib], True) and comes, f"a program that a press in one app has started puts its dialog over another app's window: behind, as any other; a window of its own comes forward for that press: {s}, {comes}")
        p.close()
        started.close()
        wait_for(lambda: k.win("plain") is None, 3)

        # Another window of F's came up over all while a button was down in the dialog.
        k.click(k.corner(ia))
        f(opens)
        k.button(k.mid("ask"), "press")
        f("d open late 60 40 33aaaa")
        k.button(k.mid("ask"), "release")
        s = (k.keyboard(), k.order())
        f("d close ask")
        t = k.keyboard()
        f("d close late")
        expect(s == ("ask", [ib, ia, "ask", "late"]) and t == ia, f"the dialog closes with a window of its app's own over all: the keyboard goes to the window that the dialog was of: {s}, {t}")

        # A token F was given.
        k.click(k.corner(ia))
        for c in (KEY_A, KEY_B):
            k.key(c)
        t = token(a)
        f("d open tok 200 120 aa5533 modal via=i later")
        f(f"d activate tok {t}")
        f("d show tok")
        expect(k.keyboard() == "tok", f"a good token for the dialog: it has the keyboard, though the person types: {k.keyboard()}")
        f("d close tok")

        # A surface above all, with the keyboard for itself.
        k.click(k.corner(ia))
        k.strip("layer lock overlay 200 60 444444 keyboard=exclusive")
        f(opens)
        s = (k.keyboard(), k.strip("kfocus"))
        k.click(k.corner(ia))
        t = (k.keyboard(), k.strip("kfocus"))
        n = number(k.strip, "keys")
        k.key(KEY_A)
        n = number(k.strip, "keys") - n
        k.strip("layer-destroy lock")
        u = wait_for(lambda: k.keyboard() == "ask", 2)
        expect(s == t == (None, "kfocus other") and n == 1 and u, f"a surface of the system above all that has the keyboard for itself keeps it, from the dialog and from a press on the held window: {s}, {t}, {n}; then the dialog has it")
        k.strip("layer lock overlay 200 60 444444 keyboard=exclusive")
        s = k.strip("kfocus")
        f("d close ask")
        t = k.strip("kfocus")
        k.strip("layer-destroy lock")
        expect(s == t == "kfocus other" and wait_for(lambda: k.keyboard() == ia, 2), f"also from its window as the dialog closes: {s}, {t}")
        c, ic = k.app("100 80", "8855aa")
        k.click(k.corner(ia))
        k.strip("layer lock overlay 200 60 444444 keyboard=exclusive")
        a("unmap")
        f("d open late 60 40 33aaaa")
        s = k.order()
        k.strip("layer-destroy lock")
        a("remap")
        f("d close late")
        k.gone(c)
        expect(s == [ib, "late", ic], f"a window opens meanwhile, and the one that waited for the keyboard is hidden: under the front one: {s}")

    # -- 8. The app's own windows beside another app's dialog.
    with Desk("beside") as k:
        a, ia = k.app()
        a("asked off")
        b, ib = k.app("120 90", "55aa33")
        k.drag(k.mid(ib), (90, 540))
        f = k.files()
        h = export(a)
        f(f"d import i {h}")
        opens = "d open ask 200 120 aa5533 modal via=i"
        # Its bottom right corner is not under a larger one over the same middle.
        beyond = lambda n: (k.win(n)["x"] + k.win(n)["width"] - 4, k.win(n)["y"] + k.win(n)["height"] - 4)
        got = {}

        def tried(what, flags="", first=False, given_token=False):
            """The app opens a window while the dialog has the keyboard, for its press before the dialog."""
            k.click(k.corner(ia))
            t = token(a)
            a(f"d open save 160 100 33aaaa later {flags}")
            if given_token and first:
                a(f"d activate save {t}")
            f(opens)
            if given_token and not first:
                a(f"d activate save {t}")
            a("d show save")
            got[what] = (k.keyboard(), k.order(), k.win("save")["attention"])
            a("d close save")
            f("d close ask")
        tried("a dialog of the same window", "modal over=main")
        tried("a window with no parent")
        tried("with a token of that press", "over=main", given_token=True)
        tried("with one used before the dialog", "over=main", True, True)
        over = [ib, ia, "save", "ask"]
        want = {n: ("ask", [ib, "save", ia, "ask"] if n == "a window with no parent" else over, True) for n in got}
        expect(got == want and len(got) == 4, f"an app's own window takes the keyboard from no other app's dialog, for no press before it, and goes under it: {got}")

        k.click(k.corner(ia))
        f(opens)
        f("d open next 160 100 8855aa modal via=i")
        s = (k.keyboard(), k.order(), k.win("next")["attention"])
        f("d close next")
        expect(s == ("ask", [ib, ia, "next", "ask"], True), f"nor does a second one of the dialog's app: {s}")

        # What the person asks for.
        a("d open save 160 100 33aaaa over=main")
        k.click(beyond("save"))
        s = (k.keyboard(), k.order())
        k.click(k.corner(ia))
        t = (k.keyboard(), k.order())
        expect(s == ("save", over) and t == ("ask", over), f"a press on the app's own dialog gives it the keyboard, and it stays under the one that a handle put there: {s}; and a press on the window: {t}")
        a("d close save")
        k.click((400, 10))
        t = token(k.strip)
        a("d open late 160 100 33aaaa later")
        a(f"d activate late {t}")
        a("d show late")
        s = (k.keyboard(), k.order())
        a("d close late")
        expect(s == ("late", [ib, ia, "ask", "late"]), f"a window that a press on the bar asked the app for comes forward: {s}")
        f("d close ask")

        # Orders of the app that move windows.
        a("d open x 100 80 cccc33")
        k.click(k.corner(ia))
        f(opens)
        was = k.order()
        a("d over x main")
        s = (k.order(), k.keyboard())
        a("d close x")
        expect(was == [ib, "x", ia, "ask"] and s == ([ib, ia, "x", "ask"], "ask"), f"a window that the app puts over the same one, by its parent: under the dialog: {was}, {s}")
        a("d open q 300 200 cccc33")
        f(f"d import j {export(a, 'q')}")
        f("d open e 120 80 33aaaa modal via=j")
        k.click(k.corner("q"))
        was = k.order()
        a("d over main q")
        s = (k.order(), k.win(ia)["dialog"]["parent"] == k.win("q")["id"])
        expect(was == [ib, ia, "ask", "q", "e"] and s == ([ib, "q", ia, "ask", "e"], True), f"the app puts one held window over another: it changes nothing between their dialogs: {was}, {s}")
        a("d over main none")
        f("d close e")
        f("d unimport j")
        a("d close q")
        f("d close ask")

        # The dialog between goes, and the handle after it.
        f(opens)
        f("d open sub 80 60 33aaaa modal over=ask")
        f("d hide ask")
        up = (k.win("sub")["dialog"]["parent"], k.held_by(ia))
        a(f"d unexport {h}")
        end = (k.win("sub")["dialog"]["parent"], k.held_by(ia))
        f("d close sub")
        f("d close ask")
        f("d unimport i")
        expect(up == (ia, "sub") and end == (None, None), f"a dialog between two is hidden: its own is the window's, by the same handle, and is let go as that ends: {up}, {end}")
        h = export(a)
        f(f"d import i {h}")
        f(opens)
        g = k.files()
        dialog(g, "on", export(f, "ask"), "100 60")
        was = k.held_by("ask")
        f("d close ask")
        s = (k.win("on")["dialog"]["parent"], k.held_by(ia))
        expect(was == "on" and s == (None, None), f"one that a third program put over the dialog between gets no window that gave it no handle: {was}, {s}")
        k.gone(g)

    # -- 9. A hold that begins with the dialog on the screen.
    with Desk("late") as k:
        a, ia = k.app()
        f = k.files()
        f(f"d import i {export(a)}")
        ask_is = lambda how: f(f"d mark ask {how}")
        got = {}
        k.click(k.corner(ia))
        f("d open ask 200 120 aa5533 via=i")
        k.click(k.corner(ia))
        was = [k.keyboard()]
        ask_is("modal")
        got["marked"] = k.keyboard()
        f("d over ask none")
        k.click(k.corner(ia))
        was.append(k.keyboard())
        f("d via ask i")
        got["put over the window"] = k.keyboard()
        ask_is("none")
        f("d open own 80 60 33aaaa modal over=ask")
        k.click(k.corner(ia))
        was.append(k.keyboard())
        f("d hide ask")
        got["one between them is hidden"] = k.keyboard()
        f("d close own")
        f("d close ask")
        expect(was == [ia] * 3 and got == {"marked": "ask", "put over the window": "ask", "one between them is hidden": "own"}, f"the window has the keyboard as a dialog that is there begins to hold it: the dialog gets it: {was}, {got}")
        f("d open ask 200 120 aa5533 via=i")
        k.click(k.corner(ia))
        for c in (KEY_A, KEY_B):
            k.key(c)
        ask_is("modal")
        s = (k.keyboard(), k.held_by(ia), k.win("ask")["attention"])
        expect(s == (ia, "ask", True), f"not while the person types there; the dialog asks for attention: {s}")
        k.click(k.corner(ia))

        # On the screen, whatever takes it from the window that it moved along with.
        # (It is put near the edge, and its window drawn that way.)
        c, ic = k.app()
        f(f"d import c {export(c)}")
        got = {}

        def moved_out(what, how, back=None):
            f("d open far 200 120 33aaaa modal via=c")
            k.shift("far", (280, 0))
            at = k.pull(ic, (150, 0))
            out = k.inside("far")
            how()
            got[what] = (out, k.inside("far"))
            k.let_go(at)
            if back:
                back()
            f("d close far")
            k.shift(ic, (200 - k.at(ic)[0], 164 - k.at(ic)[1]))
        moved_out("its mark is taken off", lambda: f("d mark far none"))
        moved_out("its parent is taken off", lambda: f("d over far none"))
        moved_out("another parent", lambda: f("d via far i"))
        moved_out("its window is hidden", lambda: c("unmap"), lambda: c("remap"))
        moved_out("the handle ends", lambda: c("d unexport all"))
        expect(all(g == (False, True) for g in got.values()) and len(got) == 5, f"a dialog that moves off the screen along with its window, whose button is still down, is whole on it again at once: {got}")
        k.gone(c)
        k.click(k.corner(ia))
        k.shift("ask", (350, 0))
        out = k.inside("ask")
        k.click(k.corner(ia))
        expect(not out and k.inside("ask"), f"one that the person moved half off comes back with a press on its window: {k.at('ask')}")
        f("d close ask")

        # A second object for one window.
        g = k.files()
        g("d open two 60 40 777777")
        r = g("d twice two")
        k.gone(g)
        expect(r == "the connection ended" and wait_for(lambda: k.win("two") is None, 3) and k.comp.poll() is None and k.win(ia), f"a second xdg_dialog object for one window: an error of the protocol, and only that app ends: {r}")

    # -- 10. The keyboard after a dialog whose handle, or whose whole program, went.
    with Desk("after") as k:
        a, ia = k.app()
        b, ib = k.app("120 90", "55aa33")
        k.drag(k.mid(ib), (90, 540))
        for p in (a, b):
            p("asked off")
            p("d open note 30 20 cccc33 over=main")
        ha, hb = export(a), export(b)
        wrong = []
        for i in range(20):
            f = k.files()
            f(f"d import x {ha}")
            f(f"d import y {hb}")
            two = [("x", ia), ("y", ib)][::1 if i % 2 else -1]
            for name, over in two:
                k.click(k.corner(over))
                f(f"d open {name} 60 40 aa5533 modal via={name}")
            name, over = two[1]
            had = k.keyboard()
            if i % 4 > 1:
                f(f"d unimport {name}")
            f.p.kill()
            f.p.wait()
            wait_for(lambda: k.win("x") is None and k.win("y") is None, 3)
            if (had, k.keyboard()) != (name, over):
                wrong.append((i, had, k.keyboard(), over))
            k.gone(f)
        expect(not wrong, f"a program with dialogs over two apps' windows is killed, 20 times, 10 of them with the import of the last given up before: the keyboard goes to the window whose dialog had it: wrong {wrong}")
        f = k.files()
        f("d open own 60 40 777777")
        f(f"d import x {ha}")
        k.click(k.corner(ia))
        f("d open x 120 80 aa5533 modal via=x")
        f("d unimport x")
        f("d close x")
        f("d open new 60 40 777777")
        s = (k.keyboard(), k.win("new")["attention"])
        expect(s == (ia, True), f"and the dialog's app opens no window in front for the one that went: {s}")

    # -- 11. A smaller screen, and a fullscreen window under another's.
    with Desk("screen") as k:
        a, ia = k.app("600 500")
        f = k.files()
        dialog(f, "ask", export(a), "120 80")
        got = [k.between(ia, "ask")]
        k.strip("layer low bottom 0 100 444444 anchor=blr exclusive=100 keyboard=none")
        a("pointer")  # its app has read of the smaller size, and not drawn it
        k.strip("layer lower bottom 0 100 555555 anchor=blr exclusive=100 keyboard=none")
        at, early = [k.at(ia)], k.at("ask")
        a("frame 500")
        still = k.at("ask") == early
        got.append(k.between(ia, "ask"))
        k.strip("layer lowest bottom 0 100 666666 anchor=blr exclusive=100 keyboard=none")
        a("frame 500")
        at.append(k.at(ia))
        size = [k.win(ia)[s] for s in ("width", "height")]
        got.append(k.between(ia, "ask"))
        for n in ("low", "lower", "lowest"):
            k.strip(f"layer-destroy {n}")
        a("frame 500")
        got.append(k.between(ia, "ask"))
        ask(k.ctl, {"cmd": "set_scale", "scale": 1.5})
        a("frame 500")
        got.append(k.between(ia, "ask"))
        expect(max(got) <= 1 and still and at[0] == at[1] and size[1] <= 272, f"a smaller screen, by the shell's pieces and by the scale: the dialog is over the middle of the size its window is asked to take, also when that stays at its place, and before its app has drawn it ({still}): {got} half points, {at}, {size}")
    with Desk("full") as k:
        a, ia = k.app()
        a("asked off")
        b, ib = k.app("300 200", "55aa33")
        k.click(k.corner(ia))
        a("fullscreen on")
        a("frame 500")
        full = pixel(k.picture(), 400, 6)
        a("d open small 80 60 cccc33")
        # Each app hands the other the token of the press it got.
        k.click(k.corner(ia))
        b(f"activate {token(a)}")
        k.click(k.mid(ib))
        a(f"d activate small {token(b)}")
        was = k.order()
        a("d over small main")
        s = (k.order(), pixel(k.picture(), 400, 6))
        k.click(k.mid("small"))
        t = (k.order(), pixel(k.picture(), 400, 6))
        expect(close(full, (0x33, 0x55, 0xaa)) and was == s[0] == [ia, ib, "small"] and close(s[1], (0x22, 0x22, 0x22)) and t[0] == [ib, ia, "small"] and t[1] == full,
               f"a window put over a fullscreen one with another app's between them: the bar stays until the two stand together: {full}, {was}, {s}, {t}")

    # -- 12. Orders that nobody means.
    with Desk("odd") as k:
        a, ia = k.app()
        f = k.files()
        alive = lambda: k.comp.poll() is None and ask(k.ctl, {"cmd": "windows"})["ok"]
        h = export(a)
        names = ("x", "y", "z")
        for order in itertools.permutations(names):
            f(f"d import i {h}")
            f("d open x 90 60 aa5533 modal via=i")
            f("d open y 80 50 55aa33 modal over=x")
            f("d open z 70 40 5533aa modal over=y")
            for i, n in enumerate(order):
                f(f"d close {n}" + (" keep" if i % 2 else ""))
                k.click(k.corner(ia))
            f("d old")
            f("d unimport i")
        n = number(a, "buttons")
        k.click(k.corner(ia))
        expect(alive() and k.order() == [ia] and k.held_by(ia) is None and number(a, "buttons") - n == 2, f"a dialog, its dialog and that one's, closed in each order, their old objects used after: nothing is left, the window is free: {k.order()}")
        # The middle one goes: its dialog is its parent's.
        f(f"d import i {h}")
        f("d open x 90 60 aa5533 modal via=i")
        f("d open y 80 50 55aa33 modal over=x")
        f("d close x")
        up = k.win("y")["dialog"]["parent"]
        f("d close y")
        expect(up == ia, f"a dialog between two closes: the last is a dialog of the first: {up}")
        # A new window on the surface of a dialog whose object is kept.
        f("d open x 90 60 aa5533 modal via=i")
        f("d open x 90 60 aa5533 again")
        f("d old mark")
        s = k.win("x")["dialog"]
        f("d old")
        f("d close x")
        expect(s["modal"] is False and s["parent"] is None and alive(), f"a new window on a dialog's surface is not marked by the old one's object: {s}")
        f("d open x 90 60 aa5533 modal via=i")
        f("d open x 90 60 aa5533 modal via=i again")
        f("d old unmark")
        got = [k.win("x")["dialog"]["modal"]]
        f("d mark x none")
        got.append(k.win("x")["dialog"]["modal"])
        f("d old mark")
        got.append(k.win("x")["dialog"]["modal"])
        f("d mark x modal")
        got.append(k.win("x")["dialog"]["modal"])
        f("d old")
        f("d close x")
        expect(got == [True, False, False, True], f"nor does that object keep the new window's own marks from being heard: {got}")
        # Round, by two handles.
        f("d open p 90 60 aa5533 modal via=i")
        f("d open q 80 50 55aa33 modal over=p")
        hp, hq = export(f, "p"), export(f, "q")
        f(f"d import ip {hp}")
        f(f"d import iq {hq}")
        for n, i in (("p", "ip"), ("p", "iq"), ("q", "iq"), ("q", "ip"), ("p", "iq")):
            f(f"d via {n} {i}")
        k.click(k.mid("p"))
        s = [k.win(n)["dialog"]["parent"] for n in ("p", "q")]
        expect(alive() and s == [ia, k.win("p")["id"]], f"windows put above themselves and above one another, by handles: nothing changes: {s}")
        f("d close p")
        f("d close q")
        # Deep: 32 above one another, and not one more, also by joining two.
        f("d open m 40 30 777777")
        g = k.files()
        g("toplevel 40 30 8855aa")
        g("d many 40 chain modal")
        deep = [w["dialog"]["parent"] for w in k.all() if re.fullmatch(r"m\d+", w["title"])]
        k.click(k.corner(ia))
        expect(alive() and len(deep) == 40 and deep.count(None) == 1 and deep.index(None) == 32,
               f"40 dialogs, each of the last: 32 windows above one another, the next has no parent: {[i for i, p in enumerate(deep) if p is None]}")
        g("d over m0 none")
        g("d over m32 m31")
        t = g("d export m31").split()[-1]
        given.append(t)
        f(f"d import deep {t}")
        f("d via m deep")
        one = k.win("m")["dialog"]["parent"]
        f("d over m none")
        f("d open n 30 20 777777 over=m")
        f("d via m deep")
        two = k.win("m")["dialog"]["parent"]
        expect(alive() and one == k.win("m31")["id"] and two is None, f"two chains joined by a handle: a window at the depth of 32 is put there, one that has a dialog of its own is not: {one}, {two}")
        t0 = time.monotonic()
        g("d over-flood m39 m38 2000", 20)
        took = time.monotonic() - t0
        expect(alive() and took < 5, f"a parent set 2,000 times in a row: {took:.2f} s")
        k.gone(g)
        expect(wait_for(lambda: not any(w["title"].startswith("m") and w["title"] != "m" for w in k.all()), 5) and alive(), "all of them gone at once")


def dialogs_cost(renderer, target, work):
    """T664: what the hold costs with 1,000 windows, where it is worked out
    anew each time: a pointer motion over the held window, a press on it, and
    the close of them all; the same with windows that are no dialogs. Asked for
    by name: figures, not a verdict."""
    rt = os.path.join(work, renderer + "-dialogs-cost")
    os.mkdir(rt, 0o700)
    N = 1000

    def spent(pid):
        """The processor time of a process so far, in ms, all its threads."""
        total = 0
        for t in os.listdir(f"/proc/{pid}/task"):
            with contextlib.suppress(OSError), open(f"/proc/{pid}/task/{t}/schedstat") as f:
                total += int(f.read().split()[0])
        return total / 1e6

    for i, (kind, flags) in enumerate((("windows of their own", "alone"), ("dialogs of one window, not modal", ""), ("modal dialogs of one window", "modal"),
                                       ("modal dialogs, 32 above one another", "modal chain"))):
        comp, ctl, cenv, log = start(renderer, target, rt, f"wayland-cost{i}", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"})
        p = Probe(target, {k: v for k, v in cenv.items() if k != "PROBE_CONTROL"})
        try:
            p("toplevel 500 400 3355aa")
            made = spent(comp.pid)
            p(f"d many {N} {flags}", 60)
            made = spent(comp.pid) - made
            w = next(w for w in ask(ctl, {"cmd": "windows"})["windows"] if w["title"] == "probe")
            at = (w["x"] + 12, w["y"] + w["height"] - 12)

            def cost(req, n):
                before = spent(comp.pid)
                for i in range(n):
                    ask(ctl, dict(req, x=at[0] + i % 2, y=at[1]), 60)
                return (spent(comp.pid) - before) / n

            def frames():
                f = ask(ctl, {"cmd": "frames"})["frames"]
                return f["drawn"] + f["empty"]
            motion, drawn = cost({"cmd": "test_motion"}, 300), frames()
            press = cost({"cmd": "test_click"}, 30)
            drawn = (frames() - drawn) / 30
            q = Probe(target, cenv)
            q("toplevel 60 40 55aa33")  # in front of them all
            rise = cost({"cmd": "test_click"}, 1)
            q.close()
            at = (10, SIZE[1] - 10)
            bare = cost({"cmd": "test_motion"}, 300)
            # The app's own requests, many between two frames.
            asked = {}

            def asks(what, line, n):
                before = spent(comp.pid)
                p(line, 60)
                asked[what] = round((spent(comp.pid) - before) / n, 2)
            for i in range(20):
                p(f"d open t{i} 40 30 8855aa")
            asks("one gets a parent or none", "d over-flood m999 main 400", 400)
            asks("one is marked or not", "d flood modal m999 400", 400)
            asks("the window gets a parent above it, with all of its own", "d flood climb main 20", 20)
            asks("the window is zoomed or put back", "d flood zoom main 40", 40)
            for i in range(20):
                p(f"d open s{i} 40 30 8855aa over=main later")
            asks("20 more are shown, each", "d flood show main 20", 20)
            asks("20 close, each", "d flood close main 20", 20)
            gone = spent(comp.pid)
            p.p.kill()
            left = wait_for(lambda: not ask(ctl, {"cmd": "windows"}, 60)["windows"], 60, 0.2)
            gone = spent(comp.pid) - gone
            check(left, f"{renderer}: {N} {kind}: shown {made:.0f} ms, a motion {motion:.2f} ms ({bare:.2f} over the desktop), a press and its release {press:.2f} ms with {drawn:.1f} frames ({rise:.0f} ms from behind another window), all of them gone {gone:.0f} ms "
                        f"(the compositor's processor time, its frames in it) (T664)")
            print(f"     one request with them: {asked} ms", flush=True)
        finally:
            p.close()
            stop(comp, log)


def focus_feed(renderer, target, work):
    """T431: the focused window, for the shell's pieces that ask for it only
    (feed.rs). A piece whose file says `feed = yes` gets an inherited
    descriptor (ROUGE_SHELL_FEED) carrying lines of JSON: the version, the
    state at its start, then one line a change. Here:
    - the first lines are {"feed":1} and {"focus":null}; a folder piece
      without the key, a `--shell` piece and an ordinary client have none;
      the piece cannot write to its own;
    - a window that takes the focus as it opens, a change of its title
      (escaped as JSON), another window, its close, each a line; the same
      state is never a line twice; a layer surface that takes the keyboard
      is no line, a popup that takes it neither (it is its window's);
    - a window unmapped (a null buffer) while a layer surface has the
      keyboard is no longer the focus: a line says none; mapped again, it is;
      the keyboard on a window that is not mapped is no focus;
    - control characters, line and paragraph separators and the explicit
      bidirectional controls are taken out; a title of 600 characters is cut
      to 512;
    - 10,000 titles set by a window without the focus build no line; set by
      the focused one, a line a turn of the loop at most (the control
      socket's `feed` counts the lines built); 5,000 each followed by a
      roundtrip, a line every 16 ms at most;
    - a piece that does not read (its socket full) holds nothing back: the
      compositor answers at once, and the piece then reads fewer lines than
      were built, the last the latest; a feed that cannot wait for its piece
      (the check's fault) is closed, in one line of the log;
    - a piece started again gets a new feed, from the version line."""
    rt = os.path.join(work, renderer + "-focus-feed")
    os.mkdir(rt, 0o700)
    folder = os.path.join(rt, "shell.d")
    os.mkdir(folder)
    socks = {k: os.path.join(rt, f"{k}.sock") for k in ("bar", "strip", "sh")}
    listeners = {}
    for k, path in socks.items():
        listeners[k] = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        listeners[k].bind(path)
        listeners[k].listen(4)
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    with open(os.path.join(folder, "bar.shell"), "w") as f:
        f.write(f"command = {probe} --connect {socks['bar']}\norder = 10\nfeed = yes\n")
    with open(os.path.join(folder, "strip.shell"), "w") as f:
        f.write(f"command = {probe} --connect {socks['strip']}\norder = 20\n")
    comp, ctl, cenv, log = start(renderer, target, rt, "wayland-feed", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"},
                                 ("--shell-folders", folder, "--shell", f"{probe} --connect {socks['sh']}"))
    probes, shells = [], {}
    APP = "org.rouge.CompositorProbe"

    def feed():
        r = shells["bar"]("feed")
        return json.loads(r) if r.startswith("{") else {"lines": [], "error": r, "partial": -1}

    def last():
        lines = feed()["lines"]
        return json.loads(lines[-1]) if lines else None

    def focus(title):
        return {"focus": {"app_id": APP, "title": title}}

    def built():
        r = ask(ctl, {"cmd": "feed"})
        return (r.get("feed") or {}).get("built", -1)

    try:
        for k in ("bar", "strip", "sh"):
            try:
                shells[k] = ShellProbe(listeners[k])
            except OSError as e:
                check(False, f"{renderer}: the piece `{k}` started and connected: {e!r} (T431 feed)")
                return
        sh = shells["bar"]
        f = wait_for(lambda: (lambda v: v if len(v["lines"]) >= 2 else None)(feed()), 5) or feed()
        check(f["lines"][:2] == ['{"feed":1}', '{"focus":null}'], f"{renderer}: a piece that asks has a feed, its version and no focus first: {f} (T431 feed)")
        got = (shells["strip"]("feed"), shells["sh"]("feed"))
        check(got == ("feed none", "feed none"), f"{renderer}: a piece that does not ask and a --shell piece have no feed: {got} (T431 feed)")
        o = Probe(target, cenv)
        probes.append(o)
        check(o("feed") == "feed none", f"{renderer}: an ordinary client has no feed (T431 feed)")
        w = sh("feed-write")
        check(w.startswith("refused"), f"{renderer}: the piece cannot write to its feed: {w} (T431 feed)")

        o("toplevel 300 200 3355aa")
        check(wait_for(lambda: last() == focus("probe"), 5), f"{renderer}: a window that takes the focus as it opens is a line: {last()} (T431 feed)")
        check(feed()["lines"].count('{"focus":null}') == 1, f"{renderer}: the state at the start is not sent again: {feed()['lines'][:4]} (T431 feed)")
        title = 'Hello, "world" \\ ✓'
        o("title " + title)
        check(wait_for(lambda: last() == focus(title), 5), f"{renderer}: its new title is a line, as JSON: {feed()['lines'][-1:]} (T431 feed)")
        o2 = Probe(target, cenv)
        probes.append(o2)
        o2("toplevel 200 150 aa5533")
        o2("title second")
        check(wait_for(lambda: last() == focus("second"), 5), f"{renderer}: another window that takes the focus is a line: {last()} (T431 feed)")
        o2.close()
        probes.remove(o2)
        check(wait_for(lambda: last() in (focus(title), {"focus": None}), 5),
              f"{renderer}: its close is a line, the focus back or none: {last()} (T431 feed)")
        wa = window(ctl)
        ask(ctl, {"cmd": "test_click", "x": wa["x"] + 50, "y": wa["y"] + 50})
        wait_for(lambda: last() == focus(title), 5)
        lines = feed()["lines"]
        dup = [i for i in range(3, len(lines)) if lines[i] == lines[i - 1]]
        check(not dup, f"{renderer}: the same state is never two lines in a row: {[lines[i][:40] for i in dup]} (T431 feed)")

        # A popup with the keyboard is its window's; a layer surface's is no line.
        n = len(feed()["lines"])
        serial = o("serial").split()[-1]
        r = o(f"popup 40 40 ff0000 grab {serial}")
        time.sleep(0.3)
        check(r.startswith("ok") and len(feed()["lines"]) == n and last() == focus(title),
              f"{renderer}: a popup that takes the keyboard is its window's, no line: {r}, {feed()['lines'][n:]} (T431 feed)")
        o("popup-destroy")
        time.sleep(0.2)
        n = len(feed()["lines"])
        sh("layer launcher overlay 100 100 ff00ff anchor=tl keyboard=exclusive")
        time.sleep(0.3)
        check(len(feed()["lines"]) == n, f"{renderer}: a layer surface that takes the keyboard is no line: {feed()['lines'][n:]} (T431 feed)")
        # Unmapped under it: no longer the focus.
        o("unmap")
        check(wait_for(lambda: last() == {"focus": None}, 3), f"{renderer}: a window unmapped while a layer surface has the keyboard is no longer the focus: {last()} (T431 feed)")
        sh("layer-destroy launcher")
        # Mapped again (with the same toplevel, whose title and app id the
        # unmap reset, as the protocol has it): the focus again.
        o("remap")
        check(wait_for(lambda: last() == {"focus": {"app_id": "", "title": ""}}, 5), f"{renderer}: mapped again, it is the focus again: {last()} (T431 feed)")
        o("title " + title)
        wait_for(lambda: last() == {"focus": {"app_id": "", "title": title}}, 5)
        # The keyboard on a window that is not mapped (the check's own
        # command): no focus, not the window before.
        u = Probe(target, cenv)
        probes.append(u)
        u("toplevel 100 100 5533aa nobuffer")
        uid = next((w["id"] for w in ask(ctl, {"cmd": "windows"})["windows"] if not w["mapped"]), None)
        r = ask(ctl, {"cmd": "test_focus", "id": uid})
        check(r.get("ok") and wait_for(lambda: last() == {"focus": None}, 3),
              f"{renderer}: the keyboard on a window that is not mapped is no focus: {r}, {last()} (T431 feed)")
        u.close()
        probes.remove(u)
        # (A window that never mapped gives no keyboard back when it goes:
        # the keyboard stays on its dead surface, which is no focus. A click
        # puts it on the window.)
        wo = next(w for w in ask(ctl, {"cmd": "windows"})["windows"] if w["mapped"])
        ask(ctl, {"cmd": "test_click", "x": wo["x"] + 20, "y": wo["y"] + 20})
        check(wait_for(lambda: last() == {"focus": {"app_id": "", "title": title}}, 3),
              f"{renderer}: the keyboard back on the window, it is the focus again: {last()} (T431 feed)")

        # What the strings carry.
        o("title-hex " + "a\x01b\x1b[31mc\u2028d\u2029e\u202ef\u2066g\u0085h".encode().hex())
        check(wait_for(lambda: (last() or {}).get("focus", {}) and last()["focus"]["title"] == "ab[31mcdefgh", 5),
              f"{renderer}: control characters, separators and bidirectional controls are taken out: {feed()['lines'][-1:]} (T431 feed)")
        o("title " + "\u202e" + "x" * 600)
        check(wait_for(lambda: (last() or {}).get("focus") and last()["focus"]["title"] == "x" * 512, 5),
              f"{renderer}: a title of 600 characters is cut to 512, its override taken out: {len(((last() or {}).get('focus') or {}).get('title', ''))} (T431 feed)")

        # Floods: a window without the focus, then the focused one.
        o2 = Probe(target, cenv)
        probes.append(o2)
        o2("toplevel 200 150 aa5533")
        wait_for(lambda: last() == focus("probe"), 5)
        wins = sorted((w for w in ask(ctl, {"cmd": "windows"})["windows"] if w["mapped"]), key=lambda w: w["id"])
        w1, w2 = wins[0], wins[-1]
        inside = lambda w, x, y: w["x"] <= x < w["x"] + w["width"] and w["y"] <= y < w["y"] + w["height"]
        px, py = next((x, y) for y in range(w1["y"] + 2, w1["y"] + w1["height"], 4)
                      for x in range(w1["x"] + 2, w1["x"] + w1["width"], 4) if not inside(w2, x, y))
        ask(ctl, {"cmd": "test_click", "x": px, "y": py})
        if not wait_for(lambda: (last() or {}).get("focus", {}) and last()["focus"]["title"].startswith("xxx"), 5):
            print(f"    NOTE {renderer}: the first window did not take the focus back: {last()}", flush=True)
        n, b0 = len(feed()["lines"]), built()
        o2("title-flood 10000 40")
        time.sleep(0.3)
        b1 = built()
        check(b1 == b0 and len(feed()["lines"]) == n, f"{renderer}: 10,000 titles of a window without the focus build no line: {b1 - b0} built, {len(feed()['lines']) - n} lines (T431 feed)")
        o("title-flood 10000 40")
        wait_for(lambda: (last() or {}).get("focus", {}) and last()["focus"]["title"].startswith("009999"), 5)
        b2 = built()
        print(f"MEASURE {renderer}: 10,000 titles of the focused window built {b2 - b1} lines, {len(feed()['lines']) - n} read (T431 feed)", flush=True)
        check(0 < b2 - b1 <= 1000 and last()["focus"]["title"].startswith("009999"),
              f"{renderer}: 10,000 titles of the focused window build a line a turn at most: {b2 - b1} (T431 feed)")
        # A title a roundtrip, so a turn each: still about 60 lines a second.
        a = time.monotonic()
        o("title-each 5000 40")
        wait_for(lambda: (last() or {}).get("focus", {}) and last()["focus"]["title"].startswith("004999"), 3)
        took, b3 = time.monotonic() - a, built()
        allowed = int(took / 0.016) + 3
        print(f"MEASURE {renderer}: 5,000 titles each followed by a roundtrip took {took * 1000:.0f} ms and built {b3 - b2} lines (allowed {allowed}) (T431 feed)", flush=True)
        check(0 < b3 - b2 <= allowed and last()["focus"]["title"].startswith("004999"),
              f"{renderer}: a title a turn builds a line every 16 ms at most, the last the latest: {b3 - b2} in {took * 1000:.0f} ms (T431 feed)")

        # A piece that does not read: 2.5 s of titles of 512 characters of
        # four bytes, at about 60 lines a second, fill its socket.
        n, b0 = len(feed()["lines"]), built()
        r = o("title-for 2500 512")
        latest = f"{int(r.split()[-1]) - 1:06}" if r.startswith("ok ") else "?"
        a = time.monotonic()
        info = ask(ctl, {"cmd": "info"}, timeout=5)
        answered = time.monotonic() - a
        lastt = lambda f: json.loads(f["lines"][-1])["focus"]["title"] if len(f["lines"]) > n else ""
        f = wait_for(lambda: (lambda v: v if lastt(v).startswith(latest) else None)(feed()), 3) or feed()
        new, made = f["lines"][n:], built() - b0
        print(f"MEASURE {renderer}: 2.5 s of titles of 2 KB while the piece read nothing; the control socket answered in "
              f"{answered * 1000:.0f} ms; {made} lines built, the piece then read {len(new)} (T431 feed)", flush=True)
        check(info.get("ok") and answered < 1.0, f"{renderer}: a piece that does not read holds nothing back: the compositor answered in {answered * 1000:.0f} ms (T431 feed)")
        check(0 < len(new) < made and lastt(f).startswith(latest) and f["partial"] == 0,
              f"{renderer}: what a slow piece missed is not kept, the last line is the latest: {len(new)} lines of {made} built, the last {lastt(f)[:12]}..., {f['partial']} bytes of a line (T431 feed)")

        # Started again: a new feed.
        sh("exit 1 bye")
        sh.close()
        shells["bar"] = ShellProbe(listeners["bar"])
        f = wait_for(lambda: (lambda v: v if len(v["lines"]) >= 2 else None)(feed()), 5) or feed()
        check(f["lines"][:1] == ['{"feed":1}'] and json.loads(f["lines"][1])["focus"]["title"].startswith(latest),
              f"{renderer}: a piece started again gets a new feed, the version and the state now: {[l[:60] for l in f['lines'][:2]]} (T431 feed)")
    finally:
        for pr in probes:
            pr.close()
        for sp in shells.values():
            sp.close()
        stop(comp, log)

    # A feed whose wait for the piece cannot be set (the check's fault) is
    # closed, in one line of the log with the piece's name; the compositor
    # goes on.
    comp, ctl, cenv, log = start(renderer, target, rt, "wayland-feed-fault",
                                 {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_FAULT": "feed-watch"},
                                 ("--shell-folders", folder, "--socket", "wayland-feed-fault"))
    probes, shells = [], {}
    try:
        try:
            shells["bar"] = ShellProbe(listeners["bar"])
            shells["strip"] = ShellProbe(listeners["strip"])
        except OSError as e:
            check(False, f"{renderer}: the pieces started again, with the fault: {e!r} (T431 feed)")
            return
        o = Probe(target, cenv)
        probes.append(o)
        o("toplevel 300 200 3355aa")
        o("title-for 2500 512")
        info = ask(ctl, {"cmd": "info"}, timeout=5)
        f = wait_for(lambda: (lambda v: v if v.get("eof") else None)(feed()), 3) or feed()
        text = open(os.path.join(rt, "wayland-feed-fault.log")).read()
        said = [l for l in text.splitlines() if "shell process `bar`: its feed of the focused window is closed" in l]
        check(info.get("ok") and f.get("eof") and len(said) == 1,
              f"{renderer}: a feed that cannot wait for its piece is closed, in one line of the log with its name: eof {f.get('eof')}, {said[:1]} (T431 feed)")
    finally:
        for pr in probes:
            pr.close()
        for sp in shells.values():
            sp.close()
        stop(comp, log)
        for ls in listeners.values():
            ls.close()

def system_keys(renderer, target, work):
    """T555: the system keys and Caps Lock, on the feed of a piece whose file
    says `keys = system` (feed.rs). Here:
    - its first lines are the version and the state with `capsLock`; a
      piece with the feed only has no `capsLock`;
    - each of the eleven system keys is one line, in order, `repeat` false,
      to that piece only, and never reaches the focused window; a held level
      repeats after the delay (600 ms) at the rate (25 a second), and stops
      at its release; a held mute or media key does not repeat;
    - Caps Lock reaches the window as any key, and its state, on then off,
      is a state line of the piece with the keys only;
    - a second piece that asks, later in the order, is refused the keys in
      one line of the log, and starts with its feed and without them;
    - with no piece that says `keys = system`, the system keys go to the
      focused window as any key;
    - the outside readings' cases: Shift+Play is the bar's; no serial of a
      kept key lets the window grab; a held key is in no keyboard enter; a
      bar started again under a held key is told no repeat; a repeat ends at
      its bound in one line; a bar that closes its feed, and one left
      stopped, give the keys back, each in one line; a key kept and never
      released, once the keys went back, is released where its press went
      (kept), and its next press and release are the window's (the second
      reading)."""
    rt = os.path.join(work, renderer + "-system-keys")
    os.mkdir(rt, 0o700)
    folder = os.path.join(rt, "shell.d")
    plain_folder = os.path.join(rt, "plain.d")
    os.mkdir(folder)
    os.mkdir(plain_folder)
    socks = {k: os.path.join(rt, f"{k}.sock") for k in ("bar", "strip", "late", "plain")}
    listeners = {}
    for k, path in socks.items():
        listeners[k] = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        listeners[k].bind(path)
        listeners[k].listen(4)
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    with open(os.path.join(folder, "bar.shell"), "w") as f:
        f.write(f"command = {probe} --connect {socks['bar']}\norder = 10\nfeed = yes\nkeys = system\n")
    with open(os.path.join(folder, "strip.shell"), "w") as f:
        f.write(f"command = {probe} --connect {socks['strip']}\norder = 20\nfeed = yes\n")
    with open(os.path.join(folder, "late.shell"), "w") as f:
        f.write(f"command = {probe} --connect {socks['late']}\norder = 30\nfeed = yes\nkeys = system\n")
    with open(os.path.join(plain_folder, "plain.shell"), "w") as f:
        f.write(f"command = {probe} --connect {socks['plain']}\norder = 10\nfeed = yes\n")
    # Evdev codes, and the names the feed gives them.
    KEYS = [(115, "volumeUp"), (114, "volumeDown"), (113, "mute"), (248, "micMute"), (225, "brightnessUp"),
            (224, "brightnessDown"), (230, "keyboardLightUp"), (229, "keyboardLightDown"), (164, "play"),
            (163, "next"), (165, "previous")]
    CAPS = 58

    def lines_of(sp):
        r = sp("feed")
        return json.loads(r)["lines"] if r.startswith("{") else []

    def key_lines(lines):
        return [json.loads(l) for l in lines if l.startswith('{"key"')]

    def window_keys(o):
        r = o("keys").split()
        return int(r[1]) if len(r) > 1 and r[1].isdigit() else -1

    def window_releases(o):
        r = o("keys").split()
        return int(r[5]) if len(r) > 5 and r[5].isdigit() else -1

    comp, ctl, cenv, log = start(renderer, target, rt, "wayland-keys",
                                 {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_REPEAT_LIMIT_MS": "1500"},
                                 ("--shell-folders", folder))
    probes, shells = [], {}
    try:
        for k in ("bar", "strip", "late"):
            try:
                shells[k] = ShellProbe(listeners[k])
            except OSError as e:
                check(False, f"{renderer}: the piece `{k}` started and connected: {e!r} (T555 keys)")
                return
        bar, strip, late = shells["bar"], shells["strip"], shells["late"]
        text = open(os.path.join(rt, "wayland-keys.log")).read()
        said = [l for l in text.splitlines() if "shell piece `late`: `keys = system` refused" in l]
        check(len(said) == 1 and not any("shell piece `bar`: `keys" in l for l in text.splitlines()),
              f"{renderer}: a second piece that asks is refused the keys, in one line of the log: {said[:1]} (T555 keys)")
        lfirst = wait_for(lambda: (lambda v: v if len(v) >= 2 else None)(lines_of(late)), 5) or lines_of(late)
        check(lfirst[:2] == ['{"feed":1}', '{"focus":null}'], f"{renderer}: and it starts with its feed, without Caps Lock: {lfirst[:2]} (T555 keys)")
        first = wait_for(lambda: (lambda v: v if len(v) >= 2 else None)(lines_of(bar)), 5) or lines_of(bar)
        check(first[:2] == ['{"feed":1}', '{"capsLock":false,"focus":null}'] or first[:2] == ['{"feed":1}', '{"focus":null,"capsLock":false}'],
              f"{renderer}: a piece with the keys has the version, then the state with Caps Lock: {first[:2]} (T555 keys)")
        sfirst = wait_for(lambda: (lambda v: v if len(v) >= 2 else None)(lines_of(strip)), 5) or lines_of(strip)
        check(sfirst[:2] == ['{"feed":1}', '{"focus":null}'], f"{renderer}: a piece with the feed only has no Caps Lock: {sfirst[:2]} (T555 keys)")

        o = Probe(target, cenv)
        probes.append(o)
        o("toplevel 300 200 3355aa")
        wait_for(lambda: any('"title":"probe"' in l for l in lines_of(bar)), 5)
        before = window_keys(o)
        for code, _ in KEYS:
            ask(ctl, {"cmd": "test_key", "code": code})
        got = wait_for(lambda: (lambda v: v if len(v) >= len(KEYS) else None)(key_lines(lines_of(bar))), 5) or key_lines(lines_of(bar))
        want = [{"key": n, "repeat": False} for _, n in KEYS]
        check(got == want, f"{renderer}: each system key is one line, in order, not repeated: {got} (T555 keys)")
        check(window_keys(o) == before, f"{renderer}: no system key reached the focused window: {before} then {window_keys(o)} (T555 keys)")
        check(key_lines(lines_of(strip)) == [] and key_lines(lines_of(late)) == [], f"{renderer}: a piece with the feed only, and the refused one, are told no key (T555 keys)")

        # Held: volume up repeats after the delay at the rate; mute does not.
        ask(ctl, {"cmd": "test_key", "code": 115, "state": "press"})
        time.sleep(1.0)
        ask(ctl, {"cmd": "test_key", "code": 115, "state": "release"})
        time.sleep(0.05)
        held = key_lines(lines_of(bar))[len(KEYS):]
        time.sleep(0.3)
        after = key_lines(lines_of(bar))[len(KEYS):]
        repeats = [k for k in held if k == {"key": "volumeUp", "repeat": True}]
        # 1.0 s held: the first repeat at 0.6 s, then one every 40 ms: about 10.
        check(held[:1] == [{"key": "volumeUp", "repeat": False}] and 6 <= len(repeats) <= 12 and len(held) == 1 + len(repeats),
              f"{renderer}: a held level repeats after the delay at the rate: the press and {len(repeats)} repeats in 1.0 s (T555 keys)")
        check(after == held, f"{renderer}: the repeat stops at the release: {len(held)} lines, then {len(after)} (T555 keys)")
        n = len(key_lines(lines_of(bar)))
        ask(ctl, {"cmd": "test_key", "code": 113, "state": "press"})
        time.sleep(0.9)
        ask(ctl, {"cmd": "test_key", "code": 113, "state": "release"})
        time.sleep(0.05)
        muted = key_lines(lines_of(bar))[n:]
        check(muted == [{"key": "mute", "repeat": False}], f"{renderer}: a held mute does not repeat: {muted} (T555 keys)")

        # Caps Lock: to the window, and its state to the piece with the keys.
        strip_before = len(lines_of(strip))
        before = window_keys(o)
        ask(ctl, {"cmd": "test_key", "code": CAPS})
        on = wait_for(lambda: (lambda v: v if v and json.loads(v[-1]).get("capsLock") is True else None)(lines_of(bar)), 5)
        check(bool(on), f"{renderer}: Caps Lock on is a state line: {(lines_of(bar) or [''])[-1]} (T555 keys)")
        ask(ctl, {"cmd": "test_key", "code": CAPS})
        off = wait_for(lambda: (lambda v: v if v and json.loads(v[-1]).get("capsLock") is False else None)(lines_of(bar)), 5)
        check(bool(off), f"{renderer}: and off again: {(lines_of(bar) or [''])[-1]} (T555 keys)")
        state = json.loads(lines_of(bar)[-1])
        check(state.get("focus", {}).get("title") == "probe", f"{renderer}: the state line keeps the focus: {state} (T555 keys)")
        check(window_keys(o) == before + 2, f"{renderer}: Caps Lock reaches the window as any key: {before} then {window_keys(o)} (T555 keys)")
        check(len(lines_of(strip)) == strip_before, f"{renderer}: a piece with the feed only is told nothing of Caps Lock (T555 keys)")

        # The outside readings (T555), each a check that fails without its fix.
        SHIFT = 42
        # 4. A modifier does not change who gets a system key: Shift+Play is
        # XF86AudioPause on the standard layouts, and still the bar's.
        n, before = len(key_lines(lines_of(bar))), window_keys(o)
        ask(ctl, {"cmd": "test_key", "code": SHIFT, "state": "press"})
        ask(ctl, {"cmd": "test_key", "code": 164})
        ask(ctl, {"cmd": "test_key", "code": SHIFT, "state": "release"})
        got = (wait_for(lambda: (lambda v: v if v else None)(key_lines(lines_of(bar))[n:]), 3) or [])
        check(got == [{"key": "play", "repeat": False}] and window_keys(o) == before + 1,
              f"{renderer}: Shift+Play is the bar's, by the key's first symbol: {got}, the window's keys {before} then {window_keys(o)} (Shift only) (T555 keys, reading 4)")

        # 1. A kept key gives the focused client no serial of input: a popup
        # grab with any serial from its own last key to the kept key's release
        # is refused.
        ask(ctl, {"cmd": "test_key", "code": 30})
        s0 = int(o("serial").split()[-1])
        ask(ctl, {"cmd": "test_key", "code": 115})
        taken = []
        for sv in range(s0 + 1, s0 + 5):
            r = o(f"popup 40 40 ff0000 grab {sv}")
            if r == "ok done 0":
                taken.append(sv)
            o("popup-destroy")
        check(taken == [], f"{renderer}: no serial of a kept key lets the client grab: serials {s0 + 1} to {s0 + 4}, taken {taken} (T555 keys, reading 1)")

        # 7. A system key held when the focus moves: no enter lists it, by a
        # new window or by a press on another.
        ask(ctl, {"cmd": "test_key", "code": 115, "state": "press"})
        o2 = Probe(target, cenv)
        probes.append(o2)
        o2("toplevel 120 90 aa5533")
        wait_for(lambda: any('"title":"probe"' in l for l in lines_of(bar)[-1:]), 3)
        held_new = o2("enter-keys")
        wins = sorted((w for w in ask(ctl, {"cmd": "windows"})["windows"] if w["mapped"]), key=lambda w: w["id"])
        wo, w2 = wins[0], wins[-1]
        inside = lambda w, x, y: w["x"] <= x < w["x"] + w["width"] and w["y"] <= y < w["y"] + w["height"]
        free = next((x, y) for y in range(wo["y"] + 2, wo["y"] + wo["height"], 4)
                    for x in range(wo["x"] + 2, wo["x"] + wo["width"], 4) if not inside(w2, x, y))
        ask(ctl, {"cmd": "test_click", "x": free[0], "y": free[1]})
        held_back = o("enter-keys")
        ask(ctl, {"cmd": "test_key", "code": 115, "state": "release"})
        held = lambda r: [c for c in r.split()[-1].split(",") if c] if r.startswith("held") else ["?"]
        check("115" not in held(held_new) and "115" not in held(held_back) and held_new.startswith("held") and held_back.startswith("held"),
              f"{renderer}: a held system key is in no enter: a new window's {held_new!r}, a window pressed {held_back!r} (T555 keys, reading 7)")
        o2.close()
        probes.remove(o2)

        # 3. A bar started again under a held key is told no repeat of a press
        # it never saw; the key stays kept until its release.
        before = window_keys(o)
        ask(ctl, {"cmd": "test_key", "code": 115, "state": "press"})
        bar("exit 1 restart under a held key")
        bar.close()
        shells["bar"] = bar = ShellProbe(listeners["bar"])
        time.sleep(1.0)
        again = key_lines(lines_of(bar))
        ask(ctl, {"cmd": "test_key", "code": 115, "state": "release"})
        time.sleep(0.1)
        check(again == [] and window_keys(o) == before,
              f"{renderer}: a bar started again under a held key gets no repeat, and the key stays kept: {again[:3]}, the window's keys {before} then {window_keys(o)} (T555 keys, reading 3)")

        # 6. A release that never comes: the repeat ends after the bound (1.5 s
        # here, 10 s in the product), in one line of the log.
        ended = lambda: [l for l in open(os.path.join(rt, "wayland-keys.log")).read().splitlines() if "its repeat ends (its release did not come)" in l]
        n, b0 = len(key_lines(lines_of(bar))), len(ended())
        ask(ctl, {"cmd": "test_key", "code": 115, "state": "press"})
        time.sleep(2.5)
        long = key_lines(lines_of(bar))[n:]
        ask(ctl, {"cmd": "test_key", "code": 115, "state": "release"})
        bounded = ended()[b0:]
        # The press, then a repeat every 40 ms from 0.6 s to 1.5 s: about 23.
        check(18 <= len(long) <= 27 and len(bounded) == 1,
              f"{renderer}: a held key's repeat ends at the bound, in one line: {len(long)} lines in 2.5 s, {bounded[:1]} (T555 keys, reading 6)")

        # 2. The keys go back to the focused window when the bar's feed closes
        # while it lives, and when it is left stopped, each in one line.
        # Second reading (a): a kept press whose release never comes (here:
        # pressed, never released), then the keys go back. The same key
        # pressed again is absorbed by the seat, which still holds it (no
        # press reaches the filter or the window), and its release goes where
        # the first press went: kept, as the window never had the press. The
        # next press of it is the window's, with its release.
        ask(ctl, {"cmd": "test_key", "code": 115, "state": "press"})
        time.sleep(0.1)
        bar("feed-close")
        time.sleep(0.2)
        before, rbefore = window_keys(o), window_releases(o)
        ask(ctl, {"cmd": "test_key", "code": 115})
        time.sleep(0.2)
        mid, rmid = window_keys(o), window_releases(o)
        ask(ctl, {"cmd": "test_key", "code": 115})
        text = open(os.path.join(rt, "wayland-keys.log")).read()
        closed = [l for l in text.splitlines() if "shell process `bar`: its feed is closed: the system keys go to the focused window again" in l]
        check(wait_for(lambda: window_keys(o) == before + 1, 3) and len(closed) == 1,
              f"{renderer}: a bar alive with its feed closed gives the keys back: the window's keys {before} then {window_keys(o)}, {closed[:1]} (T555 keys, reading 2)")
        check(mid == before and rmid == rbefore and wait_for(lambda: window_releases(o) == rbefore + 1, 3),
              f"{renderer}: a key kept and never released goes the same way to its release, then the next press and release are the window's: "
              f"keys {before}, {mid}, {window_keys(o)}; releases {rbefore}, {rmid}, {window_releases(o)} (T555 keys, second reading)")
        bar("exit 69 done")
        said = wait_for(lambda: any("shell process `bar` is left stopped: the system keys go to the focused window again" in l
                                    for l in open(os.path.join(rt, "wayland-keys.log")).read().splitlines()), 5)
        before = window_keys(o)
        ask(ctl, {"cmd": "test_key", "code": 114})
        check(said and wait_for(lambda: window_keys(o) == before + 1, 3),
              f"{renderer}: a bar left stopped gives the keys back, in one line: said {said}, the window's keys {before} then {window_keys(o)} (T555 keys, reading 2)")
    finally:
        for pr in probes:
            pr.close()
        for sp in shells.values():
            sp.close()
        stop(comp, log)

    # No piece says `keys = system`: the keys are any client's.
    comp, ctl, cenv, log = start(renderer, target, rt, "wayland-keys-plain", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"},
                                 ("--shell-folders", plain_folder))
    probes, shells = [], {}
    try:
        try:
            shells["plain"] = ShellProbe(listeners["plain"])
        except OSError as e:
            check(False, f"{renderer}: the piece `plain` started and connected: {e!r} (T555 keys)")
            return
        o = Probe(target, cenv)
        probes.append(o)
        o("toplevel 300 200 3355aa")
        wait_for(lambda: any('"title":"probe"' in l for l in lines_of(shells["plain"])), 5)
        before = window_keys(o)
        for code in (115, 113, 164):
            ask(ctl, {"cmd": "test_key", "code": code})
        check(wait_for(lambda: window_keys(o) == before + 3, 3), f"{renderer}: with no piece that asks, the system keys reach the window: {before} then {window_keys(o)} (T555 keys)")
        check(key_lines(lines_of(shells["plain"])) == [], f"{renderer}: and no piece is told them (T555 keys)")
    finally:
        for pr in probes:
            pr.close()
        for sp in shells.values():
            sp.close()
        stop(comp, log)
        for ls in listeners.values():
            ls.close()

def touchpad_replay(renderer, target, work):
    """T478 (D222, stage 1): a touchpad trace replayed into the compositor at
    its recorded timing, twice, gives the client the same events both times.

    The trace is the synthetic `replay-check` of desktop/touchpad (an invented
    pad, and the generator's stand-in for the input library's events), made
    and read back by rouge-touchpad-trace and sent by rouge-touchpad-replay
    through the test requests. The client is the probe, which writes what it
    receives in the probe log (desktop/touchpad/docs/probe-log.md, protocol
    level). The two logs are compared line by line: each event's own time
    counted from the first, arrival times left out. Then what the log holds:
    two fingers resting (a hold and its end), two finger scrolls each with
    its stop (up, then down, each with the hold it cancelled), the pointer
    moved right and down by the motion's amounts, two clicks (the tap's and
    the press's); and a pinch from its begin to its end, which spreads
    (T1025).

    Both logs start from the same state: before each replay the pointer is
    put at the window's middle, and the probe's `log` starts with a
    roundtrip, so the move there is read before the log begins (on run
    51072780593 the second log began with that move: the check had started
    the log before the probe had read it). `log-stop` ends with a roundtrip
    too, so each log holds every event sent before it.

    Not in the four parts: its tools are built in their own workspace, by the
    workflow's touchpad job, which runs this step by name (`--only
    touchpad_replay --touchpad-target DIR`)."""
    tools = TOUCHPAD_TARGET[0]
    rt = os.path.join(work, renderer + "-touchpad-replay")
    os.mkdir(rt, 0o700)
    name = f"{renderer}: touchpad replay"
    comp, ctl, cenv, log = start(renderer, target, rt, f"{renderer}-touchpad-replay", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"})
    pr = Probe(target, cenv)
    try:
        trace = os.path.join(rt, "replay-check.jsonl")
        with open(trace, "w") as f:
            made = subprocess.run([os.path.join(tools, "rouge-touchpad-trace"), "synth", "replay-check"], stdout=f, timeout=30)
        read = subprocess.run([os.path.join(tools, "rouge-touchpad-trace"), "check", trace], capture_output=True, text=True, timeout=30)
        summary = json.loads(read.stdout or "{}")
        check(made.returncode == 0 and summary.get("ok") and summary.get("invented") and summary.get("lib", 0) > 0,
              f"{name}: the synthetic trace is made and read back, its pad invented: {summary}")
        pr("toplevel 600 400 3355aa")
        check(pr("hold") == "ok" and pr("pinch") == "ok", f"{name}: the probe holds a pointer-gestures hold object and a pinch one")
        w = window(ctl)
        centre = (w["x"] + 300, w["y"] + 200)
        runs = []
        for i in range(2):
            # The same known state before each replay: the pointer at the
            # window's middle, and the client has read the move there (`log`
            # starts with a roundtrip, so nothing sent before it is logged).
            ask(ctl, {"cmd": "test_motion", "x": centre[0], "y": centre[1]})
            path = os.path.join(rt, f"probe-{i}.jsonl")
            check(pr(f"log {path}") == "ok", f"{name}: the probe's log {i + 1} started")
            seen = pr("pointer")
            check(seen.endswith(" at 300 200"), f"{name}: before replay {i + 1} the client has the pointer at the window's middle: {seen}")
            r = subprocess.run([os.path.join(tools, "rouge-touchpad-replay"), trace, "--socket", ctl],
                               capture_output=True, text=True, timeout=60)
            pr("log-stop")
            out = json.loads((r.stdout.strip().splitlines() or ["{}"])[-1])
            check(r.returncode == 0 and out.get("ok"), f"{name}: replay {i + 1} sent its events: {out} {r.stderr.strip()[:300]}")
            with open(path) as f:
                runs.append((out, [json.loads(l) for l in f if l.strip()]))
            print(f"    NOTE {name}: replay {i + 1} sent {out.get('sent')} requests, the latest {out.get('late_max_us')} us late (not judged)", flush=True)

        heads = [lines[0] if lines else {} for _, lines in runs]
        check(all(h.get("k") == "probe" and h.get("level") == "protocol" and h.get("v") == 1 for h in heads),
              f"{name}: each log names its writer and its level: {heads}")

        def events(lines):
            evs = [dict(e) for e in lines[1:]]
            t0 = evs[0]["t"] if evs else 0
            for e in evs:
                e.pop("arr", None)
                e["t"] -= t0
            return evs
        a, b = events(runs[0][1]), events(runs[1][1])
        diff = next(((i, x, y) for i, (x, y) in enumerate(zip(a, b)) if x != y), None)
        check(a == b and len(a) > 20,
              f"{name}: the two replays gave the client the same {len(a)} and {len(b)} events, times from the first: first difference {diff}")

        holds = [(e["phase"], e.get("fingers"), e.get("cancelled")) for e in a if e["k"] == "hold"]
        check(holds == [("begin", 2, None), ("end", None, False)] + [("begin", 2, None), ("end", None, True)] * 2,
              f"{name}: two fingers resting are a hold and its end; each scroll cancels the hold of its touch: {holds}")
        scrolls = [e for e in a if e["k"] == "scroll"]
        ends = [i for i, e in enumerate(scrolls) if e["phase"] == "end"]
        up = sum(e.get("dy", 0) for e in scrolls[:ends[0]]) if ends else 0
        down = sum(e.get("dy", 0) for e in scrolls[ends[0] + 1:ends[1]]) if len(ends) == 2 else 0
        check(len(ends) == 2 and all(scrolls[i].get("stop") == ["y"] for i in ends) and all(e["source"] == "finger" for e in scrolls)
              and up < 0 < down and not any("dx" in e for e in scrolls),
              f"{name}: two finger scrolls, up ({up:.2f} points) then down ({down:.2f}), each ending in its stop on the vertical axis: "
              f"{len(scrolls)} scroll lines, ends at {ends}")
        moves = [e for e in a if e["k"] == "move"]
        last = (moves[-1]["x"], moves[-1]["y"]) if moves else None
        check(last is not None and abs(last[0] - 500) < 1 and abs(last[1] - 250) < 1,
              f"{name}: the motion moved the pointer from the window's middle (300, 200) by its amounts, 200 and 50: at {last}")
        buttons = [(e["button"], e["state"]) for e in a if e["k"] == "button"]
        check(buttons == [(0x110, "press"), (0x110, "release")] * 2, f"{name}: the tap's click and the press's: {buttons}")
        pinch = [e for e in a if e["k"] == "pinch"]
        scales = [e["scale"] for e in pinch if e["phase"] == "change"]
        check([e["phase"] for e in pinch] == ["begin"] + ["change"] * len(scales) + ["end"] and len(scales) > 5
              and scales == sorted(scales) and abs(scales[-1] - 50 / 30) < 0.01 and pinch[0]["fingers"] == 2 and pinch[-1]["cancelled"] is False,
              f"{name}: the pinch, its fingers from 30 mm apart to 50, ends {scales[-1:]} times its begin after {len(scales)} changes")
        check(runs[0][0].get("skipped") == {}, f"{name}: the replay left nothing out: {runs[0][0]}")
    finally:
        pr.close()
        stop(comp, log)


def materials(renderer, target, work):
    """T530: rouge_material_v1 and the blur behind a surface (material.rs,
    blur.rs). Over a background of one colour, the blur of what is behind
    is that colour, so each picture is known in advance: the client's tint
    over the colour with its saturation raised (blur.rs, SATURATION), where
    the blur is drawn; the tint over the colour itself where it is not.
    Light, dark and off at scale 1, 2 and 1.5, with the window's corner band
    (the test painter's corners, as the product's); the set pending until a commit;
    a rectangle's own corners; a popup; the bounds as protocol errors; a
    client gone; the idle line; the bound on a client with many materials;
    and (pixman) one blur's time at scale 2, recorded and not judged. Each
    check names its point."""
    BG = (0x40, 0x70, 0xa0)
    LIGHT, DARK = "ccffffff", "c21e1e1e"
    probe_bin = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    tp = os.path.abspath(os.path.join(target, "examples", "test-painter"))
    size0 = SIZE

    def at_scale(scale):
        global SIZE
        rt = os.path.join(work, f"{renderer}-material-s{scale}")
        os.mkdir(rt, 0o700)
        sock = os.path.join(rt, "probe.sock")
        listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        listener.bind(sock)
        listener.listen(2)
        SIZE = (round(size0[0] * scale), round(size0[1] * scale))
        try:
            comp, ctl, cenv, log = start(renderer, target, rt, f"{renderer}-material-s{scale}", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"},
                                         ("--no-shell-folders", "--scale", str(scale), "--shell", f"{probe_bin} --connect {sock}",
                                          "--shell", f"{tp} --set s --design-shadow"))
        finally:
            SIZE = size0
        return rt, listener, comp, ctl, cenv, log

    def run_at(scale):
        name = f"{renderer} s{scale}"
        rt, listener, comp, ctl, cenv, log = at_scale(scale)
        logname = os.path.join(rt, f"{renderer}-material-s{scale}.log")
        probes = []

        def new(cmd):
            pr = Probe(target, cenv)
            probes.append(pr)
            before = {w["id"] for w in ask(ctl, {"cmd": "windows"})["windows"]}
            pr(cmd)
            wid = wait_for(lambda: next((w["id"] for w in ask(ctl, {"cmd": "windows"})["windows"] if w["id"] not in before and w["mapped"]), None), 5)
            return pr, wid

        def byid(i):
            return next((w for w in ask(ctl, {"cmd": "windows"})["windows"] if w["id"] == i), None)

        def px(x, y):
            """The output's pixel at (x, y) in points."""
            rows = png_rgba(ask(ctl, {"cmd": "picture"}, timeout=30)["png"])[2]
            return pixel(rows, round(x * scale), round(y * scale))

        def becomes(x, y, want, timeout=3):
            got = [None]

            def ok():
                got[0] = px(x, y)
                return close(got[0], want, 4)
            wait_for(ok, timeout, 0.1)
            return close(got[0], want, 4), got[0]

        def stats():
            return ask(ctl, {"cmd": "material"})["stats"]

        def logged(word):
            return any(f"protocol error {word}" in l for l in open(logname, errors="replace"))

        try:
            bg = ShellProbe(listener)
            bg("layer wall background 0 0 %02x%02x%02x anchor=tblr" % BG)
            ask(ctl, {"cmd": "test_motion", "x": 1, "y": 1})
            for look, tint in (("light", LIGHT), ("dark", DARK)):
                on, off = over(tint, saturate(BG)), over(tint, BG)
                p, wid = new(f"toplevel 240 160 {tint}")
                for c in ("shape radius 18", "shape commit"):
                    p(c)
                w = byid(wid)
                cx, cy = w["x"] + 120, w["y"] + 80
                st = p("material state")
                check(st == "drawn 1", f"{name}: the manager tells the blur is drawn: {st} (state)")
                p("material win rects 0 0 240 160 0")
                time.sleep(0.3)
                got = px(cx, cy)
                check(close(got, off, 4), f"{name}: {look}: set and not committed, nothing yet: {got}, the bare tint {off} (pending)")
                p("material win commit")
                ok, got = becomes(cx, cy, on)
                check(ok, f"{name}: {look}: committed, the tint over the saturated blur: {got}, want {on} (picture)")
                if look == "dark":
                    # The window's corner band: where the window's own edge
                    # and the material's cut are both anti-aliased, the
                    # saturated blur (bluer than the background here) must
                    # not show past the tint. A rim of it is a cut that is
                    # not where the window's corner is drawn.
                    rows = png_rgba(ask(ctl, {"cmd": "picture"}, timeout=30)["png"])[2]
                    x0, y0, n = round(w["x"] * scale), round(w["y"] * scale), round(12 * scale)
                    blue = max(rows[y][x * 4 + 2] for y in range(y0, y0 + n) for x in range(x0, x0 + n))
                    check(blue <= BG[2] + 6, f"{name}: dark: the corner band's bluest pixel {blue}, the background's {BG[2]} (corners)")
                if look == "light" and scale != 1.5:
                    # The idle line: at rest, no frame and no blur.
                    time.sleep(0.3)
                    f0, b0 = frames(ctl), stats()["blurs"]
                    time.sleep(1.0)
                    f1, b1 = frames(ctl), stats()["blurs"]
                    check((f1 - f0, b1 - b0) == (0, 0), f"{name}: one second at rest: {f1 - f0} frames, {b1 - b0} blurs (idle)")
                    if scale == 1:
                        # Pending in the other direction: none until the commit.
                        p("material win none")
                        time.sleep(0.3)
                        got = px(cx, cy)
                        ok = close(got, on, 4)
                        p("material win commit")
                        ok2, got2 = becomes(cx, cy, off)
                        check(ok and ok2, f"{name}: an empty set holds until its commit: {got}, then {got2} (pending)")
                        # A rectangle's own corners, and outside it.
                        p("material win rects 30 30 180 100 24")
                        p("material win commit")
                        ok, got = becomes(cx, cy, on)
                        corner = px(w["x"] + 32, w["y"] + 32)
                        outside = px(w["x"] + 12, w["y"] + 80)
                        check(ok and close(corner, off, 4) and close(outside, off, 4),
                              f"{name}: a rectangle with its radius: inside {got}, in its corner {corner}, outside it {outside} (corners)")
                    # Off: the clients told, the bare tint; on again.
                    ask(ctl, {"cmd": "set_material", "on": False})
                    st = p("material state")
                    ok, got = becomes(cx, cy, off)
                    check(st == "drawn 0" and ok, f"{name}: off: the client told {st}, the bare tint {got} (off)")
                    ask(ctl, {"cmd": "set_material", "on": True})
                    st = p("material state")
                    ok, got = becomes(cx, cy, on)
                    check(st == "drawn 1" and ok, f"{name}: on again: {st}, {got} (off)")
                    if renderer == "pixman" and scale == 2:
                        ask(ctl, {"cmd": "bench", "frames": 6, "reblur": True}, timeout=120)
                        s = stats()
                        print(f"    NOTE {name}: one blur of a 240x160 pt material: {s['last_blur_ms']:.1f} ms (recorded, not judged)", flush=True)
                # The client gone: its picture goes with it.
                p.close()
                probes.remove(p)
                kept = wait_for(lambda: stats()["kept"] == 0, 3)
                check(kept, f"{name}: {look}: the client gone, no picture kept: {stats()['kept']} (gone)")
            # Two parts side by side meet with no seam (the coverage rule:
            # straight edges on whole pixels), at 1 and 1.5.
            on = over(LIGHT, saturate(BG))
            if scale in (1, 1.5):
                p, wid = new(f"toplevel 240 160 {LIGHT}")
                for c in ("shape radius 18", "shape commit", "material win rects 0 0 121 160 0 121 0 119 160 0", "material win commit"):
                    p(c)
                w = byid(wid)
                becomes(w["x"] + 60, w["y"] + 80, on)
                rows = png_rgba(ask(ctl, {"cmd": "picture"}, timeout=30)["png"])[2]
                y = round((w["y"] + 80) * scale)
                row = [pixel(rows, X, y) for X in range(round((w["x"] + 117) * scale), round((w["x"] + 125) * scale))]
                check(all(close(c, on, 4) for c in row), f"{name}: two parts side by side, no seam: {row} (seam)")
                p.close()
                probes.remove(p)
            if scale != 1:
                return
            # One material over another, settled: the front one blurs the
            # back one's tint over its blur (a frame after the back one's
            # picture changes, README).
            pb, wb = new(f"toplevel 360 260 {LIGHT}")
            pb("material win rects 0 0 360 260 0")
            pb("material win commit")
            back = byid(wb)
            becomes(back["x"] + 180, back["y"] + 130, over(LIGHT, saturate(BG)))
            pf, wf = new(f"toplevel 120 80 {DARK}")
            for c in ("shape drag 0 0 120 40", "shape commit"):
                pf(c)
            front = byid(wf)
            ask(ctl, {"cmd": "test_drag", "x": front["x"] + 60, "y": front["y"] + 15, "to_x": back["x"] + 180, "to_y": back["y"] + 115})
            wait_for(lambda: byid(wf)["x"] == back["x"] + 120, 5)
            pf("material win rects 0 0 120 80 0")
            pf("material win commit")
            front = byid(wf)
            want = over(DARK, saturate(over(LIGHT, saturate(BG))))
            ok, got = becomes(front["x"] + 60, front["y"] + 40, want)
            check(ok, f"{name}: a material over another, settled: {got}, want {want} (stacked)")
            for pr in (pf, pb):
                pr.close()
                probes.remove(pr)
            # A window dragged in front of a material, across its edge and
            # inside it, changes nothing behind the material, whose place has
            # nothing in front taken away: a hundred frames of the drag, no
            # blur after the first.
            pb, wb = new(f"toplevel 360 260 {LIGHT}")
            pb("material win rects 0 0 360 260 0")
            pb("material win commit")
            back = byid(wb)
            becomes(back["x"] + 180, back["y"] + 130, over(LIGHT, saturate(BG)))
            pf, wf = new("toplevel 120 80 777777")
            for c in ("shape drag 0 0 120 40", "shape commit", "opaque"):
                pf(c)
            front = byid(wf)
            # Its middle on the material's left edge, then dragged right into it.
            ask(ctl, {"cmd": "test_drag", "x": front["x"] + 60, "y": front["y"] + 15, "to_x": back["x"], "to_y": back["y"] + 100})
            wait_for(lambda: byid(wf)["x"] == back["x"] - 60, 5)
            start = byid(wf)
            # Pressed on its bar where it is now, past the double press's time
            # (decorations.rs, DOUBLE_PRESS, 500 ms) after the drag's own
            # press, so that it is a move and not a zoom.
            time.sleep(0.6)
            x, y = start["x"] + 60, start["y"] + 15
            ask(ctl, {"cmd": "test_button", "x": x, "y": y, "state": "press"})
            s0, drawn_frames = None, 0
            for k in range(100):
                f = frames(ctl)
                x += 2
                ask(ctl, {"cmd": "test_motion", "x": x, "y": y})
                if wait_for(lambda: frames(ctl) > f, 2):
                    drawn_frames += 1
                if k == 0:
                    s0 = stats()
            s1 = stats()
            ask(ctl, {"cmd": "test_button", "x": x, "y": y, "state": "release"})
            end = byid(wf)
            moved = end["x"] - start["x"]
            check(s1["blurs"] - s0["blurs"] == 0 and drawn_frames >= 95 and moved >= 190,
                  f"{name}: a window dragged in front of a material, across its edge and inside it: {s1['blurs'] - s0['blurs']} blurs "
                  f"in {drawn_frames} frames after the first, moved {moved} (from x {start['x']} to {end['x']}, the material's "
                  f"window at x {back['x']} wide 360) (in front)")
            for pr in (pf, pb):
                pr.close()
                probes.remove(pr)
            # Geometry at i32's ends, under the checked profile: an opaque region
            # of i32::MAX on a window at a positive place in front of a material,
            # a material part of that size, a window geometry near i32::MAX
            # with a material. The compositor lives on and still blurs.
            pb, wb = new(f"toplevel 360 260 {LIGHT}")
            pb("material win rects 0 0 360 260 0")
            pb("material win commit")
            pf, wf = new("toplevel 120 80 777777")
            said = [pf("opaque-max"), pf("material win rects 0 0 2147483647 2147483647 0"), pf("material win commit")]
            pg, wg = new(f"toplevel 100 80 {LIGHT}")
            said += [pg("geometry 0 0 100 2147483647"), pg("material win rects 0 0 2147483647 2147483647 0"), pg("material win commit")]
            s0 = stats()
            bench = ask(ctl, {"cmd": "bench", "frames": 3, "reblur": True}, timeout=60)
            s1 = stats()
            alive = comp.poll() is None and ask(ctl, {"cmd": "windows"}).get("ok")
            check(alive and bench.get("ok") and s1["blurs"] > s0["blurs"] and s1["failed"] == s0["failed"],
                  f"{name}: geometry at i32's ends: {said}; bench {'ok' if bench.get('ok') else bench.get('error')}, "
                  f"{s1['blurs'] - s0['blurs']} blurs, {s1['failed'] - s0['failed']} failed, alive {alive} (ends)")
            for pr in (pg, pf, pb):
                pr.close()
                probes.remove(pr)
            # A material wholly covered by an opaque window in front takes no
            # part and is not counted as turned away by a cap.
            pb, wb = new(f"toplevel 200 150 {LIGHT}")
            pb("material win rects 0 0 200 150 0")
            pb("material win commit")
            back = byid(wb)
            pf, wf = new("toplevel 400 300 777777")
            for c in ("shape drag 0 0 400 40", "shape commit", "opaque"):
                pf(c)
            front = byid(wf)
            ask(ctl, {"cmd": "test_drag", "x": front["x"] + 200, "y": front["y"] + 20, "to_x": back["x"] + 150, "to_y": back["y"] - 30})
            wait_for(lambda: byid(wf)["x"] == back["x"] - 50, 5)
            s0 = stats()
            ask(ctl, {"cmd": "bench", "frames": 3, "reblur": True}, timeout=60)
            s1 = stats()
            at = byid(wf)
            check(s1["materials"] == 1 and s1["admitted"] == 0 and s1["without"] == s0["without"],
                  f"{name}: a material wholly covered: {s1['materials']} in the scene, {s1['admitted']} admitted, "
                  f"{s1['without'] - s0['without']} counted drawn without (the front at {at['x']},{at['y']}, the material's window at "
                  f"{back['x']},{back['y']}) (covered)")
            for pr in (pf, pb):
                pr.close()
                probes.remove(pr)
            # A client that commits 65 small separate damages: the material is
            # drawn again in those alone (past 64 it was drawn over the box of
            # them all, and the window's own picture was lost between them).
            pr, wid = new(f"toplevel 240 160 {LIGHT}")
            pr("material win rects 0 0 240 160 0")
            pr("material win commit")
            w = byid(wid)
            becomes(w["x"] + 120, w["y"] + 80, over(LIGHT, saturate(BG)))
            time.sleep(0.3)

            def window():
                rows = png_rgba(ask(ctl, {"cmd": "picture"}, timeout=30)["png"])[2]
                return [pixel(rows, x, y) for y in range(w["y"] + 2, w["y"] + 158) for x in range(w["x"] + 2, w["x"] + 238)]
            was, s0, f0 = window(), stats(), frames(ctl)
            said = pr("damages 65 4 16")
            drew = wait_for(lambda: frames(ctl) > f0, 3)
            time.sleep(0.2)
            now, s1 = window(), stats()
            off = sum(1 for a, b in zip(was, now) if not close(a, b, 1))
            check(said.startswith("ok") and drew and off == 0 and s1["blurs"] == s0["blurs"],
                  f"{name}: 65 small separate damages over a material: {off} pixels of the window changed (want 0), {s1['blurs'] - s0['blurs']} blurs made (want 0), "
                  f"a frame drawn {bool(drew)} (pieces)")
            pr.close()
            probes.remove(pr)
            # The lists a surface sends are bounded (damage.rs): 64 rectangles
            # of damage are kept as they are, more become their box; also those
            # of commits with no buffer, which add up. Judged by the pixels
            # drawn again.
            pr, wid = new(f"toplevel 420 420 {LIGHT}")
            pr("frame 500")
            time.sleep(0.3)

            def again(cmd):
                p0 = ask(ctl, {"cmd": "frames"})["frames"]
                said = pr(cmd)
                wait_for(lambda: frames(ctl) > p0["drawn"], 3)
                time.sleep(0.2)
                f = ask(ctl, {"cmd": "frames"})["frames"]
                return said, f["damaged_px"] - p0["damaged_px"], f["drawn"] - p0["drawn"]
            was = png_rgba(ask(ctl, {"cmd": "picture"}, timeout=30)["png"])[2]
            few, many, kept = again("damages 60 2 4"), again("damages 1000 2 4"), again("damages-kept 5 60 2 4")
            same = was == png_rgba(ask(ctl, {"cmd": "picture"}, timeout=30)["png"])[2]
            # 105 across: 60 in one row; 1,000 in 10 rows; 300 in 3. (60, not
            # 64: the client's own frame has left one that waits.)
            check(few[0].startswith("ok") and few[1] == 60 * 4 and many[1] >= 418 * 38 and kept[1] >= 418 * 10 and same,
                  f"{name}: damage of one surface: 60 pieces draw {few[1]} pixels again (want 240), 1000 of them {many[1]} (want their box, 15884), "
                  f"300 over five commits with no buffer {kept[1]} (want their box, 4180), the picture the same {same} (bounded)")
            # And its opaque region: 64 rectangles are kept, one more and there
            # is none (it only says what need not be drawn behind).
            said = [pr("regions opaque 64 2 4 1")]
            kept = byid(wid)["opaque"]
            said.append(pr("regions opaque 65 2 4 1"))
            check(all(s.startswith("ok") for s in said) and kept is not None and len(kept) == 64 and byid(wid)["opaque"] is None,
                  f"{name}: an opaque region of 64 rectangles is kept ({None if kept is None else len(kept)}), one of 65 is none "
                  f"({None if byid(wid)['opaque'] is None else len(byid(wid)['opaque'])}) (bounded, opaque)")
            pr.close()
            probes.remove(pr)
            # The same, with a material between the two that reads it for its
            # own blur: it takes part, so that what is seen of the one between
            # is the same with the opaque one there as without.
            pb, wb = new("toplevel 200 150 10ffffff")
            pm, wm = new("toplevel 420 300 10ffffff")
            for pr, (w, h) in ((pb, (200, 150)), (pm, (420, 300))):
                pr(f"material win rects 0 0 {w} {h} 0")
                pr("material win commit")
            wait_for(lambda: stats()["materials"] == 2, 5)
            back, mid = byid(wb), byid(wm)
            x0, y0, x1, y1 = back["x"], back["y"], back["x"] + 200, back["y"] + 150
            over_it = mid["x"] < x0 and mid["y"] < y0 and mid["x"] + 420 > x1 and mid["y"] + 300 > y1

            def between():
                ask(ctl, {"cmd": "bench", "frames": 3, "reblur": True}, timeout=60)
                time.sleep(0.2)
                return png_rgba(ask(ctl, {"cmd": "picture"}, timeout=30)["png"])[2], stats()["admitted"]
            without, _ = between()
            bg(f"layer lid top {x1 - x0} {y1 - y0} 777777 anchor=tl margin={y0},0,0,{x0}")
            under, taking = between()
            lid = pixel(under, x0 + 100, y0 + 75)
            # The window between the two, inside its own edge.
            seen = [(x, y) for y in range(mid["y"] + 2, mid["y"] + 298) for x in range(mid["x"] + 2, mid["x"] + 418) if not (x0 <= x < x1 and y0 <= y < y1)]
            worst = max((max(abs(a - b) for a, b in zip(pixel(under, x, y), pixel(without, x, y))), (x, y)) for x, y in seen) if over_it else (255, None)
            check(over_it and close(lid, (0x77, 0x77, 0x77), 2) and taking == 2 and worst[0] <= 1,
                  f"{name}: a covered material that one between reads: {taking} admitted (want 2), the one between differs by {worst[0]} at {worst[1]} "
                  f"from without the opaque one ({lid} there) (read under)")
            bg("layer-destroy lid")
            for pr in (pm, pb):
                pr.close()
                probes.remove(pr)
            # What the caps do not bound, measured once (an accepted limit):
            # the pixels read. 32 thin full-width materials, every one blurred
            # in each frame as if what is behind changed (the bench's reblur):
            # each job reads its box grown by the blur's reach.
            thin = []
            for k in range(32):
                pr, _ = new(f"toplevel {SIZE[0] - 40} 8 {LIGHT}")
                pr(f"material win rects 0 0 {SIZE[0] - 40} 8 0")
                pr("material win commit")
                thin.append(pr)
            wait_for(lambda: stats()["materials"] == 32, 10)
            s0 = stats()
            bench = ask(ctl, {"cmd": "bench", "frames": 6, "reblur": True}, timeout=300)
            s1 = stats()
            ms = sorted(bench.get("ms", [])) if bench.get("ok") else []
            print(f"    NOTE {name}: 32 thin full-width materials ({SIZE[0] - 40}x8 pt), each blurred every frame: "
                  f"{s1['admitted']} admitted, {(s1['blurs'] - s0['blurs']) / 6:.1f} blurs a frame, the prepass {s1['last_prepass_ms']:.1f} ms, "
                  f"a whole frame {ms[len(ms) // 2] if ms else 0:.1f} ms (median of 6); each job reads its box and "
                  f"{round(30 * 3)} pt around it, cut to the output (reads), recorded", flush=True)
            for pr in thin:
                pr.close()
                probes.remove(pr)
            # A part near the window's corner, not on it, is
            # cut by the window's outline; none of the blur past the corner.
            p, wid = new(f"toplevel 240 160 {DARK}")
            for c in ("shape radius 18", "shape commit", "material win rects 1 0 120 120 0", "material win commit"):
                p(c)
            w = byid(wid)
            becomes(w["x"] + 60, w["y"] + 60, over(DARK, saturate(BG)))
            rows = png_rgba(ask(ctl, {"cmd": "picture"}, timeout=30)["png"])[2]
            blue = max(rows[y][x * 4 + 2] for y in range(w["y"], w["y"] + 4) for x in range(w["x"], w["x"] + 4))
            check(blue <= BG[2] + 6, f"{name}: a part one point from the window's corner is cut by its outline: the corner's bluest {blue}, the background's {BG[2]} (outline)")
            p.close()
            probes.remove(p)
            # Sixteen copies of one rectangle cost about one.
            # Like with like (one of radius 32 against sixteen copies of it),
            # each the least blur of the bench's frames: load only adds.
            p, wid = new(f"toplevel 240 160 {LIGHT}")
            times = []
            # The first, of radius 0, is printed only (what the check once compared).
            for rects in ("0 0 240 160 0", "0 0 240 160 32", " ".join(["0 0 240 160 32"] * 16)):
                p(f"material win rects {rects}")
                p("material win commit")
                wait_for(lambda: stats()["kept"] >= 1, 3)
                ask(ctl, {"cmd": "bench", "frames": 6, "reblur": True}, timeout=120)
                times.append(stats()["least_blur_ms"])
            seen = (f"{name}: one rectangle's blur (radius 32) {times[1]:.2f} ms, sixteen copies of it {times[2]:.2f} ms, "
                    f"the least of six frames; one of radius 0 {times[0]:.2f} ms (overlap)")
            times = times[1:]
            if renderer == "pixman":
                check(times[1] <= 2.5 * times[0] + 1.0, seen)
            else:
                print(f"    NOTE {seen}, recorded", flush=True)
            p.close()
            probes.remove(p)
            # Many managers bound by one client cost each the
            # same. Binding any global many times grows faster than its count
            # (T582, the whole compositor's), so what is judged is what this
            # global adds over binding wl_compositor as many times in the same
            # round: four times as many, at most about four times as much
            # more. Each the least of three rounds, a client each: load on the
            # machine only ever adds time.
            ms = lambda a: float(a.split()[1]) if a.startswith("ok") else None
            figs = {}
            for what in ("material", "compositor"):
                for n in (5000, 20000):
                    t = []
                    for _ in range(3):
                        pm, _ = new("toplevel 100 80 777777")
                        t.append(ms(pm(f"binds {what} {n} every", timeout=60)))
                        pm.close()
                        probes.remove(pm)
                    figs[what, n] = t
            ok = all(None not in t for t in figs.values())
            least = {k: min(t) for k, t in figs.items()} if ok else {}
            add_few = max(0.0, least[("material", 5000)] - least[("compositor", 5000)]) if ok else None
            add_many = least[("material", 20000)] - least[("compositor", 20000)] if ok else None
            t0 = time.monotonic()
            ask(ctl, {"cmd": "windows"})
            gone = time.monotonic() - t0
            check(ok and add_many <= 8 * add_few + 50 and gone < 1.0,
                  f"{name}: binds, least of three (ms): material 5000 {figs[('material', 5000)]}, 20000 {figs[('material', 20000)]}; "
                  f"wl_compositor 5000 {figs[('compositor', 5000)]}, 20000 {figs[('compositor', 20000)]}; what the material adds: "
                  f"{add_few} at 5000, {add_many} at 20000 (at most 8 x + 50); the client gone, the compositor answered in {gone:.2f} s (managers)")
            if renderer == "pixman":
                # A client moving its own rectangle by a
                # point a frame is not a move: never frozen, blurred live.
                p, wid = new(f"toplevel 240 160 {LIGHT}")
                p("material win rects 0 0 200 160 0")
                p("material win commit")
                wait_for(lambda: stats()["kept"] >= 1, 3)
                ask(ctl, {"cmd": "set_material", "on": True, "freeze": "on"})
                s0 = stats()
                for k in range(1, 6):
                    f = frames(ctl)
                    p(f"material win rects {k} 0 200 160 0")
                    p("material win commit")
                    wait_for(lambda: frames(ctl) > f, 2)
                time.sleep(0.2)
                s1 = stats()
                ask(ctl, {"cmd": "set_material", "on": True, "freeze": "auto"})
                check(s1["frozen"] == s0["frozen"] and s1["blurs"] > s0["blurs"],
                      f"{name}: a client moving its own rectangle: {s1['frozen'] - s0['frozen']} frozen pictures drawn, {s1['blurs'] - s0['blurs']} blurs (client move)")
                p.close()
                probes.remove(p)
            if renderer == "pixman":
                # Two moves back to back within one frame (a grab let go
                # and taken again): the second is judged by its own choice,
                # not the first's. The first is made live, then the rule set
                # to freeze; the second must freeze, blurring nothing.
                p, wid = new(f"toplevel 240 160 {LIGHT}")
                for c in ("shape radius 18", "shape drag 0 0 240 40", "shape commit", "material win rects 0 0 240 160 0", "material win commit"):
                    p(c)
                w = byid(wid)
                x, y = w["x"] + 120, w["y"] + 20
                wait_for(lambda: stats()["kept"] >= 1, 3)

                def moves(n, dx):
                    nonlocal x
                    for _ in range(n):
                        f = frames(ctl)
                        x += dx
                        ask(ctl, {"cmd": "test_motion", "x": x, "y": y})
                        wait_for(lambda: frames(ctl) > f, 2)
                ask(ctl, {"cmd": "set_material", "on": True, "freeze": "off"})
                ask(ctl, {"cmd": "test_button", "x": x, "y": y, "state": "press"})
                moves(3, -10)
                # Held past the double press's time (decorations.rs,
                # DOUBLE_PRESS, 500 ms), so that the second press is a move
                # and not a zoom.
                time.sleep(0.6)
                f = frames(ctl)
                ask(ctl, {"cmd": "set_material", "on": True, "freeze": "on"})
                wait_for(lambda: frames(ctl) > f, 1)
                s0 = stats()
                ask(ctl, {"cmd": "test_button", "x": x, "y": y, "state": "release-press"})
                moves(4, 10)
                s1 = stats()
                moved = byid(wid)["x"] - w["x"]
                # The client changes its
                # parts, its box the same size, while frozen: the old picture's
                # mask is not the new one, so it is blurred again, not reused.
                s2 = stats()
                f = frames(ctl)
                p("material win rects 0 0 120 160 0 120 0 120 160 32")
                p("material win commit")
                wait_for(lambda: frames(ctl) > f, 2)
                reshaped = wait_for(lambda: stats()["blurs"] > s2["blurs"], 2)
                # Frozen again by the next moves; then held
                # still, the frozen drag asks for no frame.
                moves(2, 10)
                time.sleep(0.2)
                fa = frames(ctl)
                time.sleep(1.0)
                still = frames(ctl) - fa
                s3 = stats()
                ask(ctl, {"cmd": "test_button", "x": x, "y": y, "state": "release"})
                # Let go: the picture made again in the frame the release asks for.
                remade = wait_for(lambda: stats()["blurs"] > s3["blurs"], 2)
                ask(ctl, {"cmd": "set_material", "on": True, "freeze": "auto"})
                check(s1["frozen"] - s0["frozen"] >= 1 and s1["blurs"] - s0["blurs"] == 0 and moved == 10,
                      f"{name}: a move let go and taken again within a frame, the rule now freezing: frozen from its first frame "
                      f"({s1['frozen'] - s0['frozen']} frozen pictures drawn, {s1['blurs'] - s0['blurs']} blurs, moved {moved}) (move)")
                check(bool(reshaped), f"{name}: frozen, the parts changed within the same box: blurred again: {bool(reshaped)} (mask)")
                check(still == 0 and remade,
                      f"{name}: a frozen drag held still: {still} frames in a second; let go, made again: {bool(remade)} (held)")
                p.close()
                probes.remove(p)
            # A popup's material, over an opaque window of the background's colour.
            p, wid = new("toplevel 360 260 %02x%02x%02x" % BG)
            for c in ("shape radius 18", "shape commit"):
                p(c)
            w = byid(wid)
            # Centred on (10, 10) of the window, moved by (170, 120): its
            # centre 130 points or more from the window's edges.
            r = p(f"popup-at 170 120 120 80 {LIGHT}")
            p("material popup rects 0 0 120 80 0")
            p("material popup commit")
            # The pointer's picture is drawn over everything: an earlier case's
            # drag (stacked) left it at this very point on OpenGL ES (the move
            # cases, pixman only, take it elsewhere). Shown here on both
            # painters, then taken away before the popup is judged.
            want = over(LIGHT, saturate(BG))
            becomes(w["x"] + 150, w["y"] + 100, want)
            ask(ctl, {"cmd": "test_motion", "x": w["x"] + 178, "y": w["y"] + 125})
            time.sleep(0.2)
            under = px(w["x"] + 180, w["y"] + 130)
            print(f"    NOTE {name}: popup: with the pointer at +178,+125 the point +180,+130 is {under}, want {want} away from it", flush=True)
            ask(ctl, {"cmd": "test_motion", "x": 1, "y": 1})
            ok, got = becomes(w["x"] + 180, w["y"] + 130, want)
            if not ok:
                rows = png_rgba(ask(ctl, {"cmd": "picture"}, timeout=30)["png"])[2]
                grid = [[pixel(rows, round((w["x"] + gx) * scale), round((w["y"] + gy) * scale)) for gx in range(140, 330, 20)]
                        for gy in range(90, 230, 15)]
                print(f"    NOTE {name}: popup: window at {w['x']},{w['y']}, the popup at +170,+120 120x80; "
                      f"pixels from +140,+90 every 20 across, 15 down: {grid}; stats {stats()}", flush=True)
            check(ok, f"{name}: a popup's material: {got} ({r}) (popup)")
            p.close()
            probes.remove(p)
            # One window alone whose blur fails every frame: three failing
            # frames in a row turn the blur off, the clients told (state 0)
            # and the log saying it once. It comes back by itself: one
            # blur tried again after a wait (10 s, shortened here to 0.3 s by
            # the check's `retry_ms`), doubling at each failure; the check's
            # switch is turned off, the try is drawn, and the clients are told
            # after a whole frame with none failing, once.
            p, wid = new(f"toplevel 240 160 {LIGHT}")
            p("material win rects 0 0 240 160 0")
            p("material win commit")
            wait_for(lambda: stats()["kept"] >= 1, 3)
            in_log = lambda what: sum(what in l for l in open(logname, errors="replace"))
            told, tried, again, told_on = (lambda: in_log("frames in a row had a blur failing"),
                                           lambda: in_log("a blur tried again failed"), lambda: in_log("a blur tried again was drawn"),
                                           lambda: in_log("the clients are told the blur is drawn again"))
            s0, t0, r0, a0, o0 = stats(), told(), tried(), again(), told_on()
            ask(ctl, {"cmd": "set_material", "on": True, "fail": True, "retry_ms": 300})
            ask(ctl, {"cmd": "bench", "frames": 3, "reblur": True}, timeout=120)
            off = wait_for(lambda: not ask(ctl, {"cmd": "material"})["drawn"], 3)
            # The frame the turning off asks for: nothing admitted in it.
            wait_for(lambda: stats()["admitted"] == 0, 2)
            s1, t1 = stats(), told()
            # Still failing at the first try (0.3 s).
            failed_try = wait_for(lambda: tried() > r0, 3)
            # Blurs made to fail no more: that alone does not end it; the next try does.
            ask(ctl, {"cmd": "set_material", "on": True, "fail": False})
            back = wait_for(lambda: ask(ctl, {"cmd": "material"})["drawn"] and stats()["kept"] >= 1, 5)
            check(bool(off) and t1 - t0 == 1 and s1["failed"] - s0["failed"] == 3 and s1["admitted"] == 0
                  and bool(failed_try) and bool(back) and again() - a0 == 1 and told_on() - o0 == 1,
                  f"{name}: one window whose blur fails every frame: off {bool(off)} after {s1['failed'] - s0['failed']} failures, "
                  f"said {t1 - t0} times, {s1['admitted']} admitted while off; a try that failed {bool(failed_try)}; "
                  f"back by itself {bool(back)}, the try said {again() - a0} times, the clients told {told_on() - o0} times (failing)")
            p.close()
            probes.remove(p)
            # A client's buffer that imported cleanly is made unreadable (its
            # pool's file cut under it) while a material sits over it. What
            # happens to the main frame, to that client and to the blur is
            # printed; judged: the compositor lives on, and the blur is still
            # drawn (a failing frame counts once toward its health, and three
            # in a row would be needed to turn it off).
            pa, wa = new("toplevel 360 260 01336699")
            pf, wf = new(f"toplevel 120 80 {LIGHT}")
            for c in ("shape drag 0 0 120 40", "shape commit"):
                pf(c)
            back, front = byid(wa), byid(wf)
            ask(ctl, {"cmd": "test_drag", "x": front["x"] + 60, "y": front["y"] + 15, "to_x": back["x"] + 180, "to_y": back["y"] + 115})
            wait_for(lambda: byid(wf)["x"] == back["x"] + 120, 5)
            pf("material win rects 0 0 120 80 0")
            pf("material win commit")
            wait_for(lambda: stats()["kept"] >= 1, 3)
            count = lambda what: sum(what in l for l in open(logname, errors="replace"))
            s0, nd0 = stats(), count("frame not drawn")
            cut = pa("pool-cut")
            # A frame of the output (the pointer moved over the back window),
            # then frames where the material is blurred again.
            ask(ctl, {"cmd": "test_motion", "x": back["x"] + 20, "y": back["y"] + 200})
            time.sleep(0.3)
            bench = ask(ctl, {"cmd": "bench", "frames": 5, "reblur": True}, timeout=60)
            time.sleep(0.5)
            pic = ask(ctl, {"cmd": "picture"}, timeout=30)
            s1, drawn = stats(), ask(ctl, {"cmd": "material"})["drawn"]
            try:
                a_said = pa("binds compositor 1 end", timeout=10)
            except Exception as e:  # the probe itself gone
                a_said = f"no answer ({type(e).__name__})"
            print(f"    NOTE {name}: a buffer made unreadable under a material: pool-cut {cut!r}; frames not drawn "
                  f"{count('frame not drawn') - nd0}; bench {'ok' if bench.get('ok') else bench.get('error')}; a picture "
                  f"{'ok' if pic.get('ok') else pic.get('error')}; its client then answers {a_said!r}; the blur: "
                  f"{s1['blurs'] - s0['blurs']} made, {s1['failed'] - s0['failed']} failed, drawn {drawn} (unreadable)", flush=True)
            check(comp.poll() is None and drawn and s1["failed"] - s0["failed"] <= 2,
                  f"{name}: a buffer made unreadable under a material: the compositor lives on {comp.poll() is None}, the blur "
                  f"drawn {drawn}, {s1['failed'] - s0['failed']} blurs failed (at most 2) (unreadable)")
            for pr in (pf, pa):
                try:
                    pr.close()
                except Exception:
                    pass
                probes.remove(pr)
            # The bounds where they enter, as protocol errors.
            for cmds, word in ((["material win ints 1 2 3"], "too_many"),
                               (["material win rects " + " ".join(["0 0 10 10 0"] * 17)], "too_many"),
                               (["material win rects 0 0 10 10 33"], "bad_radius"),
                               (["material win rects 0 0 10 10 -1"], "bad_radius"),
                               (["material win rects 0 0 10 10 0", "material win second"], "already_has"),
                               (["material win gone"], "gone")):
                pe, _ = new("toplevel 100 80 777777")
                answers = [pe(c) for c in cmds]
                check(answers[-1].startswith("dead") and wait_for(lambda: logged(word), 2),
                      f"{name}: {' then '.join(c[:40] for c in cmds)}: a protocol error `{word}`: {answers[-1][:60]} (bounds)")
            pe, _ = new("toplevel 100 80 777777")
            a = [pe(c) for c in ("material win rects 0 0 10 10 0", "material win destroy", "material win rects 0 0 20 20 0", "material win commit")]
            check(a == ["ok"] * 4, f"{name}: destroyed, then a new object for the same surface: {a} (bounds)")
            for pr in probes:
                pr.close()
            probes.clear()
            # Many materials, each about the output's size: admitted while
            # their pictures hold at most PICTURES_OUTPUTS (2) outputs' worth,
            # so at most 2 blurs a frame; held with the passes' own at most 4;
            # the others drawn without; at rest they ask for no frame.
            n = 8
            for k in range(n):
                pr, _ = new(f"toplevel {SIZE[0] - 40} {SIZE[1] - 40} {LIGHT}")
                pr(f"material win rects 0 0 {SIZE[0] - 40} {SIZE[1] - 40} 0")
                pr("material win commit")
            wait_for(lambda: stats()["materials"] == n, 5)
            s0, f0 = stats(), frames(ctl)
            ask(ctl, {"cmd": "bench", "frames": 10, "reblur": True}, timeout=300)
            s1, f1 = stats(), frames(ctl)
            out_bytes = SIZE[0] * SIZE[1] * 4
            blurs, drawn = s1["blurs"] - s0["blurs"], 10 + (f1 - f0)
            check(s1["materials"] == n and blurs <= 2 * drawn and s1["admitted"] == 2 and s1["without"] > s0["without"]
                  and s1["bytes"] <= 4 * out_bytes,
                  f"{name}: {n} materials of about an output each: {blurs} blurs in {drawn} frames (at most 2 a frame), "
                  f"{s1['admitted']} admitted (2), {s1['without'] - s0['without']} drawn without, "
                  f"{s1['bytes'] / out_bytes:.2f} outputs held, pictures and the passes' together (at most 4) (bound)")
            quiet = wait_for(lambda: (lambda a: (time.sleep(1.0), frames(ctl) == a)[1])(frames(ctl)), 6, 0)
            check(quiet, f"{name}: those {n} materials at rest: a second with no frame (bound)")
        finally:
            for pr in probes:
                pr.close()
            stop(comp, log)
            listener.close()

    for scale in (1, 2, 1.5):
        run_at(scale)


# Where pictures to look at are kept (`--pictures`); None: nowhere.
PICTURES = [None]


def fill_wallpaper(renderer, target, work):
    """T816 with T810: the fills take the color of the wallpaper that the compositor draws. With
    nothing asked, the tint is the gradient's own mean, and an opaque fill is the tone that the
    design's code gives for it (kit/apps/prototypes/materials/wallpaper-tint.ts, `tint` at 0.3),
    light and dark. With `--pictures`, the display at scale 1 and 2, light and dark, to look at: a
    window that is all chrome, filled by the compositor, and the same with no tint. With no
    wallpaper there is no tint."""
    MEAN = "#5f5064"
    LOOKS = {"light": ("e5e5e5", "cc", (0xe8, 0xe3, 0xea)), "dark": ("181818", "c2", (0x1a, 0x17, 0x1b))}
    tp = os.path.abspath(os.path.join(target, "examples", "test-painter"))
    global SIZE
    size0 = SIZE
    for scale, wall in ((1, True), (2, True), (1, False)):
        name = f"{renderer} s{scale}{'' if wall else ' no wallpaper'}"
        rt = os.path.join(work, f"{renderer}-fw-{scale}{'' if wall else 'n'}")
        os.mkdir(rt, 0o700)
        SIZE = (size0[0] * scale, size0[1] * scale)
        try:
            comp, ctl, cenv, log = start(renderer, target, rt, f"{renderer}-fw-{scale}{'' if wall else 'n'}", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"},
                                         ("--no-shell-folders", "--scale", str(scale), "--shell", f"{tp} --set s --design-shadow"), plain=not wall)
        finally:
            SIZE = size0
        pr = None
        try:
            ask(ctl, {"cmd": "test_motion", "x": 1, "y": 1})
            told = ask(ctl, {"cmd": "material"})["tint"]
            check(told == (MEAN if wall else None), f"{name}: the fills are tinted by the wallpaper's own color: {told} (tint)")
            for look, (rgb, alpha, tone) in LOOKS.items():
                pr = Probe(target, cenv)
                pr("material version 2")
                pr("toplevel 560 380 03000000")
                answers = [pr(c) for c in ("shape radius 18", "shape commit", "material win rects 0 0 560 380 0", f"material win fill {rgb}ff", "material win commit")]
                bad = [a for a in answers if a != "ok"]
                w = wait_for(lambda: next((w for w in ask(ctl, {"cmd": "windows"})["windows"] if w["mapped"]), None), 5)
                at = [round((w["x"] + 280) * scale), round((w["y"] + 190) * scale), 1, 1]
                want = tone if wall else tuple(int(rgb[k:k + 2], 16) for k in (0, 2, 4))
                got = [None]

                def there():
                    got[0] = pixel(png_rgba(ask(ctl, {"cmd": "picture", "rect": at}, timeout=30)["png"])[2], 0, 0)
                    return close(got[0], want, 1)
                ok = wait_for(there, 3, 0.1)
                check(ok and not bad, f"{name}: {look}: an opaque fill: {got[0]}, want {want}; answers that are not ok: {bad} (tone)")
                if PICTURES[0] and wall:
                    pr(f"material win fill {rgb}{alpha}")
                    pr("material win commit")
                    for color, tag in ((MEAN, ""), (None, "-untinted")):
                        ask(ctl, {"cmd": "set_tint", "color": color})
                        time.sleep(0.4)
                        with open(os.path.join(PICTURES[0], f"fill-{look}-{scale}-{renderer}{tag}.png"), "wb") as out:
                            out.write(ask(ctl, {"cmd": "picture"}, timeout=30)["png"])
                    ask(ctl, {"cmd": "set_tint", "color": MEAN})
                pr.close()
                pr = None
                wait_for(lambda: not ask(ctl, {"cmd": "windows"})["windows"], 5)
        finally:
            if pr:
                pr.close()
            stop(comp, log)


def popup_exit(renderer, target, work):
    """T769: a popup that asked for an exit (rouge_popup_exit_v1) is seen a moment more after it is
    destroyed, as a picture the compositor keeps (leaving.rs), and is gone in every other way.
    With the fade held at a moment (`hold_leaving`): at its start the screen is what it was with
    the popup open, its material and fill included, at scale 1 and 1.5; half way it is half of the
    popup over what is behind it, at the size the curve gives, about its middle; with reduced
    motion, in place. Running: about a quarter of a second of frames, then none, and the screen as
    before the popup. A submenu and its menu; a press and a key during the fade, for what is
    behind; the window moved, and closed. At once: never asked, and taken back. The bounds, and an
    exit the protocol has not. The picture's making and a frame's cost are recorded, not judged."""
    import math
    probe_bin = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    tp = os.path.abspath(os.path.join(target, "examples", "test-painter"))
    size0 = SIZE

    def look(ms):
        """The strength and the size `ms` after it went (leaving.rs, Exit::Standard)."""
        x = 2 * math.pi / 0.2 * ms / 1000
        left = (1 + x) * math.exp(-x)
        return left, 0.96 + 0.04 * left

    def run_at(scale, part, env=None, painter=False):
        """A compositor of its own for `part`, which gets it as an object."""
        global SIZE
        name = f"{renderer} s{scale}{' reduced' if env else ''}"
        rt = os.path.join(work, f"{renderer}-exit-{part.__name__}-s{scale}")
        os.mkdir(rt, 0o700)
        sock = os.path.join(rt, "probe.sock")
        listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        listener.bind(sock)
        listener.listen(2)
        shells = ("--shell", f"{probe_bin} --connect {sock}") + (("--shell", f"{tp} --set s --design-shadow") if painter else ())
        SIZE = (round(size0[0] * scale), round(size0[1] * scale))
        try:
            comp, ctl, cenv, log = start(renderer, target, rt, f"{renderer}-exit-s{scale}", {"ROUGE_COMPOSITOR_TEST_INPUT": "1", **(env or {})},
                                         ("--no-shell-folders", "--scale", str(scale), *shells))
        finally:
            SIZE = size0
        probes = []

        class On:
            pass
        on = On()
        on.name, on.ctl, on.scale, on.log = name, ctl, scale, os.path.join(rt, f"{renderer}-exit-s{scale}.log")

        def windows():
            return [w for w in ask(ctl, {"cmd": "windows"})["windows"] if w["mapped"]]

        def new(cmd):
            pr = Probe(target, cenv)
            probes.append(pr)
            before = {w["id"] for w in windows()}
            pr("material version 2")
            pr(cmd)
            return pr, wait_for(lambda: next((w for w in windows() if w["id"] not in before), None), 5)

        def settled():
            """The screen once two pictures in a row are the same."""
            last = [None]

            def same():
                now = png_rgba(ask(ctl, {"cmd": "picture"}, timeout=30)["png"])[2]
                ok, last[0] = now == last[0], now
                return ok
            wait_for(same, 5, 0.1)
            return last[0]

        on.windows, on.new, on.settled = windows, new, settled
        on.told = lambda: ask(ctl, {"cmd": "leaving"})["leaving"]
        on.hold = lambda ms: ask(ctl, {"cmd": "hold_leaving", "ms": ms})
        on.gone = lambda: bool(wait_for(lambda: not on.told()["leaving"], 3))
        bg = None
        try:
            bg = ShellProbe(listener)
            bg("layer wall background 0 0 4070a0 anchor=tblr")
            ask(ctl, {"cmd": "test_motion", "x": 1, "y": 1})
            part(on)
        finally:
            for pr in probes:
                pr.close()
            if bg:
                bg.close()
            stop(comp, log)
            listener.close()

    def apart(a, b, but=()):
        """How far two screens are, the pixels `but` left out: the largest difference of a
        channel, and where."""
        worst = (0, None)
        for y, (p, q) in enumerate(zip(a, b)):
            if p != q:
                d, i = max(((abs(u - v), i) for i, (u, v) in enumerate(zip(p, q)) if u != v and (i // 4, y) not in but), default=(0, 0))
                if d > worst[0]:
                    worst = (d, (i // 4, y))
        return worst

    def pictures(on):
        """The start of the fade against the open popup; its end against the screen before it."""
        p, w = on.new("toplevel 420 300 4a6a8a")
        for c in ("shape radius 18", "shape commit"):
            p(c)
        for what, rgb, material in (("opaque", "22aa22", ()), ("a material and its fill", "03000000", ("rects 0 0 201 121 14", "fill ffffffcc", "commit"))):
            before = on.settled()
            p(f"popup-at 160 110 201 121 {rgb}")
            for c in material:
                p(f"material popup {c}")
            p("popup-exit standard")
            shown = on.settled()
            seen = apart(before, shown)[0]
            on.hold(0)
            p("popup-destroy")
            held, st = on.settled(), on.told()
            edge = set()
            if renderer == "pixman" and on.scale != 1 and not material:
                # The CPU painter writes an opaque buffer that it scales with a dark line round it:
                # the outermost pixels blended with nothing, and written over what is behind. The
                # picture has the same share of the popup there, drawn over the window: so these
                # pixels are judged for that, each between the popup's color and the window's.
                x0, y0, x1, y1 = (round(v * on.scale) for v in (w["x"] + 70, w["y"] + 60, w["x"] + 271, w["y"] + 181))
                edge = {(x, y) for y in range(y0 - 1, y1 + 2) for x in range(x0 - 1, x1 + 2) if not (x0 + 1 < x < x1 - 2 and y0 + 1 < y < y1 - 2)}
                wrong = [(at, pixel(held, *at)) for at in sorted(edge)
                         if not all(min(u, v) - 2 <= c <= max(u, v) + 2 for c, u, v in zip(pixel(held, *at), (0x22, 0xaa, 0x22), (0x4a, 0x6a, 0x8a)))]
                check(not wrong, f"{on.name}: {what}: the {len(edge)} pixels along its outline are the popup's color and the window's mixed: {wrong[:3] or 'each'} (start)")
            far = apart(shown, held, edge)
            check(seen > 40 and len(st["leaving"]) == 1 and far[0] <= 2,
                  f"{on.name}: {what}: the popup gone, its fade held at its start: the screen as with it open, {far[0]} apart at most "
                  f"(at {far[1]}; the popup itself {seen}), {st['leaving']} (start)")
            on.hold(None)
            ended, after = on.gone(), on.settled()
            far = apart(before, after)
            check(ended and far[0] == 0, f"{on.name}: {what}: the fade ended: {ended}, the screen as before the popup: {far} (end)")

    def halfway(on, sized=True):
        """Partway: the popup's share, and its place."""
        p, w = on.new("toplevel 420 300 dfe6ee")
        window = (0xdf, 0xe6, 0xee)
        for ms in (53, 100):
            p("popup-at 160 110 200 120 22aa22")
            p("popup-exit standard")
            on.settled()
            on.hold(ms)
            p("popup-destroy")
            rows, st = on.settled(), on.told()["leaving"]
            u = ms / 180
            strength, size = look(ms) if sized else (1 - u * u * (3 - 2 * u), 1.0)
            want = tuple(round(a * strength + b * (1 - strength)) for a, b in zip((0x22, 0xaa, 0x22), window))
            # Its middle is the window's point (170, 120) (the probe's `popup-at`).
            mx, my = w["x"] + 170, w["y"] + 120
            x0, y0 = round(mx - 100 * size), round(my - 60 * size)
            x1, y1 = round(mx + 100 * size), round(my + 60 * size)
            got = pixel(rows, mx, my)
            check(len(st) == 1 and abs(st[0]["strength"] - strength) < 0.002 and abs(st[0]["size"] - size) < 0.001 and close(got, want, 3),
                  f"{on.name}: {ms} ms after it went: {got} in its middle, want {want}; {st}, want {strength:.3f} and {size:.4f} (part)")
            edges = {"left": ((x0 + 1, my), (x0 - 2, my)), "right": ((x1 - 2, my), (x1 + 1, my)),
                     "top": ((mx, y0 + 1), (mx, y0 - 2)), "bottom": ((mx, y1 - 2), (mx, y1 + 1))}
            wrong = {k: (pixel(rows, *i), pixel(rows, *o)) for k, (i, o) in edges.items()
                     if not close(pixel(rows, *i), want, 3) or not close(pixel(rows, *o), window, 3)}
            check(not wrong, f"{on.name}: {ms} ms after it went, from ({x0}, {y0}) to ({x1}, {y1}) and no further: {wrong or 'each edge'} (place)")
            on.hold(None)
            on.gone()

    def in_place(on):
        halfway(on, sized=False)

    def ways(on):
        """What happens during a fade, and what does not have one."""
        ctl, name = on.ctl, on.name
        p, w = on.new("toplevel 420 300 dfe6ee")

        # At its own pace: frames for about a quarter of a second, then none.
        before = on.settled()
        p("popup-at 160 110 200 120 22aa22")
        p("popup-exit standard")
        on.settled()
        f0, t0 = frames(ctl), time.monotonic()
        p("popup-destroy")
        n0 = len(on.told()["leaving"])
        ended = on.gone()
        took = time.monotonic() - t0
        time.sleep(0.2)
        f1 = frames(ctl)
        time.sleep(0.8)
        f2 = frames(ctl)
        check(n0 == 1 and ended and 5 <= f1 - f0 <= 24 and f2 == f1,
              f"{name}: a fade on its own: {f1 - f0} frames, ended in {took * 1000:.0f} ms, then {f2 - f1} frames in 0.8 s (idle)")
        far = apart(before, on.settled())
        check(far[0] == 0, f"{name}: after it the screen is as before: {far} (idle)")

        # Never asked, and taken back: at once.
        for what, asks in (("never asked", ()), ("asked and taken back", ("popup-exit standard", "popup-exit none"))):
            on.hold(0)
            p("popup-at 160 110 200 120 22aa22")
            for c in asks:
                p(c)
            on.settled()
            p("popup-destroy")
            far, st = apart(before, on.settled()), on.told()
            check(far[0] == 0 and not st["leaving"], f"{name}: {what}: gone at once: {far}, {st['leaving']} (at once)")
            on.hold(None)

        # A submenu, then its menu, each held where it was; then both in one batch. Both have the
        # grab: a press during the fade is the window's, and so is the keyboard.
        def nested():
            ask(ctl, {"cmd": "test_click", "x": w["x"] + 380, "y": w["y"] + 270})
            r = p("popup-at 160 110 200 120 22aa22 grab last"), p("submenu 80 60 aa2222 grab last")
            p("popup-exit standard")
            p("popup-exit standard submenu")
            return r, on.settled()
        r, shown = nested()
        on.hold(0)
        p("submenu-destroy")
        far1, n1 = apart(shown, on.settled()), len(on.told()["leaving"])
        p("popup-destroy")
        far2, n2 = apart(shown, on.settled()), len(on.told()["leaving"])
        check(r == ("ok done 0", "ok done 0") and (n1, n2) == (1, 2) and far1[0] <= 2 and far2[0] <= 2,
              f"{name}: a submenu gone, then its menu, both held at their start: the screen as with both open: {far1}, {far2}, {n1} then {n2} leaving, {r} (submenu)")
        kf, g = p("kfocus"), ask(ctl, {"cmd": "info"}).get("grabs")
        p("keys-on")
        b0 = p("pointer").split()
        ask(ctl, {"cmd": "test_click", "x": w["x"] + 170, "y": w["y"] + 120})
        b1 = p("pointer").split()
        ask(ctl, {"cmd": "test_key", "code": 30})
        k = p("keys-on")
        check(kf == "kfocus main" and g == {"pointer": False, "keyboard": False} and int(b1[3]) - int(b0[3]) == 2 and b1[5:7] == ["170", "120"]
              and k == "keys-on main" and len(on.told()["leaving"]) == 2,
              f"{name}: a press and a key where the menu is still seen: the window's ({' '.join(b0)} -> {' '.join(b1)}, {k}; {kf}, grabs {g}) (input)")
        on.hold(None)
        on.gone()
        r, shown = nested()
        on.hold(0)
        p("popup-destroy")
        far, n = apart(shown, on.settled()), len(on.told()["leaving"])
        check(n == 2 and far[0] <= 2, f"{name}: a submenu and its menu gone in one batch: {n} leaving, the screen as with both open: {far} (submenu)")

        # A press on another client's surface (the wall) dismisses the menu: it is seen leaving while
        # its client still has it, and its client destroying it after makes no second picture.
        on.hold(None)
        on.gone()
        ask(ctl, {"cmd": "test_click", "x": w["x"] + 380, "y": w["y"] + 270})
        r = p("popup-at 160 110 200 120 22aa22 grab last")
        p("popup-exit standard")
        # The pointer is where the press will be, and its own picture there is not judged.
        ask(ctl, {"cmd": "test_motion", "x": 2, "y": 2})
        arrow = {(x, y) for x in range(40) for y in range(40)}
        shown = on.settled()
        on.hold(0)
        s0 = on.told()["stats"]["made"]
        ask(ctl, {"cmd": "test_click", "x": 2, "y": 2})
        far1, n1 = apart(shown, on.settled(), arrow), on.told()["stats"]["made"] - s0
        done = p("popup-done")
        p("popup-destroy")
        far2, n2 = apart(shown, on.settled(), arrow), on.told()["stats"]["made"] - s0
        check(r == "ok done 0" and (n1, n2) == (1, 1) and far1[0] <= 2 and far2[0] <= 2,
              f"{name}: a menu dismissed by a press outside: the screen as with it open, {far1} before its client destroys it "
              f"and {far2} after; {n1} then {n2} pictures made ({r}, {done}) (dismissed)")

        # Hidden, its surface kept, and asked for again on it without ever being shown.
        on.hold(None)
        on.gone()
        p("popup-at 160 110 200 120 22aa22")
        p("popup-exit standard")
        on.settled()
        s0 = on.told()["stats"]["made"]
        p("popup-hide")
        r = p("popup-blink 5")
        made = on.told()["stats"]["made"] - s0
        check(r == "ok" and made == 1, f"{name}: a menu hidden, then five on its surface that are never shown: {made} picture made, want 1 ({r}) (reused)")

        # The window moved meanwhile: they go with it. Then its client gone: so are they.
        on.hold(None)
        on.gone()
        p("popup-at 160 110 200 120 22aa22")
        p("popup-exit standard")
        on.settled()
        on.hold(0)
        p("popup-destroy")
        ask(ctl, {"cmd": "test_button", "x": w["x"] + 380, "y": w["y"] + 270, "state": "press"})
        p("serial")  # read, so that the move is asked for with this press
        p("move")
        ask(ctl, {"cmd": "test_motion", "x": w["x"] + 340, "y": w["y"] + 230})
        ask(ctl, {"cmd": "test_button", "x": w["x"] + 340, "y": w["y"] + 230, "state": "release"})
        v, rows = next(v for v in on.windows() if v["id"] == w["id"]), on.settled()
        by = (v["x"] - w["x"], v["y"] - w["y"])
        spot, left = pixel(rows, v["x"] + 200, v["y"] + 150), pixel(rows, w["x"] + 269, w["y"] + 179)
        check(by == (-40, -40) and close(spot, (0x22, 0xaa, 0x22), 2) and close(left, (0xdf, 0xe6, 0xee), 2),
              f"{name}: the window moved by {by}: the menu seen with it, {spot}, and not where it was, {left} (moved)")
        p.close()
        ended = on.gone()
        check(ended and not on.windows(), f"{name}: the client gone with its menu still seen: {on.told()['leaving']} leaving (closed)")

        # Its client killed with a menu open; and a menu whose buffer can no longer be read, which
        # the CPU painter finds as it makes the picture: that client is ended, and no one else.
        for what in ("killed", "pool cut"):
            p, w = on.new("toplevel 420 300 dfe6ee")
            p("popup-at 160 110 200 120 22aa22")
            p("popup-exit standard")
            on.settled()
            s0 = on.told()["stats"]["made"]
            if what == "killed":
                p.p.kill()
                ok = wait_for(lambda: not on.windows(), 5) and on.gone()
                check(ok, f"{name}: the client killed with its menu open: nothing leaves, {on.told()['leaving']} (closed)")
                continue
            p("pool-cut")
            p("popup-destroy")
            made = on.told()["stats"]["made"] - s0
            check(made == (renderer == "gles") and ask(ctl, {"cmd": "info"}).get("ok"),
                  f"{name}: a menu gone whose buffer cannot be read any more: {made} picture made, the compositor goes on (unreadable)")
            p.close()
            on.gone()

        # The bounds, the fades held so that none ends meanwhile.
        p, w = on.new("toplevel 420 300 dfe6ee")
        for cmd, want in (("popup-flood 20 60 40 cc3333", (16, 4, 16 * 2400)), ("popup-flood 3 700 500 cc3333", (1, 2, 350000))):
            on.hold(0)
            s0 = on.told()["stats"]
            p(cmd)
            st = on.told()
            got = (st["stats"]["made"] - s0["made"], st["stats"]["at_once"] - s0["at_once"], st["pixels"])
            check(got == want, f"{name}: {cmd}: {got[0]} pictures of {got[2]} pixels together, {got[1]} popups at once "
                               f"({st['stats']['why']}); want {want} (bounds)")
            if want[0] == 1:
                cost = lambda: sorted(ask(ctl, {"cmd": "bench", "frames": 30}, timeout=60)["ms"])[15]  # noqa: E731
                with_ = cost()
            on.hold(None)
            on.gone()
        print(f"    NOTE {name}: a picture of 700x500 made in {st['stats']['last_ms']:.1f} ms; a whole frame with it {with_:.2f} ms, "
              f"without {cost():.2f} ms (recorded, not judged)", flush=True)

        # An exit the protocol has not.
        p("popup-at 160 110 200 120 22aa22")
        r = p("popup-exit 7")
        told = any("protocol error bad_exit" in line for line in open(on.log, errors="replace"))
        check(r.startswith("dead") and told and ask(ctl, {"cmd": "info"}).get("ok"),
              f"{name}: an exit numbered 7: {r}, logged: {told}; the compositor goes on (protocol)")

    run_at(1, pictures, painter=True)
    run_at(1.5, pictures, painter=True)
    run_at(1, halfway)
    run_at(1, in_place, env={"ROUGE_REDUCED_MOTION": "1"})
    run_at(1, ways)


def fills(renderer, target, work):
    """T816: the material's fill (rouge_material_v1 version 2, set_fill; src/fill.rs): the client
    leaves its material unpainted and the compositor paints the color it told, tinted by the
    wallpaper's color. Over a background of one color, so that each picture is known: the fill
    over the blur, light and dark, with no tint and with two, the tones the design's own code
    gives (kit/apps/prototypes/materials/wallpaper-tint.ts). The fill is the same picture as a
    client painting that color itself, the corners included. Never a hole: with the blur off,
    failing, and past its caps, fullscreen and maximized, on a client that has stopped, on a
    popup and on a layer surface. A new tint reaches a stopped client's window: no client is
    asked for anything. Pending until the commit; a fill taken back; a fill on a surface that is
    gone; the idle line; many fills. A client that binds version 1 is the step `materials`."""
    BG = (0x40, 0x70, 0xa0)
    # A fill (RRGGBBAA), and its tones by no tint and by two wallpapers' colors.
    TINTS = (None, "#ba6047", "#af67b7")
    LOOKS = {"light": ("cc", ("ffffff", "fff7ee", "fff6ff")), "dark": ("c2", ("1e1e1e", "2d1812", "281729"))}
    OPAQUE = ("e5e5e5", "fcddd4", "f4dcf6")
    CLEAR = "03000000"
    probe_bin = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    tp = os.path.abspath(os.path.join(target, "examples", "test-painter"))
    size0 = SIZE

    def saturate(c):
        l = 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
        return tuple(min(255.0, max(0.0, l + (v - l) * 2.4)) for v in c)

    def over(rgb, alpha, c):
        a = int(alpha, 16)
        return tuple(round((int(rgb[k:k + 2], 16) * a + c[k // 2] * (255 - a)) / 255) for k in (0, 2, 4))

    def run_at(scale):
        global SIZE
        name = f"{renderer} s{scale}"
        rt = os.path.join(work, f"{renderer}-fills-s{scale}")
        os.mkdir(rt, 0o700)
        sock = os.path.join(rt, "probe.sock")
        listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        listener.bind(sock)
        listener.listen(2)
        SIZE = (round(size0[0] * scale), round(size0[1] * scale))
        try:
            comp, ctl, cenv, log = start(renderer, target, rt, f"{renderer}-fills-s{scale}", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"},
                                         ("--no-shell-folders", "--scale", str(scale), "--shell", f"{probe_bin} --connect {sock}",
                                          "--shell", f"{tp} --set s --design-shadow"))
        finally:
            SIZE = size0
        probes = []

        def windows():
            return ask(ctl, {"cmd": "windows"})["windows"]

        def new(cmd, *then):
            """A window, then each command: with its answers' first that is not ok, if any."""
            pr = Probe(target, cenv)
            probes.append(pr)
            before = {w["id"] for w in windows()}
            pr("material version 2")
            pr(cmd)
            wid = wait_for(lambda: next((w["id"] for w in windows() if w["id"] not in before and w["mapped"]), None), 5)
            bad = [a for a in (pr(c) for c in then) if a != "ok"]
            check(not bad, f"{name}: {cmd}: every command answered ok: {bad} (asked)")
            return pr, wid

        def gone(pr):
            pr.close()
            probes.remove(pr)

        def byid(i):
            return next(w for w in windows() if w["id"] == i)

        def rows():
            return png_rgba(ask(ctl, {"cmd": "picture"}, timeout=30)["png"])[2]

        def px(x, y):
            at = [round(x * scale), round(y * scale), 1, 1]
            return pixel(png_rgba(ask(ctl, {"cmd": "picture", "rect": at}, timeout=30)["png"])[2], 0, 0)

        def becomes(x, y, want, timeout=3, tol=3):
            got = [None]

            def ok():
                got[0] = px(x, y)
                return close(got[0], want, tol)
            wait_for(ok, timeout, 0.1)
            return close(got[0], want, tol), got[0]

        def tint(color):
            ask(ctl, {"cmd": "set_tint", "color": color})

        def told():
            return ask(ctl, {"cmd": "material"})

        shaped = ("shape radius 18", "shape commit")
        try:
            bg = ShellProbe(listener)
            bg("layer wall background 0 0 %02x%02x%02x anchor=tblr" % BG)
            ask(ctl, {"cmd": "test_motion", "x": 1, "y": 1})
            sat = saturate(BG)
            for look, (alpha, tones) in LOOKS.items():
                p, wid = new(f"toplevel 240 160 {CLEAR}", *shaped, "material win rects 0 0 240 160 0", f"material win fill {tones[0]}{alpha}")
                w = byid(wid)
                cx, cy = w["x"] + 120, w["y"] + 80
                time.sleep(0.2)
                got = px(cx, cy)
                check(close(got, BG, 3), f"{name}: {look}: a fill set and not committed, nothing yet: {got}, the background {BG} (pending)")
                p("material win commit")
                for color, tone in zip(TINTS, tones):
                    tint(color)
                    ok, got = becomes(cx, cy, over(tone, alpha, sat))
                    check(ok, f"{name}: {look}, tint {color}: {got}, want {over(tone, alpha, sat)}, #{tone} at {alpha} over the blur (tone)")
                check(told()["fill"]["fills"] == 1 and told()["tint"] == TINTS[-1], f"{name}: the control socket tells one fill and the tint: {told()['fill']}, {told()['tint']} (told)")
                # Outside the window's curve, the fill is cut away.
                got = px(w["x"], w["y"])
                check(not close(got, over(tones[-1], alpha, sat), 24), f"{name}: {look}: the window's corner is cut: {got} (corner)")
                # The blur off: the fill over the background itself, and never the background alone.
                ask(ctl, {"cmd": "set_material", "on": False})
                want = over(tones[-1], alpha, BG)
                ok, got = becomes(cx, cy, want)
                check(ok, f"{name}: {look}: the blur off, the fill stays: {got}, want {want} (off)")
                # The opaque form a client then asks for, tinted the same.
                p(f"material win fill {OPAQUE[0]}ff")
                p("material win commit")
                want = over(OPAQUE[-1], "ff", BG)
                ok, got = becomes(cx, cy, want)
                check(ok, f"{name}: the opaque form, tinted: {got}, want {want} (off)")
                ask(ctl, {"cmd": "set_material", "on": True})
                # Taken back: the client paints its own again (here, nothing).
                p("material win fill ffffff00")
                p("material win commit")
                ok, got = becomes(cx, cy, tuple(round(v) for v in sat), tol=4)
                check(ok, f"{name}: a fill taken back: the blur alone, {got}, want {sat} (none)")
                tint(None)
                gone(p)

            # The same picture as a client that paints the color itself, corners and edge included.
            shots = []
            for cmd, extra in ((f"toplevel 240 160 {LOOKS['light'][0]}ffffff", ()), (f"toplevel 240 160 {CLEAR}", ("material win fill ffffffcc",))):
                p, wid = new(cmd, *shaped, "material win rects 0 0 240 160 0", *extra, "material win commit")
                w = byid(wid)
                becomes(w["x"] + 120, w["y"] + 80, over("ffffff", "cc", sat))
                time.sleep(0.2)
                r = rows()
                x0, y0, x1, y1 = (round(v * scale) for v in (w["x"] - 2, w["y"] - 2, w["x"] + 242, w["y"] + 162))
                shots.append([[pixel(r, x, y) for x in range(x0, x1)] for y in range(y0, y1)])
                gone(p)
            corner = round(26 * scale)
            h, wd = len(shots[0]), len(shots[0][0])
            left, top, right, bottom = (int(v * scale + 0.5) - o for v, o in ((w["x"], x0), (w["y"], y0), (w["x"] + 240, x0), (w["y"] + 160, y0)))
            want = over("ffffff", "cc", sat)
            most, worst, edge = {"corners": 0, "edge": 0, "rest": 0}, {}, []
            for y in range(h):
                for x in range(wd):
                    d = max(abs(a - b) for a, b in zip(shots[0][y][x], shots[1][y][x]))
                    at = "rest"
                    if min(x, wd - 1 - x) < corner and min(y, h - 1 - y) < corner:
                        at = "corners"
                    elif left <= x < right and top <= y < bottom and (x in (left, right - 1) or y in (top, bottom - 1)):
                        at = "edge"
                        edge.append(shots[1][y][x])
                    if d > most[at]:
                        most[at], worst[at] = d, ((x - left, y - top), shots[0][y][x], shots[1][y][x])
            seen = f"{name}: a fill against the client painting it: at most {most['rest']} of 255 apart, {most['edge']} in the outermost pixels, {most['corners']} in the corners: {worst} (same)"
            # pixman takes a client's corners through the painter's mask, resampled at any scale but
            # 1 (T563), and a client's buffer, stretched, fades in its outermost pixels: it blends
            # them with nothing. The fill's are the design's curve and the whole color, so there it
            # is judged against its tone and not against the client's.
            fades = renderer == "pixman" and scale != int(scale)
            check(most["rest"] <= 2 and (most["edge"] <= 2 or fades) and (most["corners"] <= 24 or renderer == "pixman"), seen)
            off = [e for e in edge if not close(e, want)]
            check(len(edge) > 400 and not off, f"{name}: the fill's {len(edge)} outermost pixels are the whole color {want}: {off[:3]} (same)")

            # The corners in steps (nothing can cut them smooth: no program, no picture, or past
            # the bounds): the whole color wherever it was whole, and nothing where there was
            # nothing, outside the window's curve.
            p, wid = new(f"toplevel 240 160 {CLEAR}", *shaped, "material win rects 0 0 240 160 0", "material win fill ffffffcc", "material win commit")
            becomes(w["x"] + 120, w["y"] + 80, want)
            time.sleep(0.2)
            pics = []
            for steps in (False, True):
                ask(ctl, {"cmd": "set_material", "on": True, "steps": steps})
                wait_for(lambda: told()["fill"]["smooth"] == (0 if steps else 1), 3)
                time.sleep(0.2)
                r = rows()
                pics.append([[pixel(r, x, y) for x in range(x0 + left, x0 + right)] for y in range(y0 + top, y0 + bottom)])
            ask(ctl, {"cmd": "set_material", "on": True, "steps": False})
            n = {"whole": 0, "outside": 0}
            bad = []
            out = round(3 * scale)
            for y in range(bottom - top):
                for x in range(right - left):
                    a, b = pics[0][y][x], pics[1][y][x]
                    if close(a, want):
                        n["whole"] += 1
                        ok = close(b, want)
                    elif min(x, right - left - 1 - x) < out and min(y, bottom - top - 1 - y) < out:
                        n["outside"] += 1
                        ok = close(b, a)
                    else:
                        continue
                    if not ok:
                        bad.append(((x, y), a, b))
            check(not bad and n["outside"] == 4 * out * out and n["whole"] > (right - left) * (bottom - top) * 0.97,
                  f"{name}: corners in steps: {n} pixels as they are smooth, but {len(bad)}: {bad[:3]} (steps)")
            gone(p)

            # No client is asked for anything: a stopped one's window takes the new tint.
            p, wid = new(f"toplevel 240 160 {CLEAR}", *shaped, "material win rects 0 0 240 160 0", "material win fill ffffffcc", "material win commit")
            w = byid(wid)
            cx, cy = w["x"] + 120, w["y"] + 80
            becomes(cx, cy, over("ffffff", "cc", sat))
            os.kill(p.p.pid, signal.SIGSTOP)
            try:
                tint(TINTS[1])
                want = over(LOOKS["light"][1][1], "cc", sat)
                ok, got = becomes(cx, cy, want)
                check(ok, f"{name}: a stopped client's window takes a new tint: {got}, want {want} (stopped)")
            finally:
                os.kill(p.p.pid, signal.SIGCONT)
            # At rest, no frame; the same tint again is no change.
            time.sleep(0.5)
            f0 = frames(ctl)
            tint(TINTS[1])
            time.sleep(1.0)
            check(frames(ctl) == f0, f"{name}: a second at rest, the same tint told again: {frames(ctl) - f0} frames (idle)")
            tint(None)
            # Maximized, then fullscreen (no blur, over black): the fill is there.
            for cmd, want in (("maximize", over("ffffff", "cc", sat)), ("fullscreen on", over("ffffff", "cc", (0, 0, 0)))):
                p(cmd)
                w1, h1 = (int(v) for v in p("states").split()[-2:])
                p(f"buffer {w1} {h1}")
                p(f"material win rects 0 0 {w1} {h1} 0")
                p("material win commit")
                s = byid(wid)
                ok, got = becomes(s["x"] + w1 / 2, s["y"] + h1 / 2, want)
                check(ok and w1 > 240, f"{name}: {cmd}: the fill over the whole window ({w1}x{h1}): {got}, want {want} (modes)")
                # A buffer larger than what the mode shows, its material one round part: cut
                # straight at the screen's edges, round only at the part's own corner. The same
                # for the blur alone (nothing asks for a fill: version 1's picture).
                p(f"buffer {w1 + 120} {h1 + 90}")
                p(f"material win rects 0 0 {w1 + 120} {h1 + 90} 32")
                p("material win commit")
                s = byid(wid)
                far = (s["x"] + w1 - 1 / scale, s["y"] + h1 - 1 / scale)
                # (The far pixel had this color before: the near one says when it is drawn.)
                cut = wait_for(lambda: not close(px(s["x"], s["y"]), want, 24), 3, 0.1)
                ok, got = becomes(*far, want)
                near = px(s["x"], s["y"])
                check(ok and cut, f"{name}: {cmd}, a buffer past the screen: the fill to the screen's corner, {got}, want {want}, and cut at its own, {near} (clip)")
                if cmd == "maximize":
                    p("material win fill ffffff00")
                    p("material win commit")
                    # (At 1.5 pixman fades the ground's own picture at the display's edge, by 6.)
                    ok, got = becomes(*far, tuple(round(v) for v in sat), tol=8)
                    near = px(s["x"], s["y"])
                    check(ok and not close(near, sat, 24), f"{name}: {cmd}, the same with the blur alone: {got}, want {sat}, and {near} (clip)")
                    p("material win fill ffffffcc")
                    p("material win commit")
            gone(p)
            # A layer surface's fill, and a popup's.
            bg("material version 2")
            bg("layer dock top 200 60 %s anchor=t" % CLEAR)
            for c in ("rects 0 0 200 60 20", "fill 1e1e1ec2", "commit"):
                bg(f"material layer:dock {c}")
            want = over("1e1e1e", "c2", sat)
            ok, got = becomes(size0[0] / 2, 30, want)
            check(ok, f"{name}: a layer surface's fill: {got}, want {want} (layer)")
            bg("layer-destroy dock")
            p, wid = new("toplevel 360 260 %02x%02x%02x" % BG, *shaped)
            w = byid(wid)
            p(f"popup-at 170 120 120 80 {CLEAR}")
            for c in ("rects 0 0 120 80 12", "fill ffffffcc", "commit"):
                p(f"material popup {c}")
            want = over("ffffff", "cc", sat)
            ok, got = becomes(w["x"] + 180, w["y"] + 130, want)
            check(ok, f"{name}: a popup's fill: {got}, want {want} (popup)")
            gone(p)
            if scale == 2:
                # Eight windows of the largest corners, all with a new tint at once, the blur off:
                # on pixman more than one frame's work. The frames owed are asked for, and all the
                # corners are smooth in the end, with nothing else drawing.
                ask(ctl, {"cmd": "set_material", "on": False})
                for _ in range(8):
                    new(f"toplevel 160 120 {CLEAR}", "shape radius 32", "shape commit", "material win rects 0 0 160 120 32", "material win fill ffffffcc", "material win commit")
                wait_for(lambda: told()["fill"]["smooth"] == 8, 5)
                r0 = told()["fill"]["renewed"]
                tint(TINTS[1])
                ok = wait_for(lambda: told()["fill"]["renewed"] >= r0 + 8 and told()["fill"]["smooth"] == 8, 5)
                st = told()["fill"]
                time.sleep(0.5)
                f0 = frames(ctl)
                time.sleep(0.7)
                check(ok and frames(ctl) == f0 and (st["bytes"] > 0) == (renderer == "pixman"),
                      f"{name}: eight windows' corners after a new tint, the blur off: {st}; then {frames(ctl) - f0} frames (owed)")
                tint(None)
                # An opaque window over all of them: none keeps pictures (pixman), and they come back.
                big, wid = new("toplevel 780 560 405060")
                big("maximize")
                full = tuple(int(v) for v in big("states").split()[-2:])
                big("buffer %d %d" % full)
                b = byid(wid)
                hidden = (b["x"], b["y"], *full) == (0, 0, *size0)
                left_ = 0 if renderer == "pixman" else 8
                ok = wait_for(lambda: told()["fill"]["smooth"] == left_, 3)
                st = told()["fill"]
                gone(big)
                back = wait_for(lambda: told()["fill"]["smooth"] == 8, 5)
                check(hidden and ok and back, f"{name}: under an opaque window (over all of them: {hidden}): {st}; and once it is gone: {told()['fill']} (covered)")
                for q in list(probes):
                    gone(q)
                ask(ctl, {"cmd": "set_material", "on": True})
            if scale != 1:
                return
            # A new color of the client's is one new look, whatever a tint makes of it: two that
            # come to the same bytes, with a tint and without.
            p, wid = new(f"toplevel 80 40 {CLEAR}", "material win rects 0 0 80 40 0", "material win fill 0a0a0a01", "material win commit")
            looks = []
            for color in (None, TINTS[1]):
                tint(color)
                p("material win fill 0a0a0a01")
                p("material win commit")
                time.sleep(0.2)
                r0 = told()["fill"]["renewed"]
                p("material win fill 0b0b0b01")
                p("material win commit")
                wait_for(lambda: told()["fill"]["renewed"] != r0, 2)
                time.sleep(0.2)
                looks.append(told()["fill"]["renewed"] - r0)
            check(looks == [1, 1], f"{name}: a new color is one new look, with no tint and with one: {looks} (look)")
            tint(None)
            gone(p)
            # Every blur failing: the fill is drawn in each of those frames and after them.
            p, wid = new(f"toplevel 240 160 {CLEAR}", *shaped, "material win rects 0 0 240 160 0", "material win fill ffffffcc", "material win commit")
            w = byid(wid)
            cx, cy = w["x"] + 120, w["y"] + 80
            becomes(cx, cy, over("ffffff", "cc", sat))
            # Moved by a drag, a frame at a time: it is where the window is, and no part of it
            # is made again.
            st = told()["fill"]
            b0 = int(p("pointer").split()[3])
            ask(ctl, {"cmd": "test_button", "x": cx, "y": cy, "state": "press"})
            held = wait_for(lambda: int(p("pointer").split()[3]) > b0, 2) and p("move") == "ok"
            f0 = frames(ctl)
            for k in range(1, 11):
                ask(ctl, {"cmd": "test_motion", "x": cx + 7 * k, "y": cy + 5 * k})
                time.sleep(0.04)
            ask(ctl, {"cmd": "test_button", "x": cx + 70, "y": cy + 50, "state": "release", "still": True})
            m = byid(wid)
            by, drawn = (m["x"] - w["x"], m["y"] - w["y"]), frames(ctl) - f0
            # By its right edge, where the window was not (and where its own shadow is under it).
            ok, got = becomes(m["x"] + 230, m["y"] + 80, over("ffffff", "cc", sat), tol=12)
            check(held and min(by) > 20 and drawn >= 5 and ok and told()["fill"] == st,
                  f"{name}: a window moved by {by} in {drawn} frames, its fill with it ({got}), and none of it made again: {st}, then {told()['fill']} (moved)")
            cx, cy = m["x"] + 120, m["y"] + 80
            ask(ctl, {"cmd": "test_motion", "x": 1, "y": 1})
            ask(ctl, {"cmd": "set_material", "on": True, "fail": True, "retry_ms": 300})
            ask(ctl, {"cmd": "bench", "frames": 3, "reblur": True}, timeout=120)
            want = over("ffffff", "cc", BG)
            ok, got = becomes(cx, cy, want)
            check(ok, f"{name}: every blur failing, the fill stays: {got}, want {want} (failing)")
            ask(ctl, {"cmd": "set_material", "on": True, "fail": False})
            ok, got = becomes(cx, cy, over("ffffff", "cc", sat), timeout=6)
            check(ok, f"{name}: the blur back under it: {got} (failing)")
            gone(p)
            # Past the blur's caps: 34 windows (32 are admitted), each its own color, each drawn. The
            # first two, behind the others and so the ones left out, are large: seen around them.
            made = []
            for k in range(34):
                rgb = f"{40 + 6 * k:02x}{240 - 6 * k:02x}80"
                bw, bh = {0: (720, 500), 1: (520, 360)}.get(k, (80, 40))
                p, wid = new(f"toplevel {bw} {bh} {CLEAR}", f"material win rects 0 0 {bw} {bh} 0", f"material win fill {rgb}fe", "material win commit")
                made.append((wid, rgb, bw, bh))
            wait_for(lambda: told()["fill"]["fills"] == 34, 5)
            time.sleep(0.3)
            r, ws, holes, looked = rows(), {w["id"]: w for w in windows()}, [], []
            for k, (wid, rgb, bw, bh) in enumerate(made):
                w = ws[wid]
                in_front = [(ws[i], ow, oh) for i, _, ow, oh in made[k + 1:]]
                at = next(((x, y) for y in range(w["y"] + 2, w["y"] + bh - 2, 3) for x in range(w["x"] + 2, w["x"] + bw - 2, 3)
                           if 0 <= x < size0[0] and 0 <= y < size0[1] and not any(o["x"] <= x < o["x"] + ow and o["y"] <= y < o["y"] + oh for o, ow, oh in in_front)), None)
                if at is None:
                    continue
                looked.append(k)
                if not close(pixel(r, *at), over(rgb, "fe", BG), 4):
                    holes.append((k, at, pixel(r, *at), rgb))
            st = told()["stats"]
            check(looked[:2] == [0, 1] and len(looked) > 4 and not holes and st["materials"] == 34 and st["admitted"] == 32,
                  f"{name}: {st['materials']} windows with a fill, {st['admitted']} blurs admitted: {looked} seen, each its own color, but {holes} (caps)")
            for p in list(probes):
                gone(p)
            # Round parts one over the other, past the usual cut's bound (fill.rs, `pieces`): each
            # pixel of them is filled once (the color is translucent: twice, it is another), and
            # none beside them. The blur off: the fill over the background.
            many = [(0, 0, 191, 199, 4), (4, 30, 120, 148, 12), (11, 27, 184, 74, 12), (179, 24, 19, 67, 12), (137, 1, 48, 197, 12), (28, 4, 46, 173, 12),
                    (69, 34, 24, 21, 0), (117, 5, 67, 190, 32), (1, 20, 199, 144, 4), (29, 6, 166, 167, 32), (24, 88, 85, 75, 12)]
            ask(ctl, {"cmd": "set_material", "on": False})
            p, wid = new(f"toplevel 200 200 {CLEAR}", "material win rects " + " ".join(str(v) for m in many for v in m), "material win fill ffffff80", "material win commit")
            w = byid(wid)
            want = over("ffffff", "80", BG)
            becomes(w["x"] + 100, w["y"] + 100, want)
            time.sleep(0.2)
            r, wrong, judged = rows(), [], {"in": 0, "out": 0}
            for y in range(1, 199):
                for x in range(1, 199):
                    in_ = [m for m in many if m[0] <= x < m[0] + m[2] and m[1] <= y < m[1] + m[3]]
                    far = lambda m: min(x - m[0], m[0] + m[2] - 1 - x) > 1.25 * m[4] + 2 or min(y - m[1], m[1] + m[3] - 1 - y) > 1.25 * m[4] + 2
                    if in_ and not any(far(m) for m in in_):
                        continue  # In a corner's curve.
                    judged["in" if in_ else "out"] += 1
                    got = pixel(r, w["x"] + x, w["y"] + y)
                    if not close(got, want if in_ else BG, 2):
                        wrong.append(((x, y), got))
            check(judged["in"] > 30000 and judged["out"] > 50 and not wrong,
                  f"{name}: eleven round parts one over the other, each pixel filled once and none beside them: {judged} judged, {len(wrong)} wrong, {wrong[:3]}, want {want} (once)")
            gone(p)
            # The same in a window with a curve: nothing outside it, however its parts are drawn.
            p, wid = new(f"toplevel 200 200 {CLEAR}", *shaped, "material win rects " + " ".join(str(v) for m in many for v in m), "material win fill ffffff80", "material win commit")
            w = byid(wid)
            # (With the blur off the window's own shadow shows through its fill, as through a color
            # the client paints: a few levels at a corner.)
            ok, got = becomes(w["x"] + 9, w["y"] + 9, want, tol=8)
            outside = [px(w["x"] + d, w["y"] + e) for d, e in ((0, 0), (1, 1), (3, 0), (0, 3), (2, 2))]
            check(ok and all(close(c, BG, 24) for c in outside), f"{name}: the same in a window with round corners: {got} within its curve, want {want}, and outside it {outside} (curve)")
            ask(ctl, {"cmd": "set_material", "on": True})
            gone(p)
            # What a client can cost: sixteen round parts of its whole window, a new color at each
            # frame, and a flood of colors; the compositor answers all the while.
            p, wid = new(f"toplevel 600 400 {CLEAR}", *shaped)
            p("material win rects " + " ".join(f"{k * 7} {k * 5} {600 - k * 14} {400 - k * 10} 32" for k in range(16)))
            t = []
            for k in range(20):
                p(f"material win fill {k * 12:02x}8040cc")
                t0 = time.monotonic()
                p("material win commit")
                ask(ctl, {"cmd": "info"})
                t.append((time.monotonic() - t0) * 1000)
            flood = p("material win fill-flood 20000", timeout=30)
            p("material win fill ffffffcc")
            p("material win commit")
            ok, got = becomes(byid(wid)["x"] + 300, byid(wid)["y"] + 200, over("ffffff", "cc", sat))
            check(flood == "ok" and ok and comp.poll() is None, f"{name}: sixteen round parts, a new color a frame, then 20,000 colors: {flood}, {got} (bound)")
            print(f"    NOTE {name}: a commit of a new color over sixteen round parts and the compositor's next answer: "
                  f"median {sorted(t)[len(t) // 2]:.1f} ms, most {max(t):.1f} ms (recorded, not judged)", flush=True)
            # A client killed: its fill goes with its window.
            p.p.kill()
            left = wait_for(lambda: told()["fill"]["fills"] == 0, 5)
            check(left and close(px(size0[0] / 2, size0[1] / 2), BG, 3), f"{name}: the client killed, no fill is left: {told()['fill']['fills']} (gone)")
            # A fill asked of a surface that is gone: the protocol's error, as for a rectangle.
            pe, _ = new("toplevel 100 80 777777", "material win fill ffffffcc", "material win commit")
            answer = pe("material win gone")
            check(answer.startswith("dead"), f"{name}: a request after the surface is gone: {answer[:60]} (gone)")
        finally:
            for pr in probes:
                pr.close()
            stop(comp, log)
            listener.close()

    for scale in (1, 2, 1.5):
        run_at(scale)


def window_align(renderer, target, work):
    """T451: a dragged window resists where it lines up (src/align.rs). Every
    motion carries its own time (`time_us`), so a speed is what the check
    says it is, whatever the machine's load; each press is confirmed by the
    first motion it moves (T596). Windows of 200 by 100 (A, dragged) and 160
    by 100 (B), each with its server frame (a bar of 28): the hold's length
    at each of A's four edges meeting B's and at the screen's side, no hold
    without overlap on the other axis, same-side edges only when touching,
    an edge covered by a third window not counted, a fast drag and one with
    Alt passing, the window never moved toward a line nor further than the
    pointer, the pointer's lead kept after the hold, the gap of 1 between
    two windows that meet and none at the screen's side, two holds in a row
    never leaving the press point more than a hold outside the frame, the
    settings taking effect on the next drag, a resize by each edge and by
    one corner, and the screen's side at scale 2. The rule draws nothing: it
    runs on one renderer."""
    if renderer != "pixman":
        return
    rt = os.path.join(work, renderer + "-align")
    os.mkdir(rt, 0o700)
    comp, ctl, cenv, log = start(renderer, target, rt, renderer + "-align", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"})
    name = f"{renderer}: alignment"
    probes = []
    clock = [10_000_000]  # the input's time, in microseconds
    defaults = {"hold": 32.0, "pass_speed": 250.0, "gap": 1}
    GAP = 1  # between two windows that meet; none at the screen's side
    HOLD = 32
    BAR_Y = 14  # a press on the bar, this far below the frame's top
    pulls = []  # (series, step, pointer's step, window's step): a window moved toward a line or past the pointer

    def tick(ms):
        clock[0] += int(ms * 1000)
        return clock[0]

    def windows():
        return {w["id"]: w for w in ask(ctl, {"cmd": "windows"})["windows"]}

    def fr(i):
        f = windows()[i]["frame"]
        return f["x"], f["y"], f["width"], f["height"]

    def new(w, h, rgb):
        pr = Probe(target, cenv)
        probes.append(pr)
        before = set(windows())
        pr(f"toplevel {w} {h} {rgb}")
        pr("decoration server")
        pr("frame 500")
        i = next(k for k in windows() if k not in before)
        return pr, i

    def alignment():
        return ask(ctl, {"cmd": "alignment"}).get("alignment") or {}

    def set_align(**kw):
        return ask(ctl, dict({"cmd": "set_alignment"}, **kw))

    def motion(x, y, ms):
        return ask(ctl, {"cmd": "test_motion", "x": x, "y": y, "time_us": tick(ms)})

    def button(x, y, state, ms=0):
        ask(ctl, {"cmd": "test_button", "x": x, "y": y, "state": state, "time_us": tick(ms)})

    def place(i, fx, fy, off=100):
        """Puts a frame's top-left at (fx, fy) by a drag of its bar with the
        hold at 0; the values before are put back."""
        a = alignment()
        set_align(hold=0)
        for _ in range(3):
            x, y, _, _ = fr(i)
            if (x, y) == (fx, fy):
                break
            button(x + off, y + BAR_Y, "press", 1000)
            motion(x + off + 10, y + BAR_Y + 10, 20)
            motion(fx + off, fy + BAR_Y, 20)
            button(fx + off, fy + BAR_Y, "release", 20)
        set_align(hold=a["hold"], pass_speed=a["pass_speed"], gap=a["gap"])
        return fr(i)[:2] == (fx, fy)

    def drag(what, i, steps, dt=20, off=100, first=None, keys=(), first_dt=None):
        """A drag of i's bar from `off` points along its top: a first motion
        of `first` (at least 4 points, away from every line: the press is
        known to have arrived when the window moves by it), then each step
        (dx, dy) `dt` ms after the last. Returns [(pointer x, pointer y,
        frame x, frame y)] after the first motion and after each step, the
        button released; None if no press arrived in three tries."""
        dx0, dy0 = steps[0]
        first = first or (6 * ((dx0 > 0) - (dx0 < 0)), 6 * ((dy0 > 0) - (dy0 < 0)))
        for k in keys:
            ask(ctl, {"cmd": "test_key", "code": k, "state": "press"})
        out = None
        for _ in range(3):
            x, y, _, _ = fr(i)
            px, py = x + off, y + BAR_Y
            button(px, py, "press", 1000)
            px, py = px + first[0], py + first[1]
            motion(px, py, dt if first_dt is None else first_dt)
            x1, y1, _, _ = fr(i)
            if (x1, y1) == (x, y):
                button(px, py, "release", dt)  # the press was lost: again
                continue
            out = [(px, py, x1, y1)]
            break
        if out is not None:
            for n, (dx, dy) in enumerate(steps):
                px, py = px + dx, py + dy
                motion(px, py, dt)
                x1, y1, _, _ = fr(i)
                for p, wv in ((dx, x1 - out[-1][2]), (dy, y1 - out[-1][3])):
                    if wv * p < 0 or abs(wv) > abs(p) or (p == 0 and wv != 0):
                        pulls.append((what, n, (dx, dy), (x1 - out[-1][2], y1 - out[-1][3])))
                out.append((px, py, x1, y1))
            button(px, py, "release", dt)
        for k in reversed(keys):
            ask(ctl, {"cmd": "test_key", "code": k, "state": "release"})
        check(out is not None, f"{name}: {what}: the press arrived (the window moved by the first motion)")
        return out or [(0, 0, 0, 0)]

    def held(seq, axis, at):
        """How many steps the frame stayed at `at` on an axis after reaching
        it: the pointer's travel the hold took."""
        return max(0, sum(1 for s in seq if s[2 + axis] == at) - 1)

    def ok_hold(n, want=HOLD):
        return abs(n - want) <= 1

    try:
        a = alignment()
        check({k: a.get(k) for k in defaults} == defaults and a.get("default") == defaults,
              f"{name}: the values in force are the defaults: {a}")
        # B placed before A exists, so that nothing covers A's bar.
        pb, b = new(160, 100, "33aa55")
        check(place(b, 300, 220, 80), f"{name}: B placed at 300,220: {fr(b)}")
        pa, A = new(200, 100, "3355aa")
        check(fr(b)[2:] == (160, 128) and fr(A)[2:] == (200, 128), f"{name}: the frames are 160x128 and 200x128: {fr(b)} {fr(A)}")
        U = (ask(ctl, {"cmd": "scale"}).get("outputs") or [{}])[0].get("usable") or [0, 0, SIZE[0], SIZE[1]]
        right = U[0] + U[2]

        # The four meeting edges, each stopping GAP short: B spans x
        # 300..460 and y 220..348.
        cases = [
            ("A's right edge meets B's left", (60, 240), (1, 0), 0, 300 - 200 - GAP),
            ("A's left edge meets B's right", (500, 240), (-1, 0), 0, 460 + GAP),
            ("A's bottom edge meets B's top", (280, 52), (0, 1), 1, 220 - 128 - GAP),
            ("A's top edge meets B's bottom", (280, 388), (0, -1), 1, 348 + GAP),
        ]
        for what, at, d, axis, line in cases:
            place(A, *at)
            seq = drag(what, A, [d] * 90)
            n = held(seq, axis, line)
            check(ok_hold(n), f"{name}: {what}: held for {n} points of the pointer's travel at {line} (want {HOLD} within a point)")
            if what.startswith("A's right"):
                # The lead: no catching up after the hold.
                px, _, x, _ = seq[-1]
                check(abs((px - x) - (100 + HOLD)) <= 1 and abs(x - (66 + 90 - HOLD)) <= 1,
                      f"{name}: after the hold the pointer keeps its lead: frame at {x}, the pointer {px - x} from its left (pressed at 100; want {100 + HOLD})")

        # The screen's side (the usable area's right edge), below B.
        place(A, right - 240, 400)
        seq = drag("the screen's right side", A, [(1, 0)] * 90)
        n = held(seq, 0, right - 200)
        check(ok_hold(n), f"{name}: A's right edge on the screen's side ({right}, no gap): held for {n} (want {HOLD} within a point)")

        # No overlap on the other axis: no hold.
        place(A, 60, 400)
        seq = drag("no overlap", A, [(1, 0)] * 90)
        check(held(seq, 0, 100 - GAP) == 0 and seq[-1][2] == 156,
              f"{name}: A below B (no overlap on y) crossing B's left edge: held {held(seq, 0, 100 - GAP)}, ended at {seq[-1][2]} (want 0, 156)")

        # Same-side edges: only when touching.
        place(A, 340, 400)
        seq = drag("same side, apart", A, [(-1, 0)] * 90)
        check(held(seq, 0, 300) == 0 and seq[-1][2] == 244,
              f"{name}: A's left edge in line with B's, 52 apart: held {held(seq, 0, 300)}, ended at {seq[-1][2]} (want 0, 244)")
        place(A, 340, 348)
        seq = drag("same side, touching", A, [(-1, 0)] * 90)
        n = held(seq, 0, 300)
        check(ok_hold(n), f"{name}: A's left edge in line with B's, A touching B's bottom: held for {n} (want {HOLD} within a point)")

        # A fast drag passes, and a drag with Alt held.
        place(A, 60, 240)
        seq = drag("fast", A, [(10, 0)] * 12, dt=8, first=(10, 0))
        check(held(seq, 0, 100 - GAP) == 0 and seq[-1][2] == 190,
              f"{name}: a drag at 1250 points a second across B's left edge: held {held(seq, 0, 100 - GAP)}, ended at {seq[-1][2]} (want 0, 190)")
        place(A, 60, 240)
        seq = drag("with Alt", A, [(1, 0)] * 90, keys=(56,))
        check(held(seq, 0, 100 - GAP) == 0 and seq[-1][2] == 156,
              f"{name}: a slow drag with Alt held across B's left edge: held {held(seq, 0, 100 - GAP)}, ended at {seq[-1][2]} (want 0, 156)")

        # The press is the speed's first sample: a jump at once after it
        # passes; a press, a pause of 150 ms, then a slow approach is held; and
        # a careful start from rest whose first motion lands on a line is held.
        place(A, 60, 240)
        jumped = None
        for _ in range(3):
            button(160, 254, "press", 1000)
            motion(240, 254, 1)
            button(240, 254, "release", 1)
            jumped = fr(A)[0]
            if jumped != 60:
                break
        check(jumped == 140, f"{name}: a jump of 80 points 1 ms after the press, across B's left edge: the frame at {jumped} (want 140: not held)")
        place(A, 60, 240)
        seq = drag("a pause after the press", A, [(1, 0)] * 90, first_dt=150)
        n = held(seq, 0, 100 - GAP)
        check(ok_hold(n), f"{name}: a press, 150 ms still, then a point every 20 ms to B's left edge: held for {n} (want {HOLD})")
        place(A, 95, 240)
        seq = drag("a careful start", A, [(1, 0)] * 60, dt=16, first=(4, 0), first_dt=8)
        n = held(seq, 0, 100 - GAP)
        check(ok_hold(n), f"{name}: a careful start from rest onto the line of B's left edge (4 points in 8 ms, then a point every 16 ms): held for {n} (want {HOLD})")

        # Two holds in a row on one axis (B's left edge, B's right edge, the
        # screen's side), pressed 170 points along a frame of 200: the press
        # point never more than a hold outside the frame.
        place(A, 40, 240)
        seq = drag("two holds in a row", A, [(1, 0)] * (right - 10 - 216), off=170)
        lead = max(px - x for px, _, x, _ in seq)
        plateaus = sum(1 for at in sorted({s[2] for s in seq}) if held(seq, 0, at) >= 10)
        check(plateaus >= 2 and lead <= 200 + HOLD,
              f"{name}: a long slow drag right, pressed 170 along: {plateaus} holds, the press point at most {lead - 200} outside the frame's right edge (want at least 2 holds, at most {HOLD})")

        # An edge covered by a window above B (C, over B's left edge, its
        # bottom in line with B's) does not count; C's own edge does.
        pc, c = new(100, 110, "aa5533")
        check(place(c, 270, 210, 80) and fr(c)[2:] == (100, 138), f"{name}: C placed over B's left edge: {fr(c)}")
        place(A, 340, 348)
        seq = drag("covered", A, [(-1, 0)] * 100)
        n = held(seq, 0, 270)
        check(held(seq, 0, 300) == 0 and ok_hold(n),
              f"{name}: A touching B and C, its left edge across B's covered left edge: held {held(seq, 0, 300)} there (want 0), {n} at C's left edge (want {HOLD})")
        pc.close()
        probes.remove(pc)
        wait_for(lambda: c not in windows(), 5)

        # The values, changed on the running session, at the next drag.
        s = set_align(hold=16)
        place(A, 60, 240)
        seq = drag("hold 16", A, [(1, 0)] * 90)
        n = held(seq, 0, 100 - GAP)
        check(s.get("ok") and s["alignment"]["hold"] == 16 and ok_hold(n, 16), f"{name}: set_alignment hold 16: answered {s.get('alignment')}; held for {n} (want 16)")
        s = set_align(hold=32, gap=0)
        place(A, 60, 240)
        seq = drag("gap 0", A, [(1, 0)] * 90)
        n = held(seq, 0, 100)
        check(s.get("ok") and ok_hold(n), f"{name}: set_alignment gap 0: held for {n} with A's right edge on B's left (want {HOLD})")
        s = set_align(gap=1, pass_speed=0)
        place(A, 60, 240)
        seq = drag("pass_speed 0", A, [(10, 0)] * 12, dt=8, first=(10, 0))
        check(s.get("ok") and abs(seq[-1][2] - (190 - HOLD)) <= 1,
              f"{name}: set_alignment pass_speed 0: the fast drag held, ended at {seq[-1][2]} (want {190 - HOLD})")
        s = set_align(hold=0)
        place(A, 60, 240)
        seq = drag("hold 0", A, [(1, 0)] * 90)
        check(s.get("ok") and held(seq, 0, 100 - GAP) == 0 and seq[-1][2] == 156, f"{name}: set_alignment hold 0: held {held(seq, 0, 100 - GAP)}, ended at {seq[-1][2]} (want 0, 156)")
        s = set_align(default=True)
        bad = set_align(hold=-1)
        check(s.get("ok") and {k: s["alignment"][k] for k in defaults} == defaults and not bad.get("ok") and alignment()["hold"] == 32,
              f"{name}: set_alignment default: {s.get('alignment')}; hold -1 refused: {bad}")

        check(not pulls, f"{name}: in every drag the window moved no further than the pointer and never toward a line: {pulls[:5]}")
        for pr in (pa, pb):
            pr.close()
            probes.remove(pr)
        wait_for(lambda: not windows(), 5)

        # Resizing: a fresh window for each edge, its asked size read from
        # the client. The moving edge stops on the line for the hold, then
        # comes back under the pointer.
        pb, b = new(160, 100, "33aa55")
        place(b, 300, 220, 80)

        def resize(what, at, point, want_edges, d, edge_of, line, n_steps=60):
            pr, i = new(200, 100, "3355aa")
            place(i, *at)
            x, y, w, h = fr(i)
            hit = motion(*point, 1000).get("edges")
            seq, ok = [], False
            for _ in range(3):
                button(*point, "press", 20)
                px, py = point[0] + d[0], point[1] + d[1]
                motion(px, py, 20)
                size = [int(v) for v in pr("states").split()[-2:]]
                if size != [0, 0] and size != [200, 100]:
                    ok = True
                    break
                button(px, py, "release", 20)
            check(hit == want_edges and ok, f"{name}: resize {what}: the press at {point} is on the edges {hit} (want {want_edges}) and arrived: {ok}")
            if ok:
                seq.append((px, py, *edge_of(x, y, *size)))
                for _ in range(n_steps):
                    px, py = px + d[0], py + d[1]
                    motion(px, py, 20)
                    size = [int(v) for v in pr("states").split()[-2:]]
                    seq.append((px, py, *edge_of(x, y, *size)))
                button(px, py, "release", 20)
            pr.close()
            probes.remove(pr)
            wait_for(lambda: i not in windows(), 5)
            return seq

        # (frame's place, press point, edges, step, the moving edge (x, y) from the
        # frame's place and the asked content size, the line, its axis, the pointer less the edge)
        R = [
            ("by its right edge to B's left", (80, 240), (282, 304), 8, (1, 0), lambda x, y, w, h: (x + w, 0), 300 - GAP, 0, 2),
            ("by its left edge to B's right", (480, 240), (478, 304), 4, (-1, 0), lambda x, y, w, h: (680 - w, 0), 460 + GAP, 0, -2),
            ("by its bottom edge to B's top", (280, 72), (380, 202), 2, (0, 1), lambda x, y, w, h: (0, y + 28 + h), 220 - GAP, 1, 2),
            ("by its top edge to B's bottom", (280, 368), (380, 366), 1, (0, -1), lambda x, y, w, h: (0, 496 - h - 28), 348 + GAP, 1, -2),
        ]
        for what, at, point, edges, d, edge_of, line, axis, lead in R:
            seq = resize(what, at, point, edges, d, edge_of, line)
            if seq:
                n = max(0, sum(1 for s in seq if s[2 + axis] == line) - 1)
                back = seq[-1][axis] - seq[-1][2 + axis]
                check(ok_hold(n) and back == lead,
                      f"{name}: resize {what}: the edge held for {n} at {line} (want {HOLD} within a point), then {back} from the pointer (want {lead}, as pressed)")

        # A corner: the bottom-right one, its right edge to B's left and its
        # bottom edge to D's top, each held on its own axis.
        place(b, 400, 100, 80)
        pd, dd = new(160, 100, "aa33aa")
        place(dd, 150, 300, 80)
        along = corner_reach(FRAME_RADIUS) - 2
        seq = resize("by its bottom-right corner", (190, 150), (393, 278 - along), 10, (1, 1),
                     lambda x, y, w, h: (x + w, y + 28 + h), None, 70)
        if seq:
            nx = max(0, sum(1 for s in seq if s[2] == 400 - GAP) - 1)
            ny = max(0, sum(1 for s in seq if s[3] == 300 - GAP) - 1)
            # The first motion and 70 steps, a point each on both axes.
            check(ok_hold(nx) and ok_hold(ny) and seq[-1][2] == 390 + 71 and seq[-1][3] == 278 + 71,
                  f"{name}: resize by the bottom-right corner: its right edge held {nx} at B's left, its bottom edge {ny} at D's top (want {HOLD} each), "
                  f"ended at {seq[-1][2]},{seq[-1][3]} (want 461,349: under the pointer, as pressed)")
        for pr in list(probes):
            pr.close()
            probes.remove(pr)
        wait_for(lambda: not windows(), 5)

        # At scale 2 the rule is in points: the screen's side, on an output
        # of 400 by 300 points.
        s = ask(ctl, {"cmd": "set_scale", "scale": 2})
        U = (ask(ctl, {"cmd": "scale"}).get("outputs") or [{}])[0].get("usable") or [0, 0, 0, 0]
        right = U[0] + U[2]
        pa, A = new(140, 60, "3355aa")
        place(A, right - 180, 60)
        seq = drag("at scale 2", A, [(1, 0)] * 70)
        n = held(seq, 0, right - 140)
        check(s.get("ok") and right == SIZE[0] // 2 and ok_hold(n) and abs(seq[-1][2] - (right - 136)) <= 1,
              f"{name}: at scale 2 (usable right edge {right} points): held for {n} at the screen's side (want {HOLD}), ended at {seq[-1][2]} (want {right - 136})")
        ask(ctl, {"cmd": "set_scale", "scale": 1})
    finally:
        for pr in probes:
            pr.close()
        stop(comp, log)


# Steps run only when named with --only: their tools are built by a job of
# their own (the workflow's touchpad job builds desktop/touchpad and runs
# touchpad_replay), so the four parts do not count or run them.
ASKED = [touchpad_replay, dialogs_cost]
TOUCHPAD_TARGET = [os.path.join("..", "touchpad", "target", "checked")]


# Each step's time on a hosted arm64 runner, pixman and gles, in seconds
# (T365: measured on run 50933242678; the first gles step of each part there
# paid llvmpipe's first start, and has its earlier time). Only for sharing
# the steps out evenly: a step missing here counts as DEFAULT_SECONDS, and
# the check prints each step's time to refresh these.
STEP_SECONDS = {
    # T867: painter and painter_front on a hosted runner, with the checks of a refused picture.
    "modes": (138, 138), "painter": (49, 53), "painter_front": (11, 12), "stuck": (51, 51), "scale_follow": (31, 31),
    "scale_follow_review": (28, 28), "cursor_pictures": (50, 51), "cursors": (26, 26), "scale_review": (21, 22), "scale_ways": (22, 23),
    "shape_review": (17, 17), "scale_cost": (18, 12), "pieces_review": (11, 12), "server_frames": (11, 12),
    "shell": (11, 11), "lesser": (11, 11), "run": (8, 9), "stage1": (10, 10), "shapes": (12, 13), "scales": (7, 7),
    "session_ready": (5, 6), "first_place": (5, 5), "layer_first": (2, 2), "first_click": (4, 4), "pieces": (4, 4),
    "shadow_reach": (8, 9), "protocol": (2, 3), "cascade": (1, 1), "bad_options": (2, 2), "frame_rule": (0, 0), "window_frames": (2, 3),
    "popup_grabs": (2, 2), "popup_parents": (1, 1), "control_file": (1, 2), "display_props": (1, 1), "faults": (1, 1), "scale_after": (15, 15),
    # T983: on a hosted arm64 runner (gh-51415848365).
    "own_size": (2, 2),
    # T879: on a hosted arm64 runner (gh-51373118699).
    "bar_menus": (20, 20),
    # T563: 10.3 s pixman, 16.0 s gles on run 51350580473 (five compositors,
    # and two more on gles; most of it pictures decoded).
    "corners_any": (11, 17),
    # T796: the time of run 51424252725 without what its failures waited.
    "buffer_format": (2, 2),
    # T377, T563: 12.0 s pixman, 12.7 s gles on the same run; the surface left
    # out of the scene and the third stack since, about 8 s (4.2 of them waits).
    "corners_review": (20, 21),
    # 19.6 s pixman, 24.8 s gles on a runner (three scenes, most of it frames timed).
    "crowds": (20, 25),
    "outermost": (6, 6),
    # T530, T563: 35.5 s pixman, 35.6 s gles on the same run; the lists'
    # bounds since, about 2 s.
    "materials": (38, 38),
    # T812: about 2 s on either renderer on the remote build machine but for
    # its waits, one and a half times that for a runner.
    "dark_fallback": (3, 3),
    "surface_parents": (1, 1),
    # T816: 39.1 s pixman, 35.0 s gles on a runner (three compositors).
    "fills": (39, 35),
    # T816 with T810: 4.6 s pixman, 5.7 s gles on a runner (three compositors, two windows each).
    "fill_wallpaper": (5, 6),
    # T369, T449: not yet measured on a runner; 2.4 s on an arm64 build machine, both renderers.
    "scrolling": (3, 3),
    # T755: 10.6 and 34.3 s pixman, 10.5 and 34.3 s gles on run 51354134611.
    "toolkits": (11, 11),
    "glides": (34, 34),
    # T370: not yet measured on a runner; 0.1 s on an arm64 build machine.
    "touchpad": (1, 1),
    # T449: not yet measured on a runner; 5.0 s on an arm64 build machine.
    "holds": (6, 6),
    # T1025: 5.4 s on a hosted arm64 runner (gh-51433243562), both renderers.
    "pinches": (6, 6),
    # T431: not yet measured on a runner.
    "desktop_corners": (8, 10),
    # T810: 18.8 s pixman, 19.1 s gles on run 51344104038.
    "wallpaper": (19, 19),
    # T588: not yet measured; a hundred rounds of a client each.
    "unreadable": (39, 21),
    "focus_feed": (8, 8),
    # T609: not yet measured on a runner; 6 s, 9 s and 4 s on an
    # arm64 build machine.
    "connections": (7, 7),
    "buffers_held": (8, 8),
    "sandboxed": (3, 3), "copied_types": (2, 2),
    "callback_times": (4, 4),
    # T764: 15.8 s with each renderer on the remote build machine (7 s of it
    # fixed waits), 16.0 s at 2 CPUs; not yet measured on a runner.
    "nobody_there": (17, 17),
    # T868: 12.3 s with each renderer on a hosted arm64 runner.
    "kept_awake": (13, 13),
    # T560: 2.1 s pixman, 2.1 s gles on run 51150798927.
    "desktop_press": (3, 3),
    # T511: 15.1 s pixman, 15.2 s gles on an arm64 build machine (one wait of 3.2 s in it).
    "activation": (33, 32), "dialogs": (25, 3),
    # T555: 14.6 s pixman, 14.7 s gles on the remote build machine with the
    # readings' checks (6.5 s of it fixed waits); not yet measured on a runner.
    "system_keys": (15, 15),
    "focus_after_menu": (8, 8),
    # T769: 18.1 s pixman, 17.0 s gles on run 51365974317, two clients more since.
    "popup_exit": (21, 22),
    # T583, T683: 20.3 s pixman, 20.4 s gles on the remote build machine,
    # the same at 2 CPUs; not yet measured on a runner.
    "popup_keyboard": (22, 22),
    # T448: measured on run 51007547152 (16.5 s pixman, 16.7 s gles).
    "corner_grips": (17, 17),
    # T451: 22.3 s pixman on run 51265318314; the rule draws nothing, so it
    # returns at once with gles.
    "window_align": (23, 0),
    # T448, second round: 47.9 s pixman, 48.6 s gles on run 51032730457; the
    # tint's three pictures a scale since, about a second in all.
    "grip_band": (50, 50),
    # T478: run by the touchpad job only (ASKED); not yet measured on a
    # runner: 5.1 s with each renderer on the remote build machine (two
    # replays of a 2.3 s trace, and a compositor's start).
    "touchpad_replay": (8, 8),
}
DEFAULT_SECONDS = 15
SHARD_TOTAL = [0]


def warm_up(renderer, target, work):
    """Not a check (T365): a compositor started and stopped on this renderer,
    with a window drawn and a picture taken, so that the first step to run on
    it does not pay the renderer's first start in its own timings (on a
    runner, llvmpipe's first start took 3.7 s to ready and 200 ms to a first
    frame, and failed a 50 ms check). In one order, `run` first, the steps had
    this without asking; in parts, any step can come first.

    Then a background over the whole output, as `layer_first` maps it (T380):
    on llvmpipe, the first frame with a buffer that covers the whole output
    compiles a variant of its own (25 ms on a build machine, about 68 on a
    runner, where layer_first bounds the frame at 50), which a window does not
    pay. Mesa keeps it in its shader cache, which each step starts from (main)."""
    rt = os.path.join(work, renderer + "-warm-up")
    os.mkdir(rt, 0o700)
    t0 = time.monotonic()
    sock = os.path.join(rt, "probe.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(sock)
    listener.listen(4)
    probe = os.path.join(target, "examples", "probe-client")
    comp, ctl, cenv, log = start(renderer, target, rt, "wayland-warm", None, ("--shell", f"{probe} --connect {sock}"))
    client, sh = None, None
    try:
        sh = ShellProbe(listener)
        client = subprocess.Popen(
            [os.path.join(target, "examples", "test-client"), "64", "64", "336699", "warm-up"],
            env=cenv, stdout=subprocess.DEVNULL)
        wait_for(lambda: any(w["mapped"] for w in ask(ctl, {"cmd": "windows"})["windows"]))
        ask(ctl, {"cmd": "picture"})
        sh("layer bg background 0 0 202020 anchor=tblr first")
        sh("layer-first 1000 1 1")
        ask(ctl, {"cmd": "picture"})
    except Exception as e:
        print(f"    NOTE warm-up {renderer}: {e!r}", flush=True)
    finally:
        if client:
            client.terminate()
            client.wait(5)
        if sh:
            sh.close()
        stop(comp, log)
        listener.close()
    print(f"--- warm-up {renderer}: {time.monotonic() - t0:.1f} s (not a check)", flush=True)


def shard_of(units, spec):
    """The K-th of N parts of the (renderer, step) pairs, by spec "K/N". Every
    pair is put in exactly one part: the longest first, each into the part
    with the least time so far; the parts are then numbered from the shortest
    (the workflow's first job also runs the unit tests and clippy). A part
    runs its pairs in the usual order."""
    k, n = (int(v) for v in spec.split("/"))
    assert 1 <= k <= n, f"--shard {spec}: K from 1 to N"

    def secs(i):
        r, step = units[i]
        known = STEP_SECONDS.get(step.__name__)
        return known[r == "gles"] if known else DEFAULT_SECONDS
    parts = [[0, []] for _ in range(n)]
    for i in sorted(range(len(units)), key=lambda i: -secs(i)):
        part = min(parts, key=lambda p: p[0])
        part[0] += secs(i)
        part[1].append(i)
    parts.sort(key=lambda p: (p[0], min(p[1], default=0)))
    mine = sorted(parts[k - 1][1])
    SHARD_TOTAL[0] = len(units)
    unknown = sorted({s.__name__ for _, s in units if s.__name__ not in STEP_SECONDS})
    print(f"--- shard {spec}: {len(mine)} of {len(units)} steps, about {parts[k - 1][0]} s by the measured times "
          f"(the parts: {', '.join(str(p[0]) for p in parts)} s): "
          + ", ".join(f"{units[i][0] or 'any'} {units[i][1].__name__}" for i in mine), flush=True)
    if unknown:
        print(f"    NOTE no measured time for {', '.join(unknown)}: counted as {DEFAULT_SECONDS} s each (STEP_SECONDS)", flush=True)
    return [units[i] for i in mine]


def main():
    watch_unseen()
    ap = argparse.ArgumentParser()
    ap.add_argument("--renderer", default="all", choices=["pixman", "gles", "all"])
    ap.add_argument("--target", default=os.environ.get("CARGO_TARGET_DIR", "target") + "/checked")
    ap.add_argument("--only", help="some steps, by name (comma-separated), for a quick local run")
    ap.add_argument("--shard", help="K/N: run the K-th of N parts of the steps (the workflow's jobs)")
    ap.add_argument("--pictures", help="a folder to keep pictures to look at in (fill_wallpaper)")
    ap.add_argument("--touchpad-target", help="where desktop/touchpad's tools are built (touchpad_replay)")
    a = ap.parse_args()
    steps = [run, protocol, popup_grabs, popup_parents, surface_parents, shell, layer_first, callback_times, cascade, session_ready, stage1, painter, painter_front, window_frames, server_frames, shapes, dark_fallback, corner_grips, window_align, grip_band, shape_review, modes, stuck, first_place, own_size, first_click, lesser, control_file, display_props, shadow_reach, buffer_format, corners_any, corners_review, crowds, outermost, cursors, cursor_pictures, scrolling, toolkits, glides, holds, pinches, touchpad, desktop_corners, wallpaper, focus_feed, desktop_press, activation, dialogs, system_keys, focus_after_menu, popup_keyboard, bar_menus, pieces, pieces_review, faults, scales, scale_ways, scale_review, scale_follow, scale_follow_review, scale_after, scale_cost, materials, fills, popup_exit, fill_wallpaper, unreadable, connections, buffers_held, sandboxed, copied_types, nobody_there, kept_awake]
    if a.touchpad_target:
        TOUCHPAD_TARGET[0] = a.touchpad_target
    if a.pictures:
        os.makedirs(a.pictures, exist_ok=True)
        PICTURES[0] = a.pictures
    if a.only:
        steps = [f for f in steps + ASKED if f.__name__ in a.only.split(",")]
    renderers = ["pixman", "gles"] if a.renderer == "all" else [a.renderer]
    units = ([] if a.only else [(None, bad_options), (None, frame_rule)]) + [(r, s) for r in renderers for s in steps]
    if a.shard:
        units = shard_of(units, a.shard)
    # Where each step's time goes (T365): its sleeps (fixed ones, and the
    # pauses of wait_for's polling) and the decoding of pictures, counted
    # here and printed with the step; a sorted summary at the end.
    real_sleep, times, failed_in = time.sleep, [], []

    def counted_sleep(s):
        SLEPT["poll" if sys._getframe(1).f_code.co_name == "wait_for" else "fixed"] += s
        real_sleep(s)
    time.sleep = counted_sleep
    with tempfile.TemporaryDirectory(prefix="rouge-compositor-check-") as work:
        # Each step starts from Mesa's shader cache as the warm-up of its
        # renderer left it, a copy of its own, and from nothing an earlier step
        # compiled (T380): so the order of the steps, which the parts change
        # whenever a step is added, cannot change a step's timings, and a step
        # that passes here passes wherever it comes in a part.
        warmed = {}
        for i, (r, step) in enumerate(units):
            if r and r not in warmed:
                warmed[r] = os.path.join(work, f"mesa-{r}-warm-up")
                os.environ["MESA_SHADER_CACHE_DIR"] = warmed[r]
                warm_up(r, a.target, work)
            cache = os.path.join(work, f"mesa-step-{i}")
            if r and os.path.isdir(warmed[r]):
                shutil.copytree(warmed[r], cache)
            os.environ["MESA_SHADER_CACHE_DIR"] = cache
            print(f"--- step {r or 'any'} {step.__name__}", flush=True)
            SLEPT.update(fixed=0.0, poll=0.0)
            DECODED.update(n=0, s=0.0)
            n0, t0 = len(failures), time.monotonic()
            step(r, a.target, work) if r else step(a.target)
            # What the step left is finalized now, so that a traceback from
            # it is counted in this step (watch_unseen).
            gc.collect()
            shutil.rmtree(cache, ignore_errors=True)
            t = (time.monotonic() - t0, r or "any", step.__name__, SLEPT["fixed"], SLEPT["poll"], DECODED["n"], DECODED["s"])
            times.append(t)
            if len(failures) > n0:
                failed_in.append(f"{t[1]} {step.__name__} ({len(failures) - n0})")
            print(f"--- step {t[1]} {step.__name__}: {t[0]:.1f} s (fixed sleeps {t[3]:.1f} s, polling pauses {t[4]:.1f} s, "
                  f"{t[5]} pictures decoded in {t[6]:.1f} s), {len(failures) - n0} failed", flush=True)
    time.sleep = real_sleep
    print("--- step times, slowest first (seconds: total, fixed sleeps, polling pauses, pictures decoded, decoding)", flush=True)
    for t in sorted(times, reverse=True):
        print(f"    {t[0]:6.1f} {t[3]:6.1f} {t[4]:6.1f} {t[5]:5d} {t[6]:6.1f}  {t[1]} {t[2]}", flush=True)
    if failed_in:
        print("--- failed in: " + ", ".join(failed_in), flush=True)
    if a.shard:
        print(f"--- shard {a.shard}: ran {len(times)} of {SHARD_TOTAL[0]} steps", flush=True)
    print(f"{'FAIL' if failures else 'PASS'}: {len(failures)} failed", flush=True)
    sys.exit(1 if failures else 0)


if __name__ == "__main__":
    main()
