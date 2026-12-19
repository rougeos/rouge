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

Usage (from desktop/compositor, after `cargo build --release --examples`):

    python3 -I test/headless-check.py [--renderer pixman|gles|all] [--target DIR]

Exits 0 when every step passes; prints PASS or FAIL lines as it goes.
"""
import argparse
import json
import os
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

failures = []


def check(ok, what):
    print(("PASS " if ok else "FAIL ") + what, flush=True)
    if not ok:
        failures.append(what)
    return ok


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
    raw = zlib.decompress(idat)
    stride, bpp = w * 4, 4
    rows, prev, i = [], bytearray(stride), 0
    for _ in range(h):
        f, line = raw[i], bytearray(raw[i + 1:i + 1 + stride])
        i += 1 + stride
        for x in range(stride):
            a = line[x - bpp] if x >= bpp else 0
            b = prev[x]
            c = prev[x - bpp] if x >= bpp else 0
            if f == 1:
                line[x] = (line[x] + a) & 255
            elif f == 2:
                line[x] = (line[x] + b) & 255
            elif f == 3:
                line[x] = (line[x] + (a + b) // 2) & 255
            elif f == 4:
                p = a + b - c
                pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
                line[x] = (line[x] + (a if pa <= pb and pa <= pc else b if pb <= pc else c)) & 255
        rows.append(bytes(line))
        prev = line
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
         "--renderer", renderer, "--socket", "wayland-check", "--control"],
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
        cenv = dict(env, WAYLAND_DISPLAY="wayland-check")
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
        check(got >= 20, f"{renderer}: with a stalled reader, the animated window got {got} frame callbacks in about 1 s")

        # The stalled client is dropped once it has read nothing for 2 s;
        # then its socket ends after what was already in flight.
        time.sleep(3.0)
        hog.settimeout(2)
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


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--renderer", default="all", choices=["pixman", "gles", "all"])
    ap.add_argument("--target", default=os.environ.get("CARGO_TARGET_DIR", "target") + "/release")
    a = ap.parse_args()
    with tempfile.TemporaryDirectory(prefix="rouge-compositor-check-") as work:
        for r in (["pixman", "gles"] if a.renderer == "all" else [a.renderer]):
            run(r, a.target, work)
    print(f"{'FAIL' if failures else 'PASS'}: {len(failures)} failed", flush=True)
    sys.exit(1 if failures else 0)


if __name__ == "__main__":
    main()
