#!/usr/bin/env python3
"""T2131, a trial: buffers that the compositor makes on a card, drawn into and read by another program through
PipeWire. For a machine with a card, the kernel's vgem being one (test/shown/pack/job.sh).

    card-check.py TARGET PROGRAMS [--memory card|here] [--none-made]

TARGET: rouge-compositor and examples/probe-client. PROGRAMS: `picture` and `read`, compiled. Its last line is
"card-check: N ok, M red"; with `--memory card` a picture that ends in plain memory is red. With `--none-made` the
card is there and makes no buffer: every picture has to end in plain memory by itself."""
import argparse
import importlib.util
import os
import select
import socket
import subprocess
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
_spec = importlib.util.spec_from_file_location("speed", os.path.join(HERE, "..", "pack", "run.py"))
speed = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(speed)
hc = speed.hc
KINDS = [(what, half, choice, False) for what in ("window", "copy", "again") for half, choice in ((False, False), (True, True), (False, True))]
# An app that is slow with its first picture, while the window draws 60 times a second: it is lent every buffer, and
# has to be shown the last color all the same.
KINDS += [("window", False, True, True)]
SECOND = "804020"
results = []


def verdict(name, is_right, text):
    results.append(is_right)
    print(f"{'ok ' if is_right else 'RED'} {name}: {text}", flush=True)


def line(p, want, secs=5):
    end = time.monotonic() + secs
    while (left := end - time.monotonic()) > 0 and select.select([p.stdout], [], [], left)[0]:
        text = p.stdout.readline().decode().strip()
        if not text or text.startswith(want):
            return text
    return ""


def near(color, want):
    """Each part within 2: a picture at half the size is a mixture."""
    return all(abs(int(color[i:i + 2], 16) - int(want[i:i + 2], 16)) <= 2 for i in (0, 2, 4))


def slow_once(d, app, want):
    """The window draws 60 times a second while the app is busy with its first picture. It is lent every buffer
    meanwhile, or the case tried nothing; nobody draws into what it reads; and the last color comes."""
    for n in range(90):
        speed.said(d.apps[-1](f"repaint xrgb ff{(speed.COLORS[1], '30a0c0')[n % 2]}"), "the window")
        time.sleep(1 / 60)
    meanwhile = speed.asked(d.ctl, cmd="shown")["shown"]["picture"]
    speed.said(d.apps[-1](f"repaint xrgb ff{SECOND}"), "the window")
    first, changed, last, is_last = "", "", "none", False
    while text := line(app, ""):
        first = first or (text if text.startswith("first ") else "")
        changed = changed or (text if text.startswith("changed ") else "")
        if text.startswith("color "):
            last = text.split()[1]
            is_last = near(last, SECOND)
        if is_last:
            break
    is_right = first.startswith(f"first {want}") and not changed and is_last and meanwhile["no_buffer"] > 0
    return is_right, (f"{first or 'no first picture'}; {changed or 'never changed while it was read'}; the last: {last}; "
                      f"no buffer {meanwhile['no_buffer']} times, {len(meanwhile['pictures'])} pictures made")


class Shown:
    """The portal's place at the compositor's line: it asks, and is told the stream's number."""

    def __init__(self, path):
        self.s = socket.socket(socket.AF_UNIX, socket.SOCK_SEQPACKET)
        self.s.settimeout(10)
        self.s.connect(path)
        self.s.send(b"ask one")
        data, self.fds, _, _ = socket.recv_fds(self.s, 512, 1)
        words = data.decode().split()
        if words[0] != "stream":
            raise RuntimeError(f"no stream: {data}")
        self.node = words[2]

    def close(self):
        for fd in self.fds:
            os.close(fd)
        self.s.close()


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("target")
    ap.add_argument("programs")
    ap.add_argument("--memory", choices=("card", "here"), default="card")
    ap.add_argument("--none-made", action="store_true")
    a = ap.parse_args()
    if a.none_made:
        os.environ["ROUGE_SHOWN_NONE_MADE"] = "1"
    want = "card" if a.memory == "card" and not a.none_made else "plain"
    speed.TARGET = os.path.abspath(a.target)
    programs = os.path.abspath(a.programs)
    d = speed.Desktop(("shown", 0, 2, 0, (1280, 800)), "shm")
    others = []
    try:
        env = {**os.environ, "XDG_RUNTIME_DIR": d.rt, "DBUS_SESSION_BUS_ADDRESS": f"unix:path={d.rt}/bus", "HOME": d.rt}
        env.pop("WAYLAND_DISPLAY", None)
        log = open(os.path.join(d.rt, "pipewire.log"), "ab")
        for cmd, there in ((["dbus-daemon", "--session", "--nofork", f"--address=unix:path={d.rt}/bus"], "bus"), (["pipewire"], "pipewire-0"), (["wireplumber"], None)):
            others.append(subprocess.Popen(cmd, env=env, stdout=log, stderr=log))
            if there and not hc.wait_for(lambda: os.path.exists(os.path.join(d.rt, there)), 10):
                raise RuntimeError(f"{cmd[0]} does not start")
        front = speed.asked(d.ctl, cmd="windows")["windows"][-1]["id"]
        for what, half, choice, slow in KINDS:
            name = f"{what}{', half' if half else ''}{', layouts to choose from' if choice else ''}{', an app that is slow once' if slow else ''}"
            speed.said(d.apps[-1](f"repaint xrgb ff{speed.COLORS[1]}"), "the window")
            req = dict(what={"window": front} if what == "window" else what, half=half, picture=f"{programs}/picture", ask=f"{d.rt}/ask")
            if a.memory == "here":
                req["memory"] = "here"
            speed.asked(d.ctl, cmd="show", **req)
            shown = Shown(f"{d.rt}/ask")
            app = subprocess.Popen([f"{programs}/read", shown.node, *(["choice"] if choice else []), *(["slow"] if slow else [])], env=env, stdout=subprocess.PIPE, stderr=log, bufsize=0)
            others.append(app)
            if slow:
                verdict(name, *slow_once(d, app, want))
            else:
                first = line(app, "first ", 10)
                speed.said(d.apps[-1](f"repaint xrgb ff{SECOND}"), "the window")
                second = line(app, "color ")
                got = speed.asked(d.ctl, cmd="shown")["shown"]["picture"]
                kind, color, size = (first.split() + ["-"] * 4)[1:4]
                is_right = (kind == want and near(color, speed.COLORS[1]) and size == "x".join(map(str, got["size"]))
                            and second != "" and near(second.split()[1], SECOND) and not got["failed"])
                verdict(name, is_right, f"{first or 'no first picture'}; then {second or 'nothing'}; made: {got['buffers']}{', failed: ' + got['failed'] if got['failed'] else ''}")
            app.kill()
            app.wait()
            others.remove(app)
            speed.asked(d.ctl, cmd="show_end")
            shown.close()
            os.unlink(f"{d.rt}/ask")
    finally:
        for p in reversed(others):
            p.kill()
            p.wait()
        d.close()
        for text in getattr(speed.Desktop, "last_said", [])[-8:]:
            if "Extensions" not in text:
                print(f"      {text[:240]}")
    print(f"card-check: {sum(results)} ok, {len(results) - sum(results)} red", flush=True)
    return 0 if results and all(results) and len(results) == len(KINDS) else 1


if __name__ == "__main__":
    sys.exit(main())
