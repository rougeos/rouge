"""Computer setup on a new machine, by the keyboard alone: `setup40.py WORK OUT`. The account and
recovery panels: no picture after anything is typed, none of the recovery panel, and nothing of
the tree is printed but `yes` and `no` there."""
import base64
import importlib.util
import os
import re
import secrets
import sys
import time
import traceback
from pathlib import Path
from types import SimpleNamespace

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, "os/tests")
import integrity_lib as lib  # noqa: E402
from drive import Desk  # noqa: E402

tmp, out = Path(sys.argv[1]), Path(sys.argv[2])
lib.A = SimpleNamespace(work=str(tmp / "guest"), out=str(tmp / "guest"), disk=str(tmp / "test.raw"),
                        enrolled_vars=lib.vmtest.enrolled_vars(str(tmp / "keys"), str(tmp / "enrolled.fd")))
# The test's own words for the panels, plus Back.
source = open("os/tests/setup-walk-guest.py").read().replace('"continue": "Continue",', '"continue": "Continue", "back": "Back",')
(tmp / "walk.py").write_text(source)
spec = importlib.util.spec_from_file_location("walk_words", tmp / "walk.py")
words = importlib.util.module_from_spec(spec)
spec.loader.exec_module(words)

unit, app = "rouge-setup-first.service", "/usr/lib/rouge/apps/onboarding"
real = "--shell /usr/libexec/rouge-setup/program"
start_line = re.search(r"^ExecStart=.*$", open(f"os/services/setup/units/{unit}").read(), re.M).group()
assert real in start_line
start_line = start_line.replace(real, f'--shell "/usr/bin/kit-react start --app {app} --bundle {app}/dist/app.mjs"')
reads = "[Service]\nExecStartPost=busctl --user set-property org.a11y.Bus /org/a11y/bus org.a11y.Status IsEnabled b true\n"
early, bus = "/run/systemd/user/default.target.wants", "at-spi-dbus-bus.service"
tmpfiles = (f"d /run/systemd/user 0755 root root -\nd /run/systemd/user/{bus}.d 0755 root root -\n"
            f"f~ /run/systemd/user/{bus}.d/90-g52.conf 0644 root root - {base64.b64encode(reads.encode()).decode()}\n"
            f"d {early} 0755 root root -\nL {early}/{bus} - - - - /usr/lib/systemd/user/{bus}\n")
password = "g52-" + "".join(secrets.choice("abcdefghijklmnopqrstuvwxyz0123456789") for _ in range(12))
RESULTS = []


def verdict(step, good, note=""):
    RESULTS.append((step, bool(good)))
    print(f"STEP {'PASS' if good else 'FAIL'} {step} {note}", flush=True)
    return bool(good)


def run(case):
    q = str(tmp / f"qmp-{case}")
    args = ["-vga", "none", "-device", "virtio-vga,xres=1280,yres=800", "-device", "qemu-xhci", "-device", "usb-kbd",
            "-device", "usb-tablet", "-qmp", f"unix:{q},server=on,wait=off"]
    args += lib.smbios_cred("rouge.test.greeter", "1") + lib.smbios_cred("tmpfiles.extra", tmpfiles)
    args += lib.smbios_cred(f"systemd.unit-dropin.{unit}~90-i40", f"[Service]\nExecStart=\n{start_line}\n")
    v = lib.vm(lib.overlay(case), case, memory=6144, extra_args=args)
    d = Desk(lambda *a, **k: "", q, str(out))
    d.size = (1280, 800)

    def says(command, limit=0):
        rc, text = v.run(f"python3 -I /run/g52/walk.py {command} 2>/dev/null", timeout=limit + 150)
        lines = [line.strip() for line in text.replace("\r", "").splitlines() if line.strip()]
        return lines[-1] if rc == 0 and lines else "no"

    def at(key):
        return says(f"focused {key}") == "yes"

    def comes(key, what, limit=10):
        return says(f"wait {key} {what} {limit}", limit) == "yes"

    def note(text):
        print(f"note: {case}: {text}", flush=True)

    def panel(key, picture=True):
        good = says(f"heading {key} 60", 60) == "yes"
        if not good:
            raise RuntimeError(f"no panel {key}")
        time.sleep(3)
        if picture:
            d.shot(f"{case}-{key}")
            note(f"{key}: before any key the keyboard is at {says('where')}")

    def tab_to(key, limit=20):
        for n in range(limit + 1):
            if at(key):
                return n
            d.key("tab")
            time.sleep(0.2)
        return None

    def forward(key, next_key, button="continue", picture_focus=None):
        """Tab to the button, Return."""
        n = tab_to(button)
        if not verdict(f"{case}: {key}: Tab reaches the button", n is not None, f"({n} Tabs)"):
            raise RuntimeError(f"{key}: no button")
        time.sleep(0.8)
        if picture_focus:
            d.shot(f"{case}-{picture_focus}")
        d.key("ret")
        if says(f"heading {next_key} 20", 20) != "yes":
            verdict(f"{case}: {key}: Return goes on", False)
            d.key("spc")
        else:
            verdict(f"{case}: {key}: Return goes on", True)

    try:
        v.start()
        if case == "offline":
            v.qmp("set_link", name="n0", up=False)
        v.login(300)
        v.run("mkdir -p /run/g52/out && chmod 755 /run/g52 && chmod 1777 /run/g52/out", check=True)
        lib.push_file(v, str(tmp / "walk.py"), "/run/g52/walk.py")
        v.run("chmod 644 /run/g52/walk.py", check=True)
        if says("ready 90", 90) != "yes":
            note("the program was not on the accessibility bus; setup started once more")
            v.run(f"systemctl restart {unit}", check=True)
            says("ready 90", 90)

        panel("welcome")
        verdict(f"{case}: welcome: the button has the keyboard without a press", at("start"))
        forward("welcome", "language-page", "start", picture_focus="welcome-focus")
        panel("language-page")
        forward("language-page", "wifi-page")
        panel("wifi-page")
        forward("wifi-page", "zone-page", picture_focus="wifi-focus")
        panel("zone-page")
        if not at("zone-list"):
            note(f"Tabs from arrival to the zone list: {tab_to('zone-list')}")
        time.sleep(0.6)
        d.key("home")
        for _ in range(5):
            if comes("utc", "there", 3):
                break
            d.key("down")
        d.shot(f"{case}-zone-chosen")
        forward("zone-page", "privacy-page")
        panel("privacy-page")
        verdict(f"{case}: privacy: the first switch has the keyboard without a press", at("location"))
        tab_to("usage")
        d.shot(f"{case}-privacy-focus-usage")
        time.sleep(0.6)
        d.key("spc")
        verdict(f"{case}: privacy: Space turns a switch", comes("usage", "unchecked", 5))
        forward("privacy-page", "account-page")

        # Back by keyboard, once, and forward again.
        panel("account-page")
        verdict(f"{case}: account: Full name has the keyboard without a press", at("full"))
        n = None
        for i in range(20):
            if at("back"):
                n = i
                break
            d.key("shift+tab")
            time.sleep(0.2)
        if verdict(f"{case}: account: Shift+Tab reaches Back", n is not None, f"({n})"):
            time.sleep(0.8)
            d.shot(f"{case}-account-focus-back")
            d.key("spc")  # Return is the default button's, which is Continue, still off
            panel("privacy-page", picture=False)
            note(f"privacy again: keyboard at {says('where')}")
            forward("privacy-page", "account-page")
            panel("account-page", picture=False)
            verdict(f"{case}: account again after Back: Full name has the keyboard", at("full"))
        d.type(words.FULL)
        d.key("tab")
        verdict(f"{case}: account: Tab goes to Account name", at("account"))
        d.key("tab")
        verdict(f"{case}: account: Tab goes to Password", at("password"))
        d.type(password)
        d.key("tab")
        verdict(f"{case}: account: Tab goes to Confirm", at("confirm"))
        d.type(password)
        d.key("ret")
        if says("heading recovery-page 15", 15) == "yes":
            note("Return in Confirm password goes on to the recovery key")
        else:
            note("Return in Confirm password does not go on; Tab to Continue")
            n = tab_to("continue")
            verdict(f"{case}: account: Tab reaches Continue", n is not None, f"({n})")
            time.sleep(0.8)
            d.key("ret")

        panel("recovery-page", picture=False)
        start = [k for k in ("kept", "continue", "back") if at(k)]
        note(f"recovery: before any key the keyboard is at: {start or 'none of the checkbox, Continue and Back'}")
        verdict(f"{case}: recovery: the keyboard is on the panel without a press", bool(start))
        n = tab_to("kept")
        verdict(f"{case}: recovery: Tab reaches the checkbox", n is not None, f"({n})")
        time.sleep(0.8)
        d.key("spc")
        verdict(f"{case}: recovery: Space ticks it", comes("kept", "checked", 5))
        n = tab_to("continue")
        verdict(f"{case}: recovery: Tab reaches Continue", n is not None, f"({n})")
        time.sleep(0.8)
        d.key("ret")
        rc, text = v.run(f"python3 -I /run/g52/walk.py judge {case} 2>&1", timeout=600)
        got = words.results(rc, text)
        bad = [k for k, ok in got.items() if not ok]
        verdict(f"{case}: setup ends signed in with what was chosen", got and not bad, f"{bad}")
        time.sleep(20)
        d.shot(f"{case}-desktop")
    except Exception:  # noqa: BLE001
        traceback.print_exc()
        verdict(f"{case}: the walk ran to its end (NOT a product verdict)", False)
        note("survey " + says("survey"))
    finally:
        if v.alive():
            try:
                v.poweroff(60)
            finally:
                v.stop()
        else:
            v.stop()


for case in ("cable", "offline"):
    print(f"#### {case}", flush=True)
    run(case)
bad = [s for s, ok in RESULTS if not ok]
print(f"SUMMARY {len(RESULTS) - len(bad)} passed, {len(bad)} failed: {bad}")
