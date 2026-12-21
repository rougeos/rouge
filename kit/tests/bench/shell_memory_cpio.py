"""Unpacks a newc cpio archive (rpm2cpio's output) from standard input into the current folder:
the container may have neither bsdtar nor cpio (tests/bench/shell_memory.sh)."""
import os, stat, sys

f = sys.stdin.buffer.read()
i = 0
while True:
    h = f[i:i + 110]
    if h[:6] != b"070701":
        break
    g = lambda k: int(h[6 + 8 * k:14 + 8 * k], 16)
    mode, fs, ns = g(1), g(6), g(11)
    name = f[i + 110:i + 110 + ns - 1].decode()
    i = (i + 110 + ns + 3) & ~3
    data = f[i:i + fs]
    i = (i + fs + 3) & ~3
    if name == "TRAILER!!!":
        break
    p = os.path.normpath(name.lstrip("./"))
    if stat.S_ISDIR(mode):
        os.makedirs(p, exist_ok=True)
    elif stat.S_ISLNK(mode):
        os.makedirs(os.path.dirname(p) or ".", exist_ok=True)
        if os.path.lexists(p):
            os.remove(p)
        os.symlink(data.decode(), p)
    elif stat.S_ISREG(mode):
        os.makedirs(os.path.dirname(p) or ".", exist_ok=True)
        open(p, "wb").write(data)
        os.chmod(p, stat.S_IMODE(mode) | 0o600)
