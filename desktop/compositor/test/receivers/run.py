#!/usr/bin/env python3
"""Real programs in a sandbox as receivers of a drag (T3212; let_go.rs). Run by hand, not a check of the
workflow: it fetches browsers and installs Flatpak runtimes (needs a network and flatpak; the compositor built
with `test-hooks`, bins and examples).

    python3 -I test/receivers/run.py --target DIR --cache DIR [--renderer pixman|gles] [--repeat N]
        [--only chromium159,gtk4] [--busy-page] [--load N]

A Chromium or an Electron from its own release is put behind a security context of the check's, as a sandbox's;
Flathub's Chromium and the GTK 4 and Qt receivers run in real Flatpak sandboxes. One line a run: what arrived,
whether it is all of it, and how long after the release. A probe is what drags."""
import argparse
import importlib.util
import os
import platform
import re
import shutil
import signal
import subprocess
import tempfile
import time
import urllib.parse
import urllib.request
import zipfile

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("hc", os.path.join(HERE, "..", "headless-check.py"))
hc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(hc)

ARM = platform.machine() == "aarch64"
CFT = "https://cdn.playwright.dev/builds/cft/{}/" + ("linux-arm64/chrome-linux-arm64.zip" if ARM else "linux64/chrome-linux64.zip")
ELECTRON = "https://github.com/electron/electron/releases/download/v{0}/electron-v{0}-linux-" + ("arm64" if ARM else "x64") + ".zip"
DOWNLOADS = {"chromium159": CFT.format("159.0.8154.112"), "chromium160": CFT.format("160.0.8195.45"),
             "electron45": ELECTRON.format("45.8.3"), "electron46": ELECTRON.format("46.0.0-beta.9")}
GNOME, CHROMIUM, PYSIDE = "org.gnome.Platform//49", "org.chromium.Chromium", "PySide6-Essentials==6.12.1"
# name -> (kind, how)
RECEIVERS = {**{n: ("browser", "") for n in DOWNLOADS}, "flathub-chromium": ("browser", "flatpak"),
             "gtk4": ("gtk", "plain"), "gtk4-eager": ("gtk", "eager"), "qt": ("qt", "plain"), "qt-eager": ("qt", "eager"),
             "not-accepting-gtk4": ("gtk", "none"), "not-accepting-chromium159": ("browser", "none")}
FILE = "file:///dragged"
# payload -> (the probe's words, the size that is to arrive)
PAYLOADS = {"files": ("copy files", len(FILE)), "text": ("copy long=5242880", 5 << 20),
            "picture": ("copy picture=5242880", 5 << 20), "picture50": ("copy picture=52428800", 50 << 20)}

PAGE = """<!doctype html><title>receiver</title><body style="height:900px;background:#fc0"><script>
const say=s=>console.log('PAGE '+s), takes=!location.hash;
if(BUSY)setInterval(()=>{const e=performance.now()+150;while(performance.now()<e);},200);
for(const k of ['dragenter','dragover','drop'])addEventListener(k,e=>{if(takes)e.preventDefault();
if(k!='drop')return;e.preventDefault();const d=e.dataTransfer;
say('GOT '+(d.files.length?[...d.files][0].name.length+%d:d.getData('text/plain').length))});say('READY')</script>""" % (len(FILE) - len("dragged"))


def fetch(cache, name):
    home = os.path.join(cache, name)
    if not os.path.isdir(home):
        os.makedirs(home + ".new", exist_ok=True)
        archive = os.path.join(home + ".new", "a.zip")
        urllib.request.urlretrieve(DOWNLOADS[name], archive)
        subprocess.run(["unzip", "-q", "a.zip"], cwd=home + ".new", check=True)
        os.remove(archive)
        os.rename(home + ".new", home)
    return os.path.join(home, "electron") if name.startswith("electron") else next(
        os.path.join(r, "chrome") for r, _, files in os.walk(home) if "chrome" in files)


def command(name, args, payload, rt, work):
    """The receiver's command, and whether it is a sandbox of its own."""
    kind, how = RECEIVERS[name]
    if kind in ("gtk", "qt"):
        extra = [f"--env=PYTHONPATH={args.cache}/pyside"] if kind == "qt" else []
        return ["flatpak", "run", "--filesystem=" + HERE, "--filesystem=" + args.cache, *extra, "--command=python3", GNOME,
                os.path.join(HERE, "gtk4.py" if kind == "gtk" else "qt.py"), how, payload.rstrip("50")], True
    page = PAGE.replace("BUSY", "true" if args.busy_page else "false")
    url = "data:text/html," + urllib.parse.quote(page) + ("#none" if how == "none" else "")
    flags = ["--ozone-platform=wayland", "--enable-logging=stderr", "--no-first-run", "--password-store=basic",
             "--window-size=500,450", "--app=" + url]
    if name == "flathub-chromium":
        return ["flatpak", "run", CHROMIUM, "--user-data-dir=/tmp/receiver-profile", *flags], True
    base = name.removeprefix("not-accepting-")
    exe = [fetch(args.cache, base)]
    if base.startswith("electron"):
        exe += [HERE, "--no-sandbox"]
    flags.append("--user-data-dir=" + os.path.join(work, "profile"))
    if platform.freedesktop_os_release().get("ID") == "ubuntu" and not base.startswith("electron"):
        flags.append("--no-sandbox")
    return [*exe, *flags], False


def once(args, name, payload):
    work = tempfile.mkdtemp(prefix="receivers-")
    rt = os.path.join(work, "rt")
    os.mkdir(rt, 0o700)
    socket = "wayland-receivers"
    comp, ctl, cenv, log = hc.start(args.renderer, args.target, rt, socket, {"ROUGE_COMPOSITOR_TEST_INPUT": "1"})
    source = box = receiver = None
    said = os.path.join(work, "receiver.log")
    try:
        cmd, is_sandbox = command(name, args, payload, rt, work)
        env = dict(cenv)
        if not is_sandbox:
            box = hc.Sandbox(rt, "box", os.path.join(rt, socket), engine="org.flatpak", app="org.example.Receiver")
            env["WAYLAND_DISPLAY"] = box.path
        with open(said, "w") as out:
            receiver = subprocess.Popen(["dbus-run-session", "--", *cmd], env=env, stdout=out, stderr=subprocess.STDOUT,
                                        start_new_session=True)

        def lines(word):
            with open(said, errors="replace") as f:
                return re.findall(word + r"(?: (\d+))?", f.read())

        def windows():
            return sorted((w for w in hc.ask(ctl, {"cmd": "windows"})["windows"] if w["mapped"]), key=lambda w: w["id"])

        if not hc.wait_for(lambda: windows() and lines("READY"), 90):
            with open(said, errors="replace") as f:
                return "FAIL no window: " + f.read()[-600:].replace("\n", " | ")
        time.sleep(2)
        source = hc.Probe(args.target, cenv)
        source("toplevel 250 150 3355aa")
        hc.wait_for(lambda: len(windows()) == 2, 5)
        time.sleep(0.5)
        wr, ws = windows()
        on_a = (ws["x"] + ws["width"] // 2, ws["y"] + ws["height"] // 2)
        inside = lambda p: ws["x"] <= p[0] < ws["x"] + ws["width"] and ws["y"] <= p[1] < ws["y"] + ws["height"]  # noqa: E731
        on_b = next((x, y) for y in range(wr["y"] + 60, wr["y"] + wr["height"] - 5, 4)
                    for x in range(wr["x"] + 10, wr["x"] + wr["width"] - 20, 4) if not inside((x, y)))
        words, size = PAYLOADS[payload]
        source("clipboard")
        hc.ask(ctl, {"cmd": "test_button", "x": on_a[0], "y": on_a[1], "state": "press"})
        source("drag " + words)
        for i in range(6):
            hc.ask(ctl, {"cmd": "test_motion", "x": on_b[0] + i, "y": on_b[1]})
            source("frame 100")
            time.sleep(0.2)
        before = time.monotonic()
        hc.ask(ctl, {"cmd": "test_button", "x": on_b[0] + 5, "y": on_b[1], "state": "release"})
        got = None
        while got is None and time.monotonic() - before < (3 if RECEIVERS[name][1] == "none" else 15):
            source("frame 100", 20)
            got = (lines("GOT") or [None])[0]
        took = int(1000 * (time.monotonic() - before))
        if RECEIVERS[name][1] == "none":
            told = source("drag-cancelled")
            return ("OK" if got is None and told == "cancelled 1" else "FAIL") + f" accepted nothing: got {got}, source {told}"
        # (Qt gives a list of files back with its own line end.)
        ok = got is not None and int(got) in ((size, size + 2) if payload == "files" else (size,))
        return f"{'OK' if ok else 'FAIL'} got {got} of {size}" + (f", {took} ms after the release" if got else "")
    finally:
        if source:
            source("thaw")
            source.close()
        if receiver:
            with __import__("contextlib").suppress(ProcessLookupError):
                os.killpg(receiver.pid, signal.SIGKILL)
        if name == "flathub-chromium" or RECEIVERS[name][0] != "browser":
            subprocess.run(["flatpak", "kill", CHROMIUM if name == "flathub-chromium" else GNOME.split("//")[0]],
                           env=cenv, capture_output=True)
        if box:
            box.close()
        hc.stop(comp, log)
        with open(os.path.join(rt, socket + ".log"), errors="replace") as f:
            for line in f:
                if "panicked" in line:
                    print("    compositor:", line.strip()[:200])
        shutil.rmtree(work, ignore_errors=True)


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--target", required=True)
    p.add_argument("--cache", required=True)
    p.add_argument("--renderer", default="pixman")
    p.add_argument("--repeat", type=int, default=1)
    p.add_argument("--only", default=",".join(RECEIVERS))
    p.add_argument("--payloads")
    p.add_argument("--busy-page", action="store_true")
    p.add_argument("--load", type=int, default=0)
    args = p.parse_args()
    args.target, args.cache = os.path.abspath(args.target), os.path.abspath(args.cache)
    os.makedirs(args.cache, exist_ok=True)
    names = args.only.split(",")
    if any(RECEIVERS[n][0] in ("gtk", "qt") for n in names):
        subprocess.run(["flatpak", "install", "--user", "-y", "--noninteractive", "flathub", GNOME], check=True, capture_output=True)
    if "flathub-chromium" in names:
        subprocess.run(["flatpak", "install", "--user", "-y", "--noninteractive", "flathub", CHROMIUM], check=True, capture_output=True)
    if any(RECEIVERS[n][0] == "qt" for n in names) and not os.path.isdir(args.cache + "/pyside"):
        subprocess.run(["python3", "-m", "pip", "install", "-q", "--only-binary=:all:", "--python-version", "3.13",
                        "--target", args.cache + "/pyside", PYSIDE], check=True)
    busy = [subprocess.Popen(["sh", "-c", "while :; do :; done"]) for _ in range(args.load)]
    failed = 0
    try:
        for name in names:
            kind, how = RECEIVERS[name]
            payloads = (args.payloads.split(",") if args.payloads else
                        ["files"] if how == "none" else ["files", "text"] if kind == "browser" else ["files", "text", "picture", "picture50"])
            for payload in payloads:
                for n in range(args.repeat):
                    said = once(args, name, payload)
                    failed += not said.startswith("OK")
                    print(f"{args.renderer} {name} {payload} {n + 1}: {said}", flush=True)
    finally:
        for b in busy:
            b.kill()
    print(f"{failed} failed")
    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main())
