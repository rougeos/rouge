#!/usr/bin/env python3
"""A program with one window of its own, which gives out the window's handle (xdg-foreign v2) for an app's Save
to name as its parent. Speaks Wayland by hand: the image has no toolkit for it. Writes the handle to argv[1]."""
import array
import os
import socket
import struct
import sys
import tempfile

W, H = 520, 360
s = socket.socket(socket.AF_UNIX)
s.connect(os.path.join(os.environ["XDG_RUNTIME_DIR"], os.environ.get("WAYLAND_DISPLAY", "wayland-1")))
last = [1]


def new():
    last[0] += 1
    return last[0]


def text(v):
    b = v.encode() + b"\0"
    return struct.pack("=I", len(b)) + b + b"\0" * (-len(b) % 4)


def send(obj, op, body=b"", fd=None):
    msg = struct.pack("=II", obj, (8 + len(body)) << 16 | op) + body
    if fd is None:
        s.sendall(msg)
    else:
        s.sendmsg([msg], [(socket.SOL_SOCKET, socket.SCM_RIGHTS, array.array("i", [fd]))])


u = lambda *v: struct.pack("=%dI" % len(v), *v)
registry, done = new(), None
send(1, 1, u(registry))
done = new()
send(1, 0, u(done))
found, buf = {}, b""
ids = {}


def events():
    global buf
    while True:
        while len(buf) >= 8:
            obj, word = struct.unpack("=II", buf[:8])
            size, op = word >> 16, word & 0xFFFF
            if len(buf) < size:
                break
            body, buf = buf[8:size], buf[size:]
            yield obj, op, body
        got = s.recv(4096)
        if not got:
            sys.exit("the desktop closed the connection")
        buf += got


stream = events()
for obj, op, body in stream:
    if obj == registry and op == 0:
        name, n = struct.unpack("=II", body[:8])
        found[body[8:8 + n - 1].decode()] = (name, struct.unpack("=I", body[-4:])[0])
    elif obj == done:
        break


def bind(interface, version):
    i = new()
    send(registry, 0, u(found[interface][0]) + text(interface) + u(min(version, found[interface][1]), i))
    return i


compositor, shm, base, exporter = bind("wl_compositor", 4), bind("wl_shm", 1), bind("xdg_wm_base", 2), bind("zxdg_exporter_v2", 1)
surface, xdg, top = new(), new(), new()
send(compositor, 0, u(surface))
send(base, 2, u(xdg, surface))
send(xdg, 1, u(top))
send(top, 2, text("Caller with a window"))
send(surface, 6)
size = W * H * 4
fd = os.memfd_create("window")
os.write(fd, b"\x60\xa0\x40\xff" * (W * H))
pool, buffer = new(), new()
send(shm, 0, u(pool, size), fd=fd)
send(pool, 0, u(buffer, 0, W, H, W * 4, 1))
exported = None
for obj, op, body in stream:
    if obj == 1 and op == 0:
        sys.exit("protocol error %r" % body)
    if obj == base and op == 0:
        send(base, 3, body)
    elif obj == xdg and op == 0:
        send(xdg, 4, body)
        send(surface, 1, u(buffer, 0, 0))
        send(surface, 2, struct.pack("=iiii", 0, 0, W, H))
        send(surface, 6)
        if exported is None:
            exported = new()
            send(exporter, 1, u(exported, surface))
    elif obj == exported and op == 0:
        n = struct.unpack("=I", body[:4])[0]
        with open(sys.argv[1], "w") as f:
            f.write(body[4:4 + n - 1].decode())
