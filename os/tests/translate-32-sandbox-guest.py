#!/usr/bin/env python3
"""The translator for 32-bit programs inside a real Flatpak sandbox (task
T2408; os/tests/accounts.py, part T32). Runs as root in the booted TEST image,
standard library only, with one signed-in person. The app is made here: a
small signed repository (os/tests/flatpak-repo.sh) and on its runtime
org.rouge.Test.Bits32, which carries 32-bit programs and asks for nothing.

    t32.py USER             the row's facts, with the few instructions of
                            os/tests/translate-32-guest.py as the program
    t32.py USER DEVICE      a trial: DEVICE holds a tar of 32-bit programs and
                            of a newer translator, made by
                            os/translate-32/tests/sandbox.sh
    t32.py USER window DEVICE
                    the trial's window: starts USER's desktop and, in it, the
                    32-bit program with a window, and returns while it shows
    t32.py USER window-end
                    reads what that program wrote, and ends it and the switch

Prints one JSON object on its last line.
"""
import difflib
import hashlib
import importlib.util
import json
import os
import re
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
g40 = beside("g40", "g40.py")
WORK = "/run/t32"
APP = "org.rouge.Test.Bits32"
UNIT = "rouge-translate-32.service"
TRANSLATOR = "/usr/libexec/rouge-translate-32/rouge-translate-32"
ENTRY = "/proc/sys/fs/binfmt_misc/rouge-translate-32"
SECONDS = 60


def sh(cmd):
    return fg.sh(cmd, timeout=900)


def switch(on):
    rc, out = sh(f"systemctl {'start' if on else 'stop'} {UNIT}")
    return {"rc": rc, "out": out, "registered": os.path.exists(ENTRY)}


def run(user, cmd, timeout=SECONDS + 60):
    """`cmd` as the person, and as its last line how it ended."""
    try:
        # What a program writes need not be text: cat -v makes it so.
        return fg.as_user(user, f"o=$(mktemp) && {{ {cmd} >$o 2>&1; e=$?; cat -v $o; rm $o; echo \"exit $e\"; }}",
                          timeout=timeout)[1]
    except subprocess.TimeoutExpired:
        return f"no end after {timeout} s"


def inside(name, *args):
    return f"timeout -k 5 {SECONDS} flatpak run --cwd=/tmp --command=/app/bin/{name} {APP} {' '.join(args)}"


def install(user, programs, context=""):
    """Makes the repository and the app with these files (path under the
    app's /app: source), and installs it for the person."""
    rc, out = sh(f"bash {HERE}/flatpak-repo.sh {WORK}/repo-dir")
    if rc:
        raise RuntimeError(f"the repository: {out[-1500:]}")
    app = f"{WORK}/app"
    for path, source in programs.items():
        os.makedirs(os.path.dirname(f"{app}/files/{path}"), exist_ok=True)
        sh(f"cp -L {shlex.quote(source)} {shlex.quote(f'{app}/files/{path}')}")
        os.chmod(f"{app}/files/{path}", 0o755)
    os.makedirs(f"{app}/export", exist_ok=True)
    arch = sh("flatpak --default-arch")[1]
    with open(f"{app}/metadata", "w") as f:
        f.write(f"[Application]\nname={APP}\nruntime=org.rouge.Test.Platform/{arch}/1\n"
                f"sdk=org.rouge.Test.Platform/{arch}/1\ncommand=true\n{context}")
    gpg = f"--gpg-homedir={WORK}/repo-dir/gnupg"
    rc, out = sh(f"key=$(GNUPGHOME={WORK}/repo-dir/gnupg gpg --batch --with-colons --list-secret-keys | "
                 f"awk -F: '/^fpr:/ {{ print $10; exit }}'); flatpak build-export --gpg-sign=$key {gpg} "
                 f"{WORK}/repo-dir/repo {app} stable")
    if rc:
        raise RuntimeError(f"the app: {out[-1500:]}")
    os.chmod(WORK, 0o755)
    # The machine has no network, so the account's source from outside would only be waited for. A
    # second call of this file has a repository with a new key.
    run(user, "flatpak remote-modify --user --disable flathub")
    run(user, f"flatpak uninstall --user -y --noninteractive {APP}; flatpak remote-delete --user --force t32")
    added = run(user, f"flatpak remote-add --user --gpg-import={WORK}/repo-dir/key.gpg t32 file://{WORK}/repo-dir/repo")
    done = run(user, f"flatpak install --user -y --noninteractive t32 {APP}", timeout=600)
    if not done.endswith("exit 0"):
        raise RuntimeError(f"the install: {added}\n{done}")
    # The person's answer to the question of an app's first start, which here has no word to say yes
    # to (os/services/answers/README.md): nobody is there to press the dialog.
    said = run(user, f"python3 -I -c {shlex.quote(fg.ALLOW.replace('if not words or ', 'if '))} {APP}")
    if not said.endswith("exit 0"):
        raise RuntimeError(f"the answer at the first start: {said}")


def journal(since):
    """What the computer wrote down about the programs since then."""
    out = sh(f"journalctl -b --since=@{since} -o cat --no-pager | grep -iE "
             f"'seccomp|SIGSYS|type=1326|audit.*sig=31|dumped core|rouge-translate|would refuse|bits32' | tail -40")[1]
    return out.splitlines()


def row(user, out):
    with open(f"{WORK}/small", "wb") as f:
        f.write(g40.program())
    install(user, {"bin/small": f"{WORK}/small", "bin/true": "/usr/bin/true"})
    # The sandbox has a filter of its own (2), and the program is a good one.
    out["filter"] = run(user, f"flatpak run --command=bash {APP} -c 'while read -r a b; do "
                              f"[ $a = Seccomp: ] && echo $b; done < /proc/self/status; true'")
    since = int(time.time())
    out["installed-at"] = since
    out["off"] = run(user, inside("small"))
    out["start"] = switch(True)
    out["on"] = run(user, inside("small"))
    out["stop"] = switch(False)
    out["off-after"] = run(user, inside("small"))
    out["journal"] = journal(since)


def compare(one, other):
    if one == other:
        return "same"
    return list(difflib.unified_diff(one.splitlines(), other.splitlines(), "kernel", "translated", lineterm="", n=0))[:40]


def trial(user, device, out):
    """Each program: as the kernel runs it outside a sandbox; in the sandbox
    with the translator off; outside and inside with the image's translator
    and with the newer one."""
    tar = f"{WORK}/tar"
    os.makedirs(tar, exist_ok=True)
    rc, said = sh(f"tar -C {tar} -xf {shlex.quote(device)} && chmod -R a+rX {WORK}")
    if rc:
        raise RuntimeError(f"the tar: {said}")
    static = sorted(open(f"{tar}/static/names").read().split())
    dynamic = sorted(open(f"{tar}/dynamic/names").read().split())
    files = {f"bin/{n}": f"{tar}/static/{n}" for n in static}
    files.update({f"bin/dyn-{n}": f"{tar}/dynamic/{n}" for n in dynamic})
    files.update({f"lib32/{n}": f"{tar}/lib32/{n}" for n in os.listdir(f"{tar}/lib32")})
    files["bin/look"] = f"{tar}/look"
    files["bin/refused"] = f"{tar}/static/refused"
    install(user, files)
    names = static + [f"dyn-{n}" for n in dynamic]
    out["names"] = names
    out["uname"] = sh("uname -r")[1]
    out["sandbox"] = run(user, inside("look"))
    out["outside"] = run(user, f"{tar}/look")
    # A dynamic program names its loader under /app, so outside the sandbox
    # the static build of the same source stands for it.
    native = {n: run(user, f"cd $(mktemp -d) && timeout -k 5 {SECONDS} {tar}/static/{n}") for n in static}
    since = int(time.time())
    out["off"] = {n: run(user, inside(n)) for n in (names[0], "threads", "dyn-threads") if n in names}
    out["off-journal"] = journal(since)
    out["native-lines"] = {n: [len(t.splitlines()), t.splitlines()[-1:]] for n, t in native.items()}
    for which in ("image", "newer"):
        if which == "newer":
            sh(f"mount --bind {tar}/translator {TRANSLATOR}")
        res = out[which] = {"sha256": hashlib.sha256(open(TRANSLATOR, "rb").read()).hexdigest(), "start": switch(True)}
        since = int(time.time())
        try:
            res["inside"], res["outside"] = {}, {}
            for n in names:
                base = n.removeprefix("dyn-")
                t = run(user, inside(n))
                res["inside"][n] = compare(native.get(base, ""), t)
                if n == base:
                    # Outside the sandbox, to tell the sandbox's part from the translator's.
                    o = run(user, f"cd $(mktemp -d) && timeout -k 5 {SECONDS} {tar}/static/{n}")
                    res["outside"][n] = compare(native[n], o)
            res["look"] = run(user, inside("look"))
            res["refused-inside"] = run(user, inside("refused"))[-1500:]
        finally:
            res["stop"] = switch(False)
            res["journal"] = journal(since)
            if which == "newer":
                sh(f"umount {TRANSLATOR}")
    out["off-after"] = run(user, inside(names[0]))


def clear_desktop(since):
    """Ends the apps that the desktop opened by itself, once each has drawn: they lie over a window that is
    opened from outside the desktop, which gets no focus."""
    seen = None
    for _ in range(60):
        said = {}
        for line in sh(f"journalctl -t kit-react --since=@{since} -o short")[1].splitlines():
            found = re.search(r"kit-react\[(\d+)\]: (.*)", line)
            if found:
                said[found[1]] = said.get(found[1], "") + found[2] + "\n"
        drawing = {pid for pid, text in said.items() if "drawn on: pending" in text}
        if drawing and all("first-frame" in said[pid] for pid in drawing) and set(said) == seen:
            sh("kill " + " ".join(sorted(said)))
            return sorted(said)
        seen = set(said)
        time.sleep(2)
    return f"not all drawn: {said}"[-2000:]


def window(user, device, out):
    """A 32-bit program with a window, in the person's desktop."""
    tar = f"{WORK}/window-tar"
    os.makedirs(tar, exist_ok=True)
    rc, said = sh(f"tar -C {tar} -xf {shlex.quote(device)} && chmod -R a+rX {WORK}")
    if rc:
        raise RuntimeError(f"the tar: {said}")
    files = {f"lib/i386-linux-gnu/{n}": f"{tar}/window/lib/{n}" for n in os.listdir(f"{tar}/window/lib")}
    files["bin/window"] = f"{tar}/window/window"
    out["libraries"] = sorted(os.listdir(f"{tar}/window/lib"))
    # The one thing the app asks for.
    install(user, files, "\n[Context]\nsockets=wayland;\n")
    out["asks"] = run(user, f"flatpak info --user --show-permissions {APP}")
    sh(f"mount --bind {tar}/translator {TRANSLATOR}")
    since = int(time.time())
    out["desktop"] = list(sh(f"rouge-session start {user}"))
    out["cleared"] = clear_desktop(since)
    out["installed-at"] = int(time.time())
    command = f"flatpak run --env=SECONDS_SHOWN=600 --command=/app/bin/window {APP}"
    out["off"] = run(user, f"timeout -k 5 {SECONDS} {command}")
    out["start"] = switch(True)
    out["launch"] = run(user, f"systemd-run --user --unit=t32-window -p StandardOutput=file:/tmp/t32-window.txt "
                              f"-p StandardError=file:/tmp/t32-window.txt {command}")
    for _ in range(60):
        out["said"] = run(user, "cat /tmp/t32-window.txt")
        if "drawn" in out["said"] or "exit 0" not in out["said"]:
            break
        time.sleep(1)
    # The frame is told before the pointer and the panels around it have settled.
    time.sleep(5)
    out["programs"] = sh(f"ps -u {user} -o pid=,args= | grep -i '[b]in/window'")[1]


def window_end(user, out):
    out["said"] = run(user, "cat /tmp/t32-window.txt")
    out["state"] = run(user, "systemctl --user is-active t32-window")
    run(user, "systemctl --user stop t32-window")
    out["stop"] = switch(False)
    out["journal"] = journal(int(time.time()) - 900)
    sh(f"umount {TRANSLATOR}")


def main():
    user, out = sys.argv[1], {}
    os.makedirs(WORK, exist_ok=True)
    os.chmod(WORK, 0o755)
    try:
        # The person's service manager, through which each command of theirs runs.
        out["manager"] = fg.manager(user)["state"]
        if sys.argv[2:3] == ["window"]:
            window(user, sys.argv[3], out)
        elif sys.argv[2:3] == ["window-end"]:
            window_end(user, out)
        elif len(sys.argv) > 2:
            trial(user, sys.argv[2], out)
        else:
            row(user, out)
    except Exception as e:  # noqa: BLE001 - reported to the host
        out["harness_error"] = f"{type(e).__name__}: {e}"
    finally:
        # The window stays for its picture.
        if sys.argv[2:3] != ["window"]:
            sh(f"systemctl stop {UNIT}")
    print(json.dumps(out))


if __name__ == "__main__":
    main()
