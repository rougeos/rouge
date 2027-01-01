"""What the image 40 scenarios begin with, and how they read Preview and dialogs."""
import json
import struct
import time
import zlib

from steps import *  # noqa: F401,F403
from start import start

PREVIEW = "com.rougeos.Preview"
OUT_DIR = [None]


def begin(d, out):
    OUT_DIR[0] = out
    s = Steps(start(d).d)
    print("booted", d.call("root", "bootc status --format json 2>/dev/null | head -c 1500; echo; head -3 /etc/os-release")["out"], flush=True)
    return s


def windows(u, app):
    return sorted((w for w in u["windows"] if w["app_id"] == app), key=lambda w: w["id"])


def surfaces(u, app):
    return u["surfaces"][app]


def words(nodes):
    return [str(n[2]) for n in nodes if n[2]]


def bar(u):
    return [n[2] for n in u["shell"] or [] if (n[0] or "").startswith("menu-bar-app-menu-")]


def shell_words(u):
    return [str(n[2]) for n in u["shell"] or [] if n[2] and (n[1] in ("dialog", "alertdialog", "alert", "status") or "open" in str(n[2]).lower())]


def pixels(p, name, colour):
    """Takes a picture and counts the pixels within 12 of COLOUR."""
    p.d.shot(name)
    data = open(f"{OUT_DIR[0]}/{name}.png", "rb").read()
    w, h = struct.unpack(">II", data[16:24])
    at, idat = 8, b""
    while at < len(data):
        n = struct.unpack(">I", data[at:at + 4])[0]
        if data[at + 4:at + 8] == b"IDAT":
            idat += data[at + 8:at + 8 + n]
        at += 12 + n
    raw = zlib.decompress(idat)
    line = w * 3 + 1
    count = 0
    for y in range(0, h, 2):
        row = raw[y * line + 1:(y + 1) * line]
        for x in range(0, w * 3, 6):
            if all(abs(row[x + i] - colour[i]) <= 12 for i in range(3)):
                count += 1
    return count
