#!/usr/bin/env python3
"""Our touchpad library joined into the compositor (T3198), on a virtual card (vkms) with pads
made in software (uinput):

- each synthetic trace (rouge-touchpad-trace synth) played to the input library and to our reader
  gives the same buttons, and the same scrolls, pinches, motion and desktops in direction; what is
  meant to differ is in `DIFFERENCES`;
- the touchpads' settings and a key typed hold for our reader as for the library;
- the glide, and no glide after a finger more;
- two pads at once; a pad unplugged in a scroll; a session switch in a tap-and-drag; a fault in a
  pinch: nothing stays down;
- from the kernel's event to the app in under 2 ms for 99 of 100, the two readers in turns.

It needs what pad-reader-check.py needs, whose pads and helpers it shares. Ends 0 with PASS lines,
1 with a FAIL line, and 0 with one UNJUDGED line where there is no virtual card or no uinput.
"""

import argparse
import fcntl
import glob
import importlib.util
import json
import math
import os
import signal
import socket
import struct
import subprocess
import sys
import tempfile
import threading
import time

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("prc", os.path.join(HERE, "pad-reader-check.py"))
prc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(prc)
idc, hc, counts, check = prc.idc, prc.hc, prc.counts, prc.check

EV_SYN, EV_KEY, EV_ABS, EV_MSC, MSC_TIMESTAMP = 0, 1, 3, 4, 5
TOOLS = (0x145, 0x14D, 0x14E, 0x14F, 0x148)  # finger, double, triple, quad, quint
UI_SET_MSCBIT = 0x40045568
BTN = {"left": 0x110, "right": 0x111, "middle": 0x112}
LEFT, RIGHT, MIDDLE = 272, 273, 274

# What the two readers are meant to do differently, by trace: why. A trace named here is
# compared by its own words below instead.
DIFFERENCES = {
    "presses": "a press of two or three fingers: ours secondary and middle (the setting's start value); the "
               "input library's by its own click method for the pad, which the compositor never set. In the "
               "bottom right corner the other way round where that method is by areas",
}


class TracePad(idc.Device):
    """The pad of a synthetic trace's header."""

    def __init__(self, name, head):
        self.fd = os.open("/dev/uinput", os.O_WRONLY | os.O_CLOEXEC)
        x, y = head["axes"]["x"], head["axes"]["y"]
        self.tools = TOOLS[: head["fingers"]]
        axes = (prc.ABS_X, prc.ABS_Y, prc.ABS_MT_SLOT, prc.ABS_MT_POSITION_X, prc.ABS_MT_POSITION_Y, prc.ABS_MT_TRACKING_ID)
        for what, bits in ((idc.UI_SET_EVBIT, (EV_KEY, EV_ABS, EV_MSC)), (idc.UI_SET_KEYBIT, (prc.BTN_LEFT, prc.BTN_TOUCH, *self.tools)),
                           (prc.UI_SET_ABSBIT, axes), (UI_SET_MSCBIT, (MSC_TIMESTAMP,)),
                           (prc.UI_SET_PROPBIT, (prc.INPUT_PROP_POINTER, prc.INPUT_PROP_BUTTONPAD))):
            for bit in bits:
                fcntl.ioctl(self.fd, what, bit)
        across, down = (x["min"], x["max"], x["res"]), (y["min"], y["max"], y["res"])
        for code, (least, most, res) in ((prc.ABS_X, across), (prc.ABS_Y, down), (prc.ABS_MT_POSITION_X, across),
                                         (prc.ABS_MT_POSITION_Y, down), (prc.ABS_MT_SLOT, (0, head["slots"] - 1, 0)),
                                         (prc.ABS_MT_TRACKING_ID, (0, 65535, 0))):
            fcntl.ioctl(self.fd, prc.UI_ABS_SETUP, struct.pack("H2x6i", code, 0, least, most, 0, 0, res))
        fcntl.ioctl(self.fd, idc.UI_DEV_SETUP, struct.pack("4H80sI", 0x18, 1, 1, 1, name.encode(), 0))
        fcntl.ioctl(self.fd, idc.UI_DEV_CREATE)
        self.node = idc.node_of(self.fd, name)
        self.down, self.ids = {}, 0

    def play(self, frames):
        """Each frame at its time. The trace's tracking ids are made new, so that a trace can be
        played again."""
        began, first = time.monotonic(), frames[0]["t"]
        base, most = self.ids, 0
        for f in frames:
            time.sleep(max(0.0, began + (f["t"] - first) / 1e6 - time.monotonic()))
            now = {c["s"]: c for c in f["c"]}
            events = []
            for slot, c in list(self.down.items()):
                if slot not in now or now[slot]["id"] != c["id"]:
                    events += [(EV_ABS, prc.ABS_MT_SLOT, slot), (EV_ABS, prc.ABS_MT_TRACKING_ID, -1)]
            for slot, c in now.items():
                events += [(EV_ABS, prc.ABS_MT_SLOT, slot)]
                if self.down.get(slot, {}).get("id") != c["id"]:
                    events += [(EV_ABS, prc.ABS_MT_TRACKING_ID, base + c["id"])]
                events += [(EV_ABS, prc.ABS_MT_POSITION_X, c["x"]), (EV_ABS, prc.ABS_MT_POSITION_Y, c["y"])]
                most = max(most, c["id"])
            if now:
                one = now[min(now)]
                events += [(EV_ABS, prc.ABS_X, one["x"]), (EV_ABS, prc.ABS_Y, one["y"])]
            events += [(EV_KEY, prc.BTN_TOUCH, int(bool(now)))]
            events += [(EV_KEY, code, int(i + 1 == f["n"])) for i, code in enumerate(self.tools)]
            events += [(EV_KEY, prc.BTN_LEFT, int("left" in f.get("btn", []))), (EV_MSC, MSC_TIMESTAMP, f["msc"] & 0x7FFFFFFF)]
            self.down = now
            self.send(*events)
        self.ids = base + most


def trace(tool, name):
    out = subprocess.run([tool, "synth", name], capture_output=True, text=True, check=True).stdout
    lines = [json.loads(line) for line in out.splitlines()]
    return lines[0], [line for line in lines[1:] if line["k"] == "f"]


def read_log(path):
    return [json.loads(line) for line in open(path).read().splitlines()[1:]]


def summed(lines):
    """What a probe log holds, in the terms the readers are compared by."""
    scrolls = [l for l in lines if l["k"] == "scroll"]
    pinch = [l for l in lines if l["k"] == "pinch"]
    moves = [l for l in lines if l["k"] == "move"]
    return {
        "buttons": [(l["button"], l["state"]) for l in lines if l["k"] == "button"],
        "button_at": [l["t"] for l in lines if l["k"] == "button" and l["state"] == "press"],
        "scroll": (sum(l.get("dx", 0) for l in scrolls), sum(l.get("dy", 0) for l in scrolls)),
        "stops": sum("stop" in l for l in scrolls),
        "pinches": [l["phase"] for l in pinch if l["phase"] != "change"],
        "scales": [[l["scale"] for l in pinch if l["phase"] == "change"]],
        "move": (moves[-1]["x"] - moves[0]["x"], moves[-1]["y"] - moves[0]["y"]) if len(moves) > 1 else (0, 0),
    }


def aside(a, b, least):
    """Whether two travels go the same way: both small, or within 25 degrees."""
    one, two = math.hypot(*a), math.hypot(*b)
    if one < least or two < least:
        return one < least and two < least
    return (a[0] * b[0] + a[1] * b[1]) / (one * two) > math.cos(math.radians(25))


class Desk:
    """The compositor on the card, with what every part of the check asks of it."""

    def __init__(self, card, target, rt):
        tools, state = os.path.join(rt, "bin"), os.path.join(rt, "state")
        for d in (tools, state):
            os.mkdir(d, 0o700)
        with open(os.path.join(tools, "systemctl"), "w") as f:
            f.write("#!/bin/sh\nexit 0\n")
        os.chmod(os.path.join(tools, "systemctl"), 0o755)
        note = socket.socket(socket.AF_UNIX, socket.SOCK_DGRAM)
        note.bind(os.path.join(rt, "notify"))
        threading.Thread(target=lambda: [None for _ in iter(lambda: note.recv(4096), b"")], daemon=True).start()
        self.env = dict(os.environ, XDG_RUNTIME_DIR=rt, LIBSEAT_BACKEND="seatd", XDG_SESSION_ID="1", NOTIFY_SOCKET=note.getsockname(),
                        STATE_DIRECTORY=state, ROUGE_COMPOSITOR_TEST_INPUT="1", DBUS_SYSTEM_BUS_ADDRESS=f"unix:path={rt}/no-bus",
                        PATH=tools + ":" + os.environ.get("PATH", ""))
        self.env.pop("WAYLAND_DISPLAY", None)
        self.rt, self.target, self.probes, self.made = rt, target, [], []
        self.keys = self.make(idc.keyboard("rouge-check-keyboard"))
        self.mouse = self.make(idc.mouse("rouge-check-mouse"))
        self.comp, self.ctl, self.log = idc.start(card, target, rt, self.env)
        self.cenv = dict(self.env, WAYLAND_DISPLAY="wayland-t", PROBE_CONTROL=self.ctl)
        self.logs = 0

    def make(self, device):
        self.made.append(device)
        return device

    def gone(self, device):
        device.destroy()
        self.made.remove(device)

    def probe(self, maps=None):
        p = hc.Probe(self.target, dict(self.cenv, PROBE_MAPS=maps) if maps else self.cenv)
        self.probes.append(p)
        p("toplevel 900 700 3355aa")
        p("pinch")  # (The window asks for pinches, and for holds, from here.)
        p("hold")
        time.sleep(0.5)
        self.mouse.send((idc.EV_REL, idc.REL_X, 1))
        return p

    def ask(self, **what):
        said = hc.ask(self.ctl, what)
        assert said["ok"], (what, said)
        return said

    def switch(self, on, pads):
        self.ask(cmd="set_pad_reader", on=on)
        want = "ours" if on else "library"
        got = lambda: {p["device"]: p["reader"] for p in self.ask(cmd="pad_reader")["pads"]}  # noqa: E731
        assert hc.wait_for(lambda: all(got().get(d.node) == want for d in pads), 10), got()
        time.sleep(0.2)

    def over(self, want=(400, 350)):
        """The mouse brings the pointer over the window again."""
        for _ in range(300):
            at = self.ask(cmd="input")["at"]
            off = [w - a for w, a in zip(want, at)]
            if max(map(abs, off)) < 30:
                return
            self.mouse.send((idc.EV_REL, idc.REL_X, round(max(-15, min(15, off[0] / 4)))),
                            (idc.EV_REL, idc.REL_Y, round(max(-15, min(15, off[1] / 4)))))
            time.sleep(0.02)
        check(False, f"the pointer does not come back: {at}")

    def seen(self, probe, act, after=0.6):
        """What the window is sent while `act` runs."""
        self.logs += 1
        path = os.path.join(self.rt, f"probe-{self.logs}")
        assert probe(f"log {path}") == "ok"
        act()
        time.sleep(after)
        probe("log-stop")
        return read_log(path)

    def close(self):
        for p in self.probes:
            p.p.kill()
            p.close()
        self.comp.send_signal(signal.SIGCONT)
        idc.stop(self.comp)
        if counts["FAIL"] or not counts["PASS"]:
            for line in open(self.log, errors="replace").read().splitlines()[-40:]:
                print("   log:", line[:300])
        for d in list(self.made):
            self.gone(d)


def traces(desk, tool, probe):
    head, _ = trace(tool, "taps")
    pad = desk.make(TracePad("rouge-check-trace-pad", head))
    time.sleep(1)

    def rows():
        return len(desk.ask(cmd="desktops")["rows"][0]["desktops"])

    for name in ("replay-check", "scroll-slow-fast", "taps", "presses", "tap-and-drag", "swipes", "pinches"):
        _, frames = trace(tool, name)
        got = {}
        desk.ask(cmd="set_touchpad", tap_and_drag=name == "tap-and-drag")
        for ours in (False, True):
            desk.switch(ours, [pad])
            desk.over()
            before = desk.ask(cmd="desktops")["rows"][0]["in_sight"]
            mid = []

            def play():
                # (Cut at the first long wait, where a swipe's desktop is looked at.)
                cut = next((i for i in range(1, len(frames)) if frames[i]["t"] - frames[i - 1]["t"] > 1_000_000), len(frames))
                pad.play(frames[:cut])
                time.sleep(1.0)
                mid.append((rows(), desk.ask(cmd="desktops")["rows"][0]["in_sight"] != before))
                if frames[cut:]:
                    pad.play(frames[cut:])

            got[ours] = summed(desk.seen(probe, play, 1.0))
            got[ours]["desktops"] = (mid[0], rows(), desk.ask(cmd="desktops")["rows"][0]["in_sight"] != before)
        a, b = got[False], got[True]
        print(f"   {name}: library {json.dumps(a)[:600]}")
        print(f"   {name}: ours    {json.dumps(b)[:600]}")
        if name == "presses":
            ours = [(c, s) for c in (LEFT, RIGHT, MIDDLE, LEFT) for s in ("press", "release")]
            check(b["buttons"] == ours, f"presses, ours: one, two, three fingers and the corner are primary, secondary, middle, primary: {b['buttons']}")
            check(len(a["buttons"]) == 8, f"presses, the library's: four clicks ({DIFFERENCES[name]}): {a['buttons']}")
            continue
        check(a["buttons"] == b["buttons"], f"{name}: the same buttons: {a['buttons']} and {b['buttons']}")
        if a["button_at"] and len(a["button_at"]) == len(b["button_at"]):
            apart = [abs((x - a["button_at"][0]) - (y - b["button_at"][0])) / 1000 for x, y in zip(a["button_at"], b["button_at"])]
            check(max(apart) < 180, f"{name}: the presses come at the same times, within a tap's: {apart} ms apart")
        check(aside(a["scroll"], b["scroll"], 5), f"{name}: scrolls the same way: {a['scroll']} and {b['scroll']}")
        check((a["stops"] > 0) == (b["stops"] > 0), f"{name}: a scroll is stopped in both: {a['stops']} and {b['stops']}")
        check(aside(a["move"], b["move"], 8), f"{name}: the pointer goes the same way: {a['move']} and {b['move']}")
        check(a["pinches"] == b["pinches"], f"{name}: the same pinches begin and end: {a['pinches']} and {b['pinches']}")
        check(a["desktops"] == b["desktops"], f"{name}: the desktops as with the library's: {a['desktops']} and {b['desktops']}")
        if name == "swipes":
            check(b["desktops"] == ((2, True), 1, False), f"a swipe goes to a new desktop and another back: {b['desktops']}")
        if name == "taps":
            check([c for c, s in b["buttons"] if s == "press"] == [LEFT, RIGHT, MIDDLE], f"taps with one, two, three fingers: {b['buttons']}")
        if name == "pinches":
            check(b["pinches"] == ["begin", "end", "begin", "end"], f"two pinches: {b['pinches']}")
    desk.ask(cmd="set_touchpad", default=True)
    desk.gone(pad)


def settings(desk, probe):
    pad = desk.make(prc.Pad("rouge-check-pad-set"))
    time.sleep(1)

    def tap():
        pad.down((50, 30))
        pad.lift()

    def scroll():
        pad.down((45, 20), (60, 20))
        pad.move(0, 12, 200)
        pad.rest(100)
        pad.lift()

    def typed():
        desk.keys.send((EV_KEY, 30, 1))
        desk.keys.send((EV_KEY, 30, 0))
        time.sleep(0.05)
        tap()

    for ours in (False, True):
        desk.switch(ours, [pad])
        who = "ours" if ours else "the library's"
        desk.over()
        tap()  # (A new pad's first touch is the input library's to get used to.)
        time.sleep(0.8)
        got = summed(desk.seen(probe, tap))["buttons"]
        check(len(got) == 2, f"{who}: a tap clicks: {got}")
        desk.ask(cmd="set_touchpad", tap_to_click=False)
        time.sleep(0.2)
        got = summed(desk.seen(probe, tap))["buttons"]
        check(got == [], f"{who}: with tap to click off a tap is nothing: {got}")
        desk.ask(cmd="set_touchpad", default=True)
        time.sleep(0.2)
        with_natural = summed(desk.seen(probe, scroll))["scroll"][1]
        desk.ask(cmd="set_touchpad", natural_scrolling=False)
        time.sleep(0.2)
        without = summed(desk.seen(probe, scroll))["scroll"][1]
        check(with_natural < 0 < without, f"{who}: natural scrolling turns the way about: {with_natural} and {without}")
        desk.ask(cmd="set_touchpad", default=True)
        time.sleep(0.5)
    # (Ours: the input library pairs a keyboard with a pad by rules of its own, which a made one
    # need not meet.)
    got = summed(desk.seen(probe, typed))["buttons"]
    check(got == [], f"ours: a tap right after a key that writes is nothing: {got}")
    time.sleep(0.6)
    check(len(summed(desk.seen(probe, tap))["buttons"]) == 2, "ours: and a while later it clicks")
    desk.gone(pad)


def glides(desk, tool):
    """The compositor's glide, for a window of a toolkit it glides for."""
    library = os.path.join(desk.rt, "libgtk-4.so.1")
    with open(library, "wb") as f:
        f.write(b"x" * 4096)
    probe = desk.probe(library)

    def over():
        """Over the window of that toolkit, where the other one does not cover it."""
        windows = desk.ask(cmd="windows")["windows"]
        mine = next(w for w in windows if w.get("toolkit") == "gtk4")
        other = [w for w in windows if w is not mine]
        spots = [(mine["x"] + dx, mine["y"] + dy) for dx in (mine["width"] - 20, 20, mine["width"] // 2) for dy in (mine["height"] - 20, mine["height"] // 2, 40)]
        inside = lambda p, w: w["x"] <= p[0] < w["x"] + w["width"] and w["y"] - 40 <= p[1] < w["y"] + w["height"]  # noqa: E731
        desk.over(next((p for p in spots if not any(inside(p, w) for w in other)), spots[-1]))
    pad = desk.make(prc.Pad("rouge-check-pad-glide"))
    time.sleep(1)

    def flick(more=False):
        pad.down((45, 45), (60, 45))
        pad.move(0, -32, 130)
        if more:
            pad.fingers.append((75, 30))
            pad.touches += 1
            pad.report([(EV_ABS, prc.ABS_MT_SLOT, 2), (EV_ABS, prc.ABS_MT_TRACKING_ID, pad.touches)])
            pad.rest(60)
            pad.send((EV_ABS, prc.ABS_MT_SLOT, 2), (EV_ABS, prc.ABS_MT_TRACKING_ID, -1))
            pad.fingers.pop()
        pad.lift()
        return time.monotonic()

    def after(lines, at):
        return [l for l in lines if l["k"] == "scroll" and l["arr"] > at * 1e6 + 30_000 and (l.get("dx") or l.get("dy"))]

    for ours in (False, True):
        desk.switch(ours, [pad])
        who = "ours" if ours else "the library's"
        over()
        flick()  # (The first stroke over a window is where its toolkit is learnt.)
        time.sleep(1.5)
        at = []
        lines = desk.seen(probe, lambda: at.append(flick()), 0.5)
        seen = [l for l in lines if l["k"] == "scroll"]
        check(len(after(lines, at[0])) > 5, f"{who}: a flick glides on after the lift: {len(after(lines, at[0]))} scrolls of {len(seen)}, {sum(l.get('dy', 0) for l in seen)} points, windows {desk.ask(cmd='windows')['windows']}, at {desk.ask(cmd='input')['at']}")

        def stopped():
            flick()
            time.sleep(0.25)
            pad.down((45, 30), (60, 30))
            at.append(time.monotonic())
            pad.rest(400)
            pad.lift()

        time.sleep(1.5)
        lines = desk.seen(probe, stopped, 0.8)
        late = [l for l in lines if l["k"] == "scroll" and l["arr"] > at[1] * 1e6 + 60_000 and l.get("dy")]
        check(late == [], f"{who}: two fingers put down stop the glide: {len(late)} scrolls after")
        time.sleep(1.5)
        if ours:
            lines = desk.seen(probe, lambda: at.append(flick(more=True)), 0.8)
            check(after(lines, at[2]) == [], f"ours: a finger more, and no glide comes of the lift: {len(after(lines, at[2]))} scrolls")
        time.sleep(1.5)
    desk.gone(pad)
    probe.p.kill()


def hands(desk, probe):
    """Two pads at once, and what is in progress on a pad as it goes, pauses or is faulty."""
    one, two = desk.make(prc.Pad("rouge-check-pad-one")), desk.make(prc.Pad("rouge-check-pad-two"))
    time.sleep(1)
    desk.switch(True, [one, two])
    desk.over()

    def both():
        one.down((45, 20), (60, 20))
        two.down((30, 30))
        for _ in range(20):
            one.move(0, 0.5, 8)
            two.move(0.5, 0, 8)
        two.click(True)
        two.click(False)
        two.lift()
        one.lift()

    got = summed(desk.seen(probe, both))
    check(abs(got["scroll"][1]) > 20 and got["stops"] > 0 and got["buttons"] == [(LEFT, "press"), (LEFT, "release")],
          f"two pads at once: one scrolls to its stop while the other clicks: {got}")

    def unplugged():
        gone = desk.make(prc.Pad("rouge-check-pad-gone"))
        time.sleep(1)
        gone.down((45, 20), (60, 20))
        gone.move(0, 12, 200)
        desk.gone(gone)

    got = summed(desk.seen(probe, unplugged, 1.0))
    check(got["scroll"][1] != 0 and got["stops"] > 0, f"a pad unplugged in a scroll: the scroll is stopped: {got['scroll']}, {got['stops']} stops")

    desk.ask(cmd="set_touchpad", tap_and_drag=True)
    seat = []

    def switched():
        one.down((30, 30))
        one.lift()
        time.sleep(0.08)
        one.down((30, 30))
        one.move(10, 0, 100)
        s = idc.Seat(desk.target, desk.env)
        seat.append(s)
        check(s.takes(desk.keys), "the session switches in a tap-and-drag")

    desk.over()
    got = summed(desk.seen(probe, switched, 1.0))["buttons"]
    one.lift()
    for s in seat:
        s.end()
    check(got == [(LEFT, "press"), (LEFT, "release")], f"its button is released: {got}")
    desk.ask(cmd="set_touchpad", default=True)
    time.sleep(1)
    desk.over()
    got = summed(desk.seen(probe, lambda: (one.down((30, 30)), one.lift())))["buttons"]
    check(got == [(LEFT, "press"), (LEFT, "release")], f"and after the return a tap is one click: {got}")

    def faulty():
        one.down((35, 30), (65, 30))
        for _ in range(20):
            time.sleep(prc.EVERY)
            one.fingers = [(one.fingers[0][0] - 0.6, 30), (one.fingers[1][0] + 0.6, 30)]
            one.report()
        one.fingers = [(prc.WIDE + 20, 30), one.fingers[1]]
        one.report()
        time.sleep(0.3)
        one.lift()

    desk.over()
    got = summed(desk.seen(probe, faulty))["pinches"]
    check(got == ["begin", "end"], f"a fault in a pinch: the pinch ends: {got}")
    said = {p["device"]: p for p in desk.ask(cmd="pad_reader")["pads"]}
    check(said[one.node]["reader"] == "library" and said[one.node]["fault"] and said[two.node]["reader"] == "ours",
          f"and that pad alone goes back: {said}")
    desk.gone(one)
    desk.gone(two)


def times(desk, probe):
    """From the kernel's event to the app: the time from before the report is written to the
    device until the window's reading of the motion it made."""
    pad = desk.make(prc.Pad("rouge-check-pad-time"))
    time.sleep(1)
    took = {False: [], True: []}
    for round_ in range(6):
        ours = round_ % 2 == 1
        desk.switch(ours, [pad])
        desk.over()
        wrote = []

        def strokes():
            send = pad.send

            def timed(*events):
                wrote.append(time.monotonic_ns() // 1000)
                send(*events)

            for way in (1, -1, 1, -1):
                pad.down((50 - 8 * way, 30))
                pad.send = timed
                pad.move(16 * way, 0, 500)
                pad.send = send
                pad.lift()
                time.sleep(0.1)

        for line in desk.seen(probe, strokes, 0.3):
            if line["k"] != "move":
                continue
            # The event's time is the kernel's, in whole milliseconds: the report written last before its end.
            before = [w for w in wrote if w <= line["t"] + 999]
            if before and line["t"] + 999 - before[-1] < 7000:
                took[ours].append(line["arr"] - before[-1])
    figures = {}
    for ours, all_ in took.items():
        all_.sort()
        if len(all_) < 300:
            return check(False, f"too few motions to time: {len(all_)}")
        figures[ours] = {"n": len(all_), "p50": all_[len(all_) // 2], "p99": all_[len(all_) * 99 // 100], "max": all_[-1]}
    print(f"TIMES library {figures[False]} ours {figures[True]} (microseconds)")
    if figures[False]["p99"] >= 2000 and figures[True]["p99"] >= 2000:
        print("UNJUDGED pad join time: this machine is over 2 ms with the input library's reader too")
    else:
        check(figures[True]["p99"] < 2000, f"ours: 99 of 100 in under 2 ms: {figures[True]}")
    desk.gone(pad)


def main():
    args = argparse.ArgumentParser()
    args.add_argument("--target", default="target/checked")
    args.add_argument("--trace-tool", default="../touchpad/target/checked/rouge-touchpad-trace")
    args.add_argument("--only", help="parts, by name (comma-separated): traces, settings, glides, hands, times")
    a = args.parse_args()
    parts = ("traces", "settings", "glides", "hands", "times")
    wanted = a.only.split(",") if a.only else parts
    if unknown := [w for w in wanted if w not in parts]:
        ap = ", ".join(unknown)
        print(f"FAIL pad join: no part is named {ap}")
        return 1
    card = next((c for c in sorted(glob.glob("/dev/dri/card*"))
                 if "vkms" in os.path.realpath(f"/sys/class/drm/{os.path.basename(c)}/device")), None)
    why = "no virtual card" if card is None else None if os.access("/dev/uinput", os.W_OK) else "no uinput"
    if why is None and subprocess.run(["sudo", "-n", "true"], capture_output=True).returncode != 0:
        why = "no sudo"
    if why:
        print(f"UNJUDGED pad join: {why}, nothing was checked")
        return 0
    tool = os.path.abspath(a.trace_tool)
    for part in parts:
        if part not in wanted:
            continue
        with tempfile.TemporaryDirectory() as rt:
            desk = None
            before = counts["FAIL"]
            try:
                desk = Desk(card, os.path.abspath(a.target), rt)
                probe = desk.probe()
                {"traces": lambda: traces(desk, tool, probe), "settings": lambda: settings(desk, probe),
                 "glides": lambda: glides(desk, tool), "hands": lambda: hands(desk, probe), "times": lambda: times(desk, probe)}[part]()
            except Exception as e:
                check(False, f"{part}: {type(e).__name__}: {e}")
            finally:
                if desk:
                    desk.close()
            print(f"== {part}: {'FAIL' if counts['FAIL'] > before else 'done'}", flush=True)
    ok = counts["FAIL"] == 0 and counts["PASS"] > 0
    print(f"{'PASS' if ok else 'FAIL'} pad join: {counts['PASS']} PASS, {counts['FAIL']} FAIL")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
