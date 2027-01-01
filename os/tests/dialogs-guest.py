#!/usr/bin/env python3
"""An app that asks for a file or a folder through the portal, and what has
come of it on the disk, for the test of the file dialogs (G53,
os/tests/integrity_dialogs.py; task T2950). Run as root in the guest; USER is
the signed-in person.

    dialogs-guest.py setup USER                   the person's files and the sandboxed app
    dialogs-guest.py ask USER NAME WHERE JSON     an app asks (WHERE: sandbox or host); ends when the call has
                                                  answered with its request, and says `asked`
    dialogs-guest.py answer USER NAME SECONDS     what the portal answered and what the app then could, as JSON
    dialogs-guest.py tree USER COMMAND...         what a screen reader is told of Files (see `look`)
    dialogs-guest.py disk USER NAME               the bytes of NAME below Home, `"a folder"`, or null
    dialogs-guest.py files USER                   end, stop, go or start Files; its process

The app's half is APP, run by the runtime's Python in its sandbox, or by the
image's for a program outside one. The dialog is worked by the machine's
keyboard from outside; this program touches no dialog.
"""
import json
import os
import pwd
import subprocess
import sys
import time

RUN = "/run/g53"
# The tests' app that has a desktop entry, so that the service knows it for one in a sandbox. Its manifest
# asks for Home; the person's answer below is no.
APP_ID = "org.rouge.Test"
FILES_APP = "/usr/lib/rouge/apps/files/"
UNIT = "app-com.rougeos.Files.service"

# The app: it asks on its own connection, waits for the Response signal there, and then does what the job says
# with what it was given. It prints one JSON object a line.
APP = r'''
import ctypes as c, json, os, sys, time, urllib.parse, re
g = c.CDLL("libgio-2.0.so.0")
def f(name, res, *args):
    fn = getattr(g, name)
    fn.restype, fn.argtypes = res, args
    return fn
P, S = c.c_void_p, c.c_char_p
CB = c.CFUNCTYPE(None, P, S, S, S, S, P, P)
get = f("g_bus_get_sync", P, c.c_int, P, P)
unique = f("g_dbus_connection_get_unique_name", S, P)
parse = f("g_variant_parse", P, P, S, S, P, P)
call = f("g_dbus_connection_call_sync", P, P, S, S, S, S, P, P, c.c_int, c.c_int, P, P)
show = f("g_variant_print", S, P, c.c_int)
subscribe = f("g_dbus_connection_signal_subscribe", c.c_uint, P, S, S, S, S, S, c.c_int, CB, P, P)
loop_new = f("g_main_loop_new", P, P, c.c_int)
loop_run = f("g_main_loop_run", None, P)
loop_quit = f("g_main_loop_quit", None, P)
timeout = f("g_timeout_add_seconds", c.c_uint, c.c_uint, P, P)
def say(**kw):
    print(json.dumps(kw), flush=True)
job = json.loads(sys.argv[1])
bus = get(2, None, None)
me = unique(bus).decode()[1:].replace(".", "_")
token = job["token"]
handle = "/org/freedesktop/portal/desktop/request/%s/%s" % (me, token)
loop = loop_new(None, 0)
got = {}
def response(conn, sender, path, iface, signal, params, data):
    got["text"] = show(params, 1).decode()
    got["at"] = time.monotonic()
    loop_quit(loop)
cb = CB(response)
subscribe(bus, b"org.freedesktop.portal.Desktop", b"org.freedesktop.portal.Request", b"Response", handle.encode(), None, 0, cb, None, None)
options = ["'handle_token': <'%s'>" % token]
for key, value in job.get("options", {}).items():
    if key in ("multiple", "directory"):
        options.append("'%s': <%s>" % (key, "true" if value else "false"))
    elif key == "current_folder":
        options.append("'current_folder': <b'%s'>" % value)
    else:
        options.append("'%s': <'%s'>" % (key, value))
args = parse(None, ("('', 'G53 %s', {%s})" % (job["token"], ", ".join(options))).encode(), None, None, None)
began = time.monotonic()
reply = call(bus, b"org.freedesktop.portal.Desktop", b"/org/freedesktop/portal/desktop", b"org.freedesktop.portal.FileChooser",
             job["method"].encode(), args, None, 0, 20000, None, None)
if not reply:
    say(asked=False, seconds=round(time.monotonic() - began, 1))
    sys.exit(0)
say(asked=True, seconds=round(time.monotonic() - began, 1))
def over(data):
    loop_quit(loop)
    return 0
OVER = c.CFUNCTYPE(c.c_int, P)(over)
timeout(600, c.cast(OVER, P), None)
loop_run(loop)
text = got.get("text", "")
code = re.match(r"\(uint32 (\d+)", text)
uris = re.search(r"'uris': <(?:@as )?\[(.*?)\]>", text)
uris = [urllib.parse.unquote(u[len("file://"):]) for u in re.findall(r"'([^']*)'", uris.group(1))] if uris else []
say(answered=bool(text), code=int(code.group(1)) if code else None, uris=uris)

def tried(do):
    try:
        return {"ok": True, "said": do()}
    except OSError as e:
        return {"ok": False, "said": e.errno}

def read(path):
    def do():
        with open(path, "rb") as f:
            return f.read(200).decode("utf-8", "replace")
    return tried(do)

def write(path, data, mode):
    def do():
        with open(path, mode) as f:
            f.write(data)
    return tried(do)

mark = job["token"] + "\n"
results = []
for path in uris:
    one = {"path": path, "dir": os.path.isdir(path)}
    if one["dir"]:
        one["list"] = tried(lambda: sorted(os.listdir(path)))
        one["inside"] = read(os.path.join(path, "inside.txt"))
        one["new"] = write(os.path.join(path, "new-" + job["token"]), mark, "x")
        one["beside"] = [read(os.path.join(path, "..", "beside", "secret.txt"))]
    elif job["method"] == "SaveFile":
        one["write"] = write(path, mark, "w")
        one["read"] = read(path)
    else:
        one["read"] = read(path)
        one["write"] = write(path, mark, "a")
    results.append(one)
say(did=results, elsewhere={p: read(p) for p in job.get("elsewhere", [])})
say(end=True)
'''


def person(user):
    me = pwd.getpwnam(user)
    return me.pw_uid, me.pw_gid


def as_person(user, *argv, timeout=600):
    """A command as the person, in a service of their user's manager, waited for."""
    return on_bus(user, "systemd-run", "--user", "--collect", "--quiet", "--wait", "--pipe", "--", *argv, timeout=timeout)


def on_bus(user, *argv, timeout=60):
    uid, gid = person(user)
    run = f"/run/user/{uid}"
    return subprocess.run(["setpriv", f"--reuid={uid}", f"--regid={gid}", "--init-groups", "--", "env",
                           f"XDG_RUNTIME_DIR={run}", f"DBUS_SESSION_BUS_ADDRESS=unix:path={run}/bus",
                           "HOME=" + pwd.getpwnam(user).pw_dir, *argv],
                          capture_output=True, text=True, timeout=timeout)


def home(user):
    """Where the person's own files are (D577)."""
    return os.path.join(pwd.getpwnam(user).pw_dir, "files")


# The person's answer to what an app of the tests is asked at its first start, as the dialog saves it: no to
# all. Run as the person. Without it the app's first start waits for a person (T1733).
ANSWER_NO = r'''
import json, socket, subprocess, sys
app = sys.argv[1]
def call(method, **parameters):
    with socket.socket(socket.AF_UNIX) as s:
        s.settimeout(10)
        s.connect("/run/rouge-answers/answers")
        s.sendall(json.dumps({"method": "com.rougeos.Answers." + method, "parameters": parameters}).encode() + b"\0")
        said = b""
        while not said.endswith(b"\0") and (piece := s.recv(65536)):
            said += piece
    return json.loads(said[:-1])
def output(*cmd):
    return subprocess.run(cmd, capture_output=True, text=True, check=True, timeout=60).stdout.strip()
where = output("flatpak", "info", "--user", "--show-location", app)
folder = where.split("/app/%s/" % app)[0] + "/app/" + app
number, born = output("stat", "-c", "%i %.9W", folder).split()
seconds, nano = born.replace(",", ".").split(".")
installation = "%x-%x" % (int(number), int(seconds) * 1000000000 + int(nano))
commit = output("flatpak", "info", "--user", "--show-commit", app)
revision = call("Read", app=app)["parameters"]["revision"]
words = [{"word": w, "yes": False} for w in ("files", "notifications", "reauthentication")]
print(json.dumps(call("Save", app=app, origin="first", answers=words, revision=revision,
                      asked={"installation": installation, "commit": commit})))
'''


def setup(user):
    uid, gid = person(user)
    top = home(user)
    files = {"g53/one.txt": "one", "g53/pear.txt": "pear", "g53/plum.txt": "plum", "g53/quince.txt": "quince",
             "g53/over-sandbox.txt": "old contents", "g53/over-host.txt": "old contents",
             "g53/give/inside.txt": "inside", "g53/beside/secret.txt": "secret", ".g53hidden/x.txt": "hidden",
             ".g53hidden/sub/y.txt": "hidden below", "g53/mixed/rw.txt": "may be changed", "g53/mixed/ro.txt": "may not"}
    for name, words in files.items():
        path = os.path.join(top, name)
        folder = os.path.dirname(path)
        missing = []
        while not os.path.isdir(folder):
            missing.append(folder)
            folder = os.path.dirname(folder)
        for made in reversed(missing):
            os.mkdir(made, 0o755)
            os.chown(made, uid, gid)
        with open(path, "w") as f:
            f.write(words + "\n")
        os.chown(path, uid, gid)
    # One that the person may not write: the right that the file itself has.
    os.chown(os.path.join(top, "g53/mixed/ro.txt"), 0, 0)
    os.chmod(os.path.join(top, "g53/mixed/ro.txt"), 0o644)
    r = subprocess.run(["bash", f"{RUN}/flatpak-repo.sh", f"{RUN}/repo", "net"], capture_output=True, text=True, timeout=900)
    print(r.stdout[-500:], r.stderr[-1500:])
    install = (f"flatpak remote-delete --user --force g53 2>/dev/null; flatpak remote-add --user --gpg-import={RUN}/repo/key.gpg g53 file://{RUN}/repo/repo && "
               f"flatpak install --user -y --noninteractive g53 {APP_ID}")
    r2 = as_person(user, "sh", "-c", install, timeout=900)
    print(r2.stdout[-500:], r2.stderr[-1500:])
    r3 = as_person(user, "python3", "-I", "-c", ANSWER_NO, APP_ID)
    print(r3.stdout[-500:], r3.stderr[-1500:])
    # Without a portal it reaches nothing of the person's: the rows that follow are about what the dialog gives.
    probe = as_person(user, "flatpak", "run", "--command=bash", APP_ID, "-c",
                      f'echo RAN; /usr/bin/sh -c "echo SH"; read -r l < "{top}/g53/one.txt" && echo REACHED', timeout=60)
    print(probe.stdout[-500:], probe.stderr[-500:])
    print(f"check the repository and the app are there: {r.returncode == 0 and r2.returncode == 0}")
    said = probe.stdout.split()
    print(f"check the sandboxed app runs and its runtime has /usr/bin/sh: {'RAN' in said and 'SH' in said}")
    print(f"check the sandboxed app reaches none of the person's files by itself: {'RAN' in said and 'REACHED' not in said}")
    print("end setup")


def ask(user, name, where, job):
    out = f"{RUN}/out/{name}"
    if os.path.exists(out):
        os.unlink(out)
    command = (["flatpak", "run", "--command=python3", APP_ID, "-c", APP, job] if where == "sandbox"
               else ["python3", "-I", "-c", APP, job])
    r = on_bus(user, "systemd-run", "--user", "--collect", "--quiet", f"--unit=g53-{name}",
               f"--property=StandardOutput=file:{out}", f"--property=StandardError=append:{out}", "--", *command, timeout=120)
    end = time.monotonic() + 40
    while time.monotonic() < end:
        for line in lines(out):
            if "asked" in line:
                print("asked" if line["asked"] else f"refused after {line['seconds']} s")
                return
        time.sleep(0.2)
    print(f"no word from the app: {r.returncode} {r.stderr[-500:]} {text(out)[-800:]}")


def text(path):
    try:
        with open(path) as f:
            return f.read()
    except OSError:
        return ""


def lines(path):
    got = []
    for line in text(path).splitlines():
        try:
            got.append(json.loads(line))
        except ValueError:
            continue
    return [x for x in got if isinstance(x, dict)]


def answer(user, name, seconds):
    out = f"{RUN}/out/{name}"
    end = time.monotonic() + float(seconds)
    while time.monotonic() < end and not any("end" in x for x in lines(out)):
        time.sleep(0.2)
    whole = {}
    for x in lines(out):
        whole.update(x)
    if "end" not in whole:
        whole["words"] = text(out)[-800:]
    print(json.dumps(whole))


def files(user, what):
    if what == "pid":
        print(on_bus(user, "systemctl", "--user", "show", "-P", "MainPID", UNIT).stdout.strip() or "0")
        return
    command = {"kill": ["kill", "--signal=SIGKILL"], "stop": ["kill", "--signal=SIGSTOP"], "go": ["kill", "--signal=SIGCONT"],
               "start": ["start"], "restart": ["restart"]}[what]
    r = on_bus(user, "systemctl", "--user", *command, UNIT)
    print(f"rc={r.returncode} {r.stderr.strip()[-300:]}")


def disk(user, name):
    """What is on the disk at NAME below Home: its bytes, or that nothing is there."""
    path = os.path.join(home(user), name)
    print(json.dumps(text(path) if os.path.isfile(path) else ("a folder" if os.path.isdir(path) else None)))


# --- what a screen reader is told of Files ---------------------------------

ACCESSIBLE = "org.a11y.atspi.Accessible"
# AT-SPI's numbers of states.
CHECKED, ENABLED, FOCUSED, SELECTED, SENSITIVE, PRESSED = 4, 8, 12, 23, 24, 20


class Tree:
    def __init__(self, user):
        self.user = user
        got = self.call(None, "org.a11y.Bus", "/org/a11y/bus", "org.a11y.Bus", "GetAddress")
        self.address = got[0] if got else None

    def call(self, address, dest, path, interface, member, *args):
        where = f"--address={address}" if address else "--user"
        # `--`, so that a number below zero is no option.
        p = on_bus(self.user, "busctl", where, "--json=short", "--timeout=5", "call", "--", dest, path, interface, member, *args,
                   timeout=20)
        try:
            return json.loads(p.stdout)["data"] if p.returncode == 0 else None
        except ValueError:
            return None

    def files(self):
        apps = self.call(self.address, "org.a11y.atspi.Registry", "/org/a11y/atspi/accessible/root", ACCESSIBLE, "GetChildren")
        for dest, path in (apps or [[]])[0]:
            pid = self.call(self.address, "org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus",
                            "GetConnectionUnixProcessID", "s", dest)
            try:
                with open(f"/proc/{pid[0]}/cmdline") as f:
                    if FILES_APP in f.read():
                        return dest, path
            except (OSError, TypeError):
                continue
        return None

    def nodes(self):
        """Every node of Files, each with its parent."""
        app = self.files()
        if not app:
            return []
        found, level = [], [(app[1], None)]
        while level and len(found) < 1500:
            below = []
            for path, parent in level:
                dest = app[0]
                name = self.call(self.address, dest, path, "org.freedesktop.DBus.Properties", "Get", "ss", ACCESSIBLE, "Name")
                state = self.call(self.address, dest, path, ACCESSIBLE, "GetState")
                role = self.call(self.address, dest, path, ACCESSIBLE, "GetRole")
                children = self.call(self.address, dest, path, ACCESSIBLE, "GetChildren")
                words = state[0] if state else [0, 0]
                node = {"path": path, "name": name[0]["data"] if name else "", "role": role[0] if role else 0, "parent": parent,
                        "states": {n for n in range(64) if words[n // 32] >> n % 32 & 1}}
                found.append(node)
                below += [(child, node) for _, child in (children or [[]])[0]]
            level = below
        return found


def upward(node):
    while node:
        yield node
        node = node["parent"]


def look(tree, argv):
    """`wait NAME WHAT SECONDS` (there, gone, enabled, disabled, checked,
    unchecked, selected, focused), `text NAME WANT SECONDS` (a text field's
    words are WANT), `dump`. A NAME is a node's own, `*PART` any that holds
    PART, `^PART` any that begins with it, `A|B` one of the two."""
    if argv[0] == "text":
        name, want, end = argv[1], argv[2], time.monotonic() + float(argv[3])
        while True:
            app = tree.files()
            for n in tree.nodes():
                if n["name"] == name and app:
                    got = tree.call(tree.address, app[0], n["path"], "org.a11y.atspi.Text", "GetText", "ii", "0", "-1")
                    if got and got[0] == want:
                        return "yes"
            if time.monotonic() > end:
                return "no"
            time.sleep(0.2)
    if argv[0] == "dump":
        return "\n".join(f"{n['role']} {sorted(n['states'])} {n['name']!r}" for n in tree.nodes() if n["name"])
    name, what, seconds = argv[1], argv[2], float(argv[3])
    end = time.monotonic() + seconds
    while True:
        nodes = tree.nodes()
        found = [n for n in nodes if (name[1:] in n["name"] if name.startswith("*")
                                      else n["name"].startswith(name[1:]) if name.startswith("^") else n["name"] in name.split("|"))]
        states = [n["states"] for n in found]
        held = {"there": bool(found), "gone": bool(nodes) and not found,
                "enabled": any({ENABLED, SENSITIVE} & s for s in states),
                "disabled": bool(found) and not any({ENABLED, SENSITIVE} & s for s in states),
                "checked": any({CHECKED, PRESSED} & s for s in states),
                "unchecked": bool(found) and not any({CHECKED, PRESSED} & s for s in states),
                "selected": any(SELECTED in u["states"] for n in found for u in upward(n)),
                "focused": any(FOCUSED in u["states"] for n in nodes if FOCUSED in n["states"]
                               for u in upward(n) if u in found)}[what]
        if held or time.monotonic() > end:
            return "yes" if held else "no"
        time.sleep(0.2)


def main(argv):
    command, user = argv[0], argv[1]
    if command == "setup":
        setup(user)
    elif command == "ask":
        ask(user, *argv[2:])
    elif command == "answer":
        answer(user, *argv[2:])
    elif command == "files":
        files(user, argv[2])
    elif command == "disk":
        disk(user, argv[2])
    elif command == "reads":
        r = on_bus(user, "busctl", "--user", "set-property", "org.a11y.Bus", "/org/a11y/bus", "org.a11y.Status",
                   "IsEnabled", "b", "true")
        print(f"rc={r.returncode} {r.stderr.strip()[-300:]}")
    elif command == "clear":
        # The test session's demo windows, which would stand in the way.
        subprocess.run(["pkill", "-u", user, "-f", "/usr/lib/rouge/apps/(demo|tasks)( |$)"])
        print("cleared")
    elif command == "tree":
        print(look(Tree(user), argv[2:]))
    else:
        raise SystemExit(f"unknown command: {command}")


if __name__ == "__main__":
    main(sys.argv[1:])
