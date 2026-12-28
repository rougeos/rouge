"""Every picture that a virtual card shows, from before the compositor (test/early-check.py).

`early-reader.py CARD OUT STOP LIGHT RAW...`: as root, on a card (vkms) with one screen.

- LIGHT is a file WIDTHxHEIGHT.raw, or `-`. The screen is lit in that mode with that file's
  pixels, as the boot stub and the kernel leave it, and the card is let go. The buffer stays ours,
  so that it stays on the screen.
- Then, until the file STOP is there or a minute has gone, the screen's plane is read again and
  again: which buffer it has, and in which mode. A buffer that was not there at the last look is
  copied whole. As a real-time process, so that little comes between two looks.
- The kernel is the second witness: a probe on each commit that the compositor makes (a test is
  none), and one on each time that a mode is set. So a commit whose picture was not seen is known.

OUT is one JSON object: `looks` (from, to, buffer, mode), `pictures` (when, and what it is: the
RAW file of its size, `black`, `plain #rrggbb` or `other`), `commits` and `modes` (when). All times
are CLOCK_MONOTONIC. `other` has the color beside the middle too. The line `lit` on the standard output says that the reading has begun.
"""

import contextlib
import ctypes as C
import fcntl
import json
import mmap
import os
import re
import sys
import time

TRACING = "/sys/kernel/tracing"
OURS = f"{TRACING}/instances/rouge-early"
# The first of each that the kernel has. (A virtual card has had its own way to be switched on, and
# since about 6.18 the kernel's shared one.)
PROBES = {"early_commit": ["drm_atomic_helper_swap_state"], "early_mode": ["drm_crtc_vblank_atomic_enable", "vkms_crtc_atomic_enable"]}
XR24, AR24 = 0x34325258, 0x34325241
PICTURES = 60  # the most that are copied


def fields(kind, *names):
    return [(n, kind) for n in names]


class Mode(C.Structure):
    _fields_ = (fields(C.c_uint32, "clock") + fields(C.c_uint16, "w", "hs", "he", "ht", "hk", "h", "vs", "ve", "vt", "vk")
                + fields(C.c_uint32, "hz", "flags", "type") + [("name", C.c_char * 32)])


class Crtc(C.Structure):
    _fields_ = fields(C.c_uint64, "connectors") + fields(C.c_uint32, "count", "id", "fb", "x", "y", "gamma", "valid") + [("mode", Mode)]


class Resources(C.Structure):
    _fields_ = (fields(C.c_uint64, "fbs", "crtcs", "connectors", "encoders")
                + fields(C.c_uint32, "n_fbs", "n_crtcs", "n_connectors", "n_encoders", "w0", "w1", "h0", "h1"))


class Connector(C.Structure):
    _fields_ = (fields(C.c_uint64, "encoders", "modes", "props", "values")
                + fields(C.c_uint32, "n_modes", "n_props", "n_encoders", "encoder", "id", "type", "nth", "is_in", "mm_w", "mm_h", "pixel", "pad"))


class Cap(C.Structure):
    _fields_ = fields(C.c_uint64, "cap", "value")


class Planes(C.Structure):
    _fields_ = fields(C.c_uint64, "ptr") + fields(C.c_uint32, "count")


class Plane(C.Structure):
    _fields_ = fields(C.c_uint32, "id", "crtc", "fb", "crtcs", "gamma", "formats") + fields(C.c_uint64, "ptr")


class Fb(C.Structure):
    _fields_ = fields(C.c_uint32, "id", "w", "h", "format", "flags") + [
        ("handles", C.c_uint32 * 4), ("pitches", C.c_uint32 * 4), ("offsets", C.c_uint32 * 4), ("modifier", C.c_uint64 * 4)]


class Dumb(C.Structure):
    _fields_ = fields(C.c_uint32, "h", "w", "bpp", "flags", "handle", "pitch") + fields(C.c_uint64, "size")


class Map(C.Structure):
    _fields_ = fields(C.c_uint32, "handle", "pad") + fields(C.c_uint64, "offset")


class Close(C.Structure):
    _fields_ = fields(C.c_uint32, "handle", "pad")


def ask(fd, nr, s, direction=3):
    fcntl.ioctl(fd, (direction << 30) | (C.sizeof(s) << 16) | (ord("d") << 8) | nr, s)
    return s


def the_screen(card):
    """Its connector's id and modes, and its CRTC's id."""
    r = ask(card, 0xA0, Resources())
    crtcs, connectors = (C.c_uint32 * r.n_crtcs)(), (C.c_uint32 * r.n_connectors)()
    r = ask(card, 0xA0, Resources(crtcs=C.addressof(crtcs), connectors=C.addressof(connectors), n_crtcs=len(crtcs), n_connectors=len(connectors)))
    c = ask(card, 0xA7, Connector(id=connectors[0]))
    modes = (Mode * c.n_modes)()
    ask(card, 0xA7, Connector(id=connectors[0], modes=C.addressof(modes), n_modes=len(modes)))
    return connectors[0], list(modes), crtcs[0]


def memory(card, handle, size):
    return mmap.mmap(card, size, offset=ask(card, 0xB3, Map(handle=handle)).offset)


def light(card, path):
    w, h = map(int, re.fullmatch(r"(\d+)x(\d+)\.raw", os.path.basename(path)).groups())
    connector, modes, crtc = the_screen(card)
    mode = next(m for m in modes if (m.w, m.h) == (w, h))
    dumb = ask(card, 0xB2, Dumb(h=h, w=w, bpp=32))
    raw, px = open(path, "rb").read(), memory(card, dumb.handle, dumb.size)
    for y in range(h):
        px[y * dumb.pitch:y * dumb.pitch + w * 4] = raw[y * w * 4:(y + 1) * w * 4]
    fb = Fb(w=w, h=h, format=XR24)
    fb.handles[0], fb.pitches[0] = dumb.handle, dumb.pitch
    fb = ask(card, 0xB8, fb)
    ids = (C.c_uint32 * 1)(connector)
    ask(card, 0xA2, Crtc(connectors=C.addressof(ids), count=1, id=crtc, fb=fb.id, valid=1, mode=mode))


def copied(card, fb):
    """The buffer's format, size, bytes a row, and all its bytes."""
    f = ask(card, 0xCE, Fb(id=fb))
    m = memory(card, f.handles[0], f.pitches[0] * f.h)
    px = m[:]
    m.close()
    ask(card, 0x09, Close(handle=f.handles[0]), 1)
    return f.format, f.w, f.h, f.pitches[0], px


def what(picture, raws):
    if picture is None:
        return "unread"
    form, w, h, pitch, px = picture
    if form not in (XR24, AR24):
        return f"format {form:#x}"
    px = b"".join(px[y * pitch:y * pitch + w * 4] for y in range(h))
    # (The fourth byte of a pixel is not shown.)
    b, g, r = (px[i::4] for i in range(3))
    if raw := raws.get(f"{w}x{h}"):
        off = [x != y or v != z or n != k for x, y, v, z, n, k in zip(b, raw[0::4], g, raw[1::4], r, raw[2::4])]
        if not any(off):
            return "picture"
    else:
        off = []
    if len({*b}) == len({*g}) == len({*r}) == 1:
        return "black" if b[0] == g[0] == r[0] == 0 else f"plain #{r[0]:02x}{g[0]:02x}{b[0]:02x}"
    at = (h // 2) * w + w // 2 - 40  # beside the middle, where the pointer is
    return f"other (#{r[at]:02x}{g[at]:02x}{b[at]:02x}, {sum(off)} pixels are not the picture's)"


def put(path, text, more=os.O_TRUNC):
    # (Not `open`: to append, it seeks to the end first, which the list of probes refuses.)
    fd = os.open(path, os.O_WRONLY | more)
    try:
        os.write(fd, text.encode())
    finally:
        os.close(fd)


def probes_on():
    known = {line.split()[2] for line in open("/proc/kallsyms")}
    for name, functions in PROBES.items():
        function = next((f for f in functions if f in known), functions[0])
        try:
            put(f"{TRACING}/kprobe_events", f"p:kprobes/{name} {function}\n", os.O_APPEND)
        except OSError as e:
            raise SystemExit(f"no probe on {function}: {e}: {open(f'{TRACING}/error_log').read()[-400:]}")
    os.makedirs(OURS, exist_ok=True)
    put(f"{OURS}/trace_clock", "mono")
    put(f"{OURS}/trace", "")
    for name in PROBES:
        put(f"{OURS}/events/kprobes/{name}/enable", "1")


def probes_off():
    """Whatever of them is there."""
    for name in PROBES:
        with contextlib.suppress(OSError):
            put(f"{OURS}/events/kprobes/{name}/enable", "0")
    with contextlib.suppress(OSError):
        os.rmdir(OURS)
    for name in PROBES:
        with contextlib.suppress(OSError):
            put(f"{TRACING}/kprobe_events", f"-:kprobes/{name}\n", os.O_APPEND)


def main():
    path, out, stop, first, *files = sys.argv[1:]
    card = os.open(path, os.O_RDWR | os.O_CLOEXEC)
    ask(card, 0x0D, Cap(2, 1), 1)  # every plane is listed, the screen's own too
    if first != "-":
        light(card, first)
    try:
        fcntl.ioctl(card, (ord("d") << 8) | 0x1F)  # whoever opens the card first is its master: no more
    except OSError:
        pass
    r = ask(card, 0xB5, Planes())
    planes = (C.c_uint32 * r.count)()
    ask(card, 0xB5, Planes(ptr=C.addressof(planes), count=len(planes)))
    crtc = the_screen(card)[2]
    looks, pictures, last = [], [], 0
    try:
        probes_on()
        os.sched_setscheduler(0, os.SCHED_FIFO, os.sched_param(50))
        print("lit", flush=True)
        end = time.monotonic() + 60
        while (at := time.monotonic()) < end and not (len(looks) % 20 == 0 and os.path.exists(stop)):
            fb = next((p.fb for p in (ask(card, 0xB6, Plane(id=i)) for i in planes) if p.fb), 0)
            c = ask(card, 0xA1, Crtc(id=crtc))
            if fb and fb != last:
                try:
                    pictures.append((at, copied(card, fb) if len(pictures) < PICTURES else None))
                except OSError:
                    fb = 0  # it went between the two questions: looked at again
            last = fb
            looks.append((at, time.monotonic(), fb, f"{c.mode.w}x{c.mode.h}" if c.valid else None))
            time.sleep(0.0005)
        os.sched_setscheduler(0, os.SCHED_OTHER, os.sched_param(0))
        trace = open(f"{OURS}/trace").read()
    finally:
        probes_off()
    raws = {os.path.basename(f)[:-4]: open(f, "rb").read() for f in files}
    # Only the compositor's commits: the console on another card of the machine has its own.
    times = {name: [float(t) for who, t in re.findall(rf"^ *(\S+)-\d+ .* (\d+\.\d+): {name}:", trace, re.M) if name == "early_mode" or who.startswith("rouge-comp")]
             for name in PROBES}
    put(out, json.dumps({"looks": looks, "pictures": [(at, what(p, raws)) for at, p in pictures],
                         "commits": times["early_commit"], "modes": times["early_mode"]}), os.O_CREAT)


main()
