#!/usr/bin/env python3
"""Guest side of G7's step on the launcher (T972): what our compositor says of
the launcher's panel and of the windows, in one line of JSON.

    launcher-guest.py       as the signed-in user, XDG_RUNTIME_DIR set

{"launcher": its answer to `launcher`, "windows": id, app_id, focused, active,
sandbox of each}, or {"error": why it could not be read}. The keys are pressed from
outside, on the machine's own keyboard (os/tests/integrity.py, launcher_steps).
"""
import json
import os
import socket


def ask(path, cmd):
    s = socket.socket(socket.AF_UNIX)
    s.settimeout(10)
    s.connect(path)
    s.sendall(json.dumps({"cmd": cmd}).encode() + b"\n")
    d = b""
    while not d.endswith(b"\n"):
        c = s.recv(65536)
        if not c:
            break
        d += c
    return json.loads(d)[cmd]


try:
    rt = os.environ["XDG_RUNTIME_DIR"]
    control = os.path.join(rt, sorted(n for n in os.listdir(rt) if n.endswith(".control"))[0])
    print(json.dumps({"launcher": ask(control, "launcher"),
                      "windows": [{k: w.get(k) for k in ("id", "app_id", "focused", "active", "sandbox")} for w in ask(control, "windows")]}))
except Exception as e:  # noqa: BLE001
    print(json.dumps({"error": f"{type(e).__name__}: {e}"}))
