#!/usr/bin/env python3
"""What other toolkits do with an activation token they are started with
(T511; docs/activation.md): real GTK 4, Qt 6 Widgets, Firefox and Chromium
under our compositor's headless backend, each started for a press the person
made in another app's window (the probe client's), as a launcher starts it.

    start         the press's token in XDG_ACTIVATION_TOKEN
    start-bare    without it
    second        the app is open and behind: the same command again with a
                  new press's token (GTK, Firefox and Chromium hand it to the
                  process that runs; Qt has no such thing)
    second-bare   the same without it

Each case is one JSON line: `map_ms`, from the start to the new window on the
screen; `given`, whether the window was activated with the token it was given,
and `before_buffer`, whether that came before the window's first buffer (its
window then opens in front, and not behind for a moment); `others`, the
activations with any other token; `asked` and `asked_serial`, the tokens the
app asked for itself and how many named an input event; and what the
compositor says at the end: `keyboard` and `attention` of the new window.

The app's own side is read from libwayland's log of it (WAYLAND_DEBUG), which
holds the tokens: it stays in the run's folder and goes with it.

    dbus-run-session -- python3 activation.py --root build/toolkits/root --target target/checked
"""
import argparse
import json
import os
import re
import select
import shutil
import subprocess
import sys
import tempfile
import time

import toolkits

HERE = os.path.dirname(os.path.abspath(__file__))
PAGE = "data:text/html,<title>toolkit-page</title>"
OBJ = r"[#@](\d+)"
ACTIVATE = re.compile(rf'xdg_activation_v1{OBJ}\.activate\("([^"]*)", wl_surface{OBJ}\)')
ATTACH = re.compile(rf"wl_surface{OBJ}\.attach\(wl_buffer{OBJ}")


class Probe:
    """The other app: the compositor's probe client, one command a line."""

    def __init__(self, target, env):
        self.p = subprocess.Popen([os.path.join(target, "examples", "probe-client")], env=env,
                                  stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, bufsize=1)

    def __call__(self, line):
        self.p.stdin.write(line + "\n")
        self.p.stdin.flush()
        r, _, _ = select.select([self.p.stdout], [], [], 10)
        return self.p.stdout.readline().strip() if r else "(no answer)"


def command(name, root, profile):
    if name == "gtk4":
        return [sys.executable, os.path.join(HERE, "gtk_list.py")]
    if name == "qt-widgets":
        return [sys.executable, os.path.join(HERE, "qt_widgets.py")]
    if name == "firefox":
        return [os.path.join(root, "usr/lib64/firefox/firefox"), "--profile", profile, "--new-window", PAGE]
    return [os.path.join(root, "usr/lib64/chromium-browser/chromium-browser"), "--ozone-platform=wayland", "--no-sandbox",
            "--no-first-run", "--no-default-browser-check", "--disable-background-networking", "--disable-component-update",
            "--password-store=basic", f"--user-data-dir={profile}", f"--app={PAGE}"]


def read_log(path, start, token):
    """What the app did from `start` (a byte of its log) on."""
    with open(path, errors="replace") as f:
        f.seek(start)
        lines = f.read().splitlines()
    out = {"given": False, "before_buffer": None, "others": 0, "asked": 0, "asked_serial": 0}
    drawn = set()
    for line in lines:
        if a := ATTACH.search(line):
            drawn.add(a.group(1))
        elif a := ACTIVATE.search(line):
            if token and a.group(2) == token:
                out["given"], out["before_buffer"] = True, a.group(3) not in drawn
            else:
                out["others"] += 1
        elif "get_activation_token(" in line:
            out["asked"] += 1
        elif re.search(rf"xdg_activation_token_v1{OBJ}\.set_serial\(", line):
            out["asked_serial"] += 1
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", default="build/toolkits/root")
    ap.add_argument("--target", default="target/checked", help="where the compositor and its examples were built")
    ap.add_argument("--only", default="gtk4,qt-widgets,firefox,chromium")
    ap.add_argument("--settle", type=float, default=3.0, help="how long after the window's map the app is still watched")
    args = ap.parse_args()
    root, target = os.path.abspath(args.root), os.path.abspath(args.target)
    work = tempfile.mkdtemp(prefix="toolkits-activation-")
    comp, rt, ctl = toolkits.start_compositor(os.path.join(target, "rouge-compositor"), work, 1)

    def windows():
        return [w for w in ctl.ask({"cmd": "windows"})["windows"] if w["mapped"]]

    try:
        probe = Probe(target, dict(os.environ, XDG_RUNTIME_DIR=rt, WAYLAND_DISPLAY="toolkits"))
        probe("toplevel 300 200 3355aa")
        mine = windows()[0]
        at = (mine["x"] + 20, mine["y"] + 20)

        def press():
            """The person clicks the probe's window; the token for that press."""
            ctl.ask({"cmd": "test_click", "x": at[0], "y": at[1]})
            probe("pointer")
            return probe("token last").split()[-1]

        for name in args.only.split(","):
            env = toolkits.client_env(root, rt, ["WAYLAND_DEBUG=client"])
            env.pop("XDG_ACTIVATION_TOKEN", None)

            def run(case, log_path, argv):
                """One start of the app, judged; the process it left."""
                token = press()
                bare = case.endswith("-bare")
                before = {w["id"] for w in windows()}
                start = os.path.getsize(log_path) if os.path.exists(log_path) else 0
                log = open(log_path, "a")
                t0 = time.monotonic()
                proc = subprocess.Popen(argv, env=env if bare else dict(env, XDG_ACTIVATION_TOKEN=token), stdout=log,
                                        stderr=subprocess.STDOUT, start_new_session=True)
                new = None
                while time.monotonic() - t0 < 40 and not new:
                    new = next((w for w in windows() if w["id"] not in before), None)
                    time.sleep(0.01)
                took = round((time.monotonic() - t0) * 1000)
                time.sleep(args.settle)
                now = next((w for w in windows() if new and w["id"] == new["id"]), {})
                print(json.dumps({"toolkit": name, "case": case, "map_ms": took if new else None,
                                  **read_log(log_path, start, None if bare else token),
                                  "keyboard": now.get("focused"), "attention": now.get("attention")}), flush=True)
                if not new:
                    print(open(log_path, errors="replace").read()[-1500:].replace(token, "TOKEN"), flush=True)
                return proc

            for bare in ("", "-bare"):
                profile = os.path.join(work, f"{name}{bare}-profile")
                os.makedirs(profile)
                if name == "firefox":
                    with open(os.path.join(profile, "user.js"), "w") as f:
                        for k, v in toolkits.FIREFOX_PREFS.items():
                            f.write(f'user_pref("{k}", {toolkits.pref_value(v)});\n')
                # One log for the app's two starts: the second's is written by the process that runs.
                log_path = os.path.join(work, f"{name}{bare}.log")
                argv = command(name, root, profile)
                procs = [run("start" + bare, log_path, argv)]
                if name != "qt-widgets":
                    procs.append(run("second" + bare, log_path, argv))
                for p in reversed(procs):
                    toolkits.stop_window(p)
                end = time.monotonic() + 10
                while time.monotonic() < end and len(windows()) > 1:
                    time.sleep(0.1)
        probe.p.kill()
    finally:
        comp.terminate()
        try:
            comp.wait(10)
        except subprocess.TimeoutExpired:
            comp.kill()
        shutil.rmtree(work, ignore_errors=True)


if __name__ == "__main__":
    main()
