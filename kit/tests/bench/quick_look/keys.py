#!/usr/bin/env python3
"""Presses the keys for table.py (T102), from a keyboard of its own: the only part that needs root.

    python3 keys.py [PHOTOS]          PHOTOS: how many photos table.py was given, 2 if not said

It makes one keyboard with /dev/uinput, waits until a program other than logind has it open, and
presses Space, Down and Escape alone, in the order of `plan`. It reads no input, opens no other
device, starts no program and writes no file. It prints a line for each press, `TIME WHAT PHOTO`:
TIME is CLOCK_MONOTONIC in seconds, taken just before the press is written.

The keyboard goes at the end, on a signal and after LIMIT seconds in any case. If this process is
killed, the kernel removes the keyboard as it closes the file."""
import fcntl, glob, os, signal, struct, sys, time

LIMIT = 115
SPACE, DOWN, ESCAPE = 57, 108, 1
EACH = 20

# linux/uinput.h and linux/input-event-codes.h.
UI_SET_EVBIT, UI_SET_KEYBIT, UI_DEV_SETUP = 0x40045564, 0x40045565, 0x405C5503
UI_DEV_CREATE, UI_DEV_DESTROY, UI_GET_SYSNAME = 0x5501, 0x5502, 0x8040552C
EV_SYN, EV_KEY = 0, 1


def plan(photos):
    """(what, key, seconds to wait after it, photo). Each photo has EACH + 1 rows in the app's list:
    the panel is opened and dismissed EACH times on the first, then stepped down over the others."""
    for photo in range(photos):
        for _ in range(EACH):
            yield "open", SPACE, 0.7, photo
            yield "dismiss", SPACE, 0.3, photo
        yield "open", SPACE, 0.7, photo
        for _ in range(EACH):
            yield "step", DOWN, 0.7, photo
        yield "dismiss", ESCAPE, 0.3, photo
        if photo + 1 < photos:
            yield "move", DOWN, 0.5, photo


class Keyboard:
    def __init__(self):
        self.fd = os.open("/dev/uinput", os.O_WRONLY | os.O_NONBLOCK | os.O_CLOEXEC)
        fcntl.ioctl(self.fd, UI_SET_EVBIT, EV_KEY)
        # Named as a whole keyboard's keys, or the system does not take it for one.
        for code in range(1, 112):
            fcntl.ioctl(self.fd, UI_SET_KEYBIT, code)
        fcntl.ioctl(self.fd, UI_DEV_SETUP, struct.pack("<4H80sI", 6, 0x1209, 0x0102, 1, b"quick-look-times", 0))
        fcntl.ioctl(self.fd, UI_DEV_CREATE)

    def wait_until_taken(self):
        """Until a program that is not logind has the device open: the compositor."""
        name = fcntl.ioctl(self.fd, UI_GET_SYSNAME, bytes(64)).split(b"\0")[0].decode()
        until = time.monotonic() + 10
        while time.monotonic() < until:
            for event in glob.glob(f"/sys/devices/virtual/input/{name}/event*"):
                device = "/dev/input/" + os.path.basename(event)
                for link in glob.glob("/proc/[0-9]*/fd/*"):
                    try:
                        if os.readlink(link) != device:
                            continue
                        with open(f"/proc/{link.split('/')[2]}/comm") as f:
                            if f.read().strip() != "systemd-logind":
                                return True
                    except OSError:
                        pass
            time.sleep(0.2)
        return False

    def press(self, code):
        at = time.monotonic()
        self.write(code, 1)
        time.sleep(0.02)
        self.write(code, 0)
        return at

    def write(self, code, value):
        # The kernel gives the events their time.
        os.write(self.fd, struct.pack("@llHHi", 0, 0, EV_KEY, code, value) + struct.pack("@llHHi", 0, 0, EV_SYN, 0, 0))

    def close(self):
        fcntl.ioctl(self.fd, UI_DEV_DESTROY)
        os.close(self.fd)


def main():
    photos = int(sys.argv[1]) if len(sys.argv) > 1 else 2
    for number in (signal.SIGTERM, signal.SIGINT, signal.SIGHUP, signal.SIGALRM):
        signal.signal(number, lambda n, _: sys.exit(f"keys.py: ended by {signal.Signals(n).name}"))
    signal.alarm(LIMIT)
    keyboard = Keyboard()
    try:
        if not keyboard.wait_until_taken():
            sys.exit("keys.py: no program took the keyboard in 10 s; nothing was pressed")
        time.sleep(1)
        for what, code, pause, photo in plan(photos):
            print(f"{keyboard.press(code):.6f} {what} {photo}", flush=True)
            time.sleep(pause)
        print("done", flush=True)
    finally:
        keyboard.close()


if __name__ == "__main__":
    main()
