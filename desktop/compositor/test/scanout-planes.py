"""Which buffers the card's planes show, as the card says it (test/scanout-check.py).

`scanout-planes.py CARD OUT STOP`: a line a sample to OUT, each with its time (CLOCK_MONOTONIC)
and the dma-buf inode of every lit plane's framebuffer, until the file STOP is there or two
minutes have gone. As root: what a framebuffer holds is told to root alone. Only reads.
"""

import ctypes as C
import fcntl
import json
import os
import sys
import time


def request(direction, nr, size):
    return (direction << 30) | (size << 16) | (ord("d") << 8) | nr


def ioc(fd, direction, nr, s):
    fcntl.ioctl(fd, request(direction, nr, C.sizeof(s)), s)
    return s


class Cap(C.Structure):
    _fields_ = [("cap", C.c_uint64), ("value", C.c_uint64)]


class Planes(C.Structure):
    _fields_ = [("ptr", C.c_uint64), ("count", C.c_uint32)]


class Plane(C.Structure):
    _fields_ = [(n, C.c_uint32) for n in ("id", "crtc", "fb", "crtcs", "gamma", "formats")] + [("ptr", C.c_uint64)]


class Fb(C.Structure):
    _fields_ = [(n, C.c_uint32) for n in ("id", "w", "h", "format", "flags")] + [
        ("handles", C.c_uint32 * 4), ("pitches", C.c_uint32 * 4), ("offsets", C.c_uint32 * 4), ("modifier", C.c_uint64 * 4)]


class Prime(C.Structure):
    _fields_ = [("handle", C.c_uint32), ("flags", C.c_uint32), ("fd", C.c_int32)]


class Close(C.Structure):
    _fields_ = [("handle", C.c_uint32), ("pad", C.c_uint32)]


def shown(card):
    r = ioc(card, 3, 0xB5, Planes())
    ids = (C.c_uint32 * r.count)()
    r.ptr = C.addressof(ids)
    ioc(card, 3, 0xB5, r)
    inodes = []
    for i in ids:
        p = ioc(card, 3, 0xB6, Plane(id=i))
        if not p.fb:
            continue
        try:
            f = ioc(card, 3, 0xCE, Fb(id=p.fb))
            q = ioc(card, 3, 0x2D, Prime(f.handles[0], os.O_CLOEXEC, -1))
            inodes.append(os.fstat(q.fd).st_ino)
            os.close(q.fd)
            ioc(card, 1, 0x09, Close(f.handles[0], 0))
        except OSError:
            continue  # the framebuffer went between the two questions
    return inodes


def main():
    card = os.open(sys.argv[1], os.O_RDWR)
    ioc(card, 1, 0x0D, Cap(2, 1))  # every plane is listed, the screen's own and the pointer's too
    end = time.monotonic() + 120
    with open(sys.argv[2], "w") as out:
        while time.monotonic() < end and not os.path.exists(sys.argv[3]):
            before = time.monotonic()
            inodes = shown(card)
            out.write(json.dumps({"t": before, "inodes": inodes}) + "\n")
            out.flush()
            time.sleep(0.005)


main()
