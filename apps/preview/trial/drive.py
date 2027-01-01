#!/usr/bin/env python3
"""The machine's keyboard, pointer and screen through QEMU's QMP socket (T103).

    drive.py SOCKET key CODE...          the keys go down in order and come up in the other
    drive.py SOCKET click X Y [times]    at a point of the 1280x800 screen
    drive.py SOCKET type WORDS
    drive.py SOCKET shot FILE.png
"""
import json
import os
import socket
import struct
import sys
import time
import zlib

SCREEN = (1280, 800)


def qmp(path, *commands):
    s = socket.socket(socket.AF_UNIX)
    s.settimeout(60)
    s.connect(path)
    f = s.makefile("rw")
    f.readline()
    for name, arguments in [("qmp_capabilities", {}), *commands]:
        f.write(json.dumps({"execute": name, "arguments": arguments}) + "\n")
        f.flush()
        while True:
            said = json.loads(f.readline())
            if "error" in said:
                raise RuntimeError(f"{name}: {said['error']}")
            if "return" in said:
                break
        time.sleep(0.03)
    s.close()


def key(path, *codes):
    events = lambda down, order: ("input-send-event", {"events": [
        {"type": "key", "data": {"down": down, "key": {"type": "qcode", "data": c}}} for c in order]})
    qmp(path, events(True, codes), events(False, codes[::-1]))


def move(path, x, y):
    qmp(path, ("input-send-event", {"events": [
        {"type": "abs", "data": {"axis": axis, "value": int(at * 32767 / size)}}
        for axis, at, size in (("x", x, SCREEN[0]), ("y", y, SCREEN[1]))]}))


def click(path, x, y, times=1):
    move(path, x, y)
    for _ in range(times):
        for down in (True, False):
            qmp(path, ("input-send-event", {"events": [{"type": "btn", "data": {"down": down, "button": "left"}}]}))


def typed(path, words):
    for c in words:
        key(path, *(("shift", c.lower()) if c.isupper() else ({" ": "spc", "-": "minus", ".": "dot", "/": "slash"}.get(c, c),)))


def shot(path, out):
    ppm = os.path.abspath(out) + ".ppm"
    qmp(path, ("screendump", {"filename": ppm}))
    with open(ppm, "rb") as f:
        data = f.read()
    os.unlink(ppm)
    words, at = [], 0
    while len(words) < 4:
        while data[at] in b" \t\r\n":
            at += 1
        start = at
        while data[at] not in b" \t\r\n":
            at += 1
        words.append(data[start:at])
    w, h = int(words[1]), int(words[2])
    pixels = data[at + 1:]
    rows = b"".join(b"\0" + pixels[y * w * 3:(y + 1) * w * 3] for y in range(h))
    chunk = lambda name, body: struct.pack(">I", len(body)) + name + body + struct.pack(">I", zlib.crc32(name + body) & 0xffffffff)
    with open(out, "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0))
                + chunk(b"IDAT", zlib.compress(rows)) + chunk(b"IEND", b""))


if __name__ == "__main__":
    sock, what, rest = sys.argv[1], sys.argv[2], sys.argv[3:]
    if what == "key":
        key(sock, *rest)
    elif what == "click":
        click(sock, *map(int, rest))
    elif what == "move":
        move(sock, *map(int, rest))
    elif what == "type":
        typed(sock, rest[0])
    elif what == "shot":
        shot(sock, rest[0])
    else:
        sys.exit("unknown")
