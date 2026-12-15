#!/usr/bin/env python3
"""Minimal client for Rune's inspect socket (newline-delimited JSON-RPC 2.0 over a Unix socket),
which a `tooling` build opens with `--inspect-socket PATH`.

    dev/rune_inspect.py SOCKET METHOD ['{"json": "params"}']
"""
import json, socket, sys, time


def call(path, method, params=None, timeout=20):
    s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    s.settimeout(timeout)
    s.connect(path)
    req = {"jsonrpc": "2.0", "id": 1, "method": method}
    if params is not None:
        req["params"] = params
    t0 = time.monotonic()
    s.sendall((json.dumps(req) + "\n").encode())
    buf = b""
    while b"\n" not in buf:
        c = s.recv(1 << 20)
        if not c:
            break
        buf += c
    s.close()
    return json.loads(buf.split(b"\n", 1)[0]), (time.monotonic() - t0) * 1000


if __name__ == "__main__":
    params = json.loads(sys.argv[3]) if len(sys.argv) > 3 else None
    r, ms = call(sys.argv[1], sys.argv[2], params)
    print(json.dumps(r, ensure_ascii=False)[:20000])
    print(f"# {ms:.1f} ms", file=sys.stderr)
