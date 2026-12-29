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


def work(user):
    return f"/home/{user}/.var/app/{APP}/data/real"


def prepare(user):
    os.makedirs(FILES, exist_ok=True)
    print(sh(f"tar -C {FILES} -xf {DISK} && chmod -R a+rX {FILES}"))
    print("kernel:", sh("uname -r; grep -o 'ia32_emulation=[a-z0-9]*' /proc/cmdline")[1])
    print("translator of the image:", sh(f"sha256sum {t32.TRANSLATOR} {FILES}/translator")[1])
    print(sh(f"mount --bind {FILES}/translator {t32.TRANSLATOR}"))
    since = int(time.time())
    print("desktop:", sh(f"rouge-session start {user}"))
    print("cleared:", t32.clear_desktop(since))
    print(sh(f"runuser -u {user} -- sh -c 'mkdir -p {work(user)} && cp -r {FILES}/win/. {work(user)}/' && df -h / /home/{user}"))


def install(user, which):
    print(sh("flatpak remote-add --system --if-not-exists real https://dl.flathub.org/repo/flathub.flatpakrepo"))
    for ref, commit in pins(which):
        rc, out = sh(f"flatpak install --system -y --noninteractive --no-related --no-deps real {ref} && "
                     f"flatpak update --system -y --noninteractive --no-related --no-deps --commit={commit} {ref}")
        rc2, have = sh(f"flatpak info --system --show-commit {ref}")
        print(ref, "pinned" if have.strip() == commit else f"NOT PINNED {rc} {have}\n{out[-1500:]}")
    print(sh("df -h /")[1])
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
    print(t32.run(user, f"sh {FILES}/wine-console.sh {work(user)}", timeout=3000))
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
    command = (f"flatpak run --cwd={work(user)} --env=WINEDEBUG=err+all,fixme-all --command=wine "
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
    print(t32.run(user, f"cd {work(user)} && start=$(date +%s) && timeout -k 10 300 flatpak run --cwd={work(user)} "
                        f"--env=WINEDEBUG=-all --command=wine {APP}//stable-25.08 7z-setup.exe /S; echo exit $? after $(($(date +%s)-start)) s; "
                        f"flatpak run --command=sh {APP}//stable-25.08 -c 'ls \"/var/data/wine/drive_c/Program Files (x86)/7-Zip\"'", timeout=600))
    said(since)


def default(user):
    """Flathub's default Wine (its newer way) with a 32-bit Windows program."""
    since = int(time.time())
    for n in ("first", "second"):
        print(t32.run(user, f"start=$(date +%s); timeout -k 10 300 flatpak run --env=WINEPREFIX=/var/data/wine-default --env=WINEDEBUG=err+all,fixme-all "
                            f"--command=wine {APP}//stable 'C:\\windows\\syswow64\\cmd.exe' /c ver 2>&1 | grep -v '^$' | tail -12; "
                            f"echo after $(($(date +%s)-start)) s; timeout 60 flatpak kill {APP}; true", timeout=600))
    said(since)


def end(user):
    print("switch:", t32.switch(False))


if __name__ == "__main__":
    step = {"prepare": prepare, "install": install, "off": off, "console": console, "window": window, "window-end": window_end,
            "setup7": setup7, "default": default, "end": end}[sys.argv[2]]
    step(sys.argv[1], *sys.argv[3:])
