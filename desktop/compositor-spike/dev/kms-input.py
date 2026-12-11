#!/usr/bin/env python3
"""Inject real kernel input events for the --kms backend's libinput check.

Creates a virtual keyboard and mouse through /dev/uinput (needs root and
python3-evdev), moves the pointer by a relative amount, clicks, and types a
line. The compositor sees them as new libinput devices, like real hardware.
Usage: sudo python3 dev/kms-input.py 'text to type' [dx dy]
"""
import sys
import time

from evdev import UInput, ecodes as e

text = sys.argv[1] if len(sys.argv) > 1 else "echo typed through libinput"
dx, dy = (int(sys.argv[2]), int(sys.argv[3])) if len(sys.argv) > 3 else (0, 0)

KEYS = {c: getattr(e, "KEY_" + c.upper()) for c in "abcdefghijklmnopqrstuvwxyz0123456789"}
KEYS.update({" ": e.KEY_SPACE, "-": e.KEY_MINUS, ".": e.KEY_DOT, "/": e.KEY_SLASH, "=": e.KEY_EQUAL})
SHIFTED = {"_": e.KEY_MINUS, "+": e.KEY_EQUAL, "*": e.KEY_8, "(": e.KEY_9, ")": e.KEY_0, "$": e.KEY_4}

# Two devices, like real hardware: libinput did not treat one device with
# both letter keys and relative axes as a pointer.
kb_caps = {e.EV_KEY: list(set(KEYS.values()) | set(SHIFTED.values()) | {e.KEY_LEFTSHIFT, e.KEY_ENTER})}
mouse_caps = {e.EV_KEY: [e.BTN_LEFT, e.BTN_RIGHT, e.BTN_MIDDLE], e.EV_REL: [e.REL_X, e.REL_Y, e.REL_WHEEL]}
with UInput(kb_caps, name="spike-test-keyboard") as ui, UInput(mouse_caps, name="spike-test-mouse") as mouse:
    time.sleep(1.5)  # let udev and libinput pick the devices up
    if dx or dy:
        for _ in range(10):
            mouse.write(e.EV_REL, e.REL_X, dx // 10)
            mouse.write(e.EV_REL, e.REL_Y, dy // 10)
            mouse.syn()
            time.sleep(0.02)
        time.sleep(0.2)
        mouse.write(e.EV_KEY, e.BTN_LEFT, 1); mouse.syn(); time.sleep(0.05)
        mouse.write(e.EV_KEY, e.BTN_LEFT, 0); mouse.syn(); time.sleep(0.3)
    for c in text:
        shift = c in SHIFTED or c.isupper()
        code = SHIFTED.get(c) or KEYS[c.lower()]
        if shift:
            ui.write(e.EV_KEY, e.KEY_LEFTSHIFT, 1)
        ui.write(e.EV_KEY, code, 1); ui.syn()
        ui.write(e.EV_KEY, code, 0)
        if shift:
            ui.write(e.EV_KEY, e.KEY_LEFTSHIFT, 0)
        ui.syn()
        time.sleep(0.02)
    ui.write(e.EV_KEY, e.KEY_ENTER, 1); ui.syn()
    ui.write(e.EV_KEY, e.KEY_ENTER, 0); ui.syn()
    time.sleep(0.5)
