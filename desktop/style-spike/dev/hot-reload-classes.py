#!/usr/bin/env python3
"""Time class-string edits under `dx serve` (run inside the machine, in the session).

Edits the `title` heading's class in crates/style-demo/src/screen.rs and polls the app's
semantic tree (agent socket) every 20 ms until the heading's height matches the new class:

  existing: text-3xl -> text-xl   (text-xl is already in the stylesheet: 28 px line box)
  new:      text-3xl -> text-5xl  (not in the stylesheet: 48 px; needs regeneration)

Each edit is reverted and the revert timed too.

  dev/hot-reload-classes.py SCREEN_RS [--repeat N] [--only existing|new] [--timeout S]
"""
import argparse
import json
import os
import socket
import time

SOCK = os.environ.get("ROUGE_AGENT_SOCKET", "/tmp/dx-session/agent.sock")
ORIG = 'h1 { id: "title", class: "text-3xl font-bold tracking-tight"'
CASES = {
    # name: (new class, expected line-box height in px, tolerance)
    "existing": ("text-xl", 28),
    "new": ("text-5xl", 48),
}
ORIG_H = 36  # text-3xl: 1.875rem with line-height 2.25rem


def title_height():
    try:
        s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        s.settimeout(2)
        s.connect(SOCK)
        s.sendall(b'{"cmd":"tree"}\n')
        buf = b""
        while not buf.endswith(b"\n"):
            c = s.recv(1 << 20)
            if not c:
                break
            buf += c
        s.close()
        stack = json.loads(buf)["tree"]
        while stack:
            n = stack.pop()
            if n.get("id") == "title":
                return n["bounds"][3]
            stack.extend(n.get("children", []))
    except (OSError, ValueError, KeyError):
        return None


def wait_height(h, timeout):
    t0 = time.monotonic()
    while time.monotonic() - t0 < timeout:
        cur = title_height()
        if cur is not None and abs(cur - h) < 1.5:
            return time.monotonic() - t0
        time.sleep(0.02)
    return None


def edit(path, old, new):
    src = open(path).read()
    assert old in src, f"pattern not found: {old}"
    open(path, "w").write(src.replace(old, new))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("screen")
    ap.add_argument("--repeat", type=int, default=3)
    ap.add_argument("--only")
    ap.add_argument("--timeout", type=float, default=30)
    a = ap.parse_args()
    print(f"load average: {os.getloadavg()}")
    print(f"start height: {title_height()}")
    for r in range(a.repeat):
        for name, (cls, h) in CASES.items():
            if a.only and name != a.only:
                continue
            new = ORIG.replace("text-3xl", cls)
            edit(a.screen, ORIG, new)
            t = wait_height(h, a.timeout)
            print(f"round {r + 1} {name:8} edit   -> {cls:9} {'%.3f s' % t if t is not None else 'NOT SEEN (%s px)' % title_height()}", flush=True)
            edit(a.screen, new, ORIG)
            t = wait_height(ORIG_H, a.timeout)
            print(f"round {r + 1} {name:8} revert -> text-3xl  {'%.3f s' % t if t is not None else 'NOT SEEN (%s px)' % title_height()}", flush=True)
            time.sleep(1.0)
    print(f"load average: {os.getloadavg()}")


if __name__ == "__main__":
    main()
