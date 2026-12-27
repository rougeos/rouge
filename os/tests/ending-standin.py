#!/usr/bin/env python3
"""A stand-in for the compositor's session socket (integrity test LV3).

    ending-standin.py MODE SOCKET LOG

MODE: answer (the reply the compositor gives), silent (none), junk (no
Varlink), flood (bytes without end), close (the connection closed at once);
gone leaves a socket that nobody listens on; file and link put at the socket's
place a plain file, or a link to a socket that answers. LOG/called gets "milliseconds uid" at each connection.
"""
import os
import socket
import struct
import sys
import threading
import time

mode, path, log = sys.argv[1:4]


def serve(c):
    uid = struct.unpack("3i", c.getsockopt(socket.SOL_SOCKET, socket.SO_PEERCRED, 12))[1]
    with open(f"{log}/called", "a") as f:
        f.write(f"{time.time_ns() // 1_000_000} {uid}\n")
    try:
        if mode == "close":
            return
        c.recv(4096)
        if mode == "junk":
            c.sendall(b"no, not at all\0")
        elif mode == "flood":
            while True:
                c.sendall(b"x" * 65536)
        elif mode != "silent":
            c.sendall(b'{"parameters":{}}\0')
        time.sleep(3600)
    except OSError:
        pass


os.makedirs(os.path.dirname(path), mode=0o700, exist_ok=True)
if os.path.lexists(path):
    os.unlink(path)
listener = socket.socket(socket.AF_UNIX)
if mode == "file":
    open(path, "w").close()
    listener.bind(path + ".other")
elif mode == "link":
    listener.bind(path + ".other")
    os.symlink(path + ".other", path)
else:
    listener.bind(path)
listener.listen()
if mode == "gone":
    listener.close()
open(f"{log}/ready", "w").close()
if mode == "gone":
    sys.exit()
while True:
    threading.Thread(target=serve, args=(listener.accept()[0],), daemon=True).start()
