#!/usr/bin/env python3
"""Guest side of F39, several files opened at once with different rights (T2782). Runs as root inside the booted
TEST image, with the person's manager up, from flatpak-guest.py, after the tests' repository is added:

    mixed-open-guest.py USER org.rouge.Test.Ask.None

The image's portal front end, document portal and Flatpak are asked by a sandboxed app that has no files of its
own. A stand-in in the desktop's place answers each Open with the files of the case and its word "writable".
now-playing-guest.py, which lends this machine's Python to the sandbox, and links-guest.py, whose messages the app
speaks to the bus with, must be in the same folder.

Prints one JSON object on its last line: {"checks": {what: held}, "seen": ...}.
"""
import importlib.util
import json
import os
import shutil
import subprocess
import sys
import time
import traceback
from urllib.parse import quote

HERE = os.path.dirname(os.path.abspath(__file__))
# Not under a folder that a sandbox sees.
BASE = "/run/mixed-open"
NAME = "org.freedesktop.impl.portal.desktop.mixedopen"
NEW = "saved by the app\n"


def load(name):
    spec = importlib.util.spec_from_file_location(name.replace("-", "_"), f"{HERE}/{name}.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def standin(answer):
    """In the desktop's place: answers every OpenFile with what the file ANSWER says at that moment."""
    from gi.repository import Gio, GLib

    node = Gio.DBusNodeInfo.new_for_xml(
        '<node><interface name="org.freedesktop.impl.portal.FileChooser"><method name="OpenFile">'
        + "".join(f'<arg type="{kind}" direction="in"/>' for kind in ("o", "s", "s", "s", "a{sv}"))
        + '<arg type="u" direction="out"/><arg type="a{sv}" direction="out"/></method></interface></node>')

    def call(*args):
        with open(answer) as f:
            said = json.load(f)
        args[-1].return_value(GLib.Variant("(ua{sv})", (0, {"uris": GLib.Variant("as", said["uris"]),
                                                          "writable": GLib.Variant("b", said["writable"])})))

    bus = Gio.bus_get_sync(Gio.BusType.SESSION)
    bus.register_object("/org/freedesktop/portal/desktop", node.interfaces[0], call, None, None)
    Gio.bus_own_name_on_connection(bus, NAME, Gio.BusNameOwnerFlags.NONE, None, None)
    GLib.MainLoop().run()


# What the app does, after links-guest.py's messages (`a`): it asks to open, waits for the answer, and tries what it
# was given. Its argument is "files" or "folders".
APP_SIDE = r'''
# (The lent Python has few modules: no urllib.)
import errno, json, os, re, socket, struct, sys
pad, text, parse, message = a["pad"], a["text"], a["parse"], a["message"]

def ask(directory):
    bus = socket.socket(socket.AF_UNIX)
    bus.settimeout(30)
    bus.connect(os.environ["DBUS_SESSION_BUS_ADDRESS"].split("path=", 1)[1].split(",")[0])
    bus.sendall(b"\0AUTH EXTERNAL " + str(os.getuid()).encode().hex().encode() + b"\r\n")
    assert bus.recv(4096).startswith(b"OK")
    bus.sendall(b"BEGIN\r\n")
    held = b""

    def receive(is_it):
        nonlocal held
        while True:
            got = parse(held)
            if got:
                held = got[3]
                if is_it(got):
                    return got
                continue
            chunk = bus.recv(65536)
            assert chunk, "the bus went"
            held += chunk

    def call(serial, to, path, interface, member, sig="", body=b""):
        bus.sendall(message(serial, path, to, interface, member, sig, body))
        got = receive(lambda m: m[1].get(5) == serial)
        assert got[0] == 2, got[1]
        return got[2]

    call(1, "org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus", "Hello")
    words = b""
    for key, value in (("multiple", True), ("directory", directory)):
        words = pad(words, 8) + pad(text(key) + b"\x01b\0", 4) + struct.pack("<I", value)
    body = pad(pad(text(""), 4) + text("Open"), 4) + struct.pack("<I", len(words))
    call(2, "org.freedesktop.portal.Desktop", "/org/freedesktop/portal/desktop", "org.freedesktop.portal.FileChooser",
         "OpenFile", "ssa{sv}", pad(body, 8) + words)
    end = receive(lambda m: m[0] == 4 and m[1].get(3) == "Response")
    code, = struct.unpack_from("<I", end[2])
    return code, [u.decode() for u in re.findall(rb"file://[^\0]*", end[2])]

def tried(path):
    seen = {"write_bit": bool(os.stat(path).st_mode & 0o222), "may_write": os.access(path, os.W_OK)}
    try:
        with open(path) as f:
            seen["read"] = f.read()
    except OSError as e:
        seen["read"] = errno.errorcode[e.errno]
    try:
        with open(path, "r+") as f:
            f.truncate(0)
            f.write(sys.argv[2])
        seen["save"] = "saved"
    except OSError as e:
        seen["save"] = errno.errorcode[e.errno]
    return seen

folders = sys.argv[1] == "folders"
code, uris = ask(folders)
given = {}
for uri in uris:
    path = re.sub("%([0-9A-Fa-f]{2})", lambda m: chr(int(m[1], 16)), uri[len("file://"):])
    name = os.path.basename(path)
    if folders:
        given[name] = tried(os.path.join(path, "inside.txt"))
        try:
            with open(os.path.join(path, "new.txt"), "w") as f:
                f.write(sys.argv[2])
            given[name]["new"] = "made"
        except OSError as e:
            given[name]["new"] = errno.errorcode[e.errno]
    else:
        given[name] = tried(path)
    given[name]["through_the_portal"] = "/doc/" in path
print(json.dumps({"code": code, "given": given}))
'''

# Each case: what the app asks for, the desktop's word, and the items chosen, each with whether the app may save it.
# A name under "ro/" is on a file system mounted read-only; "nobit" has no write bit for the person, and "roots" is
# root's, with a write bit for root alone.
CASES = {
    "several files": ("files", True, {"first.txt": True, "nobit.txt": False, "roots.txt": False,
                                "ro/mounted.txt": False, "last.txt": True}),
    "several folders": ("folders", True, {"open-folder": True, "nobit-folder": False, "ro/mounted-folder": False}),
    "reading only": ("files", False, {"read-one.txt": False, "read-two.txt": False, "ro/mounted-read.txt": False}),
}


def old(name):
    return f"as {name} was\n"


def make_files(uid, gid):
    shutil.rmtree(BASE, ignore_errors=True)
    os.makedirs(f"{BASE}/ro")
    subprocess.run(["mount", "-t", "tmpfs", "-o", "mode=755", "mixed-open", f"{BASE}/ro"], check=True)
    os.chmod(BASE, 0o755)

    def put(path, mode, name):
        with open(path, "w") as f:
            f.write(old(name))
        os.chown(path, uid, gid)
        os.chmod(path, mode)

    for kind, _, items in CASES.values():
        for name, may_save in items.items():
            path = f"{BASE}/{name}"
            # On the read-only file system the bits allow writing: the mount alone says no.
            no_bit = not may_save and name.startswith("nobit")
            if kind == "folders":
                os.mkdir(path)
                put(f"{path}/inside.txt", 0o444 if no_bit else 0o644, name)
                os.chown(path, uid, gid)
                os.chmod(path, 0o555 if no_bit else 0o755)
            else:
                put(path, 0o444 if no_bit else 0o644, name)
                if name.startswith("roots"):
                    os.chown(path, 0, 0)
    subprocess.run(["mount", "-o", "remount,ro", f"{BASE}/ro"], check=True)


def inside(kind, name):
    return f"{BASE}/{name}/inside.txt" if kind == "folders" else f"{BASE}/{name}"


def cases(app):
    """Asks each case with APP(kind, NEW), which gives what APP_SIDE printed, and ANSWER already in place."""
    checks, seen = {}, {}
    for title, (kind, writable, items) in CASES.items():
        with open(f"{BASE}/answer.json", "w") as f:
            json.dump({"uris": [f"file://{quote(f'{BASE}/{name}')}" for name in items], "writable": writable}, f)
        os.chmod(f"{BASE}/answer.json", 0o644)
        said = app(kind, NEW)
        given = said["given"]
        names = {name: os.path.basename(name) for name in items}
        seen[title] = said
        checks[f"{title}: the app is given every one"] = said["code"] == 0 and sorted(given) == sorted(names.values())
        for name, may_save in items.items():
            got = given.get(names[name], {})
            with open(inside(kind, name)) as f:
                now = f.read()
            through = got.get("through_the_portal") is True and got.get("read") == old(name)
            if may_save:
                held = through and got["write_bit"] and got["may_write"] and got["save"] == "saved" and now == NEW
                if kind == "folders":
                    held = held and got["new"] == "made"
                checks[f"{title}: {name} is read and saved"] = bool(held)
            else:
                # The file system's own refusal: on a read-only one the bits it shows stay as they are.
                refusals = ("EACCES", "EROFS") if name.startswith("ro/") else ("EACCES",)
                held = through and not got["may_write"] and got["save"] in refusals and now == old(name)
                if kind == "folders":
                    held = held and got["new"] in refusals and not os.path.exists(f"{BASE}/{name}/new.txt")
                checks[f"{title}: {name} is read, may not be saved and is unchanged"] = bool(held)
    return checks, seen


def portal_folder(folder):
    """What a front end started with XDG_DESKTOP_PORTAL_DIR=FOLDER takes for the desktop: the stand-in alone."""
    os.makedirs(folder, exist_ok=True)
    with open(f"{folder}/mixedopen.portal", "w") as f:
        f.write(f"[portal]\nDBusName={NAME}\nInterfaces=org.freedesktop.impl.portal.FileChooser;\n")
    with open(f"{folder}/portals.conf", "w") as f:
        f.write("[preferred]\ndefault=mixedopen\n")
    subprocess.run(["chmod", "-R", "a+rX", folder], check=True)


def app_script():
    return f"a = {{'__name__': 'asks'}}\nexec({load('links-guest').ASKS!r}, a)\n{APP_SIDE}"


def main(user, app):
    lent = load("now-playing-guest")  # reads the same two arguments
    front = "xdg-desktop-portal.service"
    drop_in = f"{lent.RUNTIME}/systemd/user/{front}.d"
    result = {"checks": {}, "seen": {}}

    def person(*cmd, timeout=600, check=True):
        r = subprocess.run([*lent.IN_MANAGER, "--", *cmd], stdin=subprocess.DEVNULL, capture_output=True, text=True,
                           timeout=timeout)
        if check and r.returncode != 0:
            raise RuntimeError(f"{cmd[:4]}: {r.returncode}: {(r.stdout + r.stderr)[-1500:]}")
        return r.stdout.strip()

    def ctl(*words, check=True):
        return person("systemctl", "--user", *words, check=check)

    try:
        person("flatpak", "install", "--user", "-y", "--noninteractive", "rouge-test", app)
        lent.make_python()
        with open(f"{lent.WORK}/mixed.py", "w") as f:
            f.write(app_script())
        os.chmod(f"{lent.WORK}/mixed.py", 0o644)
        make_files(lent.UID, lent.USER.pw_gid)
        portal_folder(f"{BASE}/portals")
        subprocess.run([*lent.AS_USER, "mkdir", "-p", drop_in], check=True)
        with open(f"{drop_in}/zz-mixed-open.conf", "w") as f:
            f.write(f"[Service]\nEnvironment=XDG_DESKTOP_PORTAL_DIR={BASE}/portals\n")
        os.chmod(f"{drop_in}/zz-mixed-open.conf", 0o644)
        ctl("daemon-reload")
        subprocess.run([*lent.AS_USER, "systemd-run", "--user", "--quiet", "--collect", "--unit=t2782-standin", "--",
                        "python3", "-I", os.path.abspath(__file__), "standin", f"{BASE}/answer.json"], check=True)
        time.sleep(2)
        ctl("restart", front)

        def ask(kind, new):
            out = person(*lent.in_app()[len(lent.IN_MANAGER) + 1:], *lent.THERE, f"{lent.WORK}/mixed.py", kind, new,
                         timeout=120)
            return json.loads(out.splitlines()[-1])

        result["checks"], result["seen"] = cases(ask)
    except Exception:  # noqa: BLE001 - reported to the host
        result["checks"]["ran to its end"] = False
        result["seen"]["traceback"] = traceback.format_exc()[-3000:]
        result["seen"]["journal"] = person("sh", "-c", f"journalctl --user -b --no-pager -o cat -n 30 -u {front} "
                                           "-u xdg-document-portal.service -u t2782-standin | cut -c1-300", check=False)
    finally:
        shutil.rmtree(drop_in, ignore_errors=True)
        ctl("daemon-reload", check=False)
        ctl("stop", front, "t2782-standin.service", check=False)
        person("flatpak", "kill", app, check=False)
        person("flatpak", "uninstall", "--user", "-y", "--noninteractive", "--delete-data", app, check=False)
        # Lazily: the document portal may still hold a file of it, and the result is the last line written.
        subprocess.run(["umount", "-l", f"{BASE}/ro"], capture_output=True)
        shutil.rmtree(BASE, ignore_errors=True)
        shutil.rmtree(lent.WORK, ignore_errors=True)
        if os.path.exists(lent.GRANT):
            os.unlink(lent.GRANT)
    print(json.dumps(result))


if __name__ == "__main__":
    if sys.argv[1] == "standin":
        standin(sys.argv[2])
    else:
        main(*sys.argv[1:3])
