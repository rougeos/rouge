"""Keyboard, pointer and wheel of this program's own (/dev/uinput), as os/tests/system-menu-guest.py
has them. The kernel takes the devices away when the process ends, however it ends, and the
compositor releases what they held."""
import fcntl
import os
import struct
import subprocess
import time

EV_SYN, EV_KEY, EV_REL, EV_ABS = 0, 1, 2, 3
BTN_LEFT, BTN_RIGHT = 0x110, 0x111
REL_X, REL_Y, REL_WHEEL = 0, 1, 8
MOST = 32767

NAMES = {"esc": 1, "ret": 28, "tab": 15, "spc": 57, "backspace": 14, "delete": 111, "home": 102, "end": 107, "pgup": 104, "pgdn": 109,
         "up": 103, "down": 108, "left": 105, "right": 106, "ctrl": 29, "shift": 42, "alt": 56, "meta": 125}
for first, row in ((2, "1234567890-="), (16, "qwertyuiop[]"), (30, "asdfghjkl;'`"), (43, "\\zxcvbnm,./")):
    NAMES.update({c: first + i for i, c in enumerate(row)})
NAMES.update({" ": 57, "\n": 28, "\t": 15})
# US layout: what Shift gives.
SHIFTED = dict(zip('!@#$%^&*()_+{}:"~|<>?', "1234567890-=[];'`\\,./"))


def ioc(nr, size=4):
    return 1 << 30 | size << 16 | ord("U") << 8 | nr


class Devices:
    """`guard` is called before every key or button goes down and before every move."""

    def __init__(self, guard):
        self.guard, self.held, self.fds = guard, [], []
        subprocess.run(["modprobe", "uinput"], capture_output=True)
        self.keys = self.device(b"rouge air keyboard", 0x2751, keys=range(1, 249))
        self.mouse = self.device(b"rouge air pointer", 0x2752, keys=[BTN_LEFT, BTN_RIGHT], axes=True)
        self.roller = self.device(b"rouge air wheel", 0x2753, keys=[BTN_LEFT], rel=[REL_X, REL_Y, REL_WHEEL])
        time.sleep(1.5)  # the desktop takes them in

    def device(self, name, product, keys=(), axes=False, rel=()):
        fd = os.open("/dev/uinput", os.O_WRONLY | os.O_NONBLOCK)
        self.fds.append(fd)
        fcntl.ioctl(fd, ioc(100), EV_KEY)
        for k in keys:
            fcntl.ioctl(fd, ioc(101), k)
        if rel:
            fcntl.ioctl(fd, ioc(100), EV_REL)
            for r in rel:
                fcntl.ioctl(fd, ioc(102), r)
        if axes:
            fcntl.ioctl(fd, ioc(100), EV_ABS)
            for axis in (0, 1):
                fcntl.ioctl(fd, ioc(103), axis)
                fcntl.ioctl(fd, ioc(4, 28), struct.pack("HHiiiiii", axis, 0, 0, 0, MOST, 0, 0, 0))
        fcntl.ioctl(fd, ioc(3, 92), struct.pack("HHHH80sI", 3, 0x1209, product, 1, name, 0))
        fcntl.ioctl(fd, 0x5501)
        return fd

    def emit(self, fd, *events):
        for e in events + ((EV_SYN, 0, 0),):
            os.write(fd, struct.pack("llHHi", 0, 0, *e))
        time.sleep(0.015)

    def down(self, fd, code):
        self.guard()
        self.held.append((fd, code))
        self.emit(fd, (EV_KEY, code, 1))

    def up(self, fd, code):
        self.emit(fd, (EV_KEY, code, 0))
        if (fd, code) in self.held:
            self.held.remove((fd, code))

    def release(self):
        for fd, code in list(reversed(self.held)):
            self.up(fd, code)

    def chord(self, chord, gap=0.08):
        """'ctrl+shift+t', or one name."""
        codes = [NAMES[n] for n in ([chord] if len(chord) == 1 else chord.split("+"))]
        try:
            for c in codes:
                self.down(self.keys, c)
        finally:
            for c in reversed(codes):
                self.up(self.keys, c)
        time.sleep(gap)

    def type(self, text):
        for ch in text:
            shift = ch.isupper() or ch in SHIFTED
            code = NAMES[SHIFTED.get(ch, ch.lower())]
            try:
                if shift:
                    self.down(self.keys, NAMES["shift"])
                self.down(self.keys, code)
            finally:
                self.up(self.keys, code)
                if shift:
                    self.up(self.keys, NAMES["shift"])

    def move(self, x, y):
        """To a place of the screen given as two fractions."""
        self.guard()
        self.emit(self.mouse, *((EV_ABS, a, round(max(0.0, min(1.0, v)) * MOST)) for a, v in ((0, x), (1, y))))

    def button(self, down, right=False):
        (self.down if down else self.up)(self.mouse, BTN_RIGHT if right else BTN_LEFT)

    def wheel(self, notches):
        """Positive scrolls down."""
        for _ in range(abs(notches)):
            self.guard()
            self.emit(self.roller, (EV_REL, REL_WHEEL, -1 if notches > 0 else 1))
            time.sleep(0.04)

    def close(self):
        try:
            self.release()
        finally:
            for fd in self.fds:
                try:
                    fcntl.ioctl(fd, 0x5502)
                finally:
                    os.close(fd)
            self.fds = []
