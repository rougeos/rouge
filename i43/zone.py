"""T3089: Return in the first setup's search for a time zone. `zone.py WORK OUT -`: its own machine, with no account.
The setup is started in the test stand-in's place as the image test G52 does, and walked with the machine's keys."""
import base64
import os
import re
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
guest_dir = tmp / "guest"
lib.A = SimpleNamespace(work=str(guest_dir), out=str(guest_dir), disk=str(tmp / "test.raw"),
                        enrolled_vars=lib.vmtest.enrolled_vars(str(tmp / "keys"), str(tmp / "enrolled.fd")))
q = str(tmp / "qmp")
unit, app = "rouge-setup-first.service", "/usr/lib/rouge/apps/onboarding"
start = re.search(r"^ExecStart=.*$", open(f"{HERE}/setup-first.service").read(), re.M).group()
real = "--shell /usr/libexec/rouge-setup/program"
assert real in start
start = start.replace(real, f'--shell "/usr/bin/kit-react start --app {app} --bundle {app}/dist/app.mjs"')
reads = ("[Service]\nExecStartPost=busctl --user set-property org.a11y.Bus /org/a11y/bus org.a11y.Status "
         "IsEnabled b true\n")
early, bus = "/run/systemd/user/default.target.wants", "at-spi-dbus-bus.service"
tmpfiles = (f"d /run/systemd/user 0755 root root -\nd /run/systemd/user/{bus}.d 0755 root root -\n"
            f"f~ /run/systemd/user/{bus}.d/90-g52.conf 0644 root root - {base64.b64encode(reads.encode()).decode()}\n"
            f"d {early} 0755 root root -\nL {early}/{bus} - - - - /usr/lib/systemd/user/{bus}\n")
v = lib.vm(lib.overlay("t"), "t", memory=9216, extra_args=[
    "-vga", "none", "-device", "virtio-vga,xres=1280,yres=800", "-device", "qemu-xhci", "-device", "usb-kbd", "-device", "usb-tablet",
    "-qmp", f"unix:{q},server=on,wait=off",
    *lib.smbios_cred("rouge.test.greeter", "1"), *lib.smbios_cred("tmpfiles.extra", tmpfiles),
    *lib.smbios_cred(f"systemd.unit-dropin.{unit}~90-i43", f"[Service]\nExecStart=\n{start}\n")])
d = Desk(None, q, str(out))
d.size = (1280, 800)
failed = []


def says(command, limit=0):
    rc, text = v.run(f"python3 -I /run/g52/walk.py {command} 2>/dev/null", timeout=limit + 150)
    lines = [x.strip() for x in text.replace("\r", "").splitlines() if x.strip()]
    return lines[-1] if rc == 0 and lines else "no"


def verdict(step, good):
    print("STEP", "PASS" if good else "FAIL", step, flush=True)
    if not good:
        failed.append(step)
    return good


def need(step, good):
    if not verdict(step, good):
        d.shot("stopped")
        raise RuntimeError(step)


def reaches(key):
    for _ in range(30):
        if says(f"focused {key}") == "yes":
            return True
        d.key("tab")
    return False


def activates(key):
    need(f"the keyboard reaches {key}", reaches(key))
    time.sleep(0.6)
    d.key("spc")


def panel(key):
    need(f"the panel {key} comes", says(f"heading {key} 90", 90) == "yes")
    time.sleep(0.6)


def next_panel():
    need("Continue is there to press", says("wait continue enabled 30", 30) == "yes")
    activates("continue")


def on_zone(tag):
    time.sleep(3)
    d.shot(tag)
    zone = says("heading zone-page 3", 3) == "yes"
    gone = says("heading privacy-page 2", 2) == "yes"
    utc = says("wait utc there 2", 2) == "yes"
    print(tag, "on the zone panel:", zone, "on the next one:", gone, "UTC still named as selected:", utc, flush=True)
    return zone and not gone, utc


def search(words, tag):
    need(f"the keyboard reaches the search field ({tag})", reaches("search"))
    d.key("end")
    for _ in range(45):
        d.key("backspace")
    for c in words:
        d.key("spc" if c == " " else c)
    time.sleep(3)
    d.shot(tag + "-typed")


code = 0
try:
    v.start()
    v.login(300)
    v.run("mkdir -p /run/g52/out && chmod 755 /run/g52 && chmod 1777 /run/g52/out", check=True)
    lib.push_file(v, f"{HERE}/setup-walk-guest.py", "/run/g52/walk.py")
    v.run("chmod 644 /run/g52/walk.py", check=True)
    rc, pin = v.run("cat /usr/lib/rouge/kit/source-commit")
    verdict("the image is the one under test", os.environ.get("I43_PIN", "?") in pin)
    if says("ready 90", 90) != "yes":
        v.run(f"systemctl restart {unit}", check=True)
    need("the setup's program is there", says("ready 90", 90) == "yes")
    panel("welcome")
    activates("start")
    panel("language-page")
    next_panel()
    panel("wifi-page")
    next_panel()
    panel("zone-page")
    need("the list of time zones is there", says("wait zone-list there 30", 30) == "yes")
    # UTC is chosen first, so that "another zone than the one searched for" is a known one.
    need("the keyboard reaches the list", reaches("zone-list"))
    time.sleep(0.6)
    d.key("home")
    for _ in range(5):
        if says("wait utc there 3", 3) == "yes":
            break
        d.key("down")
    need("UTC is chosen", says("wait utc there 3", 3) == "yes")
    d.shot("zone-utc")
    for n in (1, 2):
        for words, tag in (("qqqzzz", "none"), ("san", "many")):
            search(words, f"{tag}{n}")
            d.key("ret")
            stays, utc = on_zone(f"{tag}{n}-return")
            need(f"T3089 {tag} found, round {n}: Return with nothing picked does not go on", stays)
            verdict(f"T3089 {tag} found, round {n}: and nothing else was picked", utc)
    # What Control-A does in this field: recorded by picture only.
    search("abc", "ctrl-a")
    d.key("ctrl+a")
    d.key("x")
    time.sleep(2)
    d.shot("ctrl-a-then-x")
    for n, words in ((1, "reykjavik"), (2, "ouagadougou")):
        search(words, f"one{n}")
        d.key("ret")
        stays, utc = on_zone(f"one{n}-return")
        verdict(f"T3089 one city found, round {n}: the first Return picks it and stays", stays and not utc)
        for k in (2, 3):
            d.key("ret")
            time.sleep(4)
            d.shot(f"one{n}-return-{k}")
            went = says("heading privacy-page 5", 5) == "yes"
            print(f"round {n}: after Return number {k}, on the next panel:", went, flush=True)
            if went:
                break
        verdict(f"T3089 round {n}: a later Return presses the highlighted Continue", went)
        if went:
            need("Back is there", reaches("back"))
            d.key("spc")
            panel("zone-page")
except Exception:  # noqa: BLE001
    traceback.print_exc()
    code = 1
finally:
    print("SUMMARY failed:", failed, flush=True)
    if v.alive():
        try:
            v.poweroff(60)
        finally:
            v.stop()
    else:
        v.stop()
sys.exit(code or bool(failed))
