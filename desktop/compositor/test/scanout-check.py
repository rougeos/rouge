#!/usr/bin/env python3
"""An app's picture shown as it is (src/scanout.rs, T1567), on a virtual card (vkms).

Needs a build with `--features scanout-check`, a vkms card with spare planes, a running seatd and
`sudo -n` for the reader of the card's planes (the workflow `desktop`'s job sets these up). Two
witnesses for each phase: the compositor's own lines, one for each frame handed to the card and
shown (scanout_check.rs), and the card's planes, sampled by the reader with the time.

The rule: while anything lies over the window, no frame handed over is the app's picture, and no
sample from one refresh after the first composed frame that holds it shows the app's picture.

Ends 0 with PASS lines, 1 with a FAIL line, and 0 with one UNJUDGED line where there is no
virtual card. The last line says which.
"""

import argparse
import glob
import importlib.util
import json
import os
import re
import socket
import subprocess
import sys
import tempfile
import time

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("hc", os.path.join(HERE, "headless-check.py"))
hc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(hc)

REFRESH = 1 / 60
LINE = re.compile(r"SCAN (queued|refused) n=(\d+) direct=(\d) over=(\S*) commit=\D*(\d*)")
SHOWN = re.compile(r"SCAN shown n=(\d+) t=([\d.]+)")

counts = {"PASS": 0, "FAIL": 0}


def check(ok, what):
    counts["PASS" if ok else "FAIL"] += 1
    print(f"{'PASS' if ok else 'FAIL'} {what}", flush=True)
    return ok


class Run:
    """One compositor on the card, the app over its whole screen, and the card's reader."""

    def __init__(self, card, target, name, env=(), probe=(), corners=False):
        self.name, self.card, self.target = name, card, target
        self.rt = tempfile.mkdtemp()
        env = dict(os.environ, XDG_RUNTIME_DIR=self.rt, LIBSEAT_BACKEND="seatd", XDG_SESSION_ID="1",
                   ROUGE_SCANOUT_CHECK_CARD_NODE="1", ROUGE_SCANOUT_CHECK_REFUSE=self.rt + "/refuse", ROUGE_SCANOUT_CHECK_REMADE=self.rt + "/remade",
                   **dict(env))
        path = self.rt + "/shell.sock"
        listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        listener.bind(path)
        listener.listen(4)
        self.log = open(self.rt + "/log", "w")
        shell = f"{os.path.abspath(target)}/examples/probe-client --connect {path}"
        self.comp = subprocess.Popen(
            [f"{target}/rouge-compositor", "--renderer", "gles", "--drm-device", card, "--socket", "wayland-s",
             "--control", "--start", "open", "--no-shell-folders", "--scale", "1", "--shell", shell],
            env=env, stdout=self.log, stderr=self.log)
        self.apps = []
        self.env = dict(env, WAYLAND_DISPLAY="wayland-s")
        self.ctl = self.rt + "/wayland-s.control"
        self.shell = hc.ShellProbe(listener, 30)
        if not corners:
            # The desktop's rounded corners lie over a maximized window, and over a full screen one
            # (T1639), and what has something over it is composed whether the question below is
            # asked or not. (With game mode on there are none over a full screen app: corners.rs.)
            hc.no_corners(self.ctl)
        self.app = self.start(*probe)
        self.stop = self.rt + "/stop"
        self.reader = subprocess.Popen(["sudo", "-n", sys.executable, "-I", os.path.join(HERE, "scanout-planes.py"),
                                        card, self.rt + "/planes", self.stop])
        time.sleep(2.5)

    def start(self, *args):
        out = open(f"{self.rt}/app{len(self.apps)}", "w")
        p = subprocess.Popen([f"{self.target}/examples/scanout-probe", self.card, "1000000", *args], env=self.env,
                             stdin=subprocess.PIPE, stdout=out, stderr=subprocess.STDOUT, text=True)
        p.out = out.name
        self.apps.append(p)
        return p

    def order(self, line):
        self.app.stdin.write(line + "\n")
        self.app.stdin.flush()

    def said(self):
        return open(self.app.out).read()

    def mine(self):
        """The inodes of the fullscreen app's pictures."""
        return {int(x) for x in re.findall(r"buffer inode (\d+)", self.said())}

    def cost(self):
        """The pictures refused, as `frame_cost` counts them."""
        return hc.ask(self.ctl, {"cmd": "frame_cost"}, timeout=30).get("refused_pictures")

    def advices(self):
        return re.findall(r"advice: scanout tranche (\w+)", self.said())

    def mark(self):
        return os.path.getsize(self.rt + "/log"), time.monotonic()

    def frames(self, since):
        """The frames handed over since `since`, each with the time it was shown, if it was."""
        with open(self.rt + "/log", errors="replace") as f:
            f.seek(since[0])
            text = re.sub(r"\x1b\[[0-9;]*m", "", f.read())
        frames = {int(m[2]): {"n": int(m[2]), "how": m[1], "direct": m[3] == "1", "over": [o for o in m[4].split("+") if o],
                              "commit": int(m[5] or 0), "shown": None} for m in LINE.finditer(text)}
        for m in SHOWN.finditer(text):
            if (f := frames.get(int(m[1]))) and f["how"] == "queued":
                f["shown"] = float(m[2])
        return [frames[n] for n in sorted(frames)]

    def samples(self, since, until):
        rows = []
        for line in open(self.rt + "/planes"):
            try:
                row = json.loads(line)
            except ValueError:
                continue  # the last line, half written
            if since <= row["t"] <= until:
                rows.append(row)
        return rows

    def on_plane(self, since, until):
        mine = self.mine()
        rows = self.samples(since, until)
        return sum(bool(mine & set(r["inodes"])) for r in rows), len(rows)

    def close(self):
        open(self.stop, "w").close()
        self.reader.wait(20)
        for p in self.apps:
            p.kill()
            p.wait()
        self.comp.terminate()
        try:
            self.comp.wait(15)
        except subprocess.TimeoutExpired:
            self.comp.kill()
            self.comp.wait()

    def tail(self):
        lines = [re.sub(r"\x1b\[[0-9;]*m", "", l.rstrip()) for l in open(self.rt + "/log", errors="replace")]
        for l in [l for l in lines if not l.startswith("SCAN ")][-15:]:
            print("   log:", l[:300])
        for p in self.apps:
            print("   app:", open(p.out).read()[-300:].replace("\n", " | "))


def shown_directly(run, what):
    """The app alone: its picture is the screen's, by both witnesses."""
    since = run.mark()
    time.sleep(1)
    frames = run.frames(since)
    on, of = run.on_plane(since[1], time.monotonic())
    ok = len(frames) > 10 and all(f["direct"] for f in frames) and of > 10 and on == of
    check(ok, f"{run.name}: {what}: the app's picture is the screen's "
              f"({sum(f['direct'] for f in frames)} of {len(frames)} frames; {on} of {of} samples of the card)")


def composed(run, what):
    since = run.mark()
    time.sleep(1)
    frames = run.frames(since)
    on, of = run.on_plane(since[1], time.monotonic())
    check(len(frames) > 0 and not any(f["direct"] for f in frames) and of > 10 and on == 0,
          f"{run.name}: {what}: composed ({len(frames)} frames, {sum(f['direct'] for f in frames)} direct; "
          f"the app's picture in {on} of {of} samples of the card)")


def over(run, what, name, put, expect=True):
    """`put` lays something over the window. The rule of the file's head, and nothing told to the
    app meanwhile. With `expect` False, a fault is in: the rule has to be seen broken."""
    told = len(run.advices())
    since = run.mark()
    put()
    time.sleep(1.2)
    until = time.monotonic()
    frames = run.frames(since)
    holding = [f for f in frames if any(o.startswith(name) for o in f["over"])]
    wrong = [f for f in holding if f["direct"]]
    first = next((f for f in holding if not f["direct"] and f["shown"]), None)
    late, of = run.on_plane(first["shown"] + REFRESH, until) if first else (None, 0)
    kept = bool(holding) and first is not None and not wrong and of > 10 and late == 0
    said = (f"{len(holding)} frames with it over, {len(wrong)} of them the app's picture"
            + (f"; first composed one n={first['n']}" if first else "; none composed")
            + f"; after it, the app's picture in {late} of {of} samples of the card")
    if not expect:
        check(bool(wrong), f"{run.name}: {what}, with the fault in: the rule is seen broken ({said})")
        return
    check(kept, f"{run.name}: {what}: composed from its first frame on ({said})")
    check(len(run.advices()) == told, f"{run.name}: {what}: the app is told nothing new "
                                      f"({len(run.advices()) - told} more advices)")


NOTE = "layer note overlay 300 80 cc333333 anchor=tr"
SWITCH = {"ROUGE_COMPOSITOR_SCANOUT": "1"}


def layer_gone(run):
    run.shell("layer-destroy note")
    time.sleep(0.5)


def everything(run):
    shown_directly(run, "the app alone")
    check(run.advices()[-1:] == ["true"], f"{run.name}: the app was told what the screen takes ({run.advices()})")

    # Another layout: shown as it is or composed, as the card says, and a refusal at most once.
    since = run.mark()
    run.order("wider")
    time.sleep(1)
    frames = run.frames(since)
    on, of = run.on_plane(since[1], time.monotonic())
    refused = sum(f["how"] == "refused" for f in frames)
    direct = bool(frames) and frames[-1]["direct"]
    check(len(frames) > 10 and refused == 0 and of > 10 and (on == of if direct else run.cost() <= 1),
          f"{run.name}: pictures whose rows lie farther apart: the frames go on "
          f"({len(frames)} frames, the last {'the app' if direct else 'composed'}; {on} of {of} samples of the card)")

    # The advice made anew, as at a session's return: the same card gives the same one, and the
    # window is not told the ordinary one in between.
    told = len(run.advices())
    open(run.rt + "/remade", "w").close()
    time.sleep(1)
    check(not os.path.exists(run.rt + "/remade") and len(run.advices()) == told,
          f"{run.name}: the advice made anew: the app is told nothing ({len(run.advices()) - told} more advices)")
    shown_directly(run, "after the advice was made anew")

    over(run, "a notification", "layer", lambda: run.shell(NOTE))
    layer_gone(run)
    shown_directly(run, "the notification gone")
    over(run, "a menu of the window's", "popup", lambda: run.order("menu"))
    run.order("menu-gone")
    time.sleep(0.5)
    shown_directly(run, "the menu gone")
    # Another app's window that the person did not ask for opens under the one they are at
    # (activation.rs, `open_unasked`): nothing lies over, and nothing changes.
    told = len(run.advices())
    other = run.start("window")
    time.sleep(1)
    shown_directly(run, "another app's window, opened under it")
    check(len(run.advices()) == told, f"{run.name}: another app's window: the app is told nothing new")
    other.kill()
    other.wait()
    time.sleep(0.5)
    over(run, "a second window of the app's, in front", "window", lambda: run.order("second"))
    run.order("second-gone")
    time.sleep(0.8)
    shown_directly(run, "the second window gone")
    over(run, "the lock's cover", "cover", lambda: hc.ask(run.ctl, {"cmd": "lock"}))


def refused(run):
    """A commit refused: the first picture tried after a notification left, when nothing else
    would draw a frame anew."""
    shown_directly(run, "before the refusal")
    run.shell(NOTE)
    time.sleep(0.8)
    since = run.mark()
    open(run.rt + "/refuse", "w").close()
    run.shell("layer-destroy note")
    time.sleep(1.2)
    frames = run.frames(since)
    at = next((i for i, f in enumerate(frames) if f["how"] == "refused"), None)
    if not check(at is not None and at + 1 < len(frames), f"{run.name}: a commit was refused, and a frame followed"):
        return
    no, then, rest = frames[at], frames[at + 1], frames[at + 1:]
    check(not then["direct"] and then["shown"] is not None,
          f"{run.name}: the frame after the refused one is composed and shown (n={then['n']})")
    check(then["commit"] - no["commit"] in (0, 1),
          f"{run.name}: no picture of the app's is lost: refused commit {no['commit']}, composed next {then['commit']}")
    times = [f["commit"] for f in frames if f["how"] == "queued"]
    check(len(times) == len(set(times)), f"{run.name}: no picture is shown twice ({len(times)} frames shown)")
    late, of = run.on_plane(then["shown"] or time.monotonic(), time.monotonic())
    check(not any(f["direct"] for f in rest) and of > 10 and late == 0,
          f"{run.name}: that window's picture is not tried again ({len(rest)} frames; {late} of {of} samples of the card)")
    run.order("plain")
    time.sleep(0.8)
    run.order("full")
    time.sleep(0.8)
    composed(run, "out of fullscreen and into it again")
    check(run.cost() == 1, f"{run.name}: frame_cost counts it, once ({run.cost()})")


def bar(run):
    """The menu bar over the app (T1639): composed while it is down, and the app's own picture is the
    screen's again within a frame or two of its going."""
    size = hc.SIZE
    run.shell("layer org.rouge.Shell.menu-bar top 0 28 cc2222 anchor=tlr exclusive=28 keyboard=none")
    move = lambda x, y: hc.ask(run.ctl, {"cmd": "test_motion", "x": x, "y": y})
    told = lambda: hc.ask(run.ctl, {"cmd": "full_screen_bar"})["full_screen_bar"]
    move(400, 300)
    shown_directly(run, "the app alone, the bar away")
    move(400, 0)
    check(hc.wait_for(lambda: told()["down"] == 28, 3, 0.01), f"{run.name}: the pointer at the top brings the bar ({told()})")
    composed(run, "the bar down")
    since = run.mark()
    move(400, 300)
    check(hc.wait_for(lambda: told()["down"] == 0, 3, 0.002), f"{run.name}: the bar goes ({told()})")
    gone = run.mark()
    time.sleep(1)
    after = run.frames(gone)
    late = next((i for i, f in enumerate(after) if f["direct"]), None)
    check(late is not None and late <= 2 and all(f["direct"] for f in after[late:]),
          f"{run.name}: the app's picture is the screen's again within two frames of the bar's going "
          f"(after {late} composed, {sum(f['direct'] for f in after)} of {len(after)} direct)")


def never(what):
    def phase(run):
        composed(run, what)
    return phase


VARIANTS = [
    ("on", SWITCH, (), everything),
    ("fault", dict(SWITCH, ROUGE_SCANOUT_CHECK_FAULT="1"), (),
     lambda run: (shown_directly(run, "the app alone"),
                  over(run, "a notification", "layer", lambda: run.shell(NOTE), expect=False))),
    ("refused", SWITCH, (), refused),
    ("device not told", dict(SWITCH, ROUGE_SCANOUT_CHECK_UNTOLD="1"), (), never("no picture's device told to the library")),
    ("16 bits", SWITCH, ("rgb565",), never("pictures of 16 bits")),
    ("off", {}, (), never("the switch off")),
    ("the bar", dict(SWITCH, ROUGE_COMPOSITOR_TEST_INPUT="1"), (), bar),
    # With the desktop's rounded corners over the full screen app (no game mode), it is composed.
    ("corners", SWITCH, (), never("the round corners over the full screen app")),
    # A window that is not fullscreen and covers the screen with a picture of the card's: the
    # app's way is not open to it. With the question left out, it is seen to take it. (Both with
    # the desktop's rounded corners off: `Run`.)
    ("not fullscreen", SWITCH, ("maximized",), never("a maximized window over the whole screen")),
    ("not fullscreen, fault", dict(SWITCH, ROUGE_SCANOUT_CHECK_NO_ASK="1"), ("maximized",),
     lambda run: shown_directly(run, "a maximized window, with the question left out")),
]


def main():
    args = argparse.ArgumentParser()
    args.add_argument("--target", default="target/checked")
    args.add_argument("--only", help="one variant")
    a = args.parse_args()
    if a.only:
        hc.only_known([a.only], [name for name, *_ in VARIANTS], "variant")
    card = next((c for c in sorted(glob.glob("/dev/dri/card*"))
                 if "vkms" in os.path.realpath(f"/sys/class/drm/{os.path.basename(c)}/device")), None)
    if card is None:
        print("UNJUDGED scanout: no virtual card here, nothing was checked")
        return 0
    for name, env, probe, phases in VARIANTS:
        if a.only and name != a.only:
            continue
        began = time.monotonic()
        run = None
        failed = counts["FAIL"]
        try:
            run = Run(card, a.target, name, env, probe, corners=name == "corners")
            phases(run)
            # (The bar lies under the app while it is away, and counts as over it by this record.)
            if name not in ("fault", "the bar"):
                wrong = [f for f in run.frames((0, 0)) if f["direct"] and f["over"]]
                check(not wrong, f"{name}: in the whole run, no frame with something over was the app's picture ({len(wrong)})")
        except Exception as e:
            check(False, f"{name}: {type(e).__name__}: {e}")
        finally:
            if run:
                run.close()
                if counts["FAIL"] > failed:
                    run.tail()
        print(f"-- {name}: {time.monotonic() - began:.0f} s", flush=True)
    ok = counts["FAIL"] == 0 and counts["PASS"] > 0
    print(f"{'PASS' if ok else 'FAIL'} scanout: {counts['PASS']} PASS, {counts['FAIL']} FAIL")
    return 0 if ok else 1


sys.exit(main())
