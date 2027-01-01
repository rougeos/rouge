"""The test account's session: its programs run as it, its compositor, its apps and their trees.
Nothing here reads another account's anything."""
import json
import os
import pwd
import re
import socket
import subprocess
import time
from pathlib import Path

from front import Front, Stop, exchange, run
from report import check, fact, say

ACCOUNT_FILE = "/run/rouge-apps-test-account"
PASSWORD_FILE = "/run/rouge-apps-test-password"
ROOT = Path("/run/rouge-air")
OUT, STATE = ROOT / "out", ROOT / "state"


def require_test_account(name):
    """Refuses unless root's own marker names exactly this account (T3028)."""
    if os.getuid():
        raise Stop("not root")
    try:
        st = os.lstat(ACCOUNT_FILE)
        with open(ACCOUNT_FILE) as f:
            said = f.read()
    except OSError:
        raise Stop(f"{ACCOUNT_FILE} is not there: this account was not made for tests") from None
    if st.st_uid or st.st_mode & 0o022:
        raise Stop(f"{ACCOUNT_FILE} is not root's own file")
    if not re.fullmatch(r"[a-z][a-z0-9-]{0,30}", name) or said != name + "\n":
        raise Stop(f"{ACCOUNT_FILE} names another account than the one given")


def password():
    st = os.lstat(PASSWORD_FILE)
    if st.st_uid or st.st_mode & 0o077:
        raise Stop(f"{PASSWORD_FILE} is not root's alone")
    with open(PASSWORD_FILE) as f:
        return f.read().rstrip("\n")


def until(ask, seconds, every=0.25):
    end = time.monotonic() + seconds
    while True:
        got = ask()
        if got or time.monotonic() >= end:
            return got
        time.sleep(every)


ISOLATES = dict.fromkeys(range(0x2066, 0x206A))


class Person:
    def __init__(self, name):
        me = pwd.getpwnam(name)
        self.name, self.uid, self.gid, self.home = name, me.pw_uid, me.pw_gid, me.pw_dir
        # One Home (D577): the person's files and the Trash, side by side.
        self.user, self.trash = Path(self.home, "files"), f"{self.home}/trash"
        self.runtime = f"/run/user/{self.uid}"
        self.env = {"PATH": "/usr/bin:/bin", "HOME": self.home, "USER": name, "LANG": "en_US.UTF-8",
                    "XDG_RUNTIME_DIR": self.runtime, "DBUS_SESSION_BUS_ADDRESS": f"unix:path={self.runtime}/bus"}

    def run(self, *cmd, input=None, timeout=60):
        p = subprocess.run(cmd, capture_output=True, text=True, timeout=timeout, input=input, cwd="/", env=self.env,
                           user=self.uid, group=self.gid, extra_groups=os.getgrouplist(self.name, self.gid))
        return p.returncode, (p.stdout + p.stderr).strip()

    def in_manager(self, *cmd, input=None, timeout=60):
        """As a program of the person's own service manager, with what their session gave it."""
        return self.run("systemd-run", "--user", "--wait", "--pipe", "--quiet", "--collect", "--expand-environment=no",
                        "--", *cmd, input=input, timeout=timeout)

    def sh(self, code, timeout=60):
        return self.in_manager("sh", "-c", code, timeout=timeout)

    def read(self, rel):
        """A file below ~/files, read as the person; None where it is not."""
        rc, out = self.run("cat", "--", str(self.user / rel))
        return out if rc == 0 else None

    def systemctl(self, *words):
        return self.run("systemctl", "--user", *words)


def control_socket(person):
    names = sorted(n for n in os.listdir(person.runtime) if n.endswith(".control"))
    for n in names:
        path = f"{person.runtime}/{n}"
        try:
            exchange(path, {"cmd": "info"})
            return path
        except Exception:  # noqa: BLE001 - a socket left behind
            continue
    raise Stop("the test session's compositor has no control socket: this image starts it without --control")


class Desk:
    """What the test session's compositor says, and the input, which asks first."""

    def __init__(self, person, devices_of):
        self.person = person
        self.path = control_socket(person)
        self.front = Front(person.name, self.path)
        self.front.check()
        outputs = self.ask("scale")["outputs"]
        if len(outputs) != 1:
            raise Stop(f"{len(outputs)} screens: the pointer's places are reckoned for one")
        out = outputs[0]
        self.width, self.height = out["logical"]
        self.usable = out["usable"]
        self.scale = out.get("scale")
        info = self.ask("info")
        self.info = info
        self.shortcut = "ctrl" if info.get("shortcut_key") in (None, "control", "ctrl") else "meta"
        self.layout = self.ask("lock_state").get("layout")
        if self.layout and not str(self.layout).lower().startswith(("us", "english (us")):
            raise Stop(f"the keyboard layout is {self.layout!r}: this batch types as on a US one")
        self.input = devices_of(self.front.check)
        self.pictures = 0

    def ask(self, cmd, **more):
        return exchange(self.path, {"cmd": cmd, **more}, timeout=5)

    def windows(self, app=None):
        out = [w for w in self.ask("windows")["windows"] if w.get("mapped")]
        return [w for w in out if app_of(w) == app] if app else out

    def window(self, app):
        """The focused window of APP, else its newest."""
        ws = sorted(self.windows(app), key=lambda w: (bool(w.get("focused")), w["id"]))
        return ws[-1] if ws else None

    def shot(self, name):
        """A picture of the test session, never of another or of a lock screen."""
        self.front.check()
        try:
            with socket.socket(socket.AF_UNIX) as s:
                s.settimeout(20)
                s.connect(self.path)
                s.sendall(b'{"cmd":"picture"}\n')
                f = s.makefile("rb")
                head = json.loads(f.readline())
                data = f.read(head["bytes"])
            self.front.check()  # it may have gone to the back while the picture was made
            self.pictures += 1
            path = OUT / f"{self.pictures:02d}-{re.sub(r'[^A-Za-z0-9.-]+', '-', name)[:60]}.png"
            part = path.with_suffix(".part")
            part.write_bytes(data)
            part.chmod(0o600)
            part.rename(path)
            return path
        except Stop:
            raise
        except Exception as e:  # noqa: BLE001
            say("no picture", name, type(e).__name__)
            return None

    # -- input, in the screen's points
    def move(self, x, y):
        self.input.move(x / self.width, y / self.height)

    def click(self, x, y, right=False, count=1):
        self.move(x, y)
        time.sleep(0.12)
        for _ in range(count):
            self.input.button(True, right)
            time.sleep(0.03)
            self.input.button(False, right)
            time.sleep(0.05)
        time.sleep(0.25)

    def drag(self, start, end, steps=8):
        self.move(*start)
        time.sleep(0.3)
        try:
            self.input.button(True)
            time.sleep(0.2)
            for i in range(1, steps + 1):
                self.move(*(a + (b - a) * i / steps for a, b in zip(start, end)))
                time.sleep(0.05)
        finally:
            self.input.button(False)
        time.sleep(0.8)

    def key(self, chord, gap=0.1):
        self.input.chord(chord.replace("mod", self.shortcut), gap)

    def type(self, text, enter=False):
        self.input.type(text + ("\n" if enter else ""))


def app_of(window):
    return (window.get("sandbox") or {}).get("app") or window.get("app_id")


def flat(node, out):
    if isinstance(node, list):
        for c in node:
            flat(c, out)
    elif isinstance(node, dict):
        if node.get("id") or node.get("role"):
            out.append(node)
        for k in ("children", "tree", "accessibility"):
            flat(node.get(k) or [], out)
    return out


class App:
    """An installed app of ours, driven as the person drives it and read through its own inspect socket."""

    def __init__(self, desk, ident, word):
        self.desk, self.id, self.word = desk, ident, word
        self.person = desk.person
        self.folder = f"{self.person.runtime}/app/{ident}"
        self.socket = f"{self.folder}/inspect.sock"

    def nodes(self):
        try:
            reply = exchange_tree(self.socket)
        except Exception:  # noqa: BLE001 - not there yet, or gone
            return []
        got = flat(reply, [])
        # The marks that isolate a name's direction of writing are not part of its words.
        for n in got:
            for k in ("label", "value"):
                if isinstance(n.get(k), str):
                    n[k] = n[k].translate(ISOLATES)
        return got

    def ids(self):
        return {str(n["id"]): n for n in self.nodes() if n.get("id")}

    def units(self):
        rc, out = self.person.systemctl("list-units", "--all", "--no-legend", "--plain", "app-*")
        return [line.split()[0] for line in out.split("\n") if line.split() and self.id in line.split()[0]]

    def quit_hard(self):
        """Ends the app with no input: for the start of a check and the clean-up."""
        self.person.run("flatpak", "kill", self.id)
        for unit in self.units():
            self.person.systemctl("stop", unit)
            self.person.systemctl("reset-failed", unit)
        until(lambda: not self.desk.windows(self.id), 10)

    def start(self):
        """From nothing, as a person starts it: Command-Space, its name, Return. Gives the seconds to
        its window, or None."""
        self.quit_hard()
        self.person.run("mkdir", "-p", "-m", "700", self.folder)
        self.person.systemctl("set-environment", f"KIT_INSPECT={self.socket}")
        try:
            self.desk.key("meta+spc")
            if not until(lambda: self.desk.ask("launcher")["launcher"].get("open"), 10):
                return None
            time.sleep(0.4)
            self.desk.type(self.word)
            time.sleep(1.2)
            began = time.monotonic()
            self.desk.key("ret", gap=0)
            came = until(lambda: self.desk.windows(self.id), 60, 0.1)
            took = round(time.monotonic() - began, 2)
            if not came:
                if self.desk.ask("launcher")["launcher"].get("open"):
                    self.desk.key("esc")
                return None
            until(lambda: self.ids(), 20)
            return took
        finally:
            self.person.systemctl("unset-environment", "KIT_INSPECT")

    def place(self, ident):
        """The middle of a node of its focused window, in the screen's points."""
        w, n = self.desk.window(self.id), self.ids().get(ident)
        if not w or not n or not n.get("bounds"):
            return None
        x, y, wide, high = n["bounds"]
        return w["x"] + x + wide / 2, w["y"] + y + high / 2

    def press(self, ident, seconds=20, count=1, right=False):
        at = until(lambda: self.place(ident), seconds)
        if not at:
            # The picture while the window is still there: a part closes its apps on the way out.
            self.desk.shot(f"missing-{ident}")
            raise LookupError(f"{ident} is not in {self.word}'s window")
        time.sleep(0.3)
        self.desk.click(*(self.place(ident) or at), count=count, right=right)
        time.sleep(0.5)

    def wait(self, ident, seconds=20):
        return until(lambda: ident in self.ids(), seconds)

    def texts(self):
        out = []
        for n in self.nodes():
            for k in ("label", "value"):
                if isinstance(n.get(k), str) and n[k] and n[k] not in out:
                    out.append(n[k])
        return out

    def focused(self):
        return [str(n.get("id")) for n in self.nodes() if "focused" in (n.get("states") or [])]


def exchange_tree(path):
    with socket.socket(socket.AF_UNIX) as s:
        s.settimeout(10)
        s.connect(path)
        s.sendall(b'{"op":"tree"}\n')
        data = b""
        while not data.endswith(b"\n"):
            got = s.recv(65536)
            if not got:
                break
            data += got
    return json.loads(data).get("ok") or []
