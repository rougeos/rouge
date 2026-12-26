#!/usr/bin/env python3
"""What other toolkits do with an activation token they are started with
(T511, T1296; docs/activation.md): real GTK 4, GTK 3, Qt 6 Widgets, Firefox
and Chromium under our compositor's headless backend, each started for a key
the person pressed in another app's window (the probe client's), which has the
keyboard at that moment, as a launcher starts it.

    start         the press's token under both of its names, as we give it:
                  XDG_ACTIVATION_TOKEN and the older DESKTOP_STARTUP_ID
    start-new     under the new name alone
    start-bare    without it
    second        the app is open and behind: the same command again with a
                  new press's token (GTK, Firefox and Chromium hand it to the
                  process that runs; Qt has no such thing)
    bus           the same by a call on the session bus, as our launcher
                  reaches an app that is started that way (GTK only): the token
                  as `activation-token` and the older `desktop-startup-id`

`second` and `bus` have a `-new` and a `-bare` too.

The browsers are also run as a person starts them: `firefox-tab` and
`chromium-tab` open a page the second time, which the open window takes as a
new tab, and `chromium-window` a new window without `--app`. For a tab, which
opens no window, `keyboard` and `attention` are the open window's.

Each case is one JSON line: `map_ms`, from the start to the new window on the
screen; `given`, how many times the app used the token it was given, and
`before_buffer`, whether that came before the window's first buffer (its
window then opens in front, and not behind for a moment); `others`, the
activations with any other token; `asked` and `asked_serial`, the tokens the
app asked for itself and how many named an input event; `asked_ids`, the app
ids those requests named; what the compositor says at the end: the window's
`app_id`, and its `keyboard` and `attention`; and `again`, whether the token
still brings a window forward after that, tried on the other app's: true only
of a token that the app did not use.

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
# The token's names, in a program's environment and in a call on the bus: the
# new one first.
VARIABLES = ("XDG_ACTIVATION_TOKEN", "DESKTOP_STARTUP_ID")
IN_CALL = ("activation-token", "desktop-startup-id")
# The names that each kind of case gives, of the two.
KINDS = {"": 2, "-new": 1, "-bare": 0}
ON_BUS = {"gtk4": "org.rouge.ToolkitCheck.Gtk", "gtk3": "org.rouge.ToolkitCheck.Gtk3"}
# The app's id, then the names; the token is in its environment.
CALL = """
import os, sys
from gi.repository import Gio, GLib
data = {name: GLib.Variant("s", os.environ["CALL_TOKEN"]) for name in sys.argv[2:]}
Gio.bus_get_sync(Gio.BusType.SESSION).call_sync(sys.argv[1], "/" + sys.argv[1].replace(".", "/"), "org.freedesktop.Application",
    "Activate", GLib.Variant("(a{sv})", (data,)), None, Gio.DBusCallFlags.NO_AUTO_START, 10000)
"""
APP_ID = re.compile(rf'xdg_activation_token_v1{OBJ}\.set_app_id\("([^"]*)"\)')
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


def command(name, root, profile, second=False):
    if name == "gtk4":
        return [sys.executable, os.path.join(HERE, "gtk_list.py")]
    if name == "gtk3":
        return [sys.executable, os.path.join(HERE, "gtk3_list.py")]
    if name == "qt-widgets":
        return [sys.executable, os.path.join(HERE, "qt_widgets.py")]
    if name == "firefox":
        return [os.path.join(root, "usr/lib64/firefox/firefox"), "--profile", profile, "--new-window", PAGE]
    if name == "firefox-tab":
        return [os.path.join(root, "usr/lib64/firefox/firefox"), "--profile", profile, PAGE]
    page = {"chromium": [f"--app={PAGE}"], "chromium-tab": [PAGE], "chromium-window": ["--new-window", PAGE] if second else [PAGE]}[name]
    return [os.path.join(root, "usr/lib64/chromium-browser/chromium-browser"), "--ozone-platform=wayland", "--no-sandbox",
            "--no-first-run", "--no-default-browser-check", "--disable-background-networking", "--disable-component-update",
            "--password-store=basic", f"--user-data-dir={profile}"] + page


def read_log(path, start, token):
    """What the app did from `start` (a byte of its log) on."""
    with open(path, errors="replace") as f:
        f.seek(start)
        lines = f.read().splitlines()
    out = {"given": 0, "before_buffer": None, "others": 0, "asked": 0, "asked_serial": 0, "asked_ids": []}
    drawn = set()
    for line in lines:
        if a := ATTACH.search(line):
            drawn.add(a.group(1))
        elif a := ACTIVATE.search(line):
            if token and a.group(2) == token:
                out["given"] += 1
                if out["given"] == 1:
                    out["before_buffer"] = a.group(3) not in drawn
            else:
                out["others"] += 1
        elif "get_activation_token(" in line:
            out["asked"] += 1
        elif re.search(rf"xdg_activation_token_v1{OBJ}\.set_serial\(", line):
            out["asked_serial"] += 1
        elif a := APP_ID.search(line):
            out["asked_ids"] = sorted({*out["asked_ids"], a.group(2)})
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", default="build/toolkits/root")
    ap.add_argument("--target", default="target/checked", help="where the compositor and its examples were built")
    ap.add_argument("--only", default="gtk4,gtk3,qt-widgets,firefox,firefox-tab,chromium,chromium-window,chromium-tab")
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

        def press():
            """The person goes to the probe's window and presses a key there; the
            token for that press. By the window's id: the app's may cover it."""
            ctl.ask({"cmd": "test_focus", "id": mine["id"]})
            ctl.ask({"cmd": "test_key", "code": 30})
            if [w["id"] for w in windows() if w["focused"]] != [mine["id"]]:
                raise RuntimeError("the probe's window does not have the keyboard")
            probe("keys")
            return probe("token last").split()[-1]

        for name in args.only.split(","):
            env = toolkits.client_env(root, rt, ["WAYLAND_DEBUG=client"])
            for variable in VARIABLES:
                env.pop(variable, None)

            def run(case, log_path, argv, names=()):
                """One start of the app, or a call to it, with the token by
                these names, judged; the process it left."""
                token = press()
                given = dict.fromkeys(names, token)
                before = {w["id"] for w in windows()}
                start = os.path.getsize(log_path) if os.path.exists(log_path) else 0
                log = open(log_path, "a")
                t0 = time.monotonic()
                proc = subprocess.Popen(argv, env=dict(env, **given), stdout=log, stderr=subprocess.STDOUT,
                                        start_new_session=True)
                new = None
                # A tab opens no window: a while, in case it does after all.
                is_tab = case.startswith("second") and name.endswith("-tab")
                while time.monotonic() - t0 < (3 if is_tab else 40) and not new:
                    new = next((w for w in windows() if w["id"] not in before), None)
                    time.sleep(0.01)
                took = round((time.monotonic() - t0) * 1000)
                time.sleep(args.settle)
                now = next((w for w in windows() if (w["id"] == new["id"] if new else is_tab and w["id"] != mine["id"])), {})
                probe(f"activate {token}")
                time.sleep(0.2)
                again = next(w["focused"] for w in windows() if w["id"] == mine["id"]) if now.get("focused") else None
                print(json.dumps({"toolkit": name, "case": case, "map_ms": took if new else None,
                                  **read_log(log_path, start, token if given else None),
                                  "app_id": now.get("app_id"), "keyboard": now.get("focused"), "attention": now.get("attention"),
                                  "again": again}), flush=True)
                if not new and not is_tab:
                    print(open(log_path, errors="replace").read()[-1500:].replace(token, "TOKEN"), flush=True)
                return proc

            for kind, n in KINDS.items():
                profile = os.path.join(work, f"{name}{kind}-profile")
                os.makedirs(profile)
                if name.startswith("firefox"):
                    with open(os.path.join(profile, "user.js"), "w") as f:
                        for k, v in toolkits.FIREFOX_PREFS.items():
                            f.write(f'user_pref("{k}", {toolkits.pref_value(v)});\n')
                # One log for all that reaches the app: the process that runs writes it.
                log_path = os.path.join(work, f"{name}{kind}.log")
                procs = [run("start" + kind, log_path, command(name, root, profile), VARIABLES[:n])]
                if name != "qt-widgets":
                    procs.append(run("second" + kind, log_path, command(name, root, profile, second=True), VARIABLES[:n]))
                if name in ON_BUS:
                    procs.append(run("bus" + kind, log_path, [sys.executable, "-c", CALL, ON_BUS[name], *IN_CALL[:n]], ["CALL_TOKEN"][:n]))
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
