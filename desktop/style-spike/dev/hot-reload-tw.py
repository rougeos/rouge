#!/usr/bin/env python3
"""Time an edit inside tw!("...") under `dx serve`, and show what a typo does.

The subtitle's class goes text-sm -> text-lg (20 px -> 28 px line box) and back; the class
is inside a macro, so dx cannot template-reload it and hot-patches (recompiles) instead.
Then a typo (text-mutd) is saved and dx's log is checked for the compile error.

  dev/hot-reload-tw.py SCREEN_RS DX_LOG [--repeat N]
"""
import argparse
import json
import os
import re
import socket
import time

SOCK = os.environ.get("ROUGE_AGENT_SOCKET", "/tmp/dx-session/agent.sock")
ORIG = 'tw!("text-sm text-muted")'


def height(id_):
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
            if n.get("id") == id_:
                return n["bounds"][3]
            stack.extend(n.get("children", []))
    except (OSError, ValueError, KeyError):
        return None


def wait(h, timeout=60):
    t0 = time.monotonic()
    while time.monotonic() - t0 < timeout:
        cur = height("subtitle")
        if cur is not None and abs(cur - h) < 1.5:
            return time.monotonic() - t0
        time.sleep(0.05)
    return None


def swap(path, a, b):
    s = open(path).read()
    assert a in s
    open(path, "w").write(s.replace(a, b))


ap = argparse.ArgumentParser()
ap.add_argument("screen")
ap.add_argument("log")
ap.add_argument("--repeat", type=int, default=3)
a = ap.parse_args()
print(f"load average: {os.getloadavg()}")
for r in range(a.repeat):
    new = ORIG.replace("text-sm", "text-lg")
    swap(a.screen, ORIG, new)
    t = wait(28)
    print(f"round {r + 1} tw! edit   text-sm -> text-lg  {'%.2f s' % t if t else 'NOT SEEN'}", flush=True)
    swap(a.screen, new, ORIG)
    t = wait(20)
    print(f"round {r + 1} tw! revert text-lg -> text-sm  {'%.2f s' % t if t else 'NOT SEEN'}", flush=True)
    time.sleep(2)

# Typo: expect a compile error in dx's log, and the app to keep running.
size = os.path.getsize(a.log)
typo = ORIG.replace("text-muted", "text-mutd")
swap(a.screen, ORIG, typo)
t0 = time.monotonic()
err = None
while time.monotonic() - t0 < 90 and not err:
    time.sleep(0.5)
    with open(a.log, errors="replace") as f:
        f.seek(size)
        tail = re.sub(r"\x1b\[[0-9;]*m", "", f.read())
    m = re.search(r"unknown utility class[^\n]*", tail)
    if m:
        err = m.group(0)
print(f"typo: {'error after %.1f s: %s' % (time.monotonic() - t0, err) if err else 'no error seen'}")
print(f"app still running, subtitle height {height('subtitle')}")
swap(a.screen, typo, ORIG)
print(f"load average: {os.getloadavg()}")
