#!/usr/bin/env python3
"""F14: the App Store's service, rouge-apps (task T807, os/docs/apps-service.md),
inside the booted TEST image, as root, after the Flatpak tests of the same
part, whose signed repository and helpers it uses (/run/fg/repo-dir;
flatpak-guest.py as fg.py beside this file). What changes an app is in
apps-jobs-guest.py, beside it as jobs.py. F31, what Software gets from inside
its sandbox (T516), is in apps-software-guest.py, beside it as software.py.
F40, the settings of our own apps (D578), is in apps-pages-guest.py, beside it
as pages.py. F41, the kinds of file that apps bring, is in apps-kinds-guest.py,
beside it as kinds.py.

    apps-service-guest.py USER

USER is signed in and has none of the repository's apps. For the time of the
test they are an administrator with a session at the seat (at_the_seat). The
machine has no network to the outside. The image is not written to: the folder
of the sources it names, its apps and its ceiling are stood in for with a bind
mount.

The machine needs a default route, though it leads nowhere: the service tells
"no network" from "a source is down" by it. A runner's test machine has one, a
machine on the Mac may have none (seen with QEMU 11.2 and restrict=on). Without
one the checks that need it say "not judged: no default route", and F14 does not
pass; the other checks count.

Beside this file, would-get.json holds the examples of os/tests/flatpak-would-get
as the service answers them: {"all.at-install": {"gets": …, "refused": …}, …},
and answers.json the whole answers of os/tests/apps-service-answers, by name.
appsService.ts and serviceCall.ts, with what they import, are the desktop's
reader of the service (kit/packages/system/src).

Its last line is JSON: {"checks": {name: bool, or null: not judged}, "evidence": text}.
"""
import glob
import json
import os
import re
import sys
import time
import traceback

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import fg  # noqa: E402
import guest_lib  # noqa: E402
import jobs  # noqa: E402
import kinds  # noqa: E402
import pages  # noqa: E402
import software  # noqa: E402

WORK = "/run/as"
REPO = "/run/fg/repo-dir"
APP, OTHER = "org.rouge.Test", "org.rouge.Test.Ask.None"
SOURCE, PORT = "rouge-test", 8012
REMOTES = "/usr/share/rouge/flatpak/remotes"
# Flatpak's place for the whole computer, and the image's own (T515).
MACHINE, IMAGE = "/var/lib/flatpak", f"{fg.CEIL_SHARE}/core"
UNIT = "rouge-apps.service"
# The lines of rouge-apps-rules: a unit for each question.
RULES_LOG = "SYSLOG_IDENTIFIER=rouge-apps"
EXAMPLES = {"all": "GetsAll", "part": "GetsPart", "none": "GetsNone", "every": "GetsEvery"}
BIG, MANY = "org.rouge.Test.Ceil.Big", "org.rouge.Test.Ceil.Many"
FILES_AND_BUS = "org.rouge.Test.FilesAndBus"
CLIENT = r"""
import json, socket, sys, time
path, method, parameters, more = sys.argv[1], sys.argv[2], json.loads(sys.argv[3]), len(sys.argv) > 4
s = socket.socket(socket.AF_UNIX); s.connect(path)
answers, rest, start = [], b"", time.time()
try:
    s.sendall(json.dumps({"method": method if "." in method else "com.rougeos.Apps." + method, "parameters": parameters, **({"more": True} if more else {})}).encode() + b"\0")
    while piece := s.recv(65536):
        rest += piece
except OSError as e:
    answers.append({"closed": str(e)})
answers = [json.loads(a) for a in rest.split(b"\0") if a] + answers
print(json.dumps({"answers": answers, "seconds": round(time.time() - start, 1)}))
"""
# Asks the program of rouge-apps-rules itself, as its socket would: whatever
# unit this runs in is the unit that the question is answered in.
RULES = r"""
import json, os, socket, subprocess, sys
ours, its = socket.socketpair()
p = subprocess.Popen(["/usr/libexec/rouge-apps/rouge-apps", "--rules"], stdin=its, stderr=subprocess.PIPE, text=True); its.close()
ours.sendall(json.dumps({"id": sys.argv[1], "metadata": "[Application]\nname=" + sys.argv[1] + "\n\n[Context]\nshared=network;\n", "allowed": [], "is_looked": False}).encode() + b"\0")
rest = b""
while piece := ours.recv(65536):
    rest += piece
print(json.dumps({"root": os.stat("/usr").st_uid, "said": json.loads(rest.rstrip(b"\0") or "null"), "words": p.communicate()[1]}))
"""
# A catalogue whose one app has a name of 200 MB, in 200 KB; and a List again
# and again while six Looks read it. Shows each answer on a line.
HOSTILE = r"""
import gzip, sys
with gzip.open(sys.argv[1], "wb", 1) as f:
    f.write(f'<components><component><bundle type="flatpak">{sys.argv[2]}</bundle><name>'.encode())
    for _ in range(200):
        f.write(b"a" * (1 << 20))
    f.write(b"</name></component></components>")
"""
# Run by the rules' unit in the place of its program (`FILE`): what each call
# that changes a file without opening it says there, and two that reach what
# is shared with the person's other programs. `ask SOCKET` shows its answer.
CHANGES = r"""
import ctypes, errno, json, os, platform, socket, sys
if sys.argv[1] == "ask":
    s, said = socket.socket(socket.AF_UNIX), b""
    s.connect(sys.argv[2])
    while piece := s.recv(65536):
        said += piece
    sys.exit(print(said.decode()))
path = sys.argv[1]
name, c, here = path.encode(), ctypes.CDLL(None, use_errno=True), -100
fd = os.open(path, os.O_RDONLY)
keyctl = {"x86_64": 250, "aarch64": 219}[platform.machine()]
calls = {
    "chmod": lambda: c.chmod(name, 0o640), "fchmod": lambda: c.fchmod(fd, 0o640), "fchmodat": lambda: c.fchmodat(here, name, 0o640, 0),
    "fchmodat2": lambda: c.syscall(452, here, name, 0o640, 0), "chown": lambda: c.chown(name, os.getuid(), -1),
    "utimensat": lambda: c.utimensat(here, name, None, 0), "futimens": lambda: c.futimens(fd, None),
    "setxattr": lambda: c.setxattr(name, b"user.a", b"x", 1, 0), "removexattr": lambda: c.removexattr(name, b"user.a"),
    "lsetxattr": lambda: c.lsetxattr(name, b"user.a", b"x", 1, 0), "lremovexattr": lambda: c.lremovexattr(name, b"user.a"),
    "fsetxattr": lambda: c.fsetxattr(fd, b"user.a", b"x", 1, 0), "fremovexattr": lambda: c.fremovexattr(fd, b"user.a"),
    "setxattrat": lambda: c.syscall(463, here, name, 0, b"user.a", None, 0), "removexattrat": lambda: c.syscall(466, here, name, 0, b"user.a"),
    "file_setattr": lambda: c.syscall(469, here, name, None, 0, 0),
    "shmget": lambda: c.shmctl(c.shmget(0, 4096, 0o1600), 0, None), "keyctl": lambda: c.syscall(keyctl, 0, -4, 0),
}
said = {}
for call, do in calls.items():
    ctypes.set_errno(0)
    said[call] = "done" if do() >= 0 else errno.errorcode.get(ctypes.get_errno(), "?")
os.write(0, json.dumps(said).encode())
"""
# Kills the service six times, and each time calls it once the killed process
# is gone: a call that the dying process had already taken ends with it, which
# says nothing of the next one. The same with the rules' unit, which is killed
# while it waits for a question; each call to it has a process of its own. Then
# 300 connections at once to the rules' socket, far past its places.
KILLED = r"""
import json, os, socket, subprocess, sys, time
def connect(path):
    s = socket.socket(socket.AF_UNIX); s.settimeout(30); s.connect(path)
    return s
def ask(path, message):
    said = b""
    try:
        s = connect(path); s.sendall(message + b"\0")
        while piece := s.recv(65536):
            said += piece
    except OSError as e:
        said = said or str(e).encode()
    return said
# What the rules' unit says that the app gets, in one word: Ok, Err, or what
# came in place of an answer.
def gets(said):
    try:
        return "".join(json.loads(said.rstrip(b"\0"))["gets"])
    except (ValueError, KeyError, TypeError):
        return said[:40].decode(errors="replace")
def kill(units):
    subprocess.run(["systemctl", "--user", "kill", "-s", "KILL", units], check=True)
apps, rules = sys.argv[1:]
# Kills the unit's process, and waits until it is gone.
def gone(unit):
    pid = subprocess.run(["systemctl", "--user", "show", "-P", "MainPID", unit], check=True, capture_output=True, text=True).stdout.strip()
    kill(unit)
    until = time.time() + 10
    while pid != "0" and os.path.exists(f"/proc/{pid}") and time.time() < until:
        time.sleep(0.01)
call, question = b'{"method":"com.rougeos.Apps.List"}', b'{"id":"org.example.X","metadata":"","allowed":[],"is_looked":false}'
said, start = {"apps": [], "rules": []}, time.time()
for _ in range(6):
    gone("rouge-apps.service"); said["apps"].append(ask(apps, call)[:12].decode())
said["seconds"] = round(time.time() - start, 1)
for _ in range(6):
    waits = connect(rules); time.sleep(0.2)
    kill("rouge-apps-rules@*.service"); said["rules"].append(gets(ask(rules, question)))
many = [connect(rules) for _ in range(300)]
for s in many:
    s.close()
for _ in range(20):
    said["after 300"] = gets(ask(rules, question))
    if said["after 300"] == "Ok":
        break
    time.sleep(0.5)
print(json.dumps(said))
"""
# How long the rules' unit takes for an app that asks for as much as the most
# demanding of Flathub's 4,224 does (43 things, December 2026), and for one at
# the service's limit.
TIMES = r"""
import json, socket, sys, time
names = "".join(f"org.example.N{i}={'own' if i % 2 else 'talk'}\n" for i in range(34))
cases = {"asks for 43": "shared=ipc;network;\nsockets=fallback-x11;wayland;\ndevices=dri;\nfilesystems=xdg-run/a:ro;xdg-config/b:ro;~/.c:create;\n\n"
                        "[Session Bus Policy]\n" + names + "\n[System Bus Policy]\norg.freedesktop.NetworkManager=talk\n",
         "asks for 500": "shared=network;\nfilesystems=" + "".join(f"/x/{i};" for i in range(499)) + "\n"}
for name, asks in cases.items():
    took = []
    for _ in range(5):
        s, rest, start = socket.socket(socket.AF_UNIX), b"", time.time()
        s.connect(sys.argv[1]); s.sendall(json.dumps({"id": "org.example.X", "metadata": "[Context]\n" + asks, "allowed": []}).encode() + b"\0")
        while piece := s.recv(65536):
            rest += piece
        took.append(round((time.time() - start) * 1000))
    said = json.loads(rest.rstrip(b"\0") or "{}").get("gets")
    said = {k: len(v) for k, v in said["Ok"].items()} if said and "Ok" in said else said
    print(f"{name}: {sorted(took)} ms, {len(rest)} bytes, {said}")
"""
# Connects to the rules' socket, asks nothing, and shows who waits for it.
WAITS = r"""
import socket, subprocess, sys, time
s = socket.socket(socket.AF_UNIX); s.connect(sys.argv[1]); time.sleep(1)
found = subprocess.run(["pgrep", "-f", "^/usr/libexec/rouge-apps/rouge-apps --rules"], capture_output=True, text=True).stdout.split()
print(len(found), "process"); print(open(f"/proc/{found[0]}/status").read())
"""
# A runtime whose translations are an extension of their own, and an app on
# it, added to the test's repository; two apps past the service's limits: one
# asks for 501 folders, the other brings 70 KB of settings; and one that asks
# for what its first start asks about and for what is refused for good.
WORDS = r"""
dir=$1 repo=$2/repo arch=$(flatpak --default-arch) r=org.rouge.Test.WordsRt
sign=(--gpg-sign="$(gpg --homedir "$2/gnupg" --batch --with-colons --list-secret-keys | awk -F: '/^fpr:/ { print $10; exit }')" --gpg-homedir="$2/gnupg")
put() { # ID METADATA BRANCH OPTIONS...
  mkdir -p "$dir/$1/files" "$dir/$1/export"; head -c 100000 /dev/urandom > "$dir/$1/files/data"; printf "$2" > "$dir/$1/metadata"
  flatpak build-export "${@:4}" "${sign[@]}" "$repo" "$dir/$1" "$3" >/dev/null
}
put $r "[Runtime]\nname=$r\nruntime=$r/$arch/1\nsdk=$r/$arch/1\n\n[Extension $r.Locale]\ndirectory=share/locale\nversion=1\nlocale-subset=true\n" 1 --runtime --files=files
put $r.Locale "[Runtime]\nname=$r.Locale\n\n[ExtensionOf]\nref=runtime/$r/$arch/1\n" 1 --runtime --files=files
put org.rouge.Test.Words "[Application]\nname=org.rouge.Test.Words\nruntime=$r/$arch/1\nsdk=$r/$arch/1\ncommand=x\n" stable
p=org.rouge.Test.Platform/$arch/1 many="" big=$(printf '%070000d' 0)
for ((i = 0; i < 501; i++)); do many+="~/files/$i;"; done
put $3 "[Application]\nname=$3\nruntime=$p\nsdk=$p\ncommand=x\n\n[Context]\nfilesystems=$many\n" stable
put $4 "[Application]\nname=$4\nruntime=$p\nsdk=$p\ncommand=x\n\n[Environment]\nBIG=$big\n" stable
put $5 "[Application]\nname=$5\nruntime=$p\nsdk=$p\ncommand=x\n\n[Context]\nfilesystems=home;\nsockets=session-bus;\n" stable
flatpak build-update-repo "${sign[@]}" "$repo" >/dev/null
chmod -R a+rX "$repo"
"""
# Changes the caller's own languages in their account, and says the answer.
SPEAK = r"""
import json, os, socket, sys
row = next(r for r in json.load(open(f"/run/rouge/accounts-list/{os.getuid()}.json"))["accounts"] if r["own"])
s = socket.socket(socket.AF_UNIX); s.settimeout(30); s.connect("/run/rouge/accounts-ask")
s.sendall(json.dumps({"method": "com.rougeos.Accounts.Change", "parameters": {"revision": row["revision"], **json.loads(sys.argv[1])}}).encode() + b"\0")
print(s.recv(65536).rstrip(b"\0").decode())
"""
# Before the name of a check that is F28's, not F14's.
F28 = "F28: "
checks, evidence, times = {}, [], [("", time.time())]
# The machine's default routes as run() found them, before any check changes them.
found = {"routes": ""}


def default_routes():
    return fg.sh("ip -4 route show default; ip -6 route show default")


def beside(name):
    with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), name)) as f:
        return json.load(f)


def shape(x, key=""):
    """The names and types in an answer; an error keeps its name."""
    if isinstance(x, dict):
        return {k: shape(v, k) for k, v in x.items()}
    if isinstance(x, list):
        return [shape(v) for v in x]
    return x if key == "error" else type(x).__name__


def alike(messages, example):
    """The same end, and no message before it that the example has not. How
    often Refresh tells of its progress is not the same each time."""
    seen, want = shape(messages), shape(example)
    return bool(seen) and seen[-1] == want[-1] and all(m in want for m in seen)


def note(name, ok, seen, needs_route=False):
    is_judged = not needs_route or found["routes"] != ""
    ok = bool(ok) if is_judged else None
    checks[name] = ok
    # Written as it is known, for accounts.py when this is ended from outside.
    took = time.time() - times[-1][1]
    times.append((name, time.time()))
    print(json.dumps({"check": name, "ok": ok, "seconds": round(took, 1)}), file=sys.stderr, flush=True)
    evidence.append(f"--- {name}: {'ok' if ok else 'NOT AS IT MUST BE' if is_judged else 'not judged: no default route'}\n{str(seen)[-1500:]}")


class Service:
    def __init__(self, user):
        self.user, self.uid = user, fg.uid_of(user)
        self.folder = f"/run/user/{self.uid}/rouge-apps"
        self.socket, self.rules = f"{self.folder}/apps", f"{self.folder}/rules"
        self.sockets = [f"{self.folder}/{name}" for name in ("apps", "rules", "pull", "place", "bus")]
        self.kept = {}

    def client(self, method, parameters=None, more=False, socket=None):
        return f"python3 -I {WORK}/client.py {socket or self.socket} {method} '{json.dumps(parameters or {})}'" + (" more" if more else "")

    def read(self, result):
        try:
            return json.loads(result[1].splitlines()[-1])
        except (ValueError, IndexError):
            return {"answers": [], "seconds": 0, "raw": result}

    def ask(self, method, parameters=None, more=False, keep=None):
        """A call of the person's own: every answer, and how long it took.
        `keep` names the example in os/tests/apps-service-answers it is like."""
        r = self.read(fg.as_user(self.user, self.client(method, parameters, more), timeout=180))
        if keep:
            self.kept[keep] = r["answers"]
        return r

    def one(self, method, parameters=None, keep=None):
        a = self.ask(method, parameters, keep=keep)["answers"]
        return (a[0].get("parameters") or {}, a[0].get("error")) if len(a) == 1 else ({}, f"{len(a)} answers")

    def show(self, what):
        return fg.as_user(self.user, f"systemctl --user show -P {what} {UNIT}")[1].strip()

    def restart(self):
        """The refusals that are logged are the first and one in a hundred."""
        fg.as_user(self.user, f"systemctl --user stop {UNIT}")
        self.mark = time.time()

    def logged(self, words, where=f"_SYSTEMD_USER_UNIT={UNIT}"):
        for _ in range(20):
            _, out = fg.sh(f"journalctl -q -o cat --since=@{int(self.mark)} _UID={self.uid} {where}")
            if words in out:
                return True, out
            time.sleep(0.5)
        return False, out


def typed(gets, refused):
    """What Flatpak prints of an app, as the service says it, but for `from`,
    `asked` and `part`: written apart from the service's own reading."""
    kinds = {"shared": "share", "sockets": "socket", "devices": "device", "features": "feature", "filesystems": "folder"}
    buses = {"Session Bus Policy": "session_name", "System Bus Policy": "system_name"}

    def read(text):
        out, group = set(), ""
        for line in text.splitlines():
            key, sep, value = line.partition("=")
            if line.startswith("["):
                group = line.strip("[]")
            elif sep and group in buses:
                out.add((buses[group], key, value))
            elif sep and group == "Context" and key in kinds:
                for v in filter(None, value.split(";")):
                    name, _, mode = v.partition(":") if key == "filesystems" else (v, "", "")
                    level = {"": "write", "ro": "read", "create": "create"}[mode] if key == "filesystems" else None
                    out.add((kinds[key], name, level))
        return sorted(out, key=str)
    return read(gets), read(refused)


def said(permissions):
    """The same three of each, out of the service's answer."""
    def plain(entries):
        return sorted(((e["what"]["kind"], e["what"]["name"], e["what"].get("level")) for e in entries), key=str)
    return plain(permissions["gets"]), plain(permissions["refused"])


def grant(app, line):
    """Grants an app one thing, as root does; gives what takes it back."""
    made = [d for d in (os.path.dirname(fg.CEIL_GRANTS), fg.CEIL_GRANTS) if not os.path.isdir(d)]
    os.makedirs(fg.CEIL_GRANTS, exist_ok=True)
    path = f"{fg.CEIL_GRANTS}/{app}"
    with open(path, "w") as f:
        f.write(f"rouge-flatpak-grant 1\n{line}\n")
    os.chmod(path, 0o644)

    def back():
        os.unlink(path)
        for d in reversed(made):
            os.rmdir(d)
    return back


def refused(result):
    """Told so, or closed with part of it or nothing said."""
    a = result.get("answers")
    return "raw" not in result and all(x.get("error") == "com.rougeos.Apps.NotAllowed" or "closed" in x for x in a)


def as_started():
    """The whole computer's place as a start leaves it: the image's settings
    for every app are in it, and nothing else."""
    return fg.sh(f"find {MACHINE} -mindepth 1 -maxdepth 1 ! -name overrides -exec rm -rf {{}} +")


def at_the_seat(user):
    """A person as on a real computer, an administrator with a session at the
    seat: for them Flatpak makes its folder for the whole computer by itself,
    and that is where T1142's fault showed."""
    as_started()
    said = fg.sh(f"rouge-accounts admin {user} on; chvt 9; systemd-run --unit=as-seat -p User={user} -p PAMName=rouge-signin "
                 "-p TTYPath=/dev/tty9 -p StandardInput=tty-force -E XDG_SESSION_TYPE=wayland -E XDG_SESSION_CLASS=user sleep infinity")
    for _ in range(20):
        _, session = fg.sh(f"loginctl show-session $(loginctl show-user {user} -P Display) -p Active -p Remote -p Seat; id -Gn {user}")
        if "Active=yes" in session:
            break
        time.sleep(0.5)
    note("the person is an administrator at the seat, and nothing was installed for the whole computer",
         {"Active=yes", "Remote=no", "Seat=seat0"} < set(session.splitlines()) and "wheel" in session.split() and os.listdir(MACHINE) == ["overrides"],
         (said, session, os.listdir(MACHINE)))


def reader_folder():
    """A folder with the desktop's reader, the Store's listings.ts and the
    Store's way of asking them, where the test user can run them."""
    folder = f"{WORK}/reader"
    here = os.path.dirname(os.path.abspath(__file__))
    fg.sh(f"install -Dm644 -t {folder} {here}/*.ts {here}/store-sources.mjs")
    # The reader's files import the package of localized text, for names that are
    # shown. Nothing here shows one, so a stand-in takes its place: the package
    # is TypeScript, which node does not read under node_modules. It has every
    # name that the files import, so that a new one does not stop them.
    names = set()
    for path in glob.glob(f"{folder}/*.ts"):
        with open(path) as f:
            for group in re.findall(r'import \{([^}]*)\} from "@rouge-kit/intl"', f.read()):
                names |= {n.split(" as ")[0].strip() for n in group.split(",") if n.strip() and not n.strip().startswith("type ")}
    stands = "".join(f'export const {n} = () => {{ throw new Error("{n} is asked of the stand-in"); }};\n' for n in sorted(names))
    package = f"{folder}/node_modules/@rouge-kit/intl"
    fg.sh(f"install -d -m755 {package}")
    for name, text in (("package.json", '{"name": "@rouge-kit/intl", "type": "module", "exports": "./index.js"}'),
                       ("index.js", stands)):
        with open(f"{package}/{name}", "w") as f:
            f.write(text + "\n")
        os.chmod(f"{package}/{name}", 0o644)
    return folder


def by_the_reader(user):
    """What the desktop's own reader makes of List: {id: (place, in the
    image)}, or what it said instead."""
    folder = reader_folder()
    with open(f"{folder}/list.mjs", "w") as f:
        f.write("""import { appsService } from "./appsService.ts";
import { callService } from "./serviceCall.ts";
console.log(JSON.stringify(await callService(appsService.list, {})));
""")
    _, out = fg.as_user(user, f"node {folder}/list.mjs")
    try:
        return {a["id"]: (a["place"], a["isInImage"]) for a in json.loads(out.splitlines()[-1])["value"]["apps"]}
    except (ValueError, KeyError, IndexError):
        return out


def store_at(user, stage, expected):
    """The Store's own reading of which of the two sources has its catalogue
    (T1869)."""
    rc, out = fg.as_user(user, f"node --no-warnings {reader_folder()}/store-sources.mjs", timeout=10)
    note(f"the Store accepts the right catalogues after {stage}", rc == 0 and out.strip() == expected, (rc, out))


def places(s, test):
    """The apps beside the account's. The image's are read where T515 puts them,
    with a stand-in for its own, which are out of the way here. The whole computer's
    place is not looked at, whatever is in it."""
    share = f"{WORK}/share-apps"

    def install(folder):
        return fg.sh(f"export FLATPAK_SYSTEM_DIR={folder}; flatpak remote-add --system --gpg-import={REPO}/key.gpg {SOURCE} http://127.0.0.1:{PORT}/ && "
                     f"flatpak install --system -y --noninteractive {SOURCE} {OTHER}", timeout=900)

    def seen(keep=None):
        s.restart()
        listed = s.one("List", keep=keep and f"list-{keep}")
        look, access = s.one("Look", {"id": OTHER, **test}, keep=keep and f"look-{keep}"), s.one("Access", {"id": OTHER})
        apps = {a["id"]: (a["place"], a["in_image"]) for a in listed[0].get("apps", [])}
        return apps or listed, listed[0].get("image_apps"), look[1] or look[0].get("can") or look[0].get("can_missing"), access[1] or access[0].get("place")
    account = ({APP: ("account", False)}, "known", "yes", "com.rougeos.Apps.UnknownApp")

    as_started()
    fg.sh(f"mv {MACHINE} {MACHINE}.aside")
    missing, made = seen(), os.path.exists(MACHINE)
    fg.sh(f"rm -rf {MACHINE}; mv {MACHINE}.aside {MACHINE}")
    put = install(MACHINE)
    filled = seen()
    as_started()
    note("the whole computer's place changes no answer, missing or with an app in it", missing == filled == account and not made and put[0] == 0,
         (missing, made, put, filled))

    fg.sh(f"mkdir -p {share} && cp -a {fg.CEIL_SHARE}/. {share}/ && mkdir -p {share}/core")
    put = install(f"{share}/core")
    mounted = fg.sh(f"mount --bind {share} {fg.CEIL_SHARE} && ls {IMAGE}")
    filled = seen()
    note("the image's own apps are said to be the image's", filled == ({**account[0], OTHER: ("image", True)}, "known", "com.rougeos.Apps.InImage", "image"), (put, mounted, filled))
    read = by_the_reader(s.user)
    note("the desktop's reader lists them so too", read == filled[0], read)
    fg.sh(f"rm -r {share}/core/repo/*")
    broken, log = seen("image-not-known"), s.logged("the image's apps are left out")
    note("image apps that cannot be read cost the account's no answer, and what depends on them is not known",
         broken == (account[0], "not-known", "not-known", "com.rougeos.Apps.Failed") and log[0], (broken, log))
    evidence.append("--- the image as it was\n" + str(fg.sh(f"umount {fg.CEIL_SHARE} && rm -r {share}")))
    s.restart()


def permissions(s, test):
    """What an app gets here: the service's answer is what Flatpak prints,
    under the image's own ceiling and under a strict one, before the install
    and after it, and with a grant."""
    user, share = s.user, f"{WORK}/share"
    examples = beside("would-get.json")
    apps = {name: f"org.rouge.Test.Ceil.{app}" for name, app in EXAMPLES.items()}
    answers, unlike = {}, []

    def compare(when):
        """Every example, by the service and by Flatpak."""
        look = when.startswith("before")
        for name, app in apps.items():
            method, field, command = (("Look", "permissions", f"flatpak remote-info --user {SOURCE}") if look
                                      else ("Access", "access", "flatpak info --user"))
            keep = "access-with-grant" if (when, name) == ("after, granted", "part") else None
            answer = s.one(method, {"id": app, **(test if look else {})}, keep=keep)[0].get(field)
            printed = [fg.as_user(user, f"{command} --show-{o} {app}") for o in ("permissions", "refused")]
            answers[f"{when} {name}"] = answer
            if any(rc for rc, _ in printed) or not answer or said(answer) != typed(*(text for _, text in printed)):
                unlike.append((when, name, answer, printed))

    compare("before, image")
    fg.sh(f"mkdir -p {share} && cp -a {fg.CEIL_SHARE}/. {share}/")
    with open(f"{share}/ceiling", "w") as f:
        f.write(fg.CEIL_STRICT)
    mounted = fg.sh(f"chmod 644 {share}/ceiling && mount --bind {share} {fg.CEIL_SHARE}")
    s.restart()
    compare("before, strict")
    put = fg.as_user(user, f"flatpak install --user -y --noninteractive {SOURCE} {' '.join(apps.values())}", timeout=900)
    compare("after, strict")
    ungrant = grant(apps["part"], "device all")
    compare("after, granted")
    note("what the service says an app gets is what Flatpak prints", len(answers) == 16 and not unlike, unlike or answers)
    want = {f"{when}, strict {name}": examples[f"{name}.at-install"] for when in ("before", "after") for name in apps}
    want["after, granted part"] = examples["part.installed-with-grant"]
    note("the examples are what it answers, word for word", len(want) == 9 and all(answers[k] == v for k, v in want.items()),
         {k: (answers[k], v) for k, v in want.items() if answers[k] != v})

    # Past the limits there is no answer, never a part of one.
    many = s.one("Look", {"id": MANY, **test}, keep="look-too-many")[0], s.one("Look", {"id": BIG, **test})[0]
    note("an app that asks for too much is told as such", all(
        x.get("permissions_missing") == "too-many" and "permissions" not in x and x.get("can") == "yes" for x in many), many)

    # The same question of the same program, in a unit like rouge-apps-rules
    # and in one that is shut in as rouge-apps is: there no file is root's,
    # so the rules cannot be read. This is why there are two units; if it ever
    # answers, they can be one.
    with open(f"{WORK}/rules.py", "w") as f:
        f.write(RULES)
    asked = {}
    for how, options in (("open", ""), ("shut in", "-p ProtectSystem=strict")):
        asked[how] = fg.as_user(user, f"systemd-run --user --pipe --wait -q -E FLATPAK_USER_DIR=/home/{user}/config/flatpak "
                                      f"{options} python3 -I {WORK}/rules.py {apps['all']}")
    got = {how: s.read(out) for how, out in asked.items()}
    note("shut in like the service, the same program cannot read the rules", "Ok" in (got["open"].get("said") or {}).get("gets", {}) and got["open"].get("root") == 0
         and got["shut in"].get("root") == 65534 and got["shut in"].get("said") == {"declares": [], "folders": [], "gets": {"Err": "rules-not-readable"}}, asked)

    # A file of the person's that is not one of the rules is closed to it: the
    # app's override, a link out of its folder, is followed by Flatpak's own
    # program and not by the service. And while it waits for a question:
    out_of = f"/home/{user}/files/as-override"
    link = f"/home/{user}/config/flatpak/overrides/{apps['all']}"
    fg.as_user(user, f"mkdir -p $(dirname {link}) && printf '[Context]\\nshared=!network;\\n' > {out_of} && ln -s {out_of} {link}")
    followed = fg.as_user(user, f"flatpak info --user --show-permissions {apps['all']}")
    closed = s.one("Access", {"id": apps["all"]})[0]
    fg.as_user(user, f"rm {link} && cp {out_of} {link}")
    read = s.one("Access", {"id": apps["all"]})[0].get("access") or {"gets": []}
    fg.as_user(user, f"rm {link} {out_of}")
    note("its rules' unit cannot open the person's other files", followed[0] == 0 and "network" not in followed[1]
         and closed.get("access_missing") == "rules-not-readable" and "access" not in closed
         and read["gets"] and "network" not in [g["what"]["name"] for g in read["gets"]], (followed, closed, read))
    with open(f"{WORK}/waits.py", "w") as f:
        f.write(WAITS)
    waits = fg.as_user(user, f"python3 -I {WORK}/waits.py {s.rules}")
    note("its rules' unit is hardened too, and one process", "NoNewPrivs:\t1" in waits[1] and "Seccomp:\t2" in waits[1] and "Threads:\t1" in waits[1]
         and waits[1].startswith("1 process\n"), waits)

    # Landlock does not look at a change of a file's mode, times or
    # attributes: the unit's filter does. The unit itself runs the probe, and
    # once more with nothing but its filter taken away.
    with open(f"{WORK}/changes.py", "w") as f:
        f.write(CHANGES)
    drop, target = f"/run/user/{s.uid}/systemd/user/rouge-apps-rules@.service.d", f"/home/{user}/files/to-change"
    fg.as_user(user, f"mkdir -p {drop}; echo mine > {target}")
    changes, modes = {}, {}
    for how, line in (("its filter", ""), ("no filter", "SystemCallFilter=\\n")):
        out = fg.as_user(user, f"chmod 600 {target}; printf '[Service]\\n{line}ExecStart=\\nExecStart=/usr/bin/python3 -I {WORK}/changes.py {target}\\n' > {drop}/probe.conf; "
                               f"systemctl --user daemon-reload; python3 -I {WORK}/changes.py ask {s.rules}")
        changes[how] = s.read(out)
        modes[how] = fg.sh(f"stat -c %a {target}")[1]
    fg.as_user(user, f"rm {drop}/probe.conf {target}; rmdir --ignore-fail-on-non-empty {drop}; systemctl --user daemon-reload")
    known = fg.sh("systemd-analyze --no-pager syscall-filter @file-system")[1].split()
    allowed = fg.as_user(user, "systemctl --user show -P SystemCallFilter rouge-apps-rules@probe.service")[1].split()
    missed = [n for n in known if n in allowed and re.search("chmod|chown|utime|setattr|setxattr|removexattr", n)]
    note("its rules' unit cannot change a file by its name", len(changes["its filter"]) == 18 and set(changes["its filter"].values()) == {"EPERM"}
         and len(changes["no filter"]) == 18 and "EPERM" not in changes["no filter"].values() and changes["no filter"]["chmod"] == "done"
         and modes == {"its filter": "600", "no filter": "640"} and "openat" in allowed and "chmod" in known and not missed, (changes, modes, missed, len(allowed)))

    with open(f"{WORK}/times.py", "w") as f:
        f.write(TIMES)
    evidence.append("--- how long its rules' unit takes (recorded, not judged)\n" + fg.as_user(user, f"python3 -I {WORK}/times.py {s.rules}", timeout=180)[1])

    # Rules that cannot be read are this computer's fault, not the app's.
    broken = {}
    for how, command in (("broken", f"echo nonsense >> {share}/ceiling"), ("missing", f"rm {share}/ceiling")):
        fg.sh(command)
        broken[how] = (s.one("Look", {"id": apps["all"], **test}, keep="look-rules-not-readable")[0],
                       s.one("Access", {"id": apps["all"]}, keep="access-rules-not-readable")[0])
    note("with no rules to read, it does not say that all is refused", all(
        look.get("permissions_missing") == access.get("access_missing") == "rules-not-readable" and "permissions" not in look and "access" not in access
        and access.get("asks") == []
        for look, access in broken.values()), broken)

    ungrant()
    evidence.append("--- the ceiling as it was\n" + str([mounted, put, fg.sh(f"umount {fg.CEIL_SHARE}"), fg.as_user(
        user, f"flatpak uninstall --user -y --noninteractive --delete-data {' '.join(apps.values())}")]))
    s.restart()


def run(user):
    s = Service(user)
    os.makedirs(WORK, exist_ok=True)
    fg.without_the_images_apps()
    with open(f"{WORK}/client.py", "w") as f:
        f.write(CLIENT)
    home = f"/home/{user}"
    found["routes"] = default_routes()[1]

    at_the_seat(user)

    # The service fetches by itself a catalogue that is missing, and these
    # checks are about who asked for what. So the connection is said to cost,
    # which has it fetch nothing unasked, until the jobs, which need the rounds.
    # The network's service would write over the word.
    held = fg.sh("systemctl stop rouge-network.socket rouge-network.service && mkdir -p /run/rouge/network && "
                 "echo '{\"version\":1,\"metered\":true}' > /run/rouge/network/state.json && chmod -R a+rX /run/rouge/network")

    # Its socket is the person's alone, and starts it.
    modes = fg.sh(f"stat -c '%U %a %F' {s.folder} {' '.join(s.sockets)}")
    note("the sockets are the person's alone", modes[1].splitlines() == [f"{user} 700 directory"] + [f"{user} 600 socket"] * 5, modes)
    wants, there = fg.as_user(user, "systemctl --user show -P Wants default.target")[1].split(), s.show("ActiveState")
    note("the service is there in every session", UNIT in wants and there == "active", (there, wants))
    s.restart()
    before = s.show("ActiveState")
    first = s.one("List")
    note("a call starts it when it is not there", before == "inactive" and s.show("ActiveState") == "active" and first[1] is None and os.listdir(MACHINE) == ["overrides"],
         (before, first, os.listdir(MACHINE)))
    sources = {x["name"]: x for x in first[0].get("sources", [])}
    note("List names the image's sources, Flatport before Flathub", list(sources) == ["flatport", "flathub"]
         and all(x.get("state") == "on" and x.get("catalogue_missing") == "never-fetched" and x.get("catalogue_fetch") == "metered" for x in sources.values())
         and held[0] == 0 and first[0].get("shared_disk") == 0, (held, first))

    # What it sees of the person's: Flatpak's folder, which it may write, and
    # the one that names the open apps.
    pid = s.show("MainPID")
    with open(f"/proc/{pid}/status") as f:
        status = dict(line.rstrip("\n").split(":\t", 1) for line in f if ":\t" in line)

    def writable(path):
        """Asked of the path as the service reaches it: its table of mounts also
        names the ones that lie hidden under its empty /home."""
        return not os.statvfs(f"/proc/{pid}/root{path}").f_flag & os.ST_RDONLY
    own = [f"{home}/config/flatpak", f"{home}/config/xdg/state/rouge-apps"]
    # Of Flatpak's folder, not the apps, what the session starts of them, or the
    # person's own rules.
    reads = [f"{own[0]}/{x}" for x in ("app", "exports", "overrides")]
    can = {p: writable(p) for p in (*own, *reads, home, f"/run/user/{s.uid}/.flatpak", f"/run/user/{s.uid}/rouge-apps", "/etc", "/usr")}
    sees = {p: os.listdir(f"/proc/{pid}/root{p}") for p in ("/home", home, f"{home}/config", f"{home}/config/xdg", f"{home}/config/xdg/state", f"/run/user/{s.uid}")}
    note("it runs hardened, and can write in Flatpak's folder and its own only",
         status.get("NoNewPrivs") == "1" and status.get("Seccomp") == "2" and [p for p in can if can[p]] == own,
         (status.get("NoNewPrivs"), status.get("Seccomp"), can))
    with open(f"/proc/{pid}/environ") as f:
        env = dict(x.split("=", 1) for x in f.read().split("\0") if "=" in x)
    note("it has the image's language", env.get("LANG", "").startswith("en_US"), env.get("LANG"))
    note("it sees nothing else of the person's", [sorted(x) for x in sees.values()] == [[user], ["config"], ["flatpak", "xdg"], ["state"], ["rouge-apps"], [".flatpak", "rouge-apps"]], sees)

    # Root's own manager has no person's folder: the socket is left out, and
    # that is no failure.
    fg.sh("systemctl start user@0.service")
    m = "systemctl --user -M root@.host"
    shown = fg.sh(f"{m} show -P ActiveState -P ConditionResult -P Result rouge-apps.socket; {m} show -P Wants default.target | tr ' ' '\\n' | grep -x rouge-apps.socket; "
                  f"ls -d /run/user/0/rouge-apps; {m} --failed --plain --no-legend list-units 'rouge-apps*'")
    note("a manager with no person's folder has no socket, and nothing failed",
         shown[1].splitlines() == ["inactive", "no", "success", "rouge-apps.socket", "ls: cannot access '/run/user/0/rouge-apps': No such file or directory"], shown)

    # A source of the test's: named by the image (in its place), and there in
    # the account with its checks on.
    fg.sh(f"mkdir -p {WORK}/remotes && cp {REMOTES}/*.flatpakrepo {WORK}/remotes/")
    with open(f"{WORK}/remotes/{SOURCE}.flatpakrepo", "w") as f:
        f.write("[Flatpak Repo]\nTitle=The test\n")
    # Flatpak asks every source of the account for what an app needs, and in the
    # test's machine nothing answers for Flathub's name: each install would wait
    # four minutes. Until the checks that are about it, nobody is there at once.
    fg.sh(f"touch /etc/hosts; cp -a /etc/hosts {WORK}/hosts; echo 127.0.0.1 dl.flathub.org dl.flatport.org >> /etc/hosts; sleep 3")
    web = fg.sh(f"systemd-run --unit=as-web python3 -m http.server {PORT} --bind 127.0.0.1 -d {REPO}/repo && mount --bind {WORK}/remotes {REMOTES}")
    s.restart()
    added = fg.as_user(user, f"flatpak remote-add --user --gpg-import={REPO}/key.gpg {SOURCE} http://127.0.0.1:{PORT}/")
    evidence.append(f"--- set up\n{web}\n{added}")
    test = {"source": SOURCE}

    look = s.one("Look", {"id": APP, **test})
    note("Look says what an install would bring", look[1] is None and look[0].get("can") == "yes" and look[0].get("branch") == "stable" and len(look[0].get("commit", "")) == 64
         and look[0].get("download", 0) > 0 and [b["id"] for b in look[0].get("brings", [])] == ["org.rouge.Test.Platform"]
         and "permissions" in look[0] and "version" not in look[0] and look[0].get("version_missing") == "no-catalogue", look)
    note("an unknown app is UnknownApp", s.one("Look", {"id": "org.rouge.Nothing", **test}, keep="look-unknown-app")[1] == "com.rougeos.Apps.UnknownApp", "")
    note("a source the image does not name is UnknownSource", s.one("Look", {"id": APP, "source": "elsewhere"})[1] == "com.rougeos.Apps.UnknownSource", "")

    # Translations: a runtime with its languages apart, as Flathub's are.
    words = fg.sh(["bash", "-euc", WORDS, "words", f"{WORK}/words", REPO, MANY, BIG, FILES_AND_BUS], timeout=120)
    translated = s.one("Look", {"id": "org.rouge.Test.Words", **test})[0]
    brings = {b["id"]: b.get("partial", False) for b in translated.get("brings", [])}
    note("Look says that translations come in part", brings == {"org.rouge.Test.WordsRt": False, "org.rouge.Test.WordsRt.Locale": True}, (words, translated))
    asks = s.one("Look", {"id": FILES_AND_BUS, **test}, keep="look")[0]
    note("Look says what the first start will ask, and what is refused beside it", asks.get("asks") == ["files"]
         and [(r["what"]["name"], r["part"]) for r in asks.get("permissions", {}).get("refused", [])] == [("session-bus", []), ("home", [])], asks)

    r = s.ask("Refresh", test, more=True, keep="refresh")
    steps = [a.get("parameters", {}).get("step") for a in r["answers"]]
    note("Refresh fetches the catalogue, step by step", r["answers"] and r["answers"][-1] == {"parameters": {"step": "done", "changed": True}}
         and all(a.get("continues") for a in r["answers"][:-1]) and set(steps[:-1]) <= {"waiting", "asking", "fetching"}, r)
    path = {x["name"]: x for x in s.one("List")[0].get("sources", [])}.get(SOURCE, {}).get("catalogue", {}).get("path", "")
    note("List says where the catalogue is", path.startswith(f"{home}/config/flatpak/appstream/") and os.path.exists(f"{path}/appstream.xml.gz"), path)

    # The source falls silent in a refresh, and the service is killed in it:
    # nothing of it is left, and the next one finds the catalogue whole.
    def workers():
        return fg.sh(f"pgrep -u {user} -f '^/usr/libexec/rouge-apps/'")[1].split()
    fg.sh("systemctl kill -s STOP as-web")
    fg.as_user(user, f"systemd-run --user --quiet --unit=as-refresh {s.client('Refresh', test)}")
    started = guest_lib.wait_for(workers, lambda pids: len(pids) == 2)
    time.sleep(3)  # for the kill to fall in the fetch; nothing is judged on it
    during, main = workers(), s.show("MainPID")
    fg.sh(f"kill -9 {main}")
    # Short: a worker that outlives the service may end by itself later.
    gone = guest_lib.wait_for(lambda: [p for p in workers() if p in during], lambda left: not left, 15)
    left = gone.state
    fg.sh("systemctl kill -s CONT as-web")
    after = {x["name"]: x for x in s.one("List")[0].get("sources", [])}.get(SOURCE, {}).get("catalogue", {}).get("path", "")
    again = s.one("Refresh", test)
    note("the service killed in a refresh leaves no process and the catalogue whole", main in during and len(during) == 2 and not left
         and after == path and os.path.exists(f"{after}/appstream.xml.gz") and again == ({"step": "done", "changed": False}, None),
         (str(started), during, main, str(gone), after, again))

    # Which source supplied a catalogue (T1765), with a second one beside.
    two = f"{SOURCE}-two"

    def address(url):
        return fg.as_user(user, f"flatpak remote-modify --user --url={url} {SOURCE}")

    def supplied():
        """Of each of the two: whether its catalogue is its own."""
        by = {x["name"]: x for x in s.one("List")[0].get("sources", [])}
        return tuple(by.get(n, {}).get("mark") is not None and by[n].get("catalogue", {}).get("source_mark") == by[n]["mark"] for n in (SOURCE, two))

    fg.sh(f"cp {WORK}/remotes/{SOURCE}.flatpakrepo {WORK}/remotes/{two}.flatpakrepo")
    second = fg.as_user(user, f"flatpak remote-add --user --gpg-import={REPO}/key.gpg {two} http://127.0.0.1:{PORT}/")
    fetched = s.one("Refresh", {"source": two}), supplied()
    store_at(user, "fetch", "[true,true]")
    moved = address(f"http://localhost:{PORT}/"), supplied(), s.one("Look", {"id": APP, **test})[0].get("version_missing")
    store_at(user, "move", "[false,true]")
    note("after another address the catalogue is not the source's, and the other source's stays its own",
         fetched[1] == (True, True) and moved[1] == (False, True) and moved[2] == "no-catalogue", (second, fetched, moved))
    failed = address("http://127.0.0.1:1/"), s.one("Refresh", test), supplied(), address(f"http://localhost:{PORT}/"), supplied()
    store_at(user, "failure", "[false,true]")
    note("a refresh that fails changes nothing of it", failed[1][1] is not None and failed[2] == (False, True) and failed[4] == (False, True), failed)
    fixed = s.one("Refresh", test), supplied()
    store_at(user, "refresh", "[true,true]")
    note("a refresh that works makes it the source's", fixed[0][1] is None and fixed[1] == (True, True), fixed)
    s.restart()
    kept = supplied()
    store_at(user, "restart", "[true,true]")
    note("which source supplied each is known after a restart", kept == (True, True), kept)
    address(f"http://127.0.0.1:{PORT}/")
    s.one("Refresh", test)
    fg.as_user(user, f"flatpak remote-delete --user --force {two}")
    fg.sh(f"rm {WORK}/remotes/{two}.flatpakrepo")

    # A hostile catalogue costs its own app its name, and nobody else a call.
    with open(f"{WORK}/hostile.py", "w") as f:
        f.write(HOSTILE)
    file, main = f"{path}/appstream.xml.gz", s.show("MainPID")
    hostile = fg.as_user(user, f"mv {file} {file}.whole; python3 -I {WORK}/hostile.py {file} app/{APP}/$(flatpak --default-arch)/stable; stat -c %s {file}; t=$(mktemp -d); "
                               f"for i in 1 2 3 4 5 6; do {s.client('Look', {'id': APP, **test})} > $t/$i & done; "
                               f"for i in 1 2 3 4 5 6 7 8; do {s.client('List')}; done; wait; cat $t/*; rm -r $t; mv {file}.whole {file}", timeout=300)
    said_all = [json.loads(line)["answers"] for line in hostile[1].splitlines()[1:]]
    lists, looks = said_all[:8], said_all[8:]
    note("a hostile catalogue costs its app the name, and nobody a call", len(lists) == 8 and all("apps" in (a[0].get("parameters") or {}) for a in lists)
         and len(looks) == 6 and all((a[0].get("parameters") or {}).get("name_missing") == "not-listed" for a in looks)
         and s.show("MainPID") == main and s.show("OOMPolicy") == "continue", (hostile, main, s.show("MainPID"), s.show("Result")))

    fg.sh("rm /run/rouge/network/state.json; systemctl start rouge-network.socket rouge-network.service")
    jobs.changes(s, note, evidence, SOURCE, REPO, WORK, PORT)

    # The steps before removed every app of the account and left folders. With
    # them deleted nothing is kept (T770): one installed app, as the examples of
    # List say.
    fg.as_user(user, f"rm -rf /home/{user}/apps/*")
    installed = fg.as_user(user, f"flatpak install --user -y --noninteractive {SOURCE} {APP}", timeout=900)
    fg.allow(user, APP)
    listed = s.one("List", keep="list")[0]
    app = {a["id"]: a for a in listed.get("apps", [])}.get(APP, {})
    note("List has an app once it is installed", installed[0] == 0 and app.get("source") == SOURCE and app.get("place") == "account"
         and app.get("in_image") is False and app.get("update") is False and app.get("commit") == look[0].get("commit")
         and listed.get("shared_disk", 0) > 0, listed)
    # The runtime has bash and no sleep: it waits for a line that never comes.
    fg.as_user(user, f"systemd-run --user --quiet --unit=as-open sh -c \"sleep 600 | flatpak run --command=bash {APP} -c 'read x'\"")
    for _ in range(20):
        opened = {a["id"]: a.get("running") for a in s.one("List")[0].get("apps", [])}
        if opened.get(APP):
            break
        time.sleep(0.5)
    closed = fg.as_user(user, f"flatpak kill {APP}; systemctl --user stop as-open; sleep 1")
    after = {a["id"]: a.get("running") for a in s.one("List")[0].get("apps", [])}
    note("List says whether an app is open", app.get("running") is False and opened.get(APP) is True and after.get(APP) is False, (opened, closed, after))
    note("Look knows it is installed", s.one("Look", {"id": APP, **test})[0].get("can") == "AlreadyInstalled", "")
    access = s.one("Access", {"id": APP}, keep="access"), s.one("Access", {"id": OTHER})
    note("Access answers for an installed app only", access[0][1] is None and "access" in access[0][0]
         and {k: access[0][0].get(k) for k in ("id", "place", "source", "branch", "commit")}
         == {"id": APP, "place": "account", "source": SOURCE, "branch": "stable", "commit": look[0].get("commit")}
         and access[0][0].get("asks") == ["files"]
         and access[1][1] == "com.rougeos.Apps.UnknownApp", access)
    about = s.one("About", {"id": APP}, keep="about"), s.one("About", {"id": OTHER})
    note("About says who an installed app is from", about == (
        ({"id": APP, "name_missing": "not-given", "source": SOURCE, "title": "The test", "maker": "confirmed", "running": False}, None),
        ({}, "com.rougeos.Apps.UnknownApp")), about)
    places(s, test)
    software.sandboxed(s, note, evidence, grant, SOURCE, REPO, WORK)
    permissions(s, test)

    # An update that the service begins itself holds off the idle sleep
    # (T1722). Its round is held up by the source falling silent.
    def is_held():
        return "rouge-apps" in fg.sh("systemd-inhibit --list --no-legend --mode=block")[1]

    def wait(held, seconds):
        for _ in range(seconds):
            if is_held() == held:
                return True
            time.sleep(1)
        return False

    def round_begins():
        s.restart()
        fg.sh(f"rm -f {home}/config/xdg/state/rouge-apps/round; systemctl kill -s STOP as-web")
        s.one("SetUpdates", {"on": True})
        # Its first look is two minutes after its start.
        return wait(True, 200)

    began = is_held(), round_begins()
    fg.sh("systemctl kill -s CONT as-web")
    ended = wait(False, 200)
    note("sleep waits while an update that the service began runs, and no longer", began == (False, True) and ended, (began, ended))

    # F28 (T2089): the round is made, and no other is due for a day. The person
    # takes another language in Settings, while the session keeps its own.
    with open(f"{WORK}/speak.py", "w") as f:
        f.write(SPEAK)

    def words(app=jobs.SPEAKS):
        return fg.as_user(user, f"flatpak info --user {app}.Locale | sed -n 's/^ *Subdirectories: *//p'")[1].replace(",", ";").split(";")

    def fetched():
        return fg.as_user(user, "flatpak config --user --get extra-languages")[1]

    def rounds():
        return [j.get("step") for j in s.one("Watch")[0].get("jobs", []) if j.get("kind") == "update_all"]
    put = fg.as_user(user, f"flatpak install --user -y --noninteractive {SOURCE} {jobs.SPEAKS}")
    before, begun = (words(), rounds()), time.time()

    def speak(**want):
        return fg.as_user(user, f"python3 -I {WORK}/speak.py '{json.dumps(want)}'")

    def come(*all_of_them):
        """The seconds until the app has these languages, 60 at most."""
        begun = time.time()
        while not set(all_of_them) <= set(words()) and time.time() - begun < 60:
            time.sleep(1)
        return round(time.time() - begun, 1)
    changed = speak(language="de_DE.UTF-8")
    come("/de")
    took, after = round(time.time() - begun, 1), (words(), words("org.rouge.Test.WordsRt"), fetched())
    note(f"{F28}a new language's files come at once", put[0] == 0 and "error" not in changed[1] and before[0] == ["/en"]
         and all({"/de", "/en"} <= set(w) for w in after[:2]) and "de" in after[2], (put, before, changed, took, after, rounds()))
    # T172: another language that they read, and other formats.
    changed = speak(more_languages=["fr_CH.UTF-8"], formats="it_CH.UTF-8")
    took, after = come("/de", "/fr", "/it"), (words(), fetched())
    note(f"{F28}so do those of the others that they read and of their formats", "error" not in changed[1] and {"/de", "/en", "/fr", "/it"} <= set(after[0]), (changed, took, after, rounds()))
    fg.as_user(user, f"flatpak uninstall --user -y --noninteractive {jobs.SPEAKS}")
    look = s.one("Look", {"id": jobs.SPEAKS, "source": SOURCE})[0]
    asked = s.one("Install", {"id": jobs.SPEAKS, "source": SOURCE, "commit": look.get("commit", "")})
    took, after = come("/de", "/fr", "/it"), words()
    note(f"{F28}an app that is installed later has them all", "job" in asked[0] and {"/de", "/en", "/fr", "/it"} <= set(after), (look, asked, took, after))
    before = rounds()
    changed = speak(language="", more_languages=[], formats="")
    for _ in range(20):
        if not {"de", "fr", "it"} & set(fetched().split(";")):
            break
        time.sleep(0.5)
    time.sleep(3)
    left = fetched()
    note(f"{F28}the computer's language again leaves no setting behind, and fetches nothing", "error" not in changed[1] and not {"de", "fr", "it"} & set(left.split(";"))
         and rounds() == before, (changed, left, before, rounds()))
    fg.as_user(user, f"flatpak uninstall --user -y --noninteractive {jobs.SPEAKS}")

    # Flathub: a network with nothing behind it, then none at all.
    # The name service looks at the file every two seconds.
    out = {"id": "org.gnome.Maps", "source": "flathub"}
    fg.sh(f"cat {WORK}/hosts > /etc/hosts; sleep 3")
    r = s.ask("Look", out, keep="look-source-down")
    note("a source that does not answer is SourceDown, in time", [a.get("error") for a in r["answers"]] == ["com.rougeos.Apps.SourceDown"] and r["seconds"] < 31, r, needs_route=True)
    routes = default_routes()
    # The route is what a router announces, and the network service takes it up
    # again when the next announcement comes, also in the middle of the question:
    # its device is disconnected for this one question, not the route deleted.
    devices = sorted(set(re.findall(r" dev (\S+)", routes[1])))
    down = [fg.sh(f"nmcli device disconnect {d}") for d in devices]
    gone = default_routes()
    r = s.ask("Look", out, keep="look-offline")
    after = default_routes()
    note("no network is Offline", routes[1] != "" and gone[1] == "" and after[1] == "" and [a.get("error") for a in r["answers"]] == ["com.rougeos.Apps.Offline"] and r["seconds"] < 31,
         (routes, down, gone, r, "at its end:", after), needs_route=True)

    def kept(text):
        """Routes without the two words that change: the time one has left, and
        the number of its next hop."""
        return {re.sub(r" (expires|nhid) \S+", "", line).strip() for line in text.splitlines()}
    up = [fg.sh(f"nmcli device connect {d}") for d in devices]
    begun, now = time.time(), default_routes()
    while not kept(routes[1]) <= kept(now[1]) and time.time() - begun < 30:
        time.sleep(1)
        now = default_routes()
    note("the network is there again", routes[1] != "" and kept(routes[1]) <= kept(now[1]), (routes, up, now), needs_route=True)

    told = beside("answers.json")
    if not found["routes"]:
        # It was Offline, as said above.
        s.kept["look-source-down"] = told["look-source-down"]
    unlike = {name: (s.kept.get(name), told.get(name)) for name in {*s.kept, *told} if not alike(s.kept.get(name), told.get(name) or [{}])}
    note("its answers have the names and types of the examples", told and not unlike, (unlike, "not alike:", sorted(unlike)))

    # Who may not call. Each on a service just started: the first refusal is
    # logged.
    s.restart()
    r = s.read(fg.sh(s.client("List")))
    # The unit has a user namespace of its own, where every account but its
    # person's is "nobody": root is refused as no account at all.
    log = s.logged("caller refused: the peer has no user ID")
    note("root is refused", refused(r) and log[0], (r, log))
    # The rules' unit and the halves' have no namespace of their own, and know
    # root for what it is.
    seen = [(s.read(fg.sh(s.client("List", socket=x))), s.logged(words, RULES_LOG)) for x, words in zip(s.sockets[1:], (
        "rules: uid 0 (root) refused", "first half: uid 0 (root) refused", "second half: uid 0 (root) refused", "errand: caller refused: the peer has no user ID"))]
    note("the units beside it refuse root", all(refused(r) and log[0] for r, log in seen), seen)

    s.restart()
    r = s.read(fg.as_user(user, f"systemd-run --user --scope --quiet --unit=app-flatpak-org.rouge.Fake-4242.scope {s.client('List')}"))
    log = s.logged("in an app's scope and in no app's sandbox")
    note("an app's scope with no sandbox is refused", refused(r) and log[0], (r, log))

    s.restart()
    box = ("bwrap --tmpfs / --ro-bind /usr /usr --ro-bind /etc /etc --ro-bind /run /run --symlink usr/bin /bin --symlink usr/lib /lib "
           "--symlink usr/lib64 /lib64 --proc /proc --dev /dev --ro-bind-data 9 /.flatpak-info")
    r = s.read(fg.as_user(user, f"echo '[Application]' | {box} {s.client('List')} 9<&0"))
    log = s.logged("in an app's sandbox and in no app's scope")
    note("a sandbox with no scope is refused", refused(r) and log[0], (r, log))

    # A real app sees neither the sockets nor which apps are installed, the
    # account's or the image's (T773); the same look outside a sandbox finds
    # each of them, so no path here is wrong. Given the sockets' folder by
    # root's grant, it is refused as itself.
    entries = f"{home}/config/flatpak/exports/share/applications"
    hidden = [*s.sockets, f"{entries}/{APP}.desktop", entries, f"{home}/config/flatpak/app/{APP}", "/usr/share/applications/rouge-not-opened.desktop"]
    probe = "for p in " + " ".join(hidden) + "; do [ -e $p ] && echo $p; done; echo end"
    outside = fg.as_user(user, f"bash -c '{probe}'")
    within = fg.as_user(user, f"flatpak run --command=bash {APP} -c '{probe}'")
    note("an app sees neither the sockets nor the installed apps", outside[1].splitlines() == [*hidden, "end"] and within[1].splitlines() == ["end"],
         (outside, within))
    inside = "; ".join(f"[ -S {x} ] && echo seen; busctl --address=unix:path={x} status >/dev/null 2>&1; echo rc=$?" for x in s.sockets)
    ungrant = grant(APP, "filesystem xdg-run/rouge-apps")
    s.restart()
    given = fg.as_user(user, f"flatpak run --filesystem=xdg-run/rouge-apps --command=bash {APP} -c '{inside}'")
    log = s.logged(f"uid {s.uid} (sandbox) refused")
    logs = [s.logged(f"{unit}: uid {s.uid} (sandbox) refused", RULES_LOG) for unit in ("rules", "first half", "second half", "errand")]
    ungrant()
    note("an app that was given it is refused", given[1].splitlines() == ["seen", "rc=1"] * 5 and log[0] and all(x[0] for x in logs), (given, log, logs))
    note("the person is still answered", s.one("List")[1] is None, "")

    evidence.append(f"--- what it took (recorded, not judged)\nmemory now {s.show('MemoryCurrent')}, peak {s.show('MemoryPeak')}, tasks {s.show('TasksCurrent')}\n"
                    + fg.sh(f"journalctl -q -o cat _UID={s.uid} _SYSTEMD_USER_UNIT={UNIT} | tail -40")[1])
    with open(f"{WORK}/killed.py", "w") as f:
        f.write(KILLED)
    out = fg.as_user(user, f"python3 -I {WORK}/killed.py {s.socket} {s.rules}", timeout=180)
    killed, sockets = s.read(out), fg.as_user(user, f"systemctl --user show -P ActiveState {UNIT.replace('.service', '.socket')} rouge-apps-rules.socket")[1].split()
    note("killed six times in a row, each is there for the next call", killed.get("apps") == ['{"parameters'] * 6 and killed.get("rules") == ["Ok"] * 6
         and killed.get("after 300") == "Ok" and sockets == ["active"] * 2, (out, sockets))
    pages.run(user, note, s.one, s.restart)
    kinds.run(user, note, s.one, s.restart)
    evidence.append("--- left as it was\n" + str([
        fg.as_user(user, f"flatpak uninstall --user -y --noninteractive --delete-data {APP}; flatpak uninstall --user -y --noninteractive --unused; "
                         f"flatpak remote-delete --user --force {SOURCE}; systemctl --user stop {UNIT}"),
        fg.sh(f"umount {REMOTES}; systemctl stop as-web as-seat; chvt 1; rouge-accounts admin {user} off"), as_started()]))


if __name__ == "__main__":
    try:
        run(sys.argv[1])
    except (Exception, KeyboardInterrupt) as e:  # noqa: BLE001 - a check not reached is a failure, with its reason; the second is accounts.py's, when it takes too long
        at = [f"{f.name}, line {f.lineno}" for f in traceback.extract_tb(e.__traceback__) if f.filename.startswith("/run/ag/")]
        note("the test ran to its end", False, f"{traceback.format_exc()}\nit was at: {at}\nthe last check before that: {times[-1][0]}")
    slow = [f"{b - a:.0f} s: {name}" for (_, a), (name, b) in zip(times, times[1:]) if b - a >= 3]
    evidence.append(f"--- how long it took (recorded, not judged)\n{times[-1][1] - times[0][1]:.0f} s in all; of 3 s or more:\n" + "\n".join(slow))
    # There is room for a part of it: what failed first, then what is only
    # recorded, then the rest.
    evidence.sort(key=lambda e: (": NOT AS IT MUST BE" not in e.split("\n")[0], e.split("\n")[0].endswith(": ok")))
    print(json.dumps({"checks": checks, "evidence": "\n".join(evidence)[:14000]}))
