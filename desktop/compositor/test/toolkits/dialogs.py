#!/usr/bin/env python3
"""What other toolkits' modal dialogs do under our compositor (T664;
docs/proposals/foreign-dialogs.md): real GTK 4, GTK 3, Qt 6 Widgets, Firefox
and Chromium, each opening a dialog of its own (the browsers: the file dialog
of a page's `<input type=file>`) at a click in its window.

Each case is one JSON line: `parent`, `modal` and `held`, what the compositor
says of the two windows; `keyboard`, whether the dialog has it; `centered`, how
far its middle is from its window's, in points; `kept`, whether a click on the
window leaves the dialog with the keyboard and opens no second one; `back`,
whether the window has the keyboard, is free and opens a dialog again after
Escape; `used`, the requests of the two protocols the app made, from
libwayland's log of it. A case ending in `-sandbox` goes through a sandbox's
socket, where the importer is not offered; `gtk4-handle` puts another program's
dialog (the probe client's) above it by the handle it gives out.

    dbus-run-session -- python3 dialogs.py --root build/toolkits/root --target target/checked
"""
import argparse
import importlib.util
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import time

import toolkits

HERE = os.path.dirname(os.path.abspath(__file__))
PAGE = "<!doctype html><title>dialog-main</title><label style='position:fixed;inset:0;background:teal'><input type=file hidden></label>"
USED = re.compile(r"-> (?:xdg_wm_dialog_v1|xdg_dialog_v1|zxdg_exporter_v[12]|zxdg_importer_v[12]|zxdg_imported_v[12])[#@]\d+\.\w+|-> xdg_toplevel[#@]\d+\.set_parent\((?!nil)")
ESCAPE = 1


def headless_check():
    spec = importlib.util.spec_from_file_location("headless_check", os.path.join(os.path.dirname(HERE), "headless-check.py"))
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    return m


def command(name, root, profile):
    page = "file://" + os.path.join(profile, "page.html")
    if name == "firefox":
        return [os.path.join(root, "usr/lib64/firefox/firefox"), "--profile", profile, "--new-window", page]
    if name == "chromium":
        return [os.path.join(root, "usr/lib64/chromium-browser/chromium-browser"), "--ozone-platform=wayland", "--no-sandbox", "--no-first-run",
                "--no-default-browser-check", "--disable-background-networking", "--disable-component-update", "--password-store=basic",
                f"--user-data-dir={profile}", f"--app={page}"]
    return [sys.executable, os.path.join(HERE, "dialog_app.py"), name]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", default="build/toolkits/root")
    ap.add_argument("--target", default="target/checked", help="where the compositor and its examples were built")
    ap.add_argument("--only", default="gtk4,gtk4-handle,gtk3,qt,firefox,chromium,gtk4-sandbox,gtk3-sandbox,qt-sandbox,firefox-sandbox,chromium-sandbox")
    args = ap.parse_args()
    root, target = os.path.abspath(args.root), os.path.abspath(args.target)
    hc = headless_check()
    work = tempfile.mkdtemp(prefix="toolkits-dialogs-")
    comp, rt, ctl = toolkits.start_compositor(os.path.join(target, "rouge-compositor"), work, 1)

    def windows():
        return [w for w in ctl.ask({"cmd": "windows"})["windows"] if w["mapped"]]

    def wait(pred, timeout=5):
        return hc.wait_for(pred, timeout)

    def click(w, x, y):
        ctl.ask({"cmd": "test_click", "x": w["x"] + x, "y": w["y"] + y})

    def middle(w):
        return (w["x"] + w["width"] / 2, w["y"] + w["height"] / 2)

    def run(case):
        name, _, how = case.partition("-")
        profile, log_path = os.path.join(work, case), os.path.join(work, case + ".log")
        os.makedirs(profile)
        with open(os.path.join(profile, "user.js"), "w") as f:
            for k, v in toolkits.FIREFOX_PREFS.items():
                f.write(f'user_pref("{k}", {toolkits.pref_value(v)});\n')
        with open(os.path.join(profile, "page.html"), "w") as f:
            f.write(PAGE)
        env = toolkits.client_env(root, rt, ["WAYLAND_DEBUG=client"])
        box = None
        if how == "sandbox":
            box = hc.Sandbox(rt, case, os.path.join(rt, "toolkits"), engine="org.example.Sandbox", app="org.example.App")
            env["WAYLAND_DISPLAY"] = box.path
        out = {"case": case}
        said = lambda: open(log_path, errors="replace").read()
        proc = subprocess.Popen(command(name, root, profile), env=env, stdout=open(log_path, "w"), stderr=subprocess.STDOUT, start_new_session=True)
        try:
            win = toolkits.find_window(ctl, "dialog-main")
            if not win:
                out["error"] = f"no window: {[w['title'] for w in windows()]} " + said()[-600:]
                return out
            time.sleep(2)  # the page, or the button, is there
            now = lambda: next(w for w in windows() if w["id"] == win["id"])
            others = lambda: [w for w in windows() if w["id"] != win["id"]]
            if how == "handle":
                h = wait(lambda: re.search(r"^handle (\S+)", said(), re.M))
                probe = hc.Probe(target, dict(os.environ, XDG_RUNTIME_DIR=rt, WAYLAND_DISPLAY="toolkits"))
                try:
                    click(now(), 40, 460)
                    wait(others)
                    ctl.ask({"cmd": "test_key", "code": ESCAPE})
                    wait(lambda: not others())
                    n = said().count("clicked")
                    probe(f"d import i {h.group(1)}")
                    probe("d open ask 300 150 aa5533 modal via=i")
                    d = others()[0]
                    click(now(), 40, 460)
                    out.update(parent=d["dialog"]["parent"] == win["id"], held=now()["dialog"]["held_by"] == d["id"], keyboard=d["focused"],
                               kept=said().count("clicked") == n and others()[0]["focused"])
                    probe("d close ask")
                    click(now(), 40, 460)
                    out["back"] = bool(wait(lambda: said().count("clicked") == n + 1))
                finally:
                    probe.close()
                return out
            click(now(), 40, 460)
            if not wait(others, 15):
                out["error"] = "no dialog: " + said()[-600:]
                return out
            time.sleep(1)
            w, d = now(), others()[-1]
            a, b = middle(w), middle(d)
            out.update(title=d["title"], size=[d["width"], d["height"]], parent=d["dialog"]["parent"] == w["id"], modal=d["dialog"]["modal"], held=w["dialog"]["held_by"] == d["id"],
                       keyboard=d["focused"], centered=[round(b[0] - a[0]), round(b[1] - a[1])])
            n = len(others())
            click(w, 12, w["height"] - 12)
            time.sleep(0.5)
            out["kept"] = len(others()) == n and others()[-1]["focused"]
            ctl.ask({"cmd": "test_key", "code": ESCAPE})
            closed = wait(lambda: not others())
            w = now()
            free = w["focused"] and w["dialog"]["held_by"] is None
            click(w, 40, 460)
            out["back"] = bool(closed and free and wait(others, 10))
            out["answers"] = all(w["answering"] for w in windows())
            return out
        finally:
            used = sorted({re.sub(r"[#@]\d+|\($|-> ", "", u) for u in USED.findall(said())})
            out["used"] = used
            toolkits.stop_window(proc)
            wait(lambda: not windows(), 10)
            if box:
                box.close()

    try:
        for case in args.only.split(","):
            print(json.dumps(run(case)), flush=True)
        print(json.dumps({"compositor": "runs" if comp.poll() is None else "ended"}), flush=True)
    finally:
        comp.terminate()
        try:
            comp.wait(10)
        except subprocess.TimeoutExpired:
            comp.kill()
        shutil.rmtree(work, ignore_errors=True)


if __name__ == "__main__":
    main()
