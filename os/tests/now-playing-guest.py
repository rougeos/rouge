#!/usr/bin/env python3
"""Guest side of G14, the picture of what is playing (os/services/now-playing, T882). Runs as root
inside the booted TEST image, standard library only, with a user signed in and a Flatpak app
installed for them (its runtime holds bash).

    now-playing-guest.py USER APP

What it does: made-up players on the user's session bus, one that is an app of the image and one
inside APP's sandbox, and a request for the picture of each through the socket the image ships, as
the user. For a picture at a web address the test makes the other side itself, since the test machine
has no internet: a server and a name server in a network namespace of their own, on an address that
reads as public, which the machine's default route leads to for the test's time, with an authority of
the test's added to the machine's trust. The installed program is not changed. Kit's own checks of the program are in desktop/system/tests/artwork.py, over a stand-in
decoder and control groups written by hand; this holds what needs the image: a real sandbox, the
real decoder, and the unit's limits.

For the time of those rows the test adds a veth pair, a default route before the machine's own, two
addresses, a name server for one name's zone, a certificate authority and a line of /etc/hosts, and
takes each away again.

For the time of the test APP has a grant for one folder of the test's, read-only: this machine's
Python, since the runtime has none. It gives APP nothing of the user's. A grant file that was there
is put back as it was.

Prints one JSON object on its last line: {"checks": {name: true or false}, "seen": {...}}.
"""
import base64
import contextlib
import glob
import json
import os
import pwd
import re
import resource
import shutil
import signal
import socket
import stat
import struct
import subprocess
import sys
import threading
import time
import traceback
import zlib

USER, APP = pwd.getpwnam(sys.argv[1]), sys.argv[2]
UID, HOME, RUNTIME = USER.pw_uid, USER.pw_dir, f"/run/user/{USER.pw_uid}"
PROGRAM = "/usr/lib/rouge/kit/kit-artwork"
HELPER = "/usr/lib/rouge/kit/kit-system"
UNITS = "/usr/lib/systemd/user"
NAME = "rouge-now-playing-artwork"
SOCKET = f"{RUNTIME}/rouge-now-playing/artwork"
GROUPS = f"/sys/fs/cgroup/user.slice/user-{UID}.slice/user@{UID}.service/session.slice"
LOADER = "/usr/libexec/glycin-loaders/2+/glycin-image-rs"
JPEG = "/usr/libexec/rouge/picture-decoders/jpeg"
WORK = "/run/now-playing-test"
GRANT = f"/var/lib/rouge/flatpak/grants/{APP}"
SIDE = 128
CHECKS, SEEN = {}, {}
AS_USER = ["setpriv", f"--reuid={UID}", f"--regid={USER.pw_gid}", "--init-groups", "--", "env", "-i", "PATH=/usr/bin:/bin",
           f"HOME={HOME}", f"XDG_RUNTIME_DIR={RUNTIME}", f"DBUS_SESSION_BUS_ADDRESS=unix:path={RUNTIME}/bus"]
IN_MANAGER = [*AS_USER, "systemd-run", "--user", "--quiet", "--wait", "--pipe", "--collect"]

# The four quarters of every picture here, and a second set for a picture that must not be shown.
QUARTERS = [(200, 60, 40), (40, 160, 60), (40, 60, 200), (128, 128, 128)]
OTHERS = [(0, 0, 0), (250, 250, 0), (0, 250, 250), (250, 0, 250)]

# A media player as the public interface has it, on the bus in DBUS_SESSION_BUS_ADDRESS. The machine
# has no D-Bus library for Python, so it speaks the bus's own form. A line of JSON on its input,
# {"title", "art", "artists", "album", "url", "keep", "more"}, is a new song; `keep` ({path: base64}) are files it
# writes first, as a player writes a cover, and `more` makes its answer larger. It says its unique name, then "set" for each.
PLAYER = r'''
import base64, json, os, socket, struct, sys, threading
name = sys.argv[1]
song = {"track": 0}

class Out(bytearray):
    def to(self, n): self.extend(bytes(-len(self) % n)); return self
    def u(self, v): self.to(4).extend(struct.pack("<I", v))
    def s(self, v): v = v.encode(); self.u(len(v)); self.extend(v + b"\0")
    def g(self, v): self.extend(bytes([len(v)]) + v.encode() + b"\0")
    def v(self, sig, v): self.g(sig); self.put(sig, v)
    def put(self, sig, v):
        if sig in "so": self.s(v)
        elif sig == "b": self.u(int(v))
        elif sig == "x": self.to(8).extend(struct.pack("<q", v))
        elif sig == "d": self.to(8).extend(struct.pack("<d", v))
        elif sig == "as" and isinstance(v, int): self.u(8 * v - 3); self.extend(bytes(8 * v - 3))
        elif sig == "as": self.array(4, v, self.s)
        elif sig == "a{sv}": self.array(8, v.items(), lambda kv: (self.to(8), self.s(kv[0]), self.v(*kv[1])))
    def array(self, align, items, put):
        self.u(0); at = len(self); self.to(align); start = len(self)
        for i in items: put(i)
        self[at - 4:at] = struct.pack("<I", len(self) - start)

serial = 0
def message(kind, fields, body=b""):
    global serial
    serial += 1
    m = Out(struct.pack("<cBBBII", b"l", kind, 0, 1, len(body), serial))
    def field(f): m.to(8).append(f[0]); m.g(f[1]); m.u(f[2]) if f[1] == "u" else m.g(f[2]) if f[1] == "g" else m.s(f[2])
    m.array(8, fields, field)
    bus.sendall(m.to(8) + body)

def call(member, sig="", *args):
    body = Out()
    for a in args: body.u(a) if isinstance(a, int) else body.s(a)
    message(1, [(1, "o", "/org/freedesktop/DBus"), (2, "s", "org.freedesktop.DBus"), (3, "s", member), (6, "s", "org.freedesktop.DBus")]
            + ([(8, "g", sig)] if sig else []), bytes(body))

def read():
    def whole(n):
        b = b""
        while len(b) < n:
            c = bus.recv(n - len(b))
            if not c: os._exit(0)
            b += c
        return b
    head = whole(16)
    kind, (size, _, fields) = head[1], struct.unpack("<III", head[4:])
    raw, at, f = head + whole((fields + 7) // 8 * 8), 16, {}
    while at < 16 + fields:
        at = (at + 7) // 8 * 8
        code, n = raw[at], raw[at + 1]
        sig = raw[at + 2:at + 2 + n].decode(); at += n + 3
        if sig == "g":
            f[code] = raw[at + 1:at + 1 + raw[at]].decode(); at += raw[at] + 2; continue
        at = (at + 3) // 4 * 4
        v, = struct.unpack_from("<I", raw, at); at += 4
        if sig != "u":
            v, at = raw[at:at + v].decode(), at + v + 1
        f[code] = v
    f["serial"], = struct.unpack("<I", head[8:12])
    return kind, f, whole(size)

def text(body, at=0):
    n, = struct.unpack_from("<I", body, at)
    return body[at + 4:at + 4 + n].decode(), (at + 4 + n + 1 + 3) // 4 * 4

def player():
    data = {"mpris:trackid": ("o", "/song/%d" % song["track"])}
    if "title" in song: data["xesam:title"] = ("s", song["title"])
    if song.get("art"): data["mpris:artUrl"] = ("s", song["art"])
    if song.get("artists"): data["xesam:artist"] = ("as", song["artists"])
    if song.get("album"): data["xesam:album"] = ("s", song["album"])
    if song.get("url"): data["xesam:url"] = ("s", song["url"])
    return {"PlaybackStatus": ("s", "Playing"), "Metadata": ("a{sv}", data), "Rate": ("d", 1.0), "Position": ("x", 0),
            "CanPlay": ("b", True), "CanPause": ("b", True), "CanGoNext": ("b", True), "CanGoPrevious": ("b", True), "CanControl": ("b", True)}

def serve():
    while True:
        kind, f, body = read()
        if kind == 2 and "unique" not in song:  # the bus's answer to Hello, the first of all
            song["unique"] = text(body)[0]
            print(song["unique"], os.getpid(), flush=True)
        if kind != 1: continue
        to = [(5, "u", f["serial"]), (6, "s", f[7])]
        out = Out()
        interface, at = text(body) if f.get(3) in ("Get", "GetAll") else ("", 0)
        has = {"org.mpris.MediaPlayer2": {"Identity": ("s", "A made-up player")}, "org.mpris.MediaPlayer2.Player": player()}.get(interface, {})
        if f.get(3) == "GetAll":
            out.put("a{sv}", has); message(2, to + [(8, "g", "a{sv}")], bytes(out))
        elif f.get(3) == "Get" and text(body, at)[0] in has:
            # Only the picture's program asks for the song alone, so what is large is for it alone.
            if text(body, at)[0] == "Metadata" and song.get("more"): has["Metadata"][1]["x:more"] = ("as", song["more"])
            out.v(*has[text(body, at)[0]]); message(2, to + [(8, "g", "v")], bytes(out))
        else:
            message(3, to + [(4, "s", "org.freedesktop.DBus.Error.UnknownMethod")])

bus = socket.socket(socket.AF_UNIX)
bus.connect(os.environ["DBUS_SESSION_BUS_ADDRESS"].split("path=", 1)[1].split(",")[0])
bus.sendall(b"\0AUTH EXTERNAL " + str(os.getuid()).encode().hex().encode() + b"\r\n")
assert bus.recv(4096).startswith(b"OK")
bus.sendall(b"BEGIN\r\n")
call("Hello")
call("RequestName", "su", "org.mpris.MediaPlayer2." + name, 4)
threading.Thread(target=serve, daemon=True).start()
for line in sys.stdin:
    new = json.loads(line)
    for path, data in new.pop("keep", {}).items():
        path = os.path.expandvars(path)
        with open(path, "wb") as f: f.write(base64.b64decode(data))
    if "link" in new: os.symlink(*map(os.path.expandvars, new.pop("link")))
    new["art"] = os.path.expandvars(new.get("art", ""))
    song = {**new, "track": song["track"] + 1, "unique": song["unique"]}
    print("set", song["track"], new["art"][:200], flush=True)
'''

# What a program finds of the socket: each path it could be at, tried by connecting to it. The bus
# is tried in the same way, so that a "no" is a reading.
FINDS = r'''
import json, os, socket, sys
run = os.environ["XDG_RUNTIME_DIR"]
def can(path):
    s = socket.socket(socket.AF_UNIX); s.settimeout(5)
    try: s.connect(path); return "connected"
    except OSError as e: return type(e).__name__
names = [run + "/rouge-now-playing/artwork"]
names += ["/run/host" + n for n in names] + ["/run/host/root" + n for n in names]
if os.path.exists("/.flatpak-info"):
    names += ["/proc/%s/root%s" % (p, n) for p in filter(str.isdigit, os.listdir("/proc")) for n in names[:1]]
got = {n: can(n) for n in names}
print(json.dumps({"bus": can(os.environ["DBUS_SESSION_BUS_ADDRESS"].split("path=", 1)[1].split(",")[0]), "reached": sorted(n for n in got if got[n] == "connected"),
                  "tried": len(got), "folder": sorted(os.listdir(run))}))
'''


# The web's side, for a picture at a web address. The addresses are the test's own: none of them leaves
# the machine. PUBLIC and OWN, and the two ON_LINK, read as the public internet's.
NET, VETH = "g14web", ("g14a", "g14b")
NEAR, FAR = "10.214.0.1", "10.214.0.2"
PUBLIC, OWN, ON_LINK = "93.184.216.34", "93.184.216.50", ("93.184.217.1", "93.184.217.2")
ZONE = "g14.example.com"
WEB = "/run/now-playing-web"    # the test's keys and what its servers were asked, root's alone
ANCHOR = "/etc/pki/ca-trust/source/anchors/g14-test.pem"

# Run inside the far namespace: a name server on FAR (the names are in WEB/dns.json; A only) and a TLS
# server on every address, which answers any path ending .png with WEB/cover.png, after two seconds
# for a path under /slow/. Each name asked and each connection is a line in WEB/asked.
SERVER = r'''
import json, socket, ssl, struct, sys, threading, time
folder, far = sys.argv[1], sys.argv[2]
names = json.load(open(folder + "/dns.json"))
lock = threading.Lock()

def note(**said):
    with lock, open(folder + "/asked", "a") as f:
        f.write(json.dumps(said) + "\n")

def dns():
    s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    s.bind((far, 53))
    print("dns", flush=True)
    while True:
        asked, who = s.recvfrom(4096)
        at, labels = 12, []
        while asked[at]:
            labels.append(asked[at + 1:at + 1 + asked[at]].decode("latin-1"))
            at += 1 + asked[at]
        name, kind = ".".join(labels).lower(), struct.unpack_from(">H", asked, at + 1)[0]
        address = names.get(name)
        answer = b""
        if address and kind == 1:
            answer = b"\xc0\x0c" + struct.pack(">HHIH", 1, 1, 30, 4) + socket.inet_aton(address)
        note(dns=name, kind=kind)
        head = asked[:2] + struct.pack(">HHHHH", 0x8580 if address else 0x8583, 1, 1 if answer else 0, 0, 0)
        s.sendto(head + asked[12:at + 5] + answer, who)

def one(raw):
    to, sni, request = raw.getsockname()[0], [None], None
    try:
        context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
        context.load_cert_chain(folder + "/server.pem", folder + "/server.key")
        context.sni_callback = lambda c, name, _: sni.__setitem__(0, name)
        raw.settimeout(10)
        with context.wrap_socket(raw, server_side=True) as c:
            head = b""
            while b"\r\n\r\n" not in head:
                more = c.recv(4096)
                if not more:
                    break
                head += more
            if head:
                request = head.decode("latin-1").split("\r\n")
                path = request[0].split(" ")[1]
                note(to=to, sni=sni[0], request=[l for l in request if l])
                if path.startswith("/slow/"):
                    time.sleep(2)
                body = open(folder + "/cover.png", "rb").read()
                c.sendall(("HTTP/1.1 200 OK\r\nContent-Length: %d\r\nConnection: close\r\n\r\n" % len(body)).encode() + body)
                return
    except (OSError, ssl.SSLError, ValueError, IndexError):
        pass
    if request is None:
        note(to=to, sni=sni[0], request=None)

threading.Thread(target=dns, daemon=True).start()
listening = socket.create_server(("0.0.0.0", 443), backlog=32)
print("tls", flush=True)
while True:
    raw, _ = listening.accept()
    threading.Thread(target=one, args=(raw,), daemon=True).start()
'''


def png(colors, side=SIDE):
    """A picture with a color in each quarter."""
    half = side // 2
    rows = [b"\0" + bytes(colors[i]) * half + bytes(colors[i + 1]) * half for i in (0, 2)]
    chunk = lambda t, d: struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d))
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", side, side, 8, 2, 0, 0, 0))
            + chunk(b"IDAT", zlib.compress(rows[0] * half + rows[1] * half)) + chunk(b"IEND", b""))


def text64(data):
    return base64.b64encode(data).decode()


COVER, SECRET = png(QUARTERS), png(OTHERS)
INSIDE = "data:image/png;base64," + text64(COVER)


def shown(answer, colors=QUARTERS, by=8):
    """Whether an answer is a whole picture with these colors in its quarters."""
    head, pixels = answer[:8], answer[8:]
    if head != b"picture\n" or len(pixels) != SIDE * SIDE * 4:
        return False
    for i, c in enumerate(colors):
        at = ((SIDE * (1 + 2 * (i // 2)) // 4) * SIDE + SIDE * (1 + 2 * (i % 2)) // 4) * 4
        if any(abs(a - b) > by for a, b in zip(pixels[at:at + 4], (*c, 255))):
            return False
    return True


def fnv(data, d=0x6c62272e07bb014262b821756295c58d):
    """The published 128-bit FNV-1a, going on from `d`."""
    for byte in data:
        d = (d ^ byte) * 0x0000000001000000000000000000013b & ((1 << 128) - 1)
    return d


def told(value, d):
    """What the program counts of a value of the song (desktop/system/artwork/src/song.rs): its kind and
    its length, then the first 4096 bytes of a text, or the first 64 of a list; None is not there."""
    size = lambda n: n.to_bytes(8, "little")
    if value is None:
        return fnv(b"-" + size(0), d)
    if isinstance(value, str):
        return fnv(b"s" + size(len(value.encode())) + value.encode()[:4096], d)
    d = fnv(b"a" + size(8) + size(len(value)), d)
    for one in value[:64]:
        d = told(one, d)
    return d


def digest(*song):
    """A song's number, of its id, title, artists, album and address."""
    d = fnv(b"")
    for value in song:
        d = told(value, d)
    return f"{d:032x}"


def wanted(song, art):
    """What a request says it is for: the song, and its picture's address, the whole of it."""
    return digest(*song) + f"{fnv(b's' + len(art.encode()).to_bytes(8, 'little') + art.encode()):032x}"


class Player:
    """A made-up player, a process of its own. `before` is the command it is started by."""

    def __init__(self, name, before, python, script):
        self.proc = subprocess.Popen([*before, *python, script, name], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
        self.unique, self.pid = self.proc.stdout.readline().split()

    def says(self, title, art, artists=None, album=None, url=None, **more):
        self.proc.stdin.write(json.dumps({"title": title, "art": art, "artists": artists, "album": album, "url": url, **more}) + "\n")
        self.proc.stdin.flush()
        said = self.proc.stdout.readline().split(" ", 2)
        self.song = (f"/song/{said[1]}", title, artists, album, url)
        self.art = art if art.startswith("data:") else said[2].strip()
        return self

    def request(self):
        return f"{self.unique} {wanted(self.song, self.art)}\n".encode()

    def ends(self):
        self.proc.stdin.close()
        self.proc.wait(20)


@contextlib.contextmanager
def as_the_user():
    os.setegid(USER.pw_gid)
    os.seteuid(UID)
    try:
        yield
    finally:
        os.seteuid(0)
        os.setegid(0)


def connect():
    s = socket.socket(socket.AF_UNIX)
    s.settimeout(20)
    with as_the_user():
        s.connect(SOCKET)
    return s


def ask(player):
    """All that is answered for the player's song, as the user; and the seconds."""
    start = time.monotonic()
    got = b""
    with connect() as s:
        try:
            s.sendall(player.request())
            while chunk := s.recv(65536):
                got += chunk
        except OSError as e:
            got += f"<{type(e).__name__}>".encode()
    return got, round(time.monotonic() - start, 3)


def one(name, player, want, colors=QUARTERS):
    """One check: a picture of these colors, or this answer and no other."""
    got, s = ask(player)
    CHECKS[name] = shown(got, colors) if want == "picture" else got == want
    SEEN[name] = [got[:60].decode("latin-1"), len(got), s]
    return got


def runs():
    """The control groups of the runs there are."""
    return glob.glob(f"{GROUPS}/**/{NAME}@*.service", recursive=True)


def user(*command, **more):
    return subprocess.run([*AS_USER, *command], capture_output=True, text=True, timeout=60, **more)


def quiet(within=8.0):
    """The seconds until no run is left, in the control groups and in the manager; or None. The menu
    bar of a session asks too, for the same songs, so one of its runs may be the last."""
    start = time.monotonic()
    while time.monotonic() - start < within:
        if not runs() and not user("systemctl", "--user", "list-units", "--all", "--plain", "--no-legend", f"{NAME}@*").stdout.strip():
            return round(time.monotonic() - start, 2)
        time.sleep(0.05)
    SEEN.setdefault("left behind", []).append(runs())
    return None


class Watch(threading.Thread):
    """What a run takes, read from its control group as it goes: the most of its memory, by kind, and
    the most tasks. The group is gone with the run, so the last reading is what there is. What the
    kernel ended for memory is counted in the slice above, which stays: a run can be gone before
    its own count is read (seen once in 220)."""

    def __init__(self):
        super().__init__(daemon=True)
        self.most, self.ended, self.before = {}, threading.Event(), self.killed()
        self.start()

    @staticmethod
    def killed():
        with open(f"{GROUPS}/memory.events") as f:
            return int(re.search(r"^oom_kill (\d+)", f.read(), re.M)[1])

    def run(self):
        while not self.ended.is_set():
            for g in runs():
                with contextlib.suppress(OSError, ValueError):
                    for name in ("memory.peak", "pids.peak"):
                        with open(f"{g}/{name}") as f:
                            self.keep(name, int(f.read()))
                    with open(f"{g}/memory.stat") as f:
                        said = dict(l.split() for l in f)
                    self.keep("not files", int(said["anon"]) + int(said["shmem"]) + int(said["kernel"]))
            time.sleep(0.001)

    def keep(self, name, value):
        self.most[name] = max(value, self.most.get(name, 0))

    def end(self):
        self.ended.set()
        self.join()
        return {**self.most, "ended for memory": self.killed() - self.before}


class Instead:
    """`text` in the place of a program of the image, by a mount over it."""

    def __init__(self, program, text):
        self.program, self.stand_in = program, f"{WORK}/stand-in"
        with open(self.stand_in, "w") as f:
            f.write(text)
        os.chmod(self.stand_in, 0o755)

    def __enter__(self):
        subprocess.run(["mount", "--bind", self.stand_in, self.program], check=True)

    def __exit__(self, *_):
        subprocess.run(["umount", self.program], check=True)


def make_python():
    """This machine's Python with the few modules the scripts import, for the sandbox."""
    shutil.rmtree(WORK, ignore_errors=True)
    os.makedirs(f"{WORK}/bin", mode=0o755)
    os.chmod(WORK, 0o755)
    for name, text in (("player.py", PLAYER), ("finds.py", FINDS)):
        with open(f"{WORK}/{name}", "w") as f:
            f.write(text)
    used = subprocess.run(["python3", "-I", "-S", "-c", """if True:
        import base64, json, os, socket, struct, sys, threading
        import encodings.idna, encodings.latin_1, encodings.ascii
        "a".encode("idna")
        print(json.dumps([sorted({m.__file__ for m in sys.modules.values() if getattr(m, "__file__", None)}),
                          sorted({l.split()[-1] for l in open("/proc/self/maps") if ".so" in l}), os.__file__]))"""],
                          capture_output=True, text=True, check=True, timeout=60).stdout
    modules, libraries, landmark = json.loads(used)
    stdlib = os.path.dirname(landmark)
    for m in modules:
        to = f"{WORK}/lib/{os.path.basename(stdlib)}/{os.path.relpath(m, stdlib)}"
        os.makedirs(os.path.dirname(to), exist_ok=True)
        shutil.copyfile(m, to)
    for l in libraries:
        if not l.startswith(stdlib):
            os.makedirs(f"{WORK}/so", exist_ok=True)
            shutil.copyfile(l, f"{WORK}/so/{os.path.basename(l)}")
    shutil.copyfile(os.path.realpath("/usr/bin/python3"), f"{WORK}/bin/python3")
    subprocess.run(["chmod", "-R", "a+rX", WORK], check=True)
    os.chmod(f"{WORK}/bin/python3", 0o755)
    with open(GRANT, "w") as f:
        f.write(f"rouge-flatpak-grant 1\n# G14: this run only\nfilesystem {WORK}:ro\n")
    os.chmod(GRANT, 0o644)


HERE = ["/usr/bin/python3", "-I"]
THERE = ["-c", f'export LD_LIBRARY_PATH={WORK}/so PYTHONHOME={WORK}; exec {WORK}/bin/python3 -S -B "$@"', "-"]


def in_app(*asks):
    return [*IN_MANAGER, "--", "flatpak", "run", f"--filesystem={WORK}:ro", *asks, "--command=bash", APP]


def an_app(name):
    """As an app of the image runs: a unit with an app's name."""
    return [*IN_MANAGER, "--slice=app.slice", f"--unit=app-org.example.{name}@1.service", "--"]


def installed():
    files = [PROGRAM, f"{UNITS}/{NAME}.socket", f"{UNITS}/{NAME}@.service"]
    modes = {p: [os.lstat(p).st_uid, oct(os.lstat(p).st_mode)] for p in files if os.path.lexists(p)}
    CHECKS["the program and its units are root's, 0755 and 0644"] = modes == {
        p: [0, "0o100755" if p == PROGRAM else "0o100644"] for p in files}
    try:
        caps = os.getxattr(PROGRAM, "security.capability").hex()
    except OSError as e:
        caps = e.strerror
    links = subprocess.run(["ldd", PROGRAM], capture_output=True, text=True).stdout
    names = {os.path.basename(line.split()[0]) for line in links.splitlines() if line.strip()}
    CHECKS["the program holds no capability"] = caps == os.strerror(61)
    CHECKS["the program links the C library alone, and nothing that reads a picture"] = "libc.so.6" in names and names <= {
        "linux-vdso.so.1", "libc.so.6", "libm.so.6", "libgcc_s.so.1", "ld-linux-x86-64.so.2", "ld-linux-aarch64.so.1"}
    said = user("systemctl", "--user", "show", "-p", "ActiveState,SubState,Result,FragmentPath,DropInPaths,NAccepted", f"{NAME}.socket").stdout
    CHECKS["the socket listens since the person's service manager started"] = all(
        w in said.splitlines() for w in ("ActiveState=active", "SubState=listening", "Result=success", f"FragmentPath={UNITS}/{NAME}.socket", "DropInPaths="))
    of = {p: [os.lstat(p).st_uid, stat.filemode(os.lstat(p).st_mode)] for p in (os.path.dirname(SOCKET), SOCKET) if os.path.lexists(p)}
    CHECKS["its folder is the person's, 0700, and it 0600"] = of == {os.path.dirname(SOCKET): [UID, "drwx------"], SOCKET: [UID, "srw-------"]}
    CHECKS["no process of it at rest"] = not runs()
    SEEN["installed"] = [modes, caps, sorted(names), said, of]


def players():
    """Who may name what."""
    # Its name comes after the app's: the helper, which has seen neither start, shows the first by name.
    outside = Player("test-made-up", an_app("player"), HERE, f"{WORK}/player.py")
    app = Player(APP, in_app(), THERE, f"{WORK}/player.py")
    # Files of the person's, in no app's folder, which both players name. The first is read by the
    # player outside itself, so that its refusal is not a file that is not there.
    mine = f"{HOME}/files/now-playing-test.png"
    with as_the_user():
        with open(mine, "wb") as f:
            f.write(SECRET)
    try:
        group = open(f"/proc/{outside.pid}/cgroup").read().strip()
        SEEN["the players"] = [outside.unique, group, app.unique]
        one("no sandbox: a picture inside its message", outside.says("inside", INSIDE), "picture")
        one("no sandbox: a file it can read itself is not shown", outside.says("file", f"file://{mine}"), b"none\n")
        cover = {"/tmp/cover.png": text64(SECRET)}
        one("no sandbox: nor one in /tmp", outside.says("tmp", "file:///tmp/cover.png", keep=cover), b"none\n")
        one("a sandboxed app: a picture inside its message", app.says("inside", INSIDE), "picture")
        own_files(app)
        one("a sandboxed app: a file of the person's elsewhere", app.says("elsewhere", f"file://{mine}"), b"none\n")
        for where, folder in (("its data folder", "$XDG_DATA_HOME"), ("its runtime folder", f"$XDG_RUNTIME_DIR/app/{APP}")):
            link = f"{folder}/link.png"
            one(f"a sandboxed app: a link in {where} to that file", app.says("link", f"file://{link}", link=[mine, link]), b"none\n")
        web(outside)
        one("a song with artists, an album and an address", app.says("all of it", INSIDE, ["B", "\u00e9"], "C" * 5000, "file:///m/1.flac"), "picture")
        app.says("one", INSIDE)
        old = app.request()
        app.says("two", INSIDE)
        with connect() as s:
            s.sendall(old)
            CHECKS["a request for a song that is over"] = s.recv(100) == b"changed\n"
        through_the_helper(app)
        limits(outside)
        skips(outside)
        burst(outside)
        journal([outside, app])
    finally:
        for left in (mine, "/tmp/cover.png", f"{RUNTIME}/app/{APP}/link.png", *(f"{HOME}/apps/{APP}/{n}" for n in ("data/cover.png", "data/link.png", "cache/cover.png", "tmp/cover.png"))):
            with contextlib.suppress(OSError):
                os.unlink(left)
        for p in (outside, app):
            with contextlib.suppress(Exception):
                p.ends()


def own_files(app):
    """A sandboxed app's picture as a file in each of its folders."""
    # Its /tmp is its folder for temporary files in its own folder (os/patches/flatpak/0019).
    for where, folder in (("its /tmp", "/tmp"), ("its data folder", "$XDG_DATA_HOME"), ("its cache", "$XDG_CACHE_HOME"),
                          ("its TMPDIR", "$TMPDIR"), ("its runtime folder", f"$XDG_RUNTIME_DIR/app/{APP}")):
        path = f"{folder}/cover.png"
        one(f"a sandboxed app: a file in {where}", app.says(where, f"file://{path}", keep={path: text64(COVER)}), "picture")
    others_files(app)


def others_files(app):
    """Pictures in the person's own /tmp and in another app's, which the app names."""
    theirs, other = "/tmp/now-playing-theirs.png", f"{HOME}/apps/org.example.Other"
    made = not os.path.exists(other)
    with as_the_user():
        os.makedirs(f"{other}/tmp", exist_ok=True)
        for file in (theirs, f"{other}/tmp/now-playing-other.png"):
            with open(file, "wb") as f:
                f.write(SECRET)
    try:
        one("a sandboxed app: not the file of that name in the person's /tmp", app.says("their tmp", f"file://{theirs}"), b"none\n")
        one("a sandboxed app: not a file in another app's /tmp, by the path in its own", app.says("other tmp", "file:///tmp/now-playing-other.png"), b"none\n")
        one("a sandboxed app: not a file in another app's /tmp, by that app's path", app.says("other path", f"file://{other}/tmp/now-playing-other.png"), b"none\n")
    finally:
        os.unlink(theirs)
        os.unlink(f"{other}/tmp/now-playing-other.png")
        if made:
            shutil.rmtree(other)

def root(*command):
    subprocess.run(command, check=True, capture_output=True, text=True, timeout=60)


def asked():
    """What the test's two servers were asked so far."""
    try:
        with open(f"{WEB}/asked") as f:
            return [json.loads(line) for line in f]
    except FileNotFoundError:
        return []


@contextlib.contextmanager
def the_web():
    """The other side, and the machine's way to it: taken away again, whatever happens."""
    names = {f"{n}.{ZONE}": a for n, a in (("cover", PUBLIC), ("untrusted", PUBLIC), ("outside", PUBLIC), ("offline", PUBLIC), ("plain", PUBLIC),
                                          ("slow", PUBLIC), ("crash", PUBLIC), ("self", OWN), ("onlink", ON_LINK[1]), ("private", FAR))}
    shutil.rmtree(WEB, ignore_errors=True)
    os.makedirs(WEB, mode=0o700)
    with open("/etc/hosts", "rb") as f:
        hosts = f.read()
    server, undo = None, []
    try:
        for name, data in (("dns.json", json.dumps(names).encode()), ("cover.png", COVER), ("server.py", SERVER.encode()),
                           ("server.ext", f"subjectAltName=DNS:*.{ZONE}\nbasicConstraints=CA:FALSE\nextendedKeyUsage=serverAuth\n".encode())):
            with open(f"{WEB}/{name}", "wb") as f:
                f.write(data)
        key = ["-newkey", "ec", "-pkeyopt", "ec_paramgen_curve:P-256", "-nodes"]
        root("openssl", "req", "-x509", *key, "-days", "3650", "-subj", "/CN=G14 test", "-addext", "basicConstraints=critical,CA:TRUE",
             "-addext", "keyUsage=critical,keyCertSign", "-keyout", f"{WEB}/ca.key", "-out", f"{WEB}/ca.pem")
        root("openssl", "req", *key, "-subj", "/CN=covers", "-keyout", f"{WEB}/server.key", "-out", f"{WEB}/server.csr")
        root("openssl", "x509", "-req", "-in", f"{WEB}/server.csr", "-CA", f"{WEB}/ca.pem", "-CAkey", f"{WEB}/ca.key", "-CAcreateserial",
             "-days", "3650", "-extfile", f"{WEB}/server.ext", "-out", f"{WEB}/server.pem")
        # `ip` leaves a mount at this folder, writable, also in the view of every
        # service that has /run read-only, where G22 finds it.
        undo.append(("umount", "/run/netns"))
        root("ip", "netns", "add", NET)
        undo.append(("ip", "netns", "del", NET))
        root("ip", "link", "add", VETH[0], "type", "veth", "peer", "name", VETH[1], "netns", NET)
        undo.append(("ip", "link", "del", VETH[0]))
        # So that nothing of the machine's own takes the link's settings over.
        if shutil.which("nmcli"):
            subprocess.run(["nmcli", "device", "set", VETH[0], "managed", "no"], capture_output=True, timeout=30)
        there = ("ip", "-n", NET)
        for address, far in ((f"{NEAR}/30", f"{FAR}/30"), (f"{ON_LINK[0]}/24", f"{ON_LINK[1]}/24")):
            root("ip", "address", "add", address, "dev", VETH[0])
            root(*there, "address", "add", far, "dev", VETH[1])
        for link in ("lo", VETH[1]):
            root(*there, "link", "set", link, "up")
        root(*there, "address", "add", f"{PUBLIC}/32", "dev", "lo")
        root("ip", "link", "set", VETH[0], "up")
        root("ip", "address", "add", f"{OWN}/32", "dev", "lo")
        undo.append(("ip", "address", "del", f"{OWN}/32", "dev", "lo"))
        # Before the machine's own default: the program follows the default route alone.
        root("ip", "route", "add", "default", "via", FAR, "dev", VETH[0], "metric", "1")
        server = subprocess.Popen(["ip", "netns", "exec", NET, "python3", "-I", f"{WEB}/server.py", WEB, FAR], stdout=subprocess.PIPE, text=True)
        ready = {server.stdout.readline().strip(), server.stdout.readline().strip()}
        if ready != {"dns", "tls"}:
            raise RuntimeError(f"the test's servers did not start: {ready}")
        root("resolvectl", "dns", VETH[0], FAR)
        root("resolvectl", "domain", VETH[0], f"~{ZONE}")
        root("resolvectl", "dnssec", VETH[0], "no")
        root("resolvectl", "dnsovertls", VETH[0], "no")
        root("resolvectl", "flush-caches")
        yield
    finally:
        if os.path.exists(ANCHOR):
            os.unlink(ANCHOR)
            subprocess.run(["update-ca-trust", "extract"], capture_output=True, timeout=60)
        with open("/etc/hosts", "wb") as f:
            f.write(hosts)
        if server is not None:
            server.kill()
            server.wait()
        for command in reversed(undo):
            # Deleting the namespace takes the link and its route with it, so a later one may find nothing.
            subprocess.run(command, capture_output=True, timeout=30)
        subprocess.run(["resolvectl", "flush-caches"], capture_output=True, timeout=30)
        shutil.rmtree(WEB, ignore_errors=True)


def came(listener):
    """Whether anybody connected to it, without waiting long."""
    listener.settimeout(0.2)
    try:
        listener.accept()[0].close()
        return True
    except TimeoutError:
        return False


def reaches(address, port):
    try:
        socket.create_connection((address, port), 5).close()
        return True
    except OSError:
        return False


def heard(is_so, within=5.0):
    """What the servers were asked, once `is_so` of it, or at the end of the wait."""
    end = time.monotonic() + within
    while not is_so(said := asked()) and time.monotonic() < end:
        time.sleep(0.05)
    return said


def reached(address):
    """The test's own connection to the server there, and that the server has written it down: so
    that "nobody came" is a reading, and this one is in no later row."""
    before = len(asked())
    if not reaches(address, 443):
        return False
    came_to = lambda said: any(a.get("to") == address for a in said[before:])
    return came_to(heard(came_to))


def refused(name, player, address, looked=None, to=None, listener=None):
    """`none`; the name looked up or not, as `looked` has it; and no connection to the address `to`, or
    to `listener`, which the test itself then reaches."""
    before = len(asked())
    one(f"a web address refused: {name}", player.says(name, address), b"none\n")
    time.sleep(0.3)  # for the server to write down a connection, had one been made
    since = asked()[before:]
    host = address.split("/")[2].split(":")[0]
    if looked is not None:
        CHECKS[f"a web address refused: {name}: {'looked up first' if looked else 'not even looked up'}"] = any(a.get("dns") == host for a in since) == looked
    if to is not None:
        nobody = not any(a.get("to") == to for a in since)
        CHECKS[f"a web address refused: {name}: nobody came there, which the test itself then reached"] = nobody and reached(to)
    if listener is not None:
        nobody = not came(listener)
        where = listener.getsockname()
        CHECKS[f"a web address refused: {name}: nobody came there, which the test itself then reached"] = nobody and reaches(*where) and came(listener)
    SEEN.setdefault("refused", {})[name] = since[:6]


def alone(player, title, address):
    """The player's new song, and no run left of those that the session's own bar asks for it, so that
    the run that is looked at next is the test's."""
    player.says(title, address)
    time.sleep(0.5)
    quiet()
    return player


def web_processes():
    """The processes of the run there is: the program, and the web client it starts (its first word `web`)."""
    end = time.monotonic() + 3
    while time.monotonic() < end:
        run, client, unit = None, None, None
        for group in runs():
            with contextlib.suppress(OSError), open(f"{group}/cgroup.procs") as f:
                for pid in f.read().split():
                    with contextlib.suppress(OSError), open(f"/proc/{pid}/cmdline", "rb") as c:
                        words = c.read().split(b"\0")
                        if words[1:2] == [b"web"]:
                            client, unit = pid, os.path.basename(group)
                        else:
                            run = pid
        if run and client and status_of(client).get("Seccomp_filters") == str(int(status_of(run).get("Seccomp_filters", "0")) + 1):
            return run, client, unit
        time.sleep(0.01)
    return None, None, None


def status_of(pid):
    with contextlib.suppress(OSError), open(f"/proc/{pid}/status") as f:
        return {k: v.strip() for k, v in (l.split(":", 1) for l in f if ":" in l)}
    return {}


def unit_lines(unit):
    """What the journal has of one run's unit."""
    subprocess.run(["journalctl", "--sync"], timeout=60)
    return subprocess.run(["journalctl", "--no-pager", "-o", "cat", f"--since=@{int(BEGAN)}", f"USER_UNIT={unit}", "+",
                           f"_SYSTEMD_USER_UNIT={unit}"], capture_output=True, text=True, timeout=60).stdout.splitlines()


def cores_kept():
    return set(glob.glob("/var/lib/systemd/coredump/*"))


def handler_entries(since, pids):
    """The crash handler's entries for `pids`, and whether it wrote one for a program of the test's own,
    aborted after them with the same limit of no core: so that "no entry" is a reading. None where the
    handler is not this machine's own (a container)."""
    if subprocess.run(["systemd-detect-virt", "--container", "--quiet"]).returncode == 0:
        return None, None

    def of(pid):
        text = subprocess.run(["journalctl", "--no-pager", "-o", "json", f"--since=@{since}", f"COREDUMP_PID={pid}"],
                              capture_output=True, text=True, timeout=60).stdout
        return [json.loads(l) for l in text.splitlines()]

    control = subprocess.Popen(["sleep", "600"], preexec_fn=lambda: resource.setrlimit(resource.RLIMIT_CORE, (0, 0)))
    time.sleep(0.2)
    control.send_signal(signal.SIGABRT)
    control.wait()
    end = time.monotonic() + 60
    while not (heard := of(control.pid)) and time.monotonic() < end:
        time.sleep(1)
    while time.monotonic() < end and subprocess.run(["systemctl", "list-units", "-q", "--plain", "--state=activating,active", "systemd-coredump@*"],
                                                    capture_output=True, text=True, timeout=30).stdout.strip():
        time.sleep(1)
    return [e for pid in pids for e in of(pid)], bool(heard)


def web(outside):
    """A picture at a web address: fetched with the image's libcurl for a sandboxed app that has the
    network, and refused for everyone and everywhere else. No address of this machine or of its network
    is connected to."""
    online = Player(f"{APP}.web", in_app("--share=network"), THERE, f"{WORK}/player.py")
    offline = None
    try:
        offline = Player(f"{APP}.offline", in_app("--unshare=network"), THERE, f"{WORK}/player.py")
        with the_web():
            web_rows(online, offline, outside)
    finally:
        for p in (online, offline):
            if p is not None:
                with contextlib.suppress(Exception):
                    p.ends()


def web_rows(online, offline, outside):
    at = lambda name, path="cover.png": f"https://{name}.{ZONE}/{path}"
    # An authority the computer does not know, then the same once it does.
    before = len(asked())
    one("a web picture, its server's authority unknown to the computer: none", online.says("untrusted", at("untrusted")), b"none\n")
    said = [a for a in heard(lambda all_: any("to" in a for a in all_[before:]))[before:] if "to" in a]
    CHECKS["and the client had come to that server, and sent no request"] = bool(said) and all(a["request"] is None and a["to"] == PUBLIC for a in said)
    shutil.copyfile(f"{WEB}/ca.pem", ANCHOR)
    os.chmod(ANCHOR, 0o644)
    root("update-ca-trust", "extract")

    before, watch = len(asked()), Watch()
    one("a web picture for a sandboxed app that has the network", online.says("cover", at("cover")), "picture")
    taken, since = watch.end(), asked()[before:]
    requests = [a["request"] for a in since if a.get("request")]
    CHECKS["its name was asked of the name server, by way of systemd-resolved"] = any(a.get("dns") == f"cover.{ZONE}" for a in since)
    CHECKS["its request is for the address's path, and names the host and nothing of the computer or the person"] = (
        bool(requests) and all(r[0] == "GET /cover.png HTTP/1.1" and {l.split(":")[0].lower() for l in r[1:]} <= {"host", "accept"} for r in requests))
    SEEN["a web picture"] = [since[:6], taken]

    # A name that only the computer's own file has: the C library would answer it, the program asks DNS alone.
    with open("/etc/hosts", "a") as f:
        f.write(f"{PUBLIC} onlyhere.{ZONE}\n")
    # systemd-resolved reads the file again at most every few seconds, so it is waited for.
    end = time.monotonic() + 15
    while not (known := PUBLIC in subprocess.run(["resolvectl", "query", "-4", f"onlyhere.{ZONE}"], capture_output=True, text=True, timeout=30).stdout):
        if time.monotonic() > end:
            break
        time.sleep(0.5)
    CHECKS["a name of /etc/hosts alone: systemd-resolved answers it to others"] = known
    refused("a name of /etc/hosts alone", online, at("onlyhere"), to=PUBLIC)

    refused("a program outside every sandbox", outside, at("outside"), looked=False, to=PUBLIC)
    refused("a sandboxed app without the network", offline, at("offline"), looked=False, to=PUBLIC)
    refused("http", online, f"http://plain.{ZONE}/cover.png", looked=False, to=PUBLIC)
    with socket.create_server(("127.0.0.1", 80)) as plain, socket.create_server(("127.0.0.1", 443)) as tls, socket.create_server((OWN, 443)) as public:
        refused("http to this machine", online, "http://127.0.0.1/a.png", listener=plain)
        refused("this machine by number", online, "https://127.0.0.1/a.png", listener=tls)
        refused("this machine by name", online, "https://localhost/a.png", listener=tls)
        refused("an address of this machine that reads as public", online, at("self"), looked=True, listener=public)
    refused("a private address of the local network", online, at("private"), looked=True, to=FAR)
    refused("an address of the local network that reads as public", online, at("onlink"), looked=True, to=ON_LINK[1])

    web_client(online)
    web_crashes(online)


def web_client(online):
    """The web client on the image's kernel, while its server is slow to answer."""
    alone(online, "slow", f"https://slow.{ZONE}/slow/cover.png")
    with connect() as s:
        s.sendall(online.request())
        run, client, unit = web_processes()
        of, parent, limits, rest = status_of(client), status_of(run), None, None
        if client:
            with contextlib.suppress(OSError):
                with open(f"/proc/{client}/limits") as f:
                    limits = re.search(r"^Max core file size +(\S+) +(\S+)", f.read(), re.M).groups()
                with open(f"/proc/{client}/environ", "rb") as f:
                    rest = [f.read(), os.readlink(f"/proc/{client}/cwd"), sorted(os.listdir(f"/proc/{client}/fd"))]
        got = b""
        while chunk := s.recv(65536):
            got += chunk
    SEEN["the web client"] = [{k: of.get(k) for k in ("Seccomp", "Seccomp_filters", "NoNewPrivs", "CapEff", "Threads")},
                              parent.get("Seccomp_filters"), limits, str(rest)]
    CHECKS["the web client: a filter of its own beside the unit's, one thread, no new privileges, no capability"] = (
        of.get("Seccomp") == "2" and of.get("NoNewPrivs") == "1" and of.get("Threads") == "1" and of.get("CapEff") == "0" * 16
        and of.get("Seccomp_filters") == str(int(parent.get("Seccomp_filters", "0")) + 1))
    CHECKS["the web client: no core, no environment, and / for its folder"] = limits == ("0", "0") and rest is not None and rest[:2] == [b"", "/"]
    CHECKS["and it gave the picture"] = shown(got)
    lines = None
    if unit:
        quiet()
        lines = unit_lines(unit)
    SEEN["the journal of a run that fetched"] = lines
    CHECKS["a run that fetched leaves no line in the journal, at its start or its end"] = lines == []


def web_crashes(online):
    """A fault in the web client, then in the run while its client fetches: neither is kept, nor told of."""
    since, before, pids = int(time.time()), cores_kept(), []
    for target in ("client", "run"):
        alone(online, f"a crash of the {target}", f"https://crash.{ZONE}/slow/{target}.png")
        with connect() as s:
            s.sendall(online.request())
            run, client, unit = web_processes()
            victim = client if target == "client" else run
            if victim:
                pids.append(victim)
                os.kill(int(victim), signal.SIGABRT)
            got = b""
            with contextlib.suppress(OSError):
                got = s.recv(100)
        CHECKS[f"a crash of the web {target}: {'none is answered' if target == 'client' else 'the connection closes'}"] = (
            bool(victim) and got == (b"none\n" if target == "client" else b""))
        quiet()
        if target == "client":
            lines = unit_lines(unit) if unit else None
            CHECKS["a crash of the web client leaves no line in the journal"] = lines == []
            SEEN["the journal of a crashed client's run"] = lines
    entries, heard = handler_entries(since, pids)
    SEEN["crashes of the web part"] = {"killed": pids, "kept": sorted(cores_kept() - before), "the handler": str(entries)[:600], "it heard the control": heard}
    CHECKS["crashes of the web part: no core is kept"] = len(pids) == 2 and cores_kept() == before
    if heard is not None:
        CHECKS["crashes of the web part: the crash handler, which hears other programs, has no entry of them"] = heard and entries == []


def through_the_helper(app):
    """What the menu bar does: the framework's helper, which finds the player and the socket itself."""
    app.says("through the helper", "file://$TMPDIR/cover.png", keep={"$TMPDIR/cover.png": text64(COVER)})
    p = subprocess.Popen([*AS_USER, HELPER, "player"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
    p.stdin.write('{"watch":["player.current","player.artwork"]}\n')
    p.stdin.flush()
    end = threading.Timer(15, p.kill)
    end.start()
    said, picture = {}, None
    for line in p.stdout:
        line = json.loads(line)
        said[line.get("source")] = line.get("value") or {}
        now, art = said.get("player.current", {}), said.get("player.artwork", {})
        if now.get("title") == "through the helper" and art.get("pixels") and art.get("track") == now.get("track"):
            picture = b"picture\n" + base64.b64decode(art["pixels"])
            break
    end.cancel()
    p.stdin.close()
    p.stdout.close()
    p.wait(10)
    CHECKS["the framework's helper shows a sandboxed app's picture"] = picture is not None and shown(picture)
    SEEN["the helper"] = {k: {a: str(b)[:60] for a, b in v.items()} for k, v in said.items()}


def decoding():
    """The processes of a run, by their numbers, once its decoder is at work."""
    end, found = time.monotonic() + 3, {}
    while "jpeg" not in found.values() and time.monotonic() < end:
        time.sleep(0.02)
        for g in runs():
            with contextlib.suppress(OSError), open(f"{g}/cgroup.procs") as f:
                for pid in f.read().split():
                    with contextlib.suppress(OSError), open(f"/proc/{pid}/comm") as c:
                        found[pid] = c.read().strip()
    return found


def crash(player):
    """The program ends as a fault in it would end it, with a song and its picture in its memory: none of
    that is kept. The run is not dumpable, so the base's handler is not given it at all."""
    since, before, limits = int(time.time()), cores_kept(), []
    with connect() as s:
        s.sendall(player.says("a song and a crash", JPEG_HEAD).request())
        run = decoding()
        for pid in run:
            with contextlib.suppress(OSError), open(f"/proc/{pid}/limits") as f:
                limits.append(re.search(r"^Max core file size +(\S+) +(\S+)", f.read(), re.M).groups())
        ours = [pid for pid in run if run[pid] == "kit-artwork"]
        for pid in ours:
            with contextlib.suppress(OSError):
                os.kill(int(pid), signal.SIGABRT)
        got = s.recv(100)
    entries, heard = handler_entries(since, ours)
    SEEN["a crash"] = {"the run": run, "killed": ours, "answer": got[:40].decode("latin-1"), "limits": sorted(set(limits)), "kept": sorted(cores_kept() - before),
                       "the handler": [str(e.get("MESSAGE"))[:200] for e in entries or []], "it heard the control": heard}
    CHECKS["a crash: no process of the run may leave a file of its memory"] = len(limits) >= 3 and set(limits) == {("0", "0")}
    CHECKS["a crash: the connection closes, and no file is kept"] = bool(ours) and got == b"" and cores_kept() == before
    if heard is not None:
        CHECKS["a crash: the crash handler, which hears other programs, has no entry of the run"] = heard and entries == []


def skips(player):
    """60 songs one after the other as fast as they go, half of them left before their picture has come,
    as the framework's helper leaves one: more in a few seconds than it asks for in its first minute."""
    count = lambda: dict(l.split("=", 1) for l in user("systemctl", "--user", "show", "-p", "NAccepted,NRefused,ActiveState,Result", f"{NAME}.socket").stdout.splitlines())
    before, start, answers, refused = count(), time.monotonic(), [], []
    for i in range(60):
        player.says(f"skip {i}", INSIDE)
        # A connection that a run took is closed by its end; one that was refused is reset, or cannot be made.
        try:
            if i % 2:
                answers.append(ask(player)[0])
                continue
            with connect() as s:
                s.sendall(player.request())
                time.sleep(0.01)
                s.shutdown(socket.SHUT_WR)
                while s.recv(65536):
                    pass
        except OSError as e:
            refused.append([i, type(e).__name__])
    took, after = round(time.monotonic() - start, 1), count()
    SEEN["60 songs one after the other"] = {"seconds": took, "before": before, "after": after, "refused": refused, "with no picture": [a[:20].decode("latin-1") for a in answers if not shown(a)]}
    CHECKS["60 songs one after the other: every one that was waited for has its picture"] = len(answers) == 30 and all(map(shown, answers))
    CHECKS["and none of the 60 was refused, and the socket is as it was"] = not refused and (
        after["ActiveState"] == "active" and after["Result"] == "success" and int(after["NAccepted"]) - int(before["NAccepted"]) >= 60)


def confined(pids):
    """The program itself, while it is held: it has the unit's one filter, and the namespaces in which
    it can see who the player is (os/services/now-playing/README.md)."""
    manager = subprocess.run(["systemctl", "show", "-P", "MainPID", f"user@{UID}.service"], capture_output=True, text=True).stdout.strip()
    spaces = lambda pid: [os.readlink(f"/proc/{pid}/ns/{n}") for n in ("mnt", "user", "pid", "net")]
    said = []
    for pid in pids:
        with contextlib.suppress(OSError), open(f"/proc/{pid}/status") as f:
            of = dict(l.split(":", 1) for l in f if ":" in l)
            said.append([of["Seccomp"].strip(), of["NoNewPrivs"].strip(), of["CapEff"].strip(), spaces(pid) == spaces(manager)])
    SEEN["the program: its system-call filter, new privileges, capabilities, the manager's namespaces"] = said
    CHECKS["the program has a system-call filter and the namespaces of the person's manager, and can gain nothing"] = (
        bool(said) and all(one == ["2", "1", "0" * 16, True] for one in said))


# In the picture library's loader's place: memory it has written to, up to its own limit of 1 GiB.
GREEDY = """#!/usr/bin/python3 -IS
import time
held = []
while True:
    held.append(b"x" * (16 << 20))
"""
# In the JPEG decoder's place: one that never ends. It says first that it is confined, as all do.
ENDLESS = "#!/usr/bin/bash\nprintf C >&4\nwhile :; do :; done\n"
JPEG_HEAD = "data:image/jpeg;base64," + text64(b"\xff\xd8\xff\xe0" + b"\0" * 400)


def limits(player):
    """The unit's: the largest picture fits, and what goes past ends with an answer and leaves nothing."""
    unit = dict(l.split("=", 1) for l in user(
        "systemctl", "--user", "show", "-p", "MemoryHigh,MemoryMax,MemorySwapMax,TasksMax,RuntimeMaxUSec,LimitCORE,NoNewPrivileges,OOMPolicy,CollectMode,DropInPaths",
        f"{NAME}@1.service").stdout.splitlines())
    SEEN["the unit"] = unit
    CHECKS["the unit's limits are the ones shipped"] = (
        all(unit[k].isdigit() for k in ("MemoryHigh", "MemoryMax", "TasksMax")) and unit["MemorySwapMax"] == "0" and unit["RuntimeMaxUSec"] == "6s"
        and unit["LimitCORE"] == "0" and unit["NoNewPrivileges"] == "yes" and unit["OOMPolicy"] == "continue" and unit["DropInPaths"] == "")
    most = int(unit["MemoryMax"])
    for name, picture in LARGE.items():
        watch = Watch()
        got, s = ask(player.says(name, "data:image/avif;base64," + picture.replace("\n", "")))
        taken = watch.end()
        CHECKS[f"{name}: shown"] = shown(got, by=12)
        CHECKS[f"{name}: a fifth of the memory limit is left, and half of the tasks"] = (
            0 < taken.get("not files", 0) <= most * 0.8 and 0 < taken.get("pids.peak", 0) <= int(unit["TasksMax"]) / 2)
        SEEN[name] = [got[:8].decode("latin-1"), s, taken]
    since = int(time.time())
    with Instead(LOADER, GREEDY):
        watch = Watch()
        got, s = ask(player.says("greedy", INSIDE))
        taken = watch.end()
        SEEN["a decoder that takes all the memory"] = [got[:40].decode("latin-1"), s, taken]
        CHECKS["a decoder that takes all the memory: slowed down until its time is over, and the answer is none"] = (
            got == b"none\n" and s < 5 and taken.get("ended for memory", 1) == 0 and int(unit["MemoryHigh"]) * 0.9 < taken.get("not files", 0) < most)
        subprocess.run(["journalctl", "--sync"], timeout=60)
        kernel = subprocess.run(["journalctl", "-k", "--no-pager", "-o", "cat", f"--since=@{since}"], capture_output=True, text=True, timeout=60).stdout
        CHECKS["and the kernel says nothing of it"] = not re.search(rf"{NAME}|Killed process", kernel)
        CHECKS["nothing of it is left"] = quiet() is not None
    with Instead(JPEG, ENDLESS):
        got, s = ask(player.says("endless", JPEG_HEAD))
        SEEN["a decoder that never ends"] = [got[:40].decode("latin-1"), s]
        CHECKS["a decoder that never ends: none, in under 5 seconds"] = got == b"none\n" and 2.5 < s < 5
        CHECKS["nothing of that is left either"] = quiet() is not None
        # The program itself stopped, which its own limit of 5 seconds cannot see: the unit's can.
        start = time.monotonic()
        with connect() as s:
            s.sendall(player.says("stopped", JPEG_HEAD).request())
            stopped = decoding()
            for pid in stopped:
                with contextlib.suppress(OSError):
                    os.kill(int(pid), signal.SIGSTOP)
            confined([pid for pid in stopped if stopped[pid] == "kit-artwork"])
            try:
                got = s.recv(100)
            except OSError as e:
                got = type(e).__name__.encode()
        took = round(time.monotonic() - start, 2)
        SEEN["a run that is stopped"] = [stopped, got[:40].decode("latin-1"), took]
        CHECKS["a run that is stopped: ended by the service manager after 6 seconds"] = "kit-artwork" in stopped.values() and got == b"" and 5.5 < took < 7.5
        CHECKS["and nothing is left of it"] = quiet() is not None
        crash(player)
    large_answer(player)
    # Two connections that ask nothing, and a third.
    start = time.monotonic()
    ends = []
    with connect() as a, connect() as b:
        time.sleep(0.2)
        for s in (connect(), a, b):
            try:
                got = s.recv(100)
            except OSError as e:
                got = type(e).__name__.encode()
            ends.append([got.decode("latin-1"), round(time.monotonic() - start, 2)])
    SEEN["a third connection, then the two that ask nothing"] = ends
    CHECKS["a third connection is closed at once"] = ends[0][0] in ("", "ConnectionResetError") and ends[0][1] < 0.8
    CHECKS["a connection that asks nothing is closed after a second"] = all(got == "" and at < 2.5 for got, at in ends[1:])
    one("a picture after all that", player.says("after the limits", INSIDE), "picture")


def large_answer(player):
    """A player with a very large answer, under the bus's limit of 16 MiB: the program refuses it, or
    runs into its limit and ends. And one over that limit, from a player of its own, which the bus
    disconnects."""
    others = lambda: user("systemctl", "--user", "show", "-P", "MainPID", "-P", "NRestarts", "dbus.service").stdout.split()
    before, watch = others(), Watch()
    got, s = ask(player.says("a large answer", INSIDE, more=7 << 18))  # 8 bytes each: 14 MiB
    taken = watch.end()
    killed = taken["ended for memory"]
    was = ("refused" if got == b"none\n" and killed == 0 else
           "the run ended" if got in (b"", b"<ConnectionResetError>") else "neither")
    SEEN["a player's very large answer"] = [was, got[:40].decode("latin-1"), s, taken, before, others()]
    CHECKS["a player's very large answer: refused, or the run ended, and no picture"] = was != "neither" and s < 6.5
    CHECKS["and nothing else: the bus is the same process, the player is there, no run is left"] = (
        len(before) == 2 and int(before[0]) > 0 and others() == before and player.proc.poll() is None and quiet() is not None)
    player.says("a small answer", INSIDE)
    over = Player("made-up-over", an_app("player-over"), HERE, f"{WORK}/player.py")
    listed = lambda: user("busctl", "--user", "call", "org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus",
                          "NameHasOwner", "s", over.unique).stdout.strip()
    try:
        was_listed = listed()  # before the song: the session's bar may ask for it too
        got, s = ask(over.says("an answer over the bus's limit", INSIDE, more=9 << 18))  # 18 MiB
        SEEN["a player's answer over the bus's limit"] = [got[:40].decode("latin-1"), s, was_listed, listed(), others()]
        CHECKS["a player's answer over the bus's limit: none, in under 5 seconds"] = got == b"none\n" and s < 5
        CHECKS["and the bus has closed that player's connection, and is the same process"] = (
            was_listed == "b true" and listed() == "b false" and others() == before)
    finally:
        over.ends()
    one("a picture from the first player right after", player.says("after the large answers", INSIDE), "picture")


# The control: the same socket with systemd's own limit on starts and none on polling.
CONTROL = """[Socket]
ListenStream=%t/now-playing-control
Accept=yes
MaxConnections=2
PollLimitBurst=0
"""


def burst(player):
    """300 connections at once, over systemd's own limit of 200 starts in two seconds."""
    folder = f"{RUNTIME}/systemd/user"
    state = lambda unit: user("systemctl", "--user", "show", "-P", "ActiveState", "-P", "Result", f"{unit}.socket").stdout.split()

    def connects(path):
        done = 0
        with as_the_user():
            for _ in range(300):
                with contextlib.suppress(OSError), socket.socket(socket.AF_UNIX) as s:
                    s.connect(path)
                    done += 1
        return done

    with as_the_user():
        os.makedirs(folder, exist_ok=True)
        for name, text in (("now-playing-control.socket", CONTROL), ("now-playing-control@.service", "[Unit]\nCollectMode=inactive-or-failed\n[Service]\nExecStart=true\n")):
            with open(f"{folder}/{name}", "w") as f:
                f.write(text)
    user("systemctl", "--user", "daemon-reload")
    user("systemctl", "--user", "start", "now-playing-control.socket")
    before, n = state("now-playing-control"), connects(f"{RUNTIME}/now-playing-control")
    end = time.monotonic() + 10
    while state("now-playing-control")[0] == "active" and time.monotonic() < end:
        time.sleep(0.2)
    SEEN["the control's burst"] = [before, n, state("now-playing-control")]
    CHECKS["the control: such a burst breaks a socket with systemd's own limits"] = before == ["active", "success"] and state("now-playing-control") == ["failed", "trigger-limit-hit"]
    user("systemctl", "--user", "stop", "now-playing-control.socket")
    for name in ("now-playing-control.socket", "now-playing-control@.service"):
        os.unlink(f"{folder}/{name}")
    user("systemctl", "--user", "daemon-reload")
    user("systemctl", "--user", "reset-failed", "now-playing-control.socket")

    player.says("after the burst", INSIDE)
    n, start, tries, got = connects(SOCKET), time.monotonic(), 0, b""
    while not shown(got) and time.monotonic() - start < 40:
        tries += 1
        got, _ = ask(player)
    SEEN["the burst"] = {"connected": n, "a picture again after": round(time.monotonic() - start, 1), "tries": tries, "state": state(NAME)}
    CHECKS["300 connections at once: a picture again within 30 seconds"] = n == 300 and shown(got) and time.monotonic() - start < 30
    CHECKS["the socket never broke"] = state(NAME) == ["active", "success"]
    CHECKS["nothing of the burst is left"] = quiet() is not None


def sandbox():
    """The socket, from inside the app and from outside; the app also asks for its folder."""
    said = {}
    for name, command in (("outside", [*AS_USER, *HERE]), ("in the app", [*in_app(), *THERE]),
                          ("in the app, which asks for the folder", [*in_app("--filesystem=xdg-run/rouge-now-playing"), *THERE])):
        p = subprocess.run([*command, f"{WORK}/finds.py"], capture_output=True, text=True, timeout=60)
        try:
            said[name] = json.loads(p.stdout.strip().splitlines()[-1])
        except (ValueError, IndexError):
            said[name] = {"failed": (p.stdout + p.stderr)[-600:]}
    SEEN["who finds the socket"] = said
    CHECKS["a program of the person's reaches it"] = SOCKET in said["outside"].get("reached", [])
    for name in list(said)[1:]:
        CHECKS[f"{name}: the bus is reached, and the socket at no path"] = (
            said[name].get("bus") == "connected" and said[name].get("reached") == [] and said[name].get("tried", 0) >= 4)
    quiet()


def journal(them):
    """What the journal has of all that: no song, no address, no path, and no line for a run."""
    subprocess.run(["journalctl", "--sync"], timeout=60)
    since = f"@{int(BEGAN)}"
    text = subprocess.run(["journalctl", "--no-pager", "-o", "json", f"--since={since}", f"_UID={UID}"], capture_output=True, text=True, timeout=60).stdout
    lines = [json.loads(l) for l in text.splitlines()]
    says = lambda l: l["MESSAGE"] if isinstance(l.get("MESSAGE"), str) else repr(l.get("MESSAGE"))
    runs_ = [says(l) for l in lines if NAME in l.get("USER_UNIT", "") + l.get("_SYSTEMD_USER_UNIT", "")]
    told = [says(l) for l in lines if any(w in says(l) for w in ("cover.png", "through the helper", "base64", "after the burst", "a song and a crash", *(f"{p.unique} {p.request().split()[1].decode()[:16]}" for p in them)))]
    everyone = subprocess.run(["journalctl", "--no-pager", "-o", "cat", f"--since={since}"], capture_output=True, text=True, errors="replace", timeout=60).stdout
    # But for what the resolver says of the test's own setting (the_web).
    named = [l[:200] for l in everyone.splitlines() if ZONE in l and "set search domain list" not in l]
    CHECKS["no line of anybody's in the journal names a web address that a player said"] = not named
    SEEN["the journal, lines with a web address"] = named[:5]
    SEEN["the journal"] = {"lines": len(lines), "of the runs": sorted(set(runs_))[:20], "how many": len(runs_), "of a song": told[:5]}
    CHECKS["the journal has the person's other units, and names no song, address or path"] = bool(lines) and not told
    CHECKS["no run leaves a line in it, one that failed, ran out of time or was killed included, and no refused connection"] = not runs_


def main():
    global BEGAN
    BEGAN = time.time()
    was = open(GRANT, "rb").read() if os.path.exists(GRANT) else None
    for part in (installed, make_python, sandbox, players):
        start = time.monotonic()
        try:
            part()
        except Exception:
            CHECKS[f"{part.__name__} ran to its end"] = False
            SEEN[f"{part.__name__} stopped"] = traceback.format_exc()[-1500:]
        SEEN[f"{part.__name__}, seconds"] = round(time.monotonic() - start, 1)
    with contextlib.suppress(OSError):
        os.unlink(GRANT)
    if was is not None:
        with open(GRANT, "wb") as f:
            f.write(was)
        os.chmod(GRANT, 0o644)
    shutil.rmtree(WORK, ignore_errors=True)
    print(json.dumps({"checks": CHECKS, "seen": SEEN}))


# Pictures of 4,096 by 4,096, the most the program takes, made with avifenc (-c aom -s 8 -q 60). The
# first is an ordinary one (-y 420 -d 8). The others took the most memory of those tried: both
# -y 444 -d 12 with alpha, one with -a film-grain-test=2 and one with --grid 2x2.
LARGE = {
    "a large AVIF, 8 bits": """
AAAAIGZ0eXBhdmlmAAAAAGF2aWZtaWYxbWlhZk1BMUIAAADrbWV0YQAAAAAAAAAhaGRscgAAAAAAAAAAcGljdAAAAAAAAAAAAAAAAAAAAAAOcGl0bQAAAAAA
AQAAAB5pbG9jAAAAAEQAAAEAAQAAAAEAAAETAAACCQAAAChpaW5mAAAAAAABAAAAGmluZmUCAAAAAAEAAGF2MDFDb2xvcgAAAABqaXBycAAAAEtpcGNvAAAA
FGlzcGUAAAAAAAAQAAAAEAAAAAAQcGl4aQAAAAADCAgIAAAADGF2MUOBEAwAAAAAE2NvbHJuY2x4AAEADQAGgAAAABdpcG1hAAAAAAAAAAEAAQQBAoMEAAAC
EW1kYXQSAAoIHC7////4EIAy+gMdEZABhhhhAAA+9L9eJcttkKYOWEbukrIveZAQ38p/NvE8aAYh9HbrczD4KMDQPToFFABEIq2A0HAAJoARgl6OcpAB2jZe
YbHAQPZYX//W4arjVyJ8IBiXP8bq6uWznqgQDbnUZZfknFoU0iQ5SV+6h31DAC8IvXH/WhlRfqb1vwMTIvmpSzh6DC6AP/ZYYAIq9q4fZwQtABMvAt9YrIE1
RVZFczWy15AhhUMN1sNvObgvfMedhzKoEz15B/AS0lpKSev3o7fUIR8w2OA/9lhgAir2rh9nBC0AEy8C31isgTVFVkVzNbLXkCGFQw3Ww285uC98x52HMqgT
PXkH8BLSWkpJ6/ejt9QhHzDY4ED2WF/8h8d9brhyczND4t4xXDq5bOeqBANudRll+ScWhTSJDlJX7qHfUMALwi9cf9aGVF+pvW/AxMi+alLOHoMLoED2WF/8
h8d9brhyczND4t4xXDq5bOeqBANudRll+ScWhTSJDlJX7qHfUMALwi9cf9aGVF+pvW/AxMi+alLOHoMLoDP1DMtpqmSn67cYTdJFh+tIWGhsbcHlQ4Kyb5fP
8DpY8mb9hYMPbCkoNQ41fUvjjAwVMLro9QzLaapkp+u3GE3SRYfrSFhobG3B5UOCsm+Xz/A6WPJm/YWDD2wpKDUONX1L44wMFTC66A==""",
    "a large AVIF, 12 bits, alpha and film grain": """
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""",
    "a large AVIF, 12 bits and alpha, in four tiles": """
AAAAHGZ0eXBhdmlmAAAAAGF2aWZtaWYxbWlhZgAAAzhtZXRhAAAAAAAAACFoZGxyAAAAAAAAAABwaWN0AAAAAAAAAAAAAAAAAAAAAA5waXRtAAAAAAABAAAA
nGlsb2MAAAAARAAACgABAAAAAQAAA1wAAAAIAAIAAAABAAAGkAAAA0YAAwAAAAEAAAnWAAADGgAEAAAAAQAADPAAAAHuAAUAAAABAAAO3gAAAX4ABgAAAAEA
AANcAAAACAAHAAAAAQAAA2QAAAH4AAgAAAABAAADZAAAAfgACQAAAAEAAAVcAAABNAAKAAAAAQAABVwAAAE0AAABEmlpbmYAAAAAAAoAAAAaaW5mZQIAAAAA
AQAAZ3JpZENvbG9yAAAAABppbmZlAgAAAQACAABhdjAxQ29sb3IAAAAAGmluZmUCAAABAAMAAGF2MDFDb2xvcgAAAAAaaW5mZQIAAAEABAAAYXYwMUNvbG9y
AAAAABppbmZlAgAAAQAFAABhdjAxQ29sb3IAAAAAGmluZmUCAAAAAAYAAGdyaWRBbHBoYQAAAAAaaW5mZQIAAAEABwAAYXYwMUFscGhhAAAAABppbmZlAgAA
AQAIAABhdjAxQWxwaGEAAAAAGmluZmUCAAABAAkAAGF2MDFBbHBoYQAAAAAaaW5mZQIAAAEACgAAYXYwMUFscGhhAAAAAEJpcmVmAAAAAAAAABRkaW1nAAEA
BAACAAMABAAFAAAAFGRpbWcABgAEAAcACAAJAAoAAAAOYXV4bAAGAAEAAQAAAQ1pcHJwAAAAsWlwY28AAAAUaXNwZQAAAAAAABAAAAAQAAAAABBwaXhpAAAA
AAMMDAwAAAATY29scm5jbHgAAQANAAaAAAAAFGlzcGUAAAAAAAAIAAAACAAAAAAMYXYxQ4FMYAAAAAAOcGl4aQAAAAABDAAAADhhdXhDAAAAAHVybjptcGVn
Om1wZWdCOmNpY3A6c3lzdGVtczphdXhpbGlhcnk6YWxwaGEAAAAADGF2MUOBTHwAAAAAVGlwbWEAAAAAAAAACgABAwECAwACBAQChQMAAwQEAoUDAAQEBAKF
AwAFBAQChQMABgMBBgcABwQEBogHAAgEBAaIBwAJBAQGiAcACgQEBogHAAANCG1kYXQAAAEBEAAQABIACgdbKr///+OoMuoDHQGQCSRAAFP0uC/7wY+jqvqz
ogGmErDJLrolzNTbMvQodNcQnQ0lro6o71G511L5HuxScl4yN3PRtsqqsrN778jEnHDgSL78Mk38z0nYTDKG0/dUUDJn5rPoYvRT9Lgv+8GPo6r6s6IBphKw
yS66JczU2zL0KHTXEJ0NJa6OqO9RuddS+R7sUnJeMjdz0bbKqrKze+/IxJxw4Ei+/DJN/M9J2EwyhtP3VFAyZ+az6GL0U/S4L/vBj6Oq+rOiAaYSsMkuuiXM
1Nsy9Ch01xCdDSWujqjvUbnXUvke7FJyXjI3c9G2yqqys3vvyMSccOBIvvwyTfzPSdhMMobT91RQMmfms+hi9FP0uC/7wY+jqvqzogGmErDJLrolzNTbMvQo
dNcQnQ0lro6o71G511L5HuxScl4yN3PRtsqqsrN778jEnHDgSL78Mk38z0nYTDKG0/dUUDJn5rPoYvQi9M7p3c9/PhcBkfx9ICNsRAh9TMwzVKEzYKF4c0od
xJEKFCgi9M7p3c9/PhcBkfx9ICNsRAh9TMwzVKEzYKF4c0odxJEKFCgi9M7p3c9/PhcBkfx9ICNsRAh9TMwzVKEzYKF4c0odxJEKFCj0zundz38+FwGR/H0g
I2xECH1MzDNUoTNgoXhzSh3EkQoUKBIACgdbKr///+OoMqYCHQGQCSRAACL0zundz38+FwGR/H0gI2xECH1MzDNUoTNgoXhzSh3EkQoUKCL0zundz38+FwGR
/H0gI2xECH1MzDNUoTNgoXhzSh3EkQoUKCL0zundz38+FwGR/H0gI2xECH1MzDNUoTNgoXhzSh3EkQoUKCL0zundz38+FwGR/H0gI2xECH1MzDNUoTNgoXhz
Sh3EkQoUKCL0zundz38+FwGR/H0gI2xECH1MzDNUoTNgoXhzSh3EkQoUKCL0zundz38+FwGR/H0gI2xECH1MzDNUoTNgoXhzSh3EkQoUKCL0zundz38+FwGR
/H0gI2xECH1MzDNUoTNgoXhzSh3EkQoUKPTO6d3Pfz4XAZH8fSAjbEQIfUzMM1ShM2CheHNKHcSRChQoEgAKB1sqv///4yIyuAYdEZACSSSRAACK9L9dx49t
oefZAP8IuAMSfYwBl7izhEFybiHw0u1we+JSixHN9re8pJcIg8fwuE4ceVR5tqhNgLmJJf0VYVzLg2HI36g32nSa37cGFJfOnmqimFOqtZg2hCOvUTrHyrg8
dysC3bAsN/18d4rwlCJR72GdZaTtHY1RoqYyWedpPl8/YKNo8PpCIYiRgI72hk/hUb3ou9cM4lK910MeHAJWEhgcEH5jEhiSTdiWyKLdW0aTUOqC8RnWaBUs
kd8x6XkTMp63eEbENWUCbh/3/w7VLPoiX3LBHQ6Vj4u0WU3CxW3Rwm1itRwK8TmINP8tyecUwVq4OCIfs4FvKXwi/6EVilFXQLjrVA2ngZN6OfNIuwDxcVA2
E0O/K+8EII72hk/hUb3ou9cM4lK910MeHAJWEhgcEH5jEhiSTdiWyKLdW0aTUOqC8RnWaBUskd8x6XkTMp63eEbENWUCbh/3/w7VLPoiX3LBHQ6Vj4u0WU3C
xW3Rwm1itRwK8TmINP8tyecUwVq4OCIfs4FvKXwi/6EVilFXQLjrVA2ngZN6OfNIuwDxcVA2E0O/K+8EII72hk/hUb3ou9cM4lK910MeHAJWEhgcEH5jEhiS
TdiWyKLdW0aTUOqC8RnWaBUskd8x6XkTMp63eEbENWUCbh/3/w7VLPoiX3LBHQ6Vj4u0WU3CxW3Rwm1itRwK8TmINP8tyecUwVq4OCIfs4FvKXwi/6EVilFX
QLjrVA2ngZN6OfNIuwDxcVA2E0O/K+8EIDv2WGAACIJ/u8NBi9rkVlJMgiDq+bG/pWQqdl2Qat2QuY4Ilw+9nuh9orFWmYDvJeFZr1Lh958KGViiViw79lhg
AAiCf7vDQYva5FZSTIIg6vmxv6VkKnZdkGrdkLmOCJcPvZ7ofaKxVpmA7yXhWa9S4fefChlYolYsO/ZYYAAIgn+7w0GL2uRWUkyCIOr5sb+lZCp2XZBq3ZC5
jgiXD72e6H2isVaZgO8l4VmvUuH3nwoZWKJWLPZYYAAIgn+7w0GL2uRWUkyCIOr5sb+lZCp2XZBq3ZC5jgiXD72e6H2isVaZgO8l4VmvUuH3nwoZWKJWLBIA
CgdbKr///+MiMowGHRGQAkkkkQAAg/S/XcePbaHjr2R+99tsqrVx9A/iCCEdO5FW5OdKuugyrVBG3aIrusvrvzZMCbaD71+yP1WHdTm+8BkdkczMgcuvLrOr
UM1rDaZWvVS+caT1odGKccmfQUx29v37++mOROHZJKlCNSqfvQZQ71nQJ6xEGfshwP+nZ2lANBJwkESLxAk4cIf2hk/hUb3ou8+DoSrTruC92+egfxYy08XP
CJL+FM3M6M9yPok9DbqYlCKkPP3hEV9tzBpzG7J1uwvS7woU9SFWt4VG98NMqnYy4LNqCfL9dJVBHS8MGOzJgmZqvA7hkRHvvDn+pAB/XAOBNDC2KXTpBuiF
CGcLl5Y9EI7jOfQdbuoUeOlvLbXch/aGT+FRvei7z4OhKtOu4L3b56B/FjLTxc8Ikv4Uzczoz3I+iT0NupiUIqQ8/eERX23MGnMbsnW7C9LvChT1IVa3hUb3
w0yqdjLgs2oJ8v10lUEdLwwY7MmCZmq8DuGREe+8Of6kAH9cA4E0MLYpdOkG6IUIZwuXlj0QjuM59B1u6hR46W8ttdyH9oZP4VG96LvPg6Eq067gvdvnoH8W
MtPFzwiS/hTNzOjPcj6JPQ26mJQipDz94RFfbcwacxuydbsL0u8KFPUhVreFRvfDTKp2MuCzagny/XSVQR0vDBjsyYJmarwO4ZER77w5/qQAf1wDgTQwtil0
6QbohQhnC5eWPRCO4zn0HW7qFHjpby213Df0v16O7Jg7th/xiswLV/C/iByiHzWZsHnjzNCceBvyasFfxYKX/olg9mmwEIx3bRnvctshLEa9QDf0v16O7Jg7
th/xiswLV/C/iByiHzWZsHnjzNCceBvyasFfxYKX/olg9mmwEIx3bRnvctshLEa9QDf0v16O7Jg7th/xiswLV/C/iByiHzWZsHnjzNCceBvyasFfxYKX/olg
9mmwEIx3bRnvctshLEa9QPS/Xo7smDu2H/GKzAtX8L+IHKIfNZmweePM0Jx4G/JqwV/Fgpf+iWD2abAQjHdtGe9y2yEsRr1AEgAKB1sqv///4yIy4AMdAZAC
SSSRAAA59L9dqBwduJHSTw53g3nFyjZfSv2T+A4bVSasRtdQhBFj0w2xzcK/csoHNOvmQ6+8qJJWaSUlkrIsizn0v12oHB24kdJPDneDecXKNl9K/ZP4DhtV
JqxG11CEEWPTDbHNwr9yygc06+ZDr7yoklZpJSWSsiyLOfS/XagcHbiR0k8Od4N5xco2X0r9k/gOG1UmrEbXUIQRY9MNsc3Cv3LKBzTr5kOvvKiSVmklJZKy
LIs59L9dqBwduJHSTw53g3nFyjZfSv2T+A4bVSasRtdQhBFj0w2xzcK/csoHNOvmQ6+8qJJWaSUlkrIsizn0v12oHB24kdJPDneDecXKNl9K/ZP4DhtVJqxG
11CEEWPTDbHNwr9yygc06+ZDr7yoklZpJSWSsiyLOfS/XagcHbiR0k8Od4N5xco2X0r9k/gOG1UmrEbXUIQRY9MNsc3Cv3LKBzTr5kOvvKiSVmklJZKyLIs5
9L9dqBwduJHSTw53g3nFyjZfSv2T+A4bVSasRtdQhBFj0w2xzcK/csoHNOvmQ6+8qJJWaSUlkrIsi/S/XagcHbiR0k8Od4N5xco2X0r9k/gOG1UmrEbXUIQR
Y9MNsc3Cv3LKBzTr5kOvvKiSVmklJZKyLIsSAAoHWyq////jIjLwAh0BkAJJJJEAACv0uBro5qT+LYkE6kUKQUemjMjITiNrnw+8vvq+ui+tfVZur314v0yS
ENaEgCv0uBro5qT+LYkE6kUKQUemjMjITiNrnw+8vvq+ui+tfVZur314v0ySENaEgCv0uBro5qT+LYkE6kUKQUemjMjITiNrnw+8vvq+ui+tfVZur314v0yS
ENaEgCv0uBro5qT+LYkE6kUKQUemjMjITiNrnw+8vvq+ui+tfVZur314v0ySENaEgCv0uBro5qT+LYkE6kUKQUemjMjITiNrnw+8vvq+ui+tfVZur314v0yS
ENaEgCv0uBro5qT+LYkE6kUKQUemjMjITiNrnw+8vvq+ui+tfVZur314v0ySENaEgCv0uBro5qT+LYkE6kUKQUemjMjITiNrnw+8vvq+ui+tfVZur314v0yS
ENaEgPS4GujmpP4tiQTqRQpBR6aMyMhOI2ufD7y++r66L619Vm6vfXi/TJIQ1oSA""",
}

if __name__ == "__main__":
    main()
