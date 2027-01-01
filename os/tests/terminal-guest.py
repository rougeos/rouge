#!/usr/bin/env python3
"""The guest's side of G7's steps for Terminal (task T2866). `image TAR` runs as
root; the rest runs as the signed-in person in their service manager. The last
line of each but `image` is one JSON value."""
import base64
import json
import os
import re
import shutil
import socket
import subprocess
import sys
import threading
import time

TERMINAL, BESIDE = "com.rougeos.Terminal", "org.rouge.Test.Beside"
IMAGE = "localhost/g7-terminal"
ENV = "/usr/libexec/rouge-environments/rouge-env"
SOCKET = "xdg-run/rouge-environments/sessions.sock"
# Run inside a sandbox: what it finds at the sessions' socket.
PROBE = r"""
import json, os, socket
at = os.environ["XDG_RUNTIME_DIR"] + "/rouge-environments/sessions.sock"
if not os.path.exists(at):
    print("no socket")
else:
    with socket.socket(socket.AF_UNIX) as s:
        s.settimeout(30)
        s.connect(at)
        try:
            s.sendall(json.dumps({"method": "com.rougeos.Environments.List", "parameters": {}}).encode() + b"\0")
        except OSError:
            pass  # one that is refused may be closed before its call is read
        said = b""
        while b"\0" not in said:
            more = s.recv(65536)
            if not more:
                break
            said += more
    print(said.split(b"\0")[0].decode())
"""


def run(*command, timeout=300):
    p = subprocess.run(command, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, timeout=timeout)
    return p.returncode, p.stdout.strip()


def image(tar):
    """An environment's image from this computer's own programs: no network
    (as F38 makes one, os/tests/flatpak-guest.py)."""
    root = f"{tar}.root"
    shutil.rmtree(root, ignore_errors=True)
    files = set()
    for name in ("bash", "cat", "sleep", "stty"):
        path = shutil.which(name, path="/usr/bin")
        files.add((path, f"/usr/bin/{name}"))
        files |= {(lib, lib) for lib in re.findall(r"(/\S+\.so[^\s'`]*)(?= \(0x)", run("ldd", path)[1])}
    for src, dst in files:
        os.makedirs(os.path.dirname(root + dst), exist_ok=True)
        shutil.copy(src, root + dst)
    os.symlink("bash", f"{root}/usr/bin/sh")
    for d in ("bin", "lib", "lib64"):
        if not os.path.lexists(f"{root}/{d}") and os.path.islink(f"/{d}"):
            os.symlink(os.readlink(f"/{d}"), f"{root}/{d}")
    for d in ("proc", "dev", "sys", "tmp", "etc", "run"):
        os.makedirs(f"{root}/{d}", exist_ok=True)
    subprocess.run(["tar", "-C", root, "--owner=0", "--group=0", "--numeric-owner", "-cf", tar, "."], check=True)
    os.chmod(tar, 0o644)
    shutil.rmtree(root)


def ask(path, method, **parameters):
    with socket.socket(socket.AF_UNIX) as s:
        s.settimeout(60)
        s.connect(path)
        s.sendall(json.dumps({"method": method, "parameters": parameters}).encode() + b"\0")
        said = b""
        while not said.endswith(b"\0"):
            more = s.recv(65536)
            if not more:
                break
            said += more
    return json.loads(said[:-1])


def row():
    with open(f"/run/rouge/accounts-list/{os.getuid()}.json") as f:
        return next(r for r in json.load(f)["accounts"] if r.get("own"))


def devmode(on):
    """Dev mode as Settings sets it, with the person's password (in PW) to turn it on."""
    more = {"password": base64.b64encode(os.environ["PW"].encode()).decode()} if on else {}
    said = ask("/run/rouge/accounts-ask", "com.rougeos.Accounts.SetDevMode",
               revision=row()["revision"], dev_mode=on, **more)
    end = time.time() + 30
    while row().get("dev_mode") is not on and time.time() < end:
        time.sleep(0.5)
    return {"dev_mode": row().get("dev_mode"), "said": said, **({"first": first()} if on else {})}


def first():
    """The first environment as the switch itself makes it (T2867): read from the
    files, since a call of List would make it too."""
    at = os.path.expanduser("~/config/environments")
    end = time.time() + 20
    while not os.path.exists(f"{at}/first-made") and time.time() < end:
        time.sleep(0.5)
    made = []
    for name in os.listdir(at) if os.path.isdir(at) else []:
        try:
            with open(f"{at}/{name}/environment.json") as f:
                made.append(json.load(f))
        except OSError:
            pass  # the mark, or no environment
    # Its image is downloaded with nothing asking (T2986). Seen, and then
    # stopped: this machine is not to take a Linux down.
    began = lambda i: (os.path.exists(f"{os.environ['XDG_RUNTIME_DIR']}/rouge-environments/fetch-{i}")
                       or os.path.exists(f"{at}/{i}/image-ready"))
    while made and not began(made[0]["id"]) and time.time() < end:
        time.sleep(0.5)
    downloading = bool(made) and began(made[0]["id"])
    for one in made:
        run(ENV, "stop", one["id"])
    return {"mark": os.path.exists(f"{at}/first-made"), "made": made, "downloading": downloading,
            "folder": os.path.isdir(os.path.expanduser("~/files/Projects"))}


def undone(ids):
    """Removes the environments `ids` and what the first one and the test left."""
    said = [run(ENV, "remove", i) for i in ids]
    shutil.rmtree(os.path.expanduser("~/files/g7term"), True)
    for path, away in (("~/files/Projects", os.rmdir), ("~/config/environments/first-made", os.remove)):
        try:
            away(os.path.expanduser(path))
        except OSError as e:
            said.append(str(e))
    return said


def environment():
    folder = os.path.expanduser("~/files/g7term")
    os.makedirs(folder, exist_ok=True)
    rc, made = run(ENV, "create", "--name", "g7term", "--image", IMAGE, "--folder", folder)
    if rc:
        return {"error": made[-600:]}
    rc, url = run(ENV, "socket", made)
    if rc:
        return {"id": made, "error": url[-600:]}
    rc, out = run("podman", "--url", url, "import", "/run/g7/term.tar", IMAGE)
    return {"id": made, "folder": folder, **({"error": out[-600:]} if rc else {})}


def call(s, method, more=False, **parameters):
    s.sendall(json.dumps({"method": f"com.rougeos.Permissions.{method}", "parameters": parameters,
                          **({"more": True} if more else {})}).encode() + b"\0")


def replies(s):
    rest = b""
    while piece := s.recv(65536):
        *whole, rest = (rest + piece).split(b"\0")
        yield from map(json.loads, whole)


def say_yes(done, said):
    """The person's yes to each question of an app's start, until `done`: nobody
    vouches for the app installed here, so its start waits for one."""
    path = f"{os.environ['XDG_RUNTIME_DIR']}/rouge-permissions/questions"

    def one(method, **parameters):
        with socket.socket(socket.AF_UNIX) as s:
            s.settimeout(10)
            s.connect(path)
            call(s, method, **parameters)
            return next(replies(s), {})

    known = set()
    while not done.is_set():  # again when the desktop's own dialog takes the place
        try:
            with socket.socket(socket.AF_UNIX) as s:
                s.settimeout(2)
                s.connect(path)
                call(s, "Watch", more=True)
                for message in replies(s):
                    q = message.get("parameters", {}).get("question")
                    if not q or q["number"] in known:
                        continue
                    for _ in range(20):
                        one("Shown", number=q["number"])
                        time.sleep(0.5)
                        reply = one("Answer", number=q["number"],
                                    answers=[{"word": p["word"], "yes": True} for p in q["permissions"]])
                        if reply and "error" not in reply:
                            known.add(q["number"])
                            break
                    said.append({"id": q["id"], "answered": q["number"] in known})
        except (OSError, ValueError):
            time.sleep(0.2)


def beside():
    """Another app that asks for Terminal's socket, installed beside it, and what
    it and Terminal each find there."""
    # The top of a person's home cannot be written.
    at = os.path.expanduser("~/files/g7-beside")
    shutil.rmtree(at, ignore_errors=True)
    os.makedirs(f"{at}/app/files")
    os.makedirs(f"{at}/app/export")
    arch = run("flatpak", "--default-arch")[1]
    platform = f"org.freedesktop.Platform/{arch}/26.08"
    with open(f"{at}/app/metadata", "w") as f:
        f.write(f"[Application]\nname={BESIDE}\nruntime={platform}\nsdk={platform}\ncommand=python3\n\n"
                f"[Context]\nfilesystems={SOCKET}:ro;\n")
    made = [run("flatpak", "build-export", f"{at}/repo", f"{at}/app", "stable"),
            run("flatpak", "remote-add", "--user", "--no-gpg-verify", "g7-beside", f"file://{at}/repo"),
            run("flatpak", "install", "--user", "-y", "--noninteractive", "--no-deps", "g7-beside", BESIDE, timeout=600)]
    probe = lambda app, *flags: run("flatpak", "run", *flags, "--command=python3", app, "-I", "-c", PROBE, timeout=120)
    done, questions = threading.Event(), []
    threading.Thread(target=say_yes, args=(done, questions), daemon=True).start()
    said = {"installed": all(rc == 0 for rc, _ in made), "made": [(rc, out[-300:]) for rc, out in made],
            "questions": questions,
            "terminal": probe(TERMINAL), "asked by its package": probe(BESIDE),
            "asked on the command line too": probe(BESIDE, f"--filesystem={SOCKET}")}
    done.set()
    run("flatpak", "uninstall", "--user", "-y", "--noninteractive", "--delete-data", BESIDE)
    run("flatpak", "remote-delete", "--user", "--force", "g7-beside")
    shutil.rmtree(at, ignore_errors=True)
    return said


if __name__ == "__main__":
    what = sys.argv[1]
    if what == "image":
        image(sys.argv[2])
    else:
        sessions = f"{os.environ['XDG_RUNTIME_DIR']}/rouge-environments/sessions.sock"
        print(json.dumps({
            "row": row,
            "dev-on": lambda: devmode(True),
            "dev-off": lambda: devmode(False),
            "env": environment,
            "list": lambda: ask(sessions, "com.rougeos.Environments.List"),
            "beside": beside,
            "remove": lambda: undone(sys.argv[2:]),
        }[what]()))
