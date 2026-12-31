#!/usr/bin/env python3
"""Guest side of G46, a web link from a sandboxed app (T2055, D255). Runs as root inside the booted TEST image,
standard library only, the person's session in front. The presses come from outside, on the machine's own pointer
(os/tests/integrity_links.py); now-playing-guest.py, which lends this machine's Python to the sandbox, must be in
the same folder.

    links-guest.py USER APP setup            the two windows: APP's, and one of a program in no sandbox
    links-guest.py USER APP windows          where the two are, and which has the keyboard
    links-guest.py USER APP browsers on|off  two stand-in web browsers in the person's own apps, or none
    links-guest.py USER APP choose ID        the person's browser
    links-guest.py USER APP ask JSON         APP asks the portal, from inside its sandbox: [[method, argument], ...]
    links-guest.py USER APP front            what the portal's front end holds: requests, descriptors, memory
    links-guest.py USER APP claimers N       N of the two apps that declare one kind of link installed (T2597)
    links-guest.py USER APP declare SCHEME   what the apps service says declares it
    links-guest.py USER APP got              the links that the two apps were given
    links-guest.py USER APP stand on|off     a stand-in for the desktop's half in the desktop's place (T2596)
    links-guest.py USER APP standin          the stand-in itself
    links-guest.py USER APP done             ends what was started and takes away what was made

Each prints one JSON object on its last line.
"""
import importlib.util
import json
import os
import shlex
import shutil
import socket
import struct
import subprocess
import sys
import time

CLIENT = "rouge-gfx-client"
OTHER_CLIENT = "/usr/libexec/rouge-test/graphics/rouge-gfx-client"
BASE = "/run/links-test"
OPENED = f"{BASE}/opened"
KEPT = f"{BASE}/kept.json"
BROWSERS = ("org.example.BrowserA", "org.example.BrowserB")
UNITS = ("t2055-app", "t2055-other")
CLAIMERS = ("org.rouge.Test.LinkA", "org.rouge.Test.LinkB")
SCHEME = "t2597-app"
STANDIN = "t2597-standin"
DESKTOP_NAME = "org.freedesktop.impl.portal.desktop.rouge"

# A stand-in browser: who it is, the address it was given, whether a token came with it, and where it runs.
BROWSER = f"""#!/bin/sh
sandbox=no; [ -e /.flatpak-info ] && sandbox=yes
token=no; [ -n "$XDG_ACTIVATION_TOKEN" ] && token=yes
read -r group < /proc/self/cgroup
printf '%s\\t%s\\t%s\\t%s\\t%s\\n' "$1" "$2" "$token" "$sandbox" "$group" >> {OPENED}
"""

# What the app runs in its sandbox: it speaks the bus's own form, as the runtime has no library for it. For each
# [method, argument] of its argument it says "yes"/"no" (SchemeSupported), "error NAME", or "response N", the
# portal's answer to the request ("response none": none came). "Leave" asks to open a link as the runtime's xdg-open
# does: on a connection of its own, which ends as soon as the request has been taken ("left"). "Crowd" is N such
# callers, one after the other ("left N"). "Bolt" leaves without waiting to hear that the request was taken ("gone"):
# the portal may not know by then who asked, and gives nothing. "Close" asks, stays and closes the request at once
# ("closed", or "not closed" where it was over by then).
ASKS = r'''
import json, os, socket, struct, sys, time
DESKTOP, PATH = "org.freedesktop.portal.Desktop", "/org/freedesktop/portal/desktop"
BUS = "org.freedesktop.DBus"
def pad(b, n): return b + bytes(-len(b) % n)
def text(s): return struct.pack("<I", len(s.encode())) + s.encode() + b"\0"

def message(serial, path, to, interface, member, sig, body, fds=0):
    fields = b""
    for code, kind, value in ((1, "o", path), (6, "s", to), (2, "s", interface), (3, "s", member), (8, "g", sig), (9, "u", fds)):
        if value:
            fields = pad(fields, 8) + bytes([code, 1]) + kind.encode() + b"\0"
            if kind == "g":
                fields += bytes([len(value)]) + value.encode() + b"\0"
            elif kind == "u":
                fields += struct.pack("<I", value)
            else:
                fields = fields + text(value)
    return pad(struct.pack("<cBBBIII", b"l", 1, 0, 1, len(body), serial, len(fields)) + fields, 8) + body

def parse(data):
    """(type, {field code: value}, body, the rest), or None while DATA holds no whole message."""
    if len(data) < 16:
        return None
    size, _, length = struct.unpack_from("<III", data, 4)
    start = 16 + (length + 7) // 8 * 8
    if len(data) < start + size:
        return None
    fields, at = {}, 16
    while at < 16 + length:
        at = (at + 7) // 8 * 8
        code, kind = data[at], chr(data[at + 2])
        at += 4
        if kind == "g":
            fields[code] = data[at + 1:at + 1 + data[at]].decode()
            at += data[at] + 2
        else:
            at = (at + 3) // 4 * 4
            n, = struct.unpack_from("<I", data, at)
            if kind == "u":
                fields[code] = n
                at += 4
            else:
                fields[code] = data[at + 4:at + 4 + n].decode()
                at += n + 5
    return data[1], fields, data[start:start + size], data[start + size:]

def opens(method, argument):
    """The signature and the body of a request, and the descriptor that goes with it."""
    none = struct.pack("<I", 0)
    if method == "SchemeSupported":
        return "sa{sv}", pad(pad(text(argument), 4) + none, 8), None
    if method in ("OpenURI", "Leave", "Bolt", "Close"):
        return "ssa{sv}", pad(pad(pad(text(""), 4) + text(argument), 4) + none, 8), None
    fd = os.open(argument, os.O_RDONLY)
    return "sha{sv}", pad(pad(text(""), 4) + struct.pack("<I", 0) + none, 8), fd

def main(asked, quiet=False):
    bus = socket.socket(socket.AF_UNIX)
    bus.settimeout(10)
    bus.connect(os.environ["DBUS_SESSION_BUS_ADDRESS"].split("path=", 1)[1].split(",")[0])
    bus.sendall(b"\0AUTH EXTERNAL " + str(os.getuid()).encode().hex().encode() + b"\r\n")
    assert bus.recv(4096).startswith(b"OK")
    bus.sendall(b"NEGOTIATE_UNIX_FD\r\n")
    assert bus.recv(4096).startswith(b"AGREE")
    bus.sendall(b"BEGIN\r\n")
    held, heard, serial = b"", [], 0

    def call(to, path, interface, member, sig="", body=b"", fd=None):
        nonlocal serial
        serial += 1
        data = message(serial, path, to, interface, member, sig, body, 0 if fd is None else 1)
        if fd is None:
            bus.sendall(data)
        else:
            n = bus.sendmsg([data], [(socket.SOL_SOCKET, socket.SCM_RIGHTS, struct.pack("i", fd))])
            bus.sendall(data[n:])
        return serial

    def wait(is_it, seconds=8):
        nonlocal held
        end = time.monotonic() + seconds
        while True:
            for i, m in enumerate(heard):
                if is_it(m):
                    return heard.pop(i)
            got = parse(held)
            if got:
                heard.append(got[:3])
                held = got[3]
                continue
            bus.settimeout(max(end - time.monotonic(), 0.01))
            try:
                chunk = bus.recv(65536)
            except socket.timeout:
                return None
            assert chunk, "the bus went"
            held += chunk

    def reply(to):
        return wait(lambda m: m[1].get(5) == to)

    assert reply(call(BUS, "/org/freedesktop/DBus", BUS, "Hello"))
    said = []
    for method, argument in asked:
        if method == "Crowd":
            count, link = argument.split(" ", 1)
            left = sum(main([["Leave", link]], True) == ["left"] for _ in range(int(count)))
            said.append(f"left {left}")
            continue
        sig, body, fd = opens(method, argument)
        member = "OpenURI" if method in ("Leave", "Bolt", "Close") else method
        sent = call(DESKTOP, PATH, "org.freedesktop.portal.OpenURI", member, sig, body, fd)
        if method == "Bolt":
            said.append("gone")
            break
        got = reply(sent)
        if got is None:
            said.append("no reply")
        elif got[0] == 3:
            said.append("error " + got[1][4])
        elif method == "SchemeSupported":
            said.append("yes" if struct.unpack_from("<I", got[2])[0] else "no")
        elif method == "Leave":
            said.append("left")
            break  # and nothing more on this connection: it ends below
        else:
            n, = struct.unpack_from("<I", got[2])
            handle = got[2][4:4 + n].decode()
            if method == "Close":
                closed = reply(call(DESKTOP, handle, "org.freedesktop.portal.Request", "Close"))
                said.append("closed" if closed and closed[0] == 2 else "not closed")
                continue
            end = wait(lambda m: m[0] == 4 and m[1].get(1) == handle and m[1].get(3) == "Response")
            said.append("response " + (str(struct.unpack_from("<I", end[2])[0]) if end else "none"))
    bus.close()
    if not quiet:
        print(json.dumps(said))
    return said

if __name__ == "__main__":
    main(json.loads(sys.argv[1]))
'''


class Person:
    def __init__(self, user, app):
        spec = importlib.util.spec_from_file_location("lent", os.path.join(os.path.dirname(os.path.abspath(__file__)), "now-playing-guest.py"))
        self.lent = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(self.lent)  # reads the same first two arguments
        self.app = app

    def run(self, *cmd, timeout=60):
        return subprocess.run(cmd, stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=timeout)

    def session(self, script):
        """SCRIPT as the person's service manager has it, which names their folders."""
        r = self.run(*self.lent.IN_MANAGER, "sh", "-c", script)
        if r.returncode != 0:
            raise RuntimeError(f"{script}: {r.returncode}: {r.stderr[-500:]}")
        return r.stdout.strip()

    def folders(self):
        data, config = self.session('echo "${XDG_DATA_HOME:-$HOME/.local/share}"; echo "${XDG_CONFIG_HOME:-$HOME/.config}"').splitlines()
        return f"{data}/applications", f"{config}/mimeapps.list"

    def windows(self):
        run = self.lent.RUNTIME
        control = os.path.join(run, sorted(n for n in os.listdir(run) if n.endswith(".control"))[0])

        def ask(request):
            with socket.socket(socket.AF_UNIX) as s:
                s.settimeout(10)
                s.connect(control)
                s.sendall(json.dumps(request).encode() + b"\n")
                said = b""
                while not said.endswith(b"\n") and (piece := s.recv(65536)):
                    said += piece
            return json.loads(said)

        seen = {"screen": ask({"cmd": "scale"})["outputs"][0]["logical"]}
        # The other window is the only one of that size that no sandbox names.
        for w in ask({"cmd": "windows"})["windows"]:
            app = (w["sandbox"] or {}).get("app")
            name = "app" if app == self.app else "other" if app is None and w["own"] == [300, 640] else None
            if name and w["x"] is not None:
                seen[name] = {"rect": [w["x"], w["y"], w["width"], w["height"]], "focused": w["focused"]}
        return seen

    def setup(self):
        lent = self.lent
        granted = None
        if os.path.exists(lent.GRANT):
            with open(lent.GRANT) as f:
                granted = f.read()
        shutil.rmtree(BASE, ignore_errors=True)
        os.makedirs(BASE, mode=0o755)
        os.chmod(BASE, 0o755)
        apps, choices = self.folders()
        saved = None
        if os.path.exists(choices):
            with open(choices) as f:
                saved = f.read()
        with open(KEPT, "w") as f:
            json.dump({"grant": granted, "apps": apps, "choices": choices, "saved": saved}, f)
        lent.make_python()
        for path, content in ((f"{lent.WORK}/opens.py", ASKS), (f"{BASE}/browser.sh", BROWSER), (OPENED, "")):
            with open(path, "w") as f:
                f.write(content)
            os.chmod(path, 0o644)
        os.chown(OPENED, lent.UID, lent.USER.pw_gid)
        # The other first, so that the app's window is the one on top.
        for unit, what in ((UNITS[1], [OTHER_CLIENT, "shm", "--size", "300x640"]),
                           (UNITS[0], ["flatpak", "run", f"--command={CLIENT}", self.app, "shm", "--size", "640x300"])):
            r = self.run(*lent.AS_USER, "systemd-run", "--user", "--quiet", "--collect", f"--unit={unit}", "--", *what, "--seconds", "240")
            if r.returncode != 0:
                raise RuntimeError(f"{unit}: {r.stderr[-500:]}")
            name = "app" if unit == UNITS[0] else "other"
            end = time.monotonic() + 30
            while name not in (seen := self.windows()):
                if time.monotonic() > end:
                    raise RuntimeError(f"no window of {unit}: {seen}")
                time.sleep(0.3)
        return seen

    def kept(self):
        with open(KEPT) as f:
            return json.load(f)

    def browsers(self, on):
        folder = self.kept()["apps"]
        if on:
            self.session(f"mkdir -p {shlex.quote(folder)}")
        for name in BROWSERS:
            path = f"{folder}/{name}.desktop"
            if on:
                with open(path, "w") as f:
                    f.write(f"[Desktop Entry]\nType=Application\nName={name}\nExec=/bin/sh {BASE}/browser.sh {name} %u\n"
                            "MimeType=x-scheme-handler/http;x-scheme-handler/https;x-scheme-handler/mailto;\nCategories=Network;WebBrowser;\nStartupNotify=true\n")
                os.chown(path, self.lent.UID, self.lent.USER.pw_gid)
            elif os.path.exists(path):
                os.unlink(path)
        # The index of the folder's kinds, as update-desktop-database writes it: GLib takes them from there alone.
        cache = f"{folder}/mimeinfo.cache"
        if on:
            with open(cache, "w") as f:
                apps = "".join(f"{name}.desktop;" for name in BROWSERS)
                f.write("[MIME Cache]\n" + "".join(f"x-scheme-handler/{kind}={apps}\n" for kind in ("http", "https", "mailto")))
            os.chown(cache, self.lent.UID, self.lent.USER.pw_gid)
        elif os.path.exists(cache):
            os.unlink(cache)
        # Until the portal's front end has seen it.
        want, end = "yes" if on else "no", time.monotonic() + 15
        while (said := self.ask([["SchemeSupported", "https"]])["answers"]) != [want] and time.monotonic() < end:
            time.sleep(0.5)
        return {"https": said}

    def choose(self, name):
        path = self.kept()["choices"]
        self.session(f"mkdir -p {shlex.quote(os.path.dirname(path))}")
        with open(path, "w") as f:
            f.write(f"[Default Applications]\nx-scheme-handler/http={name}.desktop\nx-scheme-handler/https={name}.desktop\n")
        os.chown(path, self.lent.UID, self.lent.USER.pw_gid)
        return {}

    def opened(self):
        with open(OPENED) as f:
            return [line.split("\t") for line in f.read().splitlines()]

    def ask(self, asked):
        lent = self.lent
        before, t0 = len(self.opened()), time.monotonic()
        r = self.run(*lent.in_app(), *lent.THERE, f"{lent.WORK}/opens.py", json.dumps(asked))
        took = time.monotonic() - t0
        try:
            answers = json.loads(r.stdout.strip().splitlines()[-1])
        except (IndexError, ValueError):
            raise RuntimeError(f"the app could not ask: {r.returncode}: {(r.stdout + r.stderr)[-800:]}") from None
        # A browser that is started writes a moment after the answer; where none is due, the moment is given all the same.
        due = sum(answer in ("response 0", "gone") or answer.startswith("left") for answer in answers)
        # A link that was closed is given the same time to open all the same.
        due = due or any(answer.endswith("closed") for answer in answers)
        end = time.monotonic() + (10 if due else 1)
        while (due == 0 or len(self.opened()) - before < due) and time.monotonic() < end:
            time.sleep(0.2)
        return {"answers": answers, "opened": self.opened()[before:], "seconds": round(took, 1)}

    def front(self):
        pid = self.session("systemctl --user show -p MainPID --value xdg-desktop-portal.service")
        tree = self.session("busctl --user --list tree org.freedesktop.portal.Desktop")
        with open(f"/proc/{pid}/status") as f:
            memory = next(int(line.split()[1]) for line in f if line.startswith("VmRSS:"))
        return {"pid": int(pid), "requests": sum("/portal/desktop/request/" in line and line.count("/") > 6 for line in tree.splitlines()),
                "descriptors": len(os.listdir(f"/proc/{pid}/fd")), "kib": memory}

    def installed(self):
        r = self.run(*self.lent.IN_MANAGER, "--", "flatpak", "list", "--user", "--app", "--columns=application")
        return [name for name in CLAIMERS if name in r.stdout.split()]

    def claimers(self, count):
        for name in CLAIMERS:
            want, is_there = name in CLAIMERS[:count], name in self.installed()
            if want != is_there:
                what = ["install", "rouge-test", name] if want else ["uninstall", "--delete-data", name]
                r = self.run(*self.lent.IN_MANAGER, "--", "flatpak", what[0], "--user", "-y", "--noninteractive", *what[1:], timeout=120)
                if r.returncode != 0:
                    raise RuntimeError(f"{what}: {r.stderr[-500:]}")
        time.sleep(3)  # until the portal's front end has seen it
        return {"installed": self.installed()}

    def declare(self, scheme):
        # As the person: root is no caller of the apps service.
        r = self.run(*self.lent.IN_MANAGER, "--", "python3", "-I", os.path.abspath(__file__), self.lent.USER.pw_name, self.app, "asked", scheme)
        try:
            return json.loads(r.stdout.strip().splitlines()[-1])
        except (IndexError, ValueError):
            raise RuntimeError(f"the apps service could not be asked: {r.returncode}: {(r.stdout + r.stderr)[-800:]}") from None

    def got(self):
        # Read from the person's home, not in the app: the tests' runtime has no `cat`, and a program that is not
        # there reads as "nothing was given". An app's data is in apps/ID here, not in .var/app (spec 04).
        given = {}
        for name in self.installed():
            try:
                with open(os.path.join(self.lent.USER.pw_dir, "apps", name, "data/links-got"), encoding="utf-8") as f:
                    given[name] = f.read().splitlines()
            except FileNotFoundError:
                given[name] = []
        return given

    def stand(self, on):
        here = os.path.abspath(__file__)
        if on:
            script = (f"systemctl --user mask --runtime --now rouge-portal.service && "
                      f"systemd-run --user --quiet --collect --unit={STANDIN} -- python3 -I {here} {self.lent.USER.pw_name} "
                      f"{self.app} standin {shlex.quote(self.kept()['choices'])} && sleep 2 && "
                      f"systemctl --user restart xdg-desktop-portal.service && sleep 3 && systemctl --user is-active {STANDIN}")
        else:
            script = (f"systemctl --user stop {STANDIN}; systemctl --user unmask --runtime rouge-portal.service && "
                      "systemctl --user start rouge-portal.service; systemctl --user restart xdg-desktop-portal.service && sleep 3")
        self.session(script)
        return {"stand_in": on}

    def done(self):
        lent = self.lent
        if os.path.exists(KEPT):
            # Each by itself: one that fails must not leave the others' undone.
            for undo in (lambda: self.stand(False), lambda: self.claimers(0)):
                try:
                    undo()
                except (RuntimeError, subprocess.TimeoutExpired) as e:
                    print(f"not undone: {e}", file=sys.stderr)
        self.run(*lent.AS_USER, "flatpak", "kill", self.app)
        self.run(*lent.AS_USER, "systemctl", "--user", "stop", *UNITS)
        if os.path.exists(KEPT):
            kept = self.kept()
            for name in BROWSERS:
                if os.path.exists(f"{kept['apps']}/{name}.desktop"):
                    os.unlink(f"{kept['apps']}/{name}.desktop")
            if os.path.exists(f"{kept['apps']}/mimeinfo.cache"):
                os.unlink(f"{kept['apps']}/mimeinfo.cache")
            for path, content in ((kept["choices"], kept["saved"]), (lent.GRANT, kept["grant"])):
                if os.path.exists(path):
                    os.unlink(path)
                if content is not None:
                    with open(path, "w") as f:
                        f.write(content)
                    os.chmod(path, 0o644)
                    if path == kept["choices"]:
                        os.chown(path, lent.UID, lent.USER.pw_gid)
        for folder in (lent.WORK, BASE):
            shutil.rmtree(folder, ignore_errors=True)
        return {}


def links_call(scheme):
    """The apps service's Links(scheme), asked as the person: root is no caller of it."""
    with socket.socket(socket.AF_UNIX) as s:
        s.settimeout(20)
        s.connect(f"/run/user/{os.getuid()}/rouge-apps/apps")
        s.sendall(json.dumps({"method": "com.rougeos.Apps.Links", "parameters": {"scheme": scheme}}).encode() + b"\0")
        said = b""
        while not said.endswith(b"\0") and (piece := s.recv(65536)):
            said += piece
    return json.loads(said.rstrip(b"\0"))


def chosen(declaring, asker, browser):
    """The stand-in's answer for a link of an app's own kind: the entry to open it with, or None. It stands for the
    desktop's half (os/docs/apps-service.md, "For the desktop's half"): the asker is the person's browser, one app
    alone declares the kind. What the front end offers is not looked at."""
    parameters = declaring.get("parameters", {})
    apps = parameters.get("apps", []) if "error" not in declaring and parameters.get("kind") == "app" else []
    if not asker or asker != browser or len(apps) != 1:
        return None
    return next(iter(apps[0]["entries"]), None)  # the first: the one named as the app, where it has that


def read_request(body):
    """A ChooseApplication's app id, choices and content type, out of its body (handle, app_id, parent, choices,
    options)."""
    at = 0

    def number():
        nonlocal at
        at = (at + 3) // 4 * 4
        n, = struct.unpack_from("<I", body, at)
        at += 4
        return n

    def string():
        nonlocal at
        n = number()
        at += n + 1
        return body[at - n - 1:at - 1].decode()

    string()
    app = string()
    string()
    end = number() + at
    choices = []
    while at < end:
        choices.append(string())
    end = number()
    at = (at + 7) // 8 * 8
    end += at
    kind = None
    while at < end:
        at = (at + 7) // 8 * 8
        key = string()
        signature = body[at + 1:at + 1 + body[at]].decode()
        at += body[at] + 2
        if signature != "s":
            break
        value = string()
        if key == "content_type":
            kind = value
    return app, choices, kind


def standin(choices_path):
    """In the desktop's place on the bus: answers ChooseApplication for a link of an app's own kind by chosen(), and
    everything else with nothing. A link with /hold/ in it gets no answer at all."""
    a = {"__name__": "asks"}
    exec(ASKS, a)
    pad, text, parse, message = a["pad"], a["text"], a["parse"], a["message"]
    bus = socket.socket(socket.AF_UNIX)
    bus.connect(os.environ["DBUS_SESSION_BUS_ADDRESS"].split("path=", 1)[1].split(",")[0])
    bus.sendall(b"\0AUTH EXTERNAL " + str(os.getuid()).encode().hex().encode() + b"\r\n")
    assert bus.recv(4096).startswith(b"OK")
    bus.sendall(b"BEGIN\r\n")
    serial = 1
    bus.sendall(message(serial, "/org/freedesktop/DBus", "org.freedesktop.DBus", "org.freedesktop.DBus", "Hello", "", b""))
    serial += 1
    bus.sendall(message(serial, "/org/freedesktop/DBus", "org.freedesktop.DBus", "org.freedesktop.DBus", "RequestName", "su",
                        pad(text(DESKTOP_NAME), 4) + struct.pack("<I", 4)))

    def reply(to, sender, sig="", body=b""):
        nonlocal serial
        serial += 1
        fields = bytes([5, 1]) + b"u\0" + struct.pack("<I", to)
        fields = pad(fields, 8) + bytes([6, 1]) + b"s\0" + text(sender)
        if sig:
            fields = pad(fields, 8) + bytes([8, 1]) + b"g\0" + bytes([len(sig)]) + sig.encode() + b"\0"
        bus.sendall(pad(struct.pack("<cBBBIII", b"l", 2, 1, 1, len(body), serial, len(fields)) + fields, 8) + body)

    def browser():
        try:
            with open(choices_path) as f:
                lines = [line.split("=", 1)[1].strip() for line in f if line.startswith("x-scheme-handler/https=")]
        except OSError:
            return None
        return lines[0].split(";")[0].removesuffix(".desktop") if lines else None

    held = b""
    while True:
        got = parse(held)
        if not got:
            chunk = bus.recv(65536)
            if not chunk:
                return
            held += chunk
            continue
        number, = struct.unpack_from("<I", held, 8)
        kind, fields, body, held = got
        if kind != 1:
            continue
        member, sender = fields.get(3), fields[7]
        if member == "GetAll":
            reply(number, sender, "a{sv}", struct.pack("<II", 0, 0))
        elif member == "ChooseApplication" and b"/hold/" in body:
            print("holding", flush=True)
        elif member == "Close":
            print("closed by the front end", flush=True)
            reply(number, sender)
        elif member == "ChooseApplication":
            asker, choices, content = read_request(body)
            entry = None
            if content and content.startswith("x-scheme-handler/"):
                entry = chosen(links_call(content.split("/", 1)[1]), asker, browser())
            print(f"asked by {asker} for {content}, of {choices}: {entry}", flush=True)
            if entry is None:
                reply(number, sender, "ua{sv}", struct.pack("<II", 1, 0))
                continue
            entries = b""
            for key, value in (("choice", entry), ("activation_token", "standin")):
                entries = pad(entries, 8) + pad(text(key) + b"\x01s\0", 4) + text(value)
            reply(number, sender, "ua{sv}", struct.pack("<II", 0, len(entries)) + entries)
        else:
            reply(number, sender)


def main(user, app, what, *rest):
    # These two run as the person, and need nothing of what Person lends.
    if what == "asked":
        print(json.dumps(links_call(rest[0])))
        return
    if what == "standin":
        standin(rest[0])
        return
    person = Person(user, app)
    steps = {"setup": person.setup, "windows": person.windows, "done": person.done,
             "browsers": lambda: person.browsers(rest[0] == "on"), "choose": lambda: person.choose(rest[0]),
             "ask": lambda: person.ask(json.loads(rest[0])), "front": person.front, "claimers": lambda: person.claimers(int(rest[0])),
             "declare": lambda: person.declare(rest[0]), "got": person.got, "stand": lambda: person.stand(rest[0] == "on")}
    print(json.dumps(steps[what]()))


if __name__ == "__main__":
    main(*sys.argv[1:])
