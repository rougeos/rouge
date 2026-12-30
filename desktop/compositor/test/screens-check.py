#!/usr/bin/env python3
"""Several screens on a card (T985; docs/proposals/several-screens.md), on a virtual card (vkms)
with two and three connectors, made by configfs.

Needs the vkms module with no card of its own (`create_default_dev=0`), a running seatd and
`sudo -n` (the workflow `desktop`'s job sets these up). Two witnesses: what the compositor says
over its control socket, and what the kernel says of its CRTCs (its debug file).

Ends 0 with PASS lines, 1 with a FAIL line, and 0 with one UNJUDGED line where no virtual card can
be made. The last line says which.
"""

import argparse
import glob
import importlib.util
import os
import re
import select
import socket
import subprocess
import sys
import tempfile
import threading
import time

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("hc", os.path.join(HERE, "headless-check.py"))
hc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(hc)

CONFIG = "/sys/kernel/config/vkms"

counts = {"PASS": 0, "FAIL": 0}


def check(ok, what):
    counts["PASS" if ok else "FAIL"] += 1
    print(f"{'PASS' if ok else 'FAIL'} {what}", flush=True)
    return ok


def root(*command):
    return subprocess.run(["sudo", "-n", *command], check=True, capture_output=True, text=True).stdout


class Card:
    """A virtual card with `n` connectors, each with a CRTC, a primary plane and an encoder of its
    own, all connected until `plug` says otherwise."""

    def __init__(self, n):
        self.dir, self.n = f"{CONFIG}/screens{n}", n
        root("mkdir", self.dir)
        for i in range(n):
            parts = {k: f"{self.dir}/{k}s/{k}{i}" for k in ("crtc", "plane", "encoder", "connector")}
            root("mkdir", *parts.values())
            root("sh", "-c", f"echo 1 >{parts['plane']}/type")
            root("ln", "-s", parts["crtc"], f"{parts['plane']}/possible_crtcs/")
            root("ln", "-s", parts["crtc"], f"{parts['encoder']}/possible_crtcs/")
            root("ln", "-s", parts["encoder"], f"{parts['connector']}/possible_encoders/")
        before = set(glob.glob("/dev/dri/card*"))
        root("sh", "-c", f"echo 1 >{self.dir}/enabled")
        for _ in range(50):
            new = set(glob.glob("/dev/dri/card*")) - before
            if new:
                break
            time.sleep(0.1)
        self.path = new.pop()
        root("chmod", "a+rw", self.path)

    def plug(self, i, is_in):
        """Connector `i`'s cable, in or out; the kernel sends its notice."""
        root("sh", "-c", f"echo {1 if is_in else 2} >{self.dir}/connectors/connector{i}/status")

    def lit(self):
        """How many of its CRTCs are active with a picture on them, by the kernel."""
        state = root("cat", f"/sys/kernel/debug/dri/{self.path.rsplit('card', 1)[1]}/state")
        active = {m[1] for m in re.finditer(r"crtc\[\d+\]: (\S+)\n(?:\t.*\n)*?\tactive=1", state)}
        shown = {m[1] for m in re.finditer(r"plane\[\d+\]: \S+\n\tcrtc=(\S+)\n\tfb=[1-9]", state)}
        return len(active & shown)

    def remove(self):
        root("sh", "-c", f"echo 0 >{self.dir}/enabled")
        for link in glob.glob(f"{self.dir}/*/*/possible_*/*"):
            if os.path.islink(link):
                root("rm", link)
        root("rmdir", *glob.glob(f"{self.dir}/*s/*[0-9]"), self.dir)


class Compositor:
    """One running on `card`, asked over its control socket; ended and the card removed at the end.
    Its last lines are printed when a check failed while it ran."""

    def __init__(self, target, renderer, card, switch, args=(), **env):
        self.target, self.renderer, self.card, self.switch, self.args, self.more = target, renderer, card, switch, args, env

    def __enter__(self):
        rt = tempfile.mkdtemp()
        env = dict(os.environ, XDG_RUNTIME_DIR=rt, LIBSEAT_BACKEND="seatd", XDG_SESSION_ID="1", **self.more)
        env.pop("WAYLAND_DISPLAY", None)
        env.pop("ROUGE_COMPOSITOR_SCREENS", None)
        if self.switch:
            env["ROUGE_COMPOSITOR_SCREENS"] = "all"
        self.path, self.control, self.failed = rt + "/log", rt + "/wayland-s.control", counts["FAIL"]
        self.process = subprocess.Popen(
            [f"{self.target}/rouge-compositor", "--renderer", self.renderer, "--drm-device", self.card.path, "--socket", "wayland-s",
             "--control", "--start", "open", "--no-shell-folders", "--scale", "1", "--wallpaper", "none", *self.args],
            env=env, stdout=open(self.path, "w"), stderr=subprocess.STDOUT)
        return self

    def started(self):
        assert hc.wait_for(lambda: os.path.exists(self.control), 20), "no control socket"
        time.sleep(1.5)

    def outputs(self):
        return hc.ask(self.control, {"cmd": "scale"})["outputs"]

    def names(self):
        return [o["name"] for o in self.outputs()]

    def flips(self):
        return [hc.ask(self.control, {"cmd": "frames", "output": name})["frames"] for name in self.names()]

    def set_scale(self, name, scale):
        hc.ask(self.control, {"cmd": "set_scale", "scale": scale, "output": name})

    def log(self):
        return open(self.path, errors="replace").read()

    def __exit__(self, kind, error, _trace):
        if error is not None:
            check(False, f"{self.renderer}, {self.card.n} connectors: {kind.__name__}: {error}")
        self.process.terminate()
        try:
            self.process.wait(15)
        except subprocess.TimeoutExpired:
            self.process.kill()
            self.process.wait()
        self.card.remove()
        if counts["FAIL"] > self.failed:
            for line in self.log().splitlines()[-20:]:
                print("   log:", re.sub(r"\x1b\[[0-9;]*m", "", line)[:300])
        return True


def side_by_side(said):
    """Whether they are in a row from the origin, in the order given."""
    return [o["at"] for o in said] == [[sum(o["logical"][0] for o in said[:i]), 0] for i in range(len(said))]


def shows_new_scale(comp, name, i, what):
    """A scale screen `i` does not have: its new frame is asked for, shown and heard of there."""
    output = comp.outputs()[i]
    before = [f["flips"] for f in comp.flips()]
    comp.set_scale(output["name"], 1 if output["scale"] == 2 else 2)
    time.sleep(0.5)
    after = [f["flips"] for f in comp.flips()]
    check(after[i] > before[i], f"{name}: {what} is shown there ({before} to {after} frames)")


def run(target, renderer, connectors, switch):
    name = f"{renderer}, {connectors} connectors, switch {'on' if switch else 'off'}"
    screens = connectors if switch else 1
    card = Card(connectors)
    with Compositor(target, renderer, card, switch) as comp:
        comp.started()
        said = comp.outputs()
        check(len(said) == screens, f"{name}: {screens} screens ({comp.names()})")
        check(side_by_side(said), f"{name}: side by side, the main one first ({[o['at'] for o in said]})")
        check(card.lit() == screens, f"{name}: the kernel shows a picture on {card.lit()} of {connectors} CRTCs, not on more or less than {screens}")
        first = comp.flips()
        check(all(f["flips"] > 0 for f in first), f"{name}: each screen has shown a frame ({[f['flips'] for f in first]})")
        check(all(first[0]["first_flip_ms"] <= f["first_flip_ms"] for f in first if f["first_flip_ms"] is not None),
              f"{name}: none before the main one ({[f['first_flip_ms'] for f in first]} ms)")
        # A change on one screen is drawn there and its end heard of there.
        for i, output in enumerate(said):
            shows_new_scale(comp, name, i, f"a new scale on {output['name']}")
        if not switch:
            # A cable out and in changes nothing, as before.
            card.plug(0, False)
            time.sleep(1)
            card.plug(0, True)
            time.sleep(1)
            check(comp.names() == [said[0]["name"]], f"{name}: a notice changes no screen ({comp.names()})")
        time.sleep(1.2)  # past the watchdog of a frame in flight
        check("page flip lost" not in comp.log() and comp.process.poll() is None, f"{name}: no frame was lost, and it runs")


def comes_and_goes(target, renderer):
    """Cables pulled and put back, three connectors, the switch on."""
    name = f"{renderer}, cables"
    card = Card(3)
    card.plug(2, False)
    with Compositor(target, renderer, card, True) as comp:
        comp.started()
        a, b = comp.names() if len(comp.names()) == 2 else (None, None)
        check(a is not None and card.lit() == 2, f"{name}: the one that is out at the start is no screen ({comp.names()})")

        def becomes(screens, lit, what):
            """The screens named `screens`, in that order (a number: so many), and `lit` CRTCs."""
            def is_so():
                names = comp.names()
                return (len(names) == screens if isinstance(screens, int) else names == screens) and card.lit() == lit
            ok = hc.wait_for(is_so, 5)
            said = comp.outputs()
            check(ok and side_by_side(said), f"{name}: {what}: {comp.names()} at {[o['at'] for o in said]}, {card.lit()} CRTCs lit")

        card.plug(2, True)
        becomes(3, 3, "one comes")
        c = comp.names()[-1]
        shows_new_scale(comp, name, 2, "a new scale on the one that came")
        card.plug(1, False)
        becomes([a, c], 2, "one between two goes")
        shows_new_scale(comp, name, 1, "a new scale on the one after it")
        card.plug(1, True)
        becomes([a, c, b], 3, "it comes back, last")
        shows_new_scale(comp, name, 2, "a new scale on it")
        card.plug(0, False)
        becomes([c, b], 2, "the main one goes")
        shows_new_scale(comp, name, 0, "a new scale on the new main one")
        shows_new_scale(comp, name, 1, "a new scale on the other")
        card.plug(1, False)
        card.plug(2, False)
        becomes(1, 0, "all go, one stays for apps to see")
        time.sleep(1)
        card.plug(2, True)
        becomes([c], 1, "its monitor comes back")
        shows_new_scale(comp, name, 0, "a new scale after that")
        card.plug(2, False)
        becomes(1, 0, "it goes again")
        card.plug(0, True)
        becomes([a], 1, "another monitor comes to none")
        shows_new_scale(comp, name, 0, "a new scale on that one")
        card.plug(1, True)
        card.plug(2, True)
        becomes(3, 3, "the others come")
        # A loose cable: notices closer together than a screen takes to be set up or to show a frame.
        for ends_in in (True, False, True):
            for k in range(10):
                names = comp.names()
                if len(names) == 3:
                    comp.set_scale(names[1 + k % 2], 1 + k % 2)  # a frame is under way
                card.plug(1, False)
                time.sleep(0.003 * (k % 4))
                card.plug(1, True)
                time.sleep(0.003 * (k % 3))
            card.plug(1, ends_in)
            becomes(3 if ends_in else 2, 3 if ends_in else 2, f"a loose cable that ends {'in' if ends_in else 'out'}")
        for i in range(3):
            shows_new_scale(comp, name, i, f"a new scale on screen {i + 1} at the end")
        # A screen that goes while its frame is under way, with one left: the end of that frame
        # is still the one that went's, and no other screen's. The cable is pulled and frames are
        # asked for at once, until one of the pulls has found a frame under way.
        card.plug(2, False)
        becomes(2, 2, "two are left")
        ended = "the last frame of a screen that went has ended"
        since = len(comp.log())
        for k in range(20):
            if ended in comp.log()[since:]:
                break
            left, going = comp.names()
            for output in (going, left) if k % 2 else ():
                comp.set_scale(output, 1 + k // 2 % 2)
            card.plug(1, False)
            for output in () if k % 2 else (going, left):
                comp.set_scale(output, 1 + k // 2 % 2)
            becomes(1, 1, f"one of two goes, a frame under way or not ({k + 1})")
            card.plug(1, True)
            becomes(2, 2, f"it comes back ({k + 1})")
        time.sleep(1.2)  # past the giving up of a frame not heard of
        log = comp.log()
        check(ended in log[since:], f"{name}: a screen went with its frame under way, and the end of it was heard as its own")
        check("not heard of" not in log, f"{name}: the end of no frame was given up")
        check("page flip lost" not in log and comp.process.poll() is None, f"{name}: no frame was lost, and it runs")
        # What the drawing thread waited for. Switching a screen off takes a refresh, which
        # is the other thread's: the median, so that a busy machine does not decide.
        for what in (r"set up in ([0-9.]+) ms, its first picture in ([0-9.]+) ms", r"let go in ([0-9.]+) ms", r"surface ended in ([0-9.]+) ms"):
            times = [t if isinstance(t, tuple) else (t,) for t in re.findall(what, log)]
            columns = [sorted(float(t[i]) for t in times) for i in range(len(times[0]))] if times else []
            print(f"MEASURED {name}: {what.split(' (')[0]}: {len(times)} times, at most {[c[-1] for c in columns]} ms", flush=True)
            if not what.startswith("set up"):
                middle = columns[0][len(times) // 2] if times else None
                check(middle is not None and middle < 4, f"{name}: a screen that goes does not hold the drawing thread ('{what}', median {middle} ms)")


def asks_off_the_loop(target, renderer):
    """A monitor that takes long to answer (a virtual card's answers at once, so the thread that
    asks is made to wait): the screen already there draws at its pace meanwhile, and a notice that
    comes meanwhile is asked about too."""
    name = f"{renderer}, a slow monitor"
    card = Card(2)
    card.plug(1, False)
    # Its client draws as a piece of the shell does, which may have a layer surface.
    listener = socket.socket(socket.AF_UNIX)
    path = os.path.join(tempfile.mkdtemp(), "shell")
    listener.bind(path)
    listener.listen(1)
    shell = ("--shell", f"{target}/examples/probe-client --connect {path}")
    with Compositor(target, renderer, card, True, shell, ROUGE_COMPOSITOR_SCREENS_TEST_DELAY_MS="300") as comp:
        comp.started()
        client = hc.ShellProbe(listener)
        try:
            client("layer bar top 200 40 ff0000")
            done = []

            def draw():
                # A new picture each time, or nothing is drawn.
                end = time.monotonic() + 1.2
                while time.monotonic() < end:
                    done.append(client(f"layer-draw bar 200 40 {('ff0000', '00ff00')[len(done) % 2]}"))
                    time.sleep(0.008)
            drawing = threading.Thread(target=draw)
            drawing.start()
            time.sleep(0.3)
            since = hc.ask(comp.control, {"cmd": "frames"})["uptime_ms"]
            card.plug(1, True)
            came = hc.wait_for(lambda: len(comp.names()) == 2, 5)
            drawing.join()
            frames = [at for at, _ in hc.ask(comp.control, {"cmd": "frames", "output": comp.names()[0]})["frames"]["recent"]]
            gaps = [b - a for a, b in zip(frames, frames[1:]) if b > since]
            check(came and len(gaps) > 20 and max(gaps) < 150, f"{name}: the first screen draws on while the second is asked about "
                  f"({len(gaps)} frames since the cable went in, at most {max(gaps, default=0):.0f} ms apart; {len(done)} pictures, {set(done)})")
            card.plug(1, False)
            check(hc.wait_for(lambda: len(comp.names()) == 1, 5), f"{name}: it goes")
            card.plug(1, True)
            time.sleep(0.1)  # the thread has asked, and waits
            said = hc.ask(comp.control, {"cmd": "display_properties"})
            check(said["connectors"] == [] and "ask again" in said.get("why", ""), f"{name}: the card is not read for the control socket meanwhile ({said.get('why')})")
            card.plug(1, False)
            time.sleep(1)
            check(len(comp.names()) == 1 and card.lit() == 1, f"{name}: a cable pulled while it was asked about is heard of ({comp.names()})")
            card.plug(1, True)
            check(hc.wait_for(lambda: len(comp.names()) == 2 and card.lit() == 2, 5), f"{name}: and put back ({comp.names()})")
            check(hc.wait_for(lambda: len(hc.ask(comp.control, {"cmd": "display_properties"})["connectors"]) == 2, 3), f"{name}: and read once the thread is done")
        finally:
            client.close()


class Kernel:
    """The kernel's own record while it is on, on the clock of `time.monotonic` (T121): each
    page flip's end with its CRTC's index (a trace point of the DRM core; its count of refreshes
    jumps on this card, so missed ones are told by the time between two), and each CRTC switched on or off, which every mode set does (a probe on the virtual card)."""

    TRACING = "/sys/kernel/tracing"
    OURS = f"{TRACING}/instances/rouge-hotplug"
    # The virtual card's own function where it has one, else the DRM core's that it names instead.
    PROBES = {"on": ["vkms_crtc_atomic_enable", "drm_crtc_vblank_atomic_enable"],
              "off": ["vkms_crtc_atomic_disable", "drm_crtc_vblank_atomic_disable"]}

    def __enter__(self):
        known = {line.split()[2] for line in open("/proc/kallsyms")}
        for name, functions in self.PROBES.items():
            function = next(f for f in functions if f in known)
            root("sh", "-c", f"echo 'p:kprobes/hotplug_{name} {function} crtc=$arg1:x64' >>{self.TRACING}/kprobe_events")
        root("mkdir", self.OURS)
        root("sh", "-c", f"echo mono >{self.OURS}/trace_clock")
        for event in ("drm/drm_vblank_event_delivered", "kprobes/hotplug_on", "kprobes/hotplug_off"):
            root("sh", "-c", f"echo 1 >{self.OURS}/events/{event}/enable")
        return self

    def read(self):
        """`flips`: (when, CRTC's index); `sets`: (when, "on" or "off", CRTC)."""
        said = root("cat", f"{self.OURS}/trace")
        self.flips = [(float(t), int(c)) for t, c in re.findall(r"(\d+\.\d+): drm_vblank_event_delivered: .*crtc=(\d+)", said)]
        self.sets = [(float(t), what, crtc) for t, what, crtc in re.findall(r"(\d+\.\d+): hotplug_(on|off): .*crtc=(0x[0-9a-f]+)", said)]

    def __exit__(self, *_):
        for event in ("drm/drm_vblank_event_delivered", "kprobes/hotplug_on", "kprobes/hotplug_off"):
            root("sh", "-c", f"echo 0 >{self.OURS}/events/{event}/enable")
        root("rmdir", self.OURS)
        for name in self.PROBES:
            root("sh", "-c", f"echo '-:kprobes/hotplug_{name}' >>{self.TRACING}/kprobe_events")


# The most refreshes the first screen may miss as a second one comes or goes (T121).
MISSED_MOST = 1


def first_is_left_alone(target, renderer, switch):
    """A second monitor comes and goes, three times, while the first shows a picture that changes at
    every refresh (T121, D171): by the kernel's record the first screen's CRTC is never switched off
    or on (so no mode is set there) and it misses at most `MISSED_MOST` refreshes each time. With the
    switch off, as in the image today, nothing is set anywhere."""
    name = f"{renderer}, the first screen beside a second that comes and goes, switch {'on' if switch else 'off'}"
    card = Card(2)
    card.plug(1, False)
    listener = socket.socket(socket.AF_UNIX)
    path = os.path.join(tempfile.mkdtemp(), "shell")
    listener.bind(path)
    listener.listen(1)
    shell = ("--shell", f"{target}/examples/probe-client --connect {path}")
    with Compositor(target, renderer, card, switch, shell) as comp:
        comp.started()
        client = hc.ShellProbe(listener)
        stop, pictures = threading.Event(), []

        def draw():
            while not stop.is_set():
                pictures.append(client(f"layer-draw bar 200 40 {('ff0000', '00ff00')[len(pictures) % 2]}"))
                time.sleep(0.004)
        drawing = threading.Thread(target=draw)
        # What happened, and from when to when.
        windows = []

        def window(what, is_in=None):
            since = time.monotonic()
            if is_in is not None:
                card.plug(1, is_in)
                screens = 2 if switch and is_in else 1
                check(hc.wait_for(lambda: len(comp.names()) == screens, 5), f"{name}: {what}: {screens} screens ({comp.names()})")
            time.sleep(1)  # the time looked at, past the change
            windows.append((what, is_in, since, time.monotonic()))

        try:
            client("layer bar top 200 40 ff0000")
            with Kernel() as kernel:
                drawing.start()
                time.sleep(1)
                # The instrument first: with no cable touched.
                window("untouched")
                for k in range(3):
                    window(f"it comes ({k + 1})", True)
                    if switch:
                        # Its scale changed: the second screen is reconfigured, not the first.
                        other = comp.names()[1]
                        window(f"its scale changes ({k + 1})")
                        comp.set_scale(other, 2 - k % 2)
                        time.sleep(0.5)
                        windows[-1] = (*windows[-1][:3], time.monotonic())
                    window(f"it goes ({k + 1})", False)
                time.sleep(0.5)
                kernel.read()
        finally:
            stop.set()
            if drawing.ident:
                drawing.join()
            client.close()
        check(set(pictures) == {"ok"}, f"{name}: the picture was changed all along ({len(pictures)} times: {set(pictures)})")
        alone = {c for t, c in kernel.flips if t < windows[0][3]}
        if not check(len(alone) == 1, f"{name}: untouched, one CRTC shows frames ({alone})"):
            return
        first = alone.pop()
        flips = [t for t, c in kernel.flips if c == first]
        # One refresh: the usual time between two frames, untouched.
        since, to = windows[0][2:]
        untouched = [t for t in flips if since <= t <= to]
        period = sorted(b - a for a, b in zip(untouched, untouched[1:]))[len(untouched) // 2 - 1]
        seen, others = [], set()
        for what, is_in, since, to in windows:
            # From the last frame before it to the first after it.
            at = [t for t in flips if since <= t <= to]
            before, after = [t for t in flips if t < since][-1:], [t for t in flips if t > to][:1]
            row = before + at + after
            missed = sum(max(0, round((b - a) / period) - 1) for a, b in zip(row, row[1:]))
            seen.append(missed)
            sets = [(event, crtc) for t, event, crtc in kernel.sets if since <= t <= to]
            wanted = [] if not switch or is_in is None else ["on" if is_in else "off"]
            others |= {crtc for _, crtc in sets}
            check([event for event, _ in sets] == wanted and len(others) <= 1,
                  f"{name}: {what}: the card switched {wanted or 'nothing'}, never the first screen's CRTC ({sets})")
            check(len(at) > 40 and bool(after) and missed <= MISSED_MOST,
                  f"{name}: {what}: {len(at)} frames in {to - since:.1f} s, {missed} refreshes missed (at most {MISSED_MOST})")
        print(f"MEASURED {name}: refreshes missed, in order: {seen}; one refresh {period * 1e3:.2f} ms", flush=True)


def covered_on_every_screen(target, renderer):
    """Locked, screens come and go: every frame handed to any screen is the lock's cover, and
    "locked" is not said before a new screen's first. The check's build says of each frame how much
    of it is not the cover's color (a few in a hundred are the padlock and the field)."""
    name = f"{renderer}, locked"
    card = Card(3)
    card.plug(1, False)
    card.plug(2, False)
    with Compositor(target, renderer, card, True, ("--wallpaper", "gradient"), ROUGE_SCANOUT_CHECK_SEE="1") as comp:
        comp.started()
        state = lambda: hc.ask(comp.control, {"cmd": "lock_state"})["lock"]

        def seen(since):
            return [(m[1], int(m[2]), m[3] == "1") for m in re.finditer(r"SEEN (\S+) other=(\d+) said=(\d)", comp.log()[since:])]

        # The instrument first: unlocked, a screen is its wallpaper.
        comp.set_scale(comp.names()[0], 2)
        time.sleep(0.5)
        check(seen(0) and seen(0)[-1][1] > 60, f"{name}: a frame of the desktop is read as one ({seen(0)[-1:]})")
        hc.ask(comp.control, {"cmd": "lock"})
        check(hc.wait_for(lambda: state()["shown"], 5), f"{name}: locked, and said ({state()})")
        since = len(comp.log())

        def step(what, plugs, count, new, lit=None):
            mark, before = len(comp.log()), comp.names()
            for i, is_in in plugs:
                card.plug(i, is_in)
            lit = count if lit is None else lit
            came = hc.wait_for(lambda: len(comp.names()) == count and card.lit() == lit, 8)
            time.sleep(1.5)
            frames = seen(mark)
            worst = max((other for _, other, _ in frames), default=None)
            check(came and state()["shown"], f"{name}: {what}: {comp.names()}, locked is said ({state()})")
            check(worst is None or worst < 15, f"{name}: {what}: every frame is the cover ({len(frames)} frames, at most {worst} in 100 else)")
            for added in [n for n in comp.names() if n not in before] if new is None else new:
                first = next(((other, said) for n, other, said in frames if n == added), None)
                check(first is not None and not first[1], f"{name}: {what}: {added} has a frame, and locked is not said before it ({first})")

        step("one comes", [(1, True)], 2, None)
        step("another", [(2, True)], 3, None)
        step("the main one goes", [(0, False)], 2, None)
        step("it comes back", [(0, True)], 3, None)
        # All gone: one screen stays, dark, and a monitor takes it over.
        step("all go", [(0, False), (1, False), (2, False)], 1, [], lit=0)
        mark = len(comp.log())
        card.plug(1, True)
        check(hc.wait_for(lambda: card.lit() == 1, 8), f"{name}: one is plugged after all went")
        time.sleep(1.5)
        frames = seen(mark)
        check(frames and max(f[1] for f in frames) < 15 and not frames[0][2] and state()["shown"],
              f"{name}: its every frame is the cover, and locked is said after ({frames[:2]} of {len(frames)})")
        check(all(other < 15 for _, other, _ in seen(since)), f"{name}: no frame of the desktop on any screen while locked ({len(seen(since))} frames)")
        mark = len(comp.log())
        hc.ask(comp.control, {"cmd": "unlock"})
        check(hc.wait_for(lambda: seen(mark) and seen(mark)[-1][1] > 60, 5), f"{name}: opened by the test tool, the desktop is back ({seen(mark)[-1:]})")


def busy_while_lighting(target, renderer):
    """A card may refuse a page flip while a mode is set on another screen (a virtual card does
    not, so the refusals are planted): the frame is asked for again and nothing has failed."""
    name = f"{renderer}, busy while a screen is lit"
    card = Card(2)
    card.plug(1, False)
    env = dict(ROUGE_COMPOSITOR_SCREENS_TEST_DELAY_MS="300", ROUGE_COMPOSITOR_SCREENS_TEST_BUSY="3")
    with Compositor(target, renderer, card, True, **env) as comp:
        comp.started()
        card.plug(1, True)
        for k in range(20):  # frames are asked for on the first screen while the second is lit
            comp.set_scale(comp.names()[0], 1 + k % 2)
            time.sleep(0.05)
        check(hc.wait_for(lambda: len(comp.names()) == 2 and card.lit() == 2, 5), f"{name}: the second comes ({comp.names()})")
        log = comp.log()
        check("refused while a screen is lit" in log, f"{name}: a flip was refused meanwhile")
        check("frame not drawn" not in log, f"{name}: and counted as no failure")
        shows_new_scale(comp, name, 0, "a new scale after")


def short_of_bandwidth(target, renderer):
    """A card that refuses a new screen beside those that run (a virtual card never does, so the
    refusals are planted): asked again with their planes given up, then in smaller modes, and at
    last left dark, with one line, while the first screen runs on."""
    for refusals, what in ((1, "with the planes given up"), (3, "in a smaller mode"), (1000, "dark")):
        name = f"{renderer}, refused {refusals} times"
        card = Card(2)
        card.plug(1, False)
        with Compositor(target, renderer, card, True, ROUGE_COMPOSITOR_SCREENS_TEST_REFUSE=str(refusals)) as comp:
            comp.started()
            card.plug(1, True)
            if refusals < 1000:
                came = hc.wait_for(lambda: len(comp.names()) == 2 and card.lit() == 2, 10)
                sizes = [o["size"] for o in comp.outputs()]
                is_smaller = came and sizes[1][0] * sizes[1][1] < sizes[0][0] * sizes[0][1]
                check(came and is_smaller == (refusals > 1), f"{name}: the second comes {what} ({sizes})")
            else:
                said = hc.wait_for(lambda: "stays dark: refused by the check" in comp.log(), 30)
                time.sleep(0.5)
                lines = comp.log().count("stays dark")
                check(said and lines == 1 and len(comp.names()) == 1 and card.lit() == 1, f"{name}: it stays dark, said in one line ({lines})")
            shows_new_scale(comp, name, 0, "a new scale on the first")


def never_ends(target, renderer):
    """A thread that never ends, or dies with no word: given up after ten seconds, and the screen
    that is there runs on."""
    for env, said, after in ((dict(ROUGE_COMPOSITOR_SCREENS_TEST_DELAY_MS="600000"), "has not ended in 10 s", 1),
                             (dict(ROUGE_COMPOSITOR_SCREENS_TEST_PANIC="1"), "ended with no word", 2)):
        name = f"{renderer}, a thread that {'hangs' if after == 1 else 'dies'}"
        card = Card(2)
        card.plug(1, False)
        with Compositor(target, renderer, card, True, **env) as comp:
            comp.started()
            # The first thread is the one asked for at the first frame.
            check(hc.wait_for(lambda: said in comp.log(), 15), f"{name}: it is given up ({said!r} in the log)")
            card.plug(1, True)
            time.sleep(1)
            check(len(comp.names()) == after and card.lit() == after, f"{name}: a monitor put in then is {'a screen' if after == 2 else 'left'} ({comp.names()})")
            shows_new_scale(comp, name, 0, "a new scale on the first")


def dark_for_a_sleep(target, renderer):
    """T2683: the screens are put out on the card before the line on a sleep is let go, a monitor
    plugged then waits, and a person's wake lights them. The check plays the login service
    (headless-check.py, `LoginBus`). That a wake by the computer's clock leaves them off is in
    test/steps/dark_wake.py: how long a sleep was can be said only to a headless compositor."""
    name = f"{renderer}, a sleep and a wake"
    rt = tempfile.mkdtemp()
    bus, note, env = hc.as_session(rt)
    card = Card(2)
    card.plug(1, False)
    with note, Compositor(target, renderer, card, True, **env) as comp:
        comp.started()

        def sleeps():
            """The line let go: how many CRTCs showed a picture by then."""
            bus.sleeps(True)
            gone = select.select([bus.sleep_lines[-1]], [], [], 3)[0]
            return card.lit() if gone else None

        def wakes():
            n = len(bus.sleep_lines)
            bus.sleeps(False)
            assert hc.wait_for(lambda: len(bus.sleep_lines) > n, 3), "no new line"

        check(hc.wait_for(lambda: bus.sleep_lines, 5) and card.lit() == 1, f"{name}: one screen, lit, and a line on the sleep ({card.lit()})")
        lit = sleeps()
        check(lit == 0, f"{name}: the screen is off on the card by the time the line is let go ({lit} lit)")
        card.plug(1, True)
        time.sleep(2)
        check(card.lit() == 0 and len(comp.names()) == 1, f"{name}: a monitor plugged then is not lit, and waits ({card.lit()} lit, {comp.names()})")
        wakes()
        check(hc.wait_for(lambda: card.lit() == 2 and len(comp.names()) == 2, 8), f"{name}: the wake lights the screen, and sets up the one that waited ({card.lit()} lit, {comp.names()})")
        lit = sleeps()
        check(lit == 0, f"{name}: and both go out at the next sleep ({lit} lit)")
        wakes()
        check(hc.wait_for(lambda: card.lit() == 2, 5), f"{name}: and are lit again ({card.lit()} lit)")
        check("are not dark" not in comp.log() and "is not lit" not in comp.log() and comp.process.poll() is None, f"{name}: the card refused nothing")


def main():
    args = argparse.ArgumentParser()
    args.add_argument("--target", default="target/checked")
    target = os.path.abspath(args.parse_args().target)
    if subprocess.run(["sudo", "-n", "test", "-d", CONFIG]).returncode != 0:
        print("UNJUDGED screens: no virtual card can be made here, nothing was checked")
        return 0
    for renderer in ("pixman", "gles"):
        for connectors, switch in ((2, False), (1, True), (2, True), (3, True)):
            run(target, renderer, connectors, switch)
        comes_and_goes(target, renderer)
        for switch in (False, True):
            first_is_left_alone(target, renderer, switch)
        asks_off_the_loop(target, renderer)
        dark_for_a_sleep(target, renderer)
        busy_while_lighting(target, renderer)
        covered_on_every_screen(target, renderer)
        short_of_bandwidth(target, renderer)
        never_ends(target, renderer)
    ok = counts["FAIL"] == 0 and counts["PASS"] > 0
    print(f"{'PASS' if ok else 'FAIL'} screens: {counts['PASS']} PASS, {counts['FAIL']} FAIL")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
