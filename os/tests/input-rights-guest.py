#!/usr/bin/python3
"""Inside the machine, for G7: which input devices the signed-in person may
read (os/files/game-controllers/71-rouge-input.rules).

    input-rights-guest.py UID     as root, with that person's session on the
                                  screen

Makes three devices with /dev/uinput: a game controller, a keyboard, and one
that is both. The person has the first alone. Prints one line of JSON:
{NAME: {"kinds": [...], "given": true or false}, ...}, and takes them away.
"""
import fcntl
import json
import os
import re
import struct
import subprocess
import sys
import time

UI_SET_EVBIT, UI_SET_KEYBIT, UI_SET_ABSBIT, UI_DEV_CREATE = 0x40045564, 0x40045565, 0x40045567, 0x5501
EV_KEY, EV_ABS = 1, 3
BUTTONS, STICKS, KEYS = range(0x130, 0x13F), (0, 1, 3, 4), range(1, 60)
DEVICES = {"rouge-test-controller": (BUTTONS, STICKS), "rouge-test-keyboard": (KEYS, ()),
           "rouge-test-both": ([*BUTTONS, *KEYS], STICKS)}
WAIT_S = 20


def run(*command):
    return subprocess.run(command, capture_output=True, text=True, timeout=60).stdout


def make(name, keys, sticks):
    fd = os.open("/dev/uinput", os.O_WRONLY | os.O_NONBLOCK)
    for kind in (EV_KEY, *([EV_ABS] if sticks else [])):
        fcntl.ioctl(fd, UI_SET_EVBIT, kind)
    for key in keys:
        fcntl.ioctl(fd, UI_SET_KEYBIT, key)
    for stick in sticks:
        fcntl.ioctl(fd, UI_SET_ABSBIT, stick)
    # struct uinput_user_dev: name, id, effects, then the sticks' highest, lowest, fuzz and flat.
    os.write(fd, name.encode().ljust(80, b"\0") + struct.pack("<4Hi", 3, 0x1209, 1, 1, 0)
             + struct.pack("<64i", *[255] * 64) + bytes(3 * 64 * 4))
    fcntl.ioctl(fd, UI_DEV_CREATE)
    return fd


def node(name):
    for entry in os.listdir("/sys/class/input"):
        try:
            with open(f"/sys/class/input/{entry}/device/name") as f:
                if entry.startswith("event") and f.read().strip() == name:
                    return f"/dev/input/{entry}"
        except OSError:
            pass
    return None


def look(uid):
    seen = {}
    for name in DEVICES:
        path = node(name)
        facts = run("udevadm", "info", "-q", "property", path) if path else ""
        rights = run("getfacl", "-cpn", path) if path else ""
        seen[name] = {"kinds": sorted(re.findall(r"^ID_INPUT_(KEYBOARD|JOYSTICK)=1$", facts, re.M)),
                      "given": re.search(rf"^user:{uid}:r", rights, re.M) is not None}
    return seen


def main():
    uid = int(sys.argv[1])
    run("modprobe", "uinput")
    made = [make(name, *what) for name, what in DEVICES.items()]
    # udev has judged all three, and the controller's right, which is given last, is there.
    end = time.monotonic() + WAIT_S
    while True:
        run("udevadm", "settle")
        seen = look(uid)
        if all(x["kinds"] for x in seen.values()) and seen["rouge-test-controller"]["given"] or time.monotonic() > end:
            break
        time.sleep(0.25)
    print(json.dumps(seen))
    for fd in made:
        os.close(fd)


if __name__ == "__main__":
    main()
