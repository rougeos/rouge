#!/usr/bin/env python3
"""Runs web-probe's measurements on Linux under our own compositor with no screen, and says which
of them came out. The engine's environment (CEF_PATH, KIT_CEF_DIR, KIT_WEB_HELPER) is the
caller's (crates/web-cef). The pictures and the probe's output go to --out.

    python3 -I tests/tools/web-probe/run-linux.py --compositor BIN --probe BIN --out DIR

It ends what it started, and ends with `PASS: 0 failed` or `FAIL: n failed`.
"""
import argparse
import os
import re
import shutil
import signal
import subprocess
import sys
import tempfile
import time

# (name, the pattern a good run's output holds)
CHECKS = (
    ("the first page drew a first frame", r"^cold first frame: Some\("),
    ("a second view drew a first frame", r"^warm first frame .*: Some\("),
    ("the screen's picture was taken", r"^screen chart: saved"),
    ("an animating page presented frames", r"frames presented in the last 5 s: [1-9]"),
    ("a resize was answered by frames of the new width", r"matched by a frame of exactly that width: [1-9]"),
    ("twice the pixels at scale 2", r"^scale 2: .*frame Some\(\(760, "),
    ("the page repainted under the pointer", r"^pointer move to the frame with the hover change: n=[1-9]"),
    ("a click reached the field", r'^click in field: Some\("focus:field"\)'),
    ("typed characters reached the page", r"^key to the next frame after the page saw the character: n=[1-9]"),
    ("the select's list came as a second picture", r"^select popup frames: [1-9]"),
    ("the wheel scrolled the page", r"^wheel to the next frame after the page scrolled: n=[1-9]"),
)


def main():
    a = argparse.ArgumentParser()
    a.add_argument("--compositor", required=True)
    a.add_argument("--probe", required=True)
    a.add_argument("--out", required=True)
    a.add_argument("--size", default="1920x1200")
    args = a.parse_args()
    out = os.path.abspath(args.out)
    os.makedirs(out, exist_ok=True)
    rt = tempfile.mkdtemp(prefix="wp-")
    env = dict(os.environ, XDG_RUNTIME_DIR=rt, KIT_PROBE_OUT=out, KIT_NEW_INSTANCE="test", KIT_WEB_DEBUG="1")
    for name in ("WAYLAND_DISPLAY", "DISPLAY", "NOTIFY_SOCKET"):
        env.pop(name, None)
    log = open(os.path.join(out, "compositor.log"), "w")
    comp = subprocess.Popen([os.path.abspath(args.compositor), "--headless", "--size", args.size, "--renderer", "pixman",
                             "--socket", "wayland-wp", "--control", "--no-shell-folders", "--wallpaper", "none"],
                            env=env, stdout=log, stderr=subprocess.STDOUT)
    text = ""
    try:
        ctl = os.path.join(rt, "wayland-wp.control")
        end = time.monotonic() + 20
        while not os.path.exists(ctl):
            if comp.poll() is not None or time.monotonic() > end:
                sys.exit("the compositor did not start; its log is in " + log.name)
            time.sleep(0.1)
        penv = dict(env, WAYLAND_DISPLAY="wayland-wp", KIT_PROBE_COMPOSITOR=ctl, KIT_INSPECT=os.path.join(rt, "inspect.sock"))
        probe = subprocess.Popen(["dbus-run-session", "--", os.path.abspath(args.probe), "measure"], env=penv,
                                 stdout=subprocess.PIPE, stderr=subprocess.STDOUT, start_new_session=True)
        try:
            text = probe.communicate(timeout=420)[0].decode(errors="replace")
        except subprocess.TimeoutExpired:
            os.killpg(probe.pid, signal.SIGKILL)
            text = probe.communicate()[0].decode(errors="replace") + "\nTIMEOUT: the probe did not end in 420 s\n"
        text += f"\nprobe exit status: {probe.returncode}\n"
    finally:
        comp.send_signal(signal.SIGTERM)
        try:
            comp.wait(10)
        except subprocess.TimeoutExpired:
            comp.kill()
        log.close()
        shutil.rmtree(rt, ignore_errors=True)
    with open(os.path.join(out, "probe.log"), "w") as f:
        f.write(text)
    print(text)
    failed = [name for name, pattern in CHECKS if not re.search(pattern, text, re.M)]
    if not re.search(r"^probe exit status: 0$", text, re.M):
        failed.append("the probe ended on its own with status 0")
    for name in failed:
        print("FAIL:", name)
    print(f"{len(CHECKS) + 1 - len(failed)} of {len(CHECKS) + 1} passed")
    print("PASS: 0 failed" if not failed else f"FAIL: {len(failed)} failed")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
