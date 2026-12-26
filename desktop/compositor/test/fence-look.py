#!/usr/bin/env python3
"""A trial of T1573, not for landing: which fences a hosted runner offers. Run as root."""

import array
import fcntl
import glob
import os
import select
import struct
import subprocess
import threading
import time


def sh(cmd):
    r = subprocess.run(cmd, shell=True, capture_output=True, text=True)
    print(f"$ {cmd}\n{(r.stdout + r.stderr).strip()}", flush=True)


def ready(fd):
    p = select.poll()
    p.register(fd, select.POLLIN)
    return bool(p.poll(0))


def ioctl(fd, request, fmt, *values):
    buf = bytearray(struct.pack(fmt, *values))
    fcntl.ioctl(fd, request, buf)
    return struct.unpack(fmt, buf)


sh("uname -r")
sh("grep -E 'CONFIG_(DRM_VGEM|DRM_VKMS|UDMABUF|SW_SYNC)\\b' /boot/config-$(uname -r)")
sh("modprobe vgem; echo $?; modprobe udmabuf; echo $?")
sh("ls -l /dev/dri /dev/udmabuf /sys/kernel/debug/sync")
time.sleep(1)

card = next((f"/dev/dri/{os.path.basename(c)}" for c in glob.glob("/sys/class/drm/card*")
             if "vgem" in os.path.realpath(c)), None)
print("vgem node:", card)
if not card:
    raise SystemExit("UNJUDGED: no vgem")
fd = os.open(card, os.O_RDWR | os.O_CLOEXEC)
*_, handle, pitch, size = ioctl(fd, 0xC02064B2, "6IQ", 256, 256, 32, 0, 0, 0, 0)
_, _, buf = ioctl(fd, 0xC00C642D, "IIi", handle, os.O_CLOEXEC | os.O_RDWR, -1)
print("dumb buffer", size, "bytes; exported; ready without a fence:", ready(buf))


def sync(flags):
    fcntl.ioctl(buf, 0x40086200, struct.pack("Q", flags))


for round_ in range(3):
    _, _, fence, _ = ioctl(fd, 0xC0106441, "4I", handle, 1, 0, 0)  # a write fence
    print(f"round {round_}: fence {fence}; ready with it:", ready(buf))
    start = time.monotonic()
    timer = threading.Timer(0.1, lambda: fcntl.ioctl(fd, 0x40086442, struct.pack("2I", fence, 0)))
    timer.start()
    sync(1)  # begin reading on the processor
    print(f"round {round_}: DMA_BUF_IOCTL_SYNC returned after {(time.monotonic() - start) * 1000:.1f} ms")
    sync(1 | 4)  # end
    timer.join()
    print(f"round {round_}: ready after the signal:", ready(buf))

_, _, fence, _ = ioctl(fd, 0xC0106441, "4I", handle, 1, 0, 0)
start = time.monotonic()
p = select.poll()
p.register(buf, select.POLLIN)
p.poll(20000)
print(f"a fence nobody signals ends by itself after {time.monotonic() - start:.1f} s")
