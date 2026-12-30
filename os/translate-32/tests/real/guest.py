#!/usr/bin/env python3
"""The Wine trial in the guest (drive.py): as root in the booted TEST image, one step a call. Prints what it
found. guest.py USER STEP [ARGUMENT]"""
import importlib.util
import json
import os
import shlex
import subprocess
import sys
import time
from xml.etree import ElementTree

HERE = os.path.dirname(os.path.abspath(__file__))


def beside(name, file):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, file))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


fg = beside("fg", "fg.py")
t32 = beside("t32", "t32.py")
DISK = "/dev/disk/by-id/virtio-real"
FILES = "/var/tmp/real"
APP = "org.winehq.Wine"


def sh(cmd, timeout=1800):
    return fg.sh(cmd, timeout=timeout)


def pins(name):
    text = open(f"{FILES}/wine-pins.sh").read()
    return [line.split() for line in text.split(f'\n{name}="\n')[1].split('"')[0].splitlines()]


INSIDE = "/var/data/real"


def work(user):
    """Where the trial's folder in the app's own data lies for the person: found by a file that the app writes."""
    try:
        return open("/run/t32-work").read()
    except FileNotFoundError:
        t32.run(user, f"flatpak run --command=sh {APP}//stable-25.08 -c 'mkdir -p {INSIDE} && : >{INSIDE}/here'")
        found = os.path.dirname(sh(f"find /home/{user} -path '*{APP}*' -name here | head -1")[1])
        print("the app's folder is", found)
        open("/run/t32-work", "w").write(found)
        return found


def prepare(user):
    os.makedirs(FILES, exist_ok=True)
    print(sh(f"tar -C {FILES} -xf {DISK} && chmod -R a+rX {FILES}"))
    print("kernel:", sh("uname -r; grep -o 'ia32_emulation=[a-z0-9]*' /proc/cmdline")[1])
    print("translator of the image:", sh(f"sha256sum {t32.TRANSLATOR} {FILES}/translator")[1])
    print(sh(f"mount --bind {FILES}/translator {t32.TRANSLATOR}"))
    since = int(time.time())
    print("desktop:", sh(f"rouge-session start {user}"))
    print("cleared:", t32.clear_desktop(since))


def install(user, which):
    # The person's own installation, where an app's store puts it, in their folder.
    print(t32.run(user, "flatpak remote-add --user --if-not-exists real https://dl.flathub.org/repo/flathub.flatpakrepo"))
    for ref, commit in pins(which):
        out = t32.run(user, f"flatpak install --user -y --noninteractive --no-related --no-deps real {ref} 2>&1 | tail -5; "
                            f"flatpak update --user -y --noninteractive --no-related --no-deps --commit={commit} {ref} 2>&1 | tail -5; "
                            f"flatpak info --user --show-commit {ref}", timeout=1200)
        print(ref, "pinned" if commit in out else f"NOT PINNED\n{out[-1500:]}")
    print(t32.run(user, "df -h ~"))
    print(t32.run(user, f"python3 -I -c {shlex.quote(fg.ALLOW.replace('if not words or ', 'if '))} {APP}"))
    print(t32.run(user, f"flatpak info --show-permissions {APP}//stable-25.08"))


def said(since):
    print("journal:", json.dumps(t32.journal(since), indent=1))
    print("translator:", sh(f"journalctl -t rouge-translate-32 --since=@{since} -o cat --no-pager | sort | uniq -c | sort -rn | head -40")[1])


def off(user):
    """With the switch off."""
    since = int(time.time())
    print(t32.run(user, f"timeout -k 5 60 flatpak run --command=wine {APP}//stable-25.08 cmd /c ver 2>&1 | tail -15"))
    said(since)


def console(user):
    since = int(time.time())
    print("switch:", t32.switch(True))
    folder = work(user)
    print(t32.run(user, f"cp -r {FILES}/win/. {folder}/ && sh {FILES}/wine-console.sh {folder} {INSIDE}", timeout=3000))
    print(t32.run(user, f"cd {work(user)} && for f in *.err; do echo \"== $f\"; grep -v '^$' $f | head -8; done"))
    said(since)


def window(user, what):
    """Starts a program with a window and returns while it shows."""
    since = int(time.time())
    open("/run/t32-since", "w").write(str(since))
    commands = {
        "notepad": r"'C:\windows\syswow64\notepad.exe' input.txt",
        "winecfg": "winecfg",
        "npp": "npp/notepad++.exe input.txt",
        "7zfm": r"'C:\Program Files (x86)\7-Zip\7zFM.exe'",
    }
    command = (f"flatpak run --cwd={INSIDE} --env=WINEDEBUG=err+all,fixme-all --command=wine "
               f"{APP}//stable-25.08 {commands[what]}")
    print(t32.run(user, f"systemd-run --user --collect --unit=real-{what} -p StandardOutput=file:/tmp/real-{what}.txt "
                        f"-p StandardError=file:/tmp/real-{what}.txt {command}"))
    start = time.time()
    seen = None
    # A new window of the compositor's is not told here: the picture says what shows.
    time.sleep(40)
    print("programs:", sh(f"ps -u {user} -o pid=,etimes=,times=,rss=,args= | grep -iE '\\.exe|wine' | head -30")[1])


def window_end(user, what):
    print("state:", t32.run(user, f"systemctl --user is-active real-{what}"))
    print(t32.run(user, f"grep -v '^$' /tmp/real-{what}.txt | head -40"))
    print(t32.run(user, f"timeout 30 flatpak kill {APP}; systemctl --user stop real-{what} 2>/dev/null; true"))
    time.sleep(3)
    said(int(open("/run/t32-since").read()))


def setup7(user):
    since = int(time.time())
    print(t32.run(user, f"cd {work(user)} && start=$(date +%s) && timeout -k 10 300 flatpak run --cwd={INSIDE} "
                        f"--env=WINEDEBUG=-all --command=wine {APP}//stable-25.08 7z-setup.exe /S; echo exit $? after $(($(date +%s)-start)) s; "
                        f"flatpak run --command=sh {APP}//stable-25.08 -c 'ls \"/var/data/wine/drive_c/Program Files (x86)/7-Zip\"'", timeout=600))
    said(since)


def default(user):
    """Flathub's default Wine (its newer way) with a 32-bit Windows program."""
    since = int(time.time())
    for n in ("first", "second"):
        # Into a file: what stays running would hold a pipe open.
        print(t32.run(user, f"start=$(date +%s); timeout -k 5 240 flatpak run --env=WINEPREFIX=/var/data/wine-default --env=WINEDEBUG=err+all,fixme-all "
                            f"--env=WINEDLLOVERRIDES=mscoree,mshtml= --command=wine {APP}//stable 'C:\\windows\\syswow64\\cmd.exe' /c ver >/tmp/default-{n} 2>&1; e=$?; "
                            f"echo ended $e after $(($(date +%s)-start)) s; grep -v -e '^$' -e waylanddrv: /tmp/default-{n} | head -30", timeout=320))
        print(t32.run(user, f"ps -o pid=,etimes=,args= -u $(id -u) | grep -iE '\\.exe|wine' | grep -v grep | head; timeout 30 flatpak kill {APP}; true"))
        time.sleep(3)
    said(since)


TOOLS = "org.rouge.Test.Real"


def whys(native, translated):
    """What the tests that did otherwise said, each kind of words once."""
    def read(path):
        said = {}
        for case in ElementTree.parse(path).getroot().iter("testcase"):
            child = next((c for c in case if c.tag in ("failure", "error", "skipped")), None)
            words = "ok" if child is None else child.tag + ": " + ((child.get("message") or child.text or "").strip().splitlines() or [""])[-1]
            said[str(case.get("name"))] = words[:200]
        return said
    one, other = read(native), read(translated)
    words = {}
    for name in sorted(set(one) | set(other)):
        a, b = one.get(name, "not run"), other.get(name, "not run")
        if a.split(":")[0] != b.split(":")[0]:
            words.setdefault(f"natively {a!r}\n  translated {b!r}", []).append(name)
    return "\n".join(f"{len(names)}x {names[0]}\n  {text}" for text, names in words.items())


def tools(user):
    """The command-line programs of suite.sh in an app's sandbox, against what the same app showed on the runner."""
    print(t32.run(user, f"flatpak remote-add --user --no-gpg-verify real-tools file://{FILES}/repo && "
                        f"flatpak install --user -y --noninteractive real-tools {TOOLS} 2>&1 | tail -8", timeout=900))
    print(t32.run(user, f"python3 -I -c {shlex.quote(fg.ALLOW.replace('if not words or ', 'if '))} {TOOLS}"))
    print(t32.run(user, f"timeout 60 flatpak run --command=bash {TOOLS} -c 'echo ran'"))
    since = int(time.time())
    print("switch:", t32.switch(True))
    print(t32.run(user, f"flatpak run --command=bash {TOOLS} -c 'ls -l /proc/self/fd; uname -m; nproc'"))
    print(t32.run(user, f"timeout -k 10 2400 flatpak run --command=bash {TOOLS} /usr/share/real/suite.sh /var/data/out", timeout=2600))
    found = os.path.dirname(sh(f"find /home/{user} -path '*{TOOLS}*' -name shell -path '*/out/*' | head -1")[1])
    for line in open(f"{FILES}/native.lines"):
        name = line.split()[0]
        rc, diff = sh(f"diff {FILES}/native-out/{name} {found}/{name}")
        print(f"the same: {name}" if not rc else f"NOT THE SAME: {name}\n{diff[:30000]}\n{sh(f'head -c 3000 {found}/{name}.err')[1]}")
        if rc and name == "pytests":
            print(whys(f"{FILES}/native-out/junit.xml", f"{found}/junit.xml"))
    print(sh(f"cat {found}/pytests.log | tail -30")[1])
    said(since)


def end(user):
    print("switch:", t32.switch(False))


if __name__ == "__main__":
    step = {"prepare": prepare, "install": install, "off": off, "console": console, "window": window, "window-end": window_end,
            "setup7": setup7, "default": default, "tools": tools, "end": end}[sys.argv[2]]
    step(sys.argv[1], *sys.argv[3:])
