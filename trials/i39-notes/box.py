"""Host side: one TEST machine, driven by its keyboard, pointer and screen (QMP) and a root shell."""
import base64, hashlib, json, os, re, secrets, shlex, socket, struct, subprocess, sys, time, zlib

HERE = os.path.dirname(os.path.abspath(__file__))
T0 = time.time()


def say(*a):
    print(f"[{time.time() - T0:6.1f}]", *a, flush=True)


class SshBox:
    """The mac-vm machine in MAC_VM_DIR."""

    def __init__(self, directory, port):
        self.qsock = f"{directory}/qmp.sock"
        self.args = ["ssh", "-p", str(port), "-i", f"{directory}/ssh/id_ed25519", "-o", "IdentitiesOnly=yes",
                     "-o", "StrictHostKeyChecking=accept-new", "-o", f"UserKnownHostsFile={directory}/known_hosts",
                     "-o", "LogLevel=ERROR", "root@127.0.0.1"]

    def run(self, cmd, timeout=120):
        r = subprocess.run(self.args + [cmd], capture_output=True, text=True, timeout=timeout, stdin=subprocess.DEVNULL)
        return r.returncode, r.stdout + r.stderr


class SerialBox:
    """A vmtest.VM (x86_64)."""

    def __init__(self, vm, qsock):
        self.vm, self.qsock = vm, qsock

    def run(self, cmd, timeout=120):
        rc, out = self.vm.run(cmd, timeout=timeout)
        return rc, out.replace("\r", "")


class Machine:
    def __init__(self, box, out, user="trial"):
        self.box, self.out, self.user = box, out, user
        self.size = "2G"
        self.pw = "Aa1-" + secrets.token_hex(8)
        os.makedirs(out, exist_ok=True)

    # -- shell
    def run(self, cmd, timeout=120):
        return self.box.run(cmd, timeout)

    def push(self, local, remote):
        data = base64.b64encode(zlib.compress(open(local, "rb").read(), 9)).decode()
        self.run(f": > {remote}.b64")
        for i in range(0, len(data), 2500):
            self.run(f"printf '%s' '{data[i:i + 2500]}' >> {remote}.b64")
        rc, out = self.run(f"python3 -c 'import base64,zlib,sys; p=sys.argv[1]; open(p,\"wb\").write(zlib.decompress(base64.b64decode(open(p+\".b64\").read())))' {remote} && chmod 755 {remote}")
        assert rc == 0, out

    def guest(self, *args, timeout=60, asuser=False):
        pre = f"{self.mgr} " if asuser else ""
        rc, out = self.run(f"{pre}python3 -I /run/i39/guest.py " + " ".join(shlex.quote(a) for a in args) + " 2>&1 | tail -1", timeout)
        try:
            return json.loads(out.strip().splitlines()[-1])
        except (ValueError, IndexError):
            return {"error": out.strip()[-400:]}

    # -- QMP
    def qmp(self, *commands):
        s = socket.socket(socket.AF_UNIX)
        s.settimeout(60)
        s.connect(self.box.qsock)
        f = s.makefile("rw")
        f.readline()
        for c in ({"execute": "qmp_capabilities"},) + commands:
            f.write(json.dumps(c) + "\n")
            f.flush()
            while True:
                r = json.loads(f.readline())
                if "return" in r or "error" in r:
                    break
            assert "error" not in r, r
            if c["execute"] == "input-send-event":
                time.sleep(0.025)
        f.close()
        s.close()

    def events(self, *groups):
        self.qmp(*({"execute": "input-send-event", "arguments": {"events": g}} for g in groups))

    @staticmethod
    def _key(code, down):
        return [{"type": "key", "data": {"down": down, "key": {"type": "qcode", "data": code}}}]

    def key(self, code, *mods, times=1):
        for _ in range(times):
            self.events(*[self._key(m, True) for m in mods], self._key(code, True), self._key(code, False),
                        *[self._key(m, False) for m in reversed(mods)])

    def type(self, text):
        names = {" ": "spc", "\n": "ret", "-": "minus", ".": "dot", ",": "comma"}
        groups = []
        for ch in text:
            code = names.get(ch, ch.lower())
            if ch.isupper():
                groups += [self._key("shift", True), self._key(code, True), self._key(code, False), self._key("shift", False)]
            else:
                groups += [self._key(code, True), self._key(code, False)]
        for i in range(0, len(groups), 40):
            self.events(*groups[i:i + 40])

    def move(self, x, y):
        self.events([{"type": "abs", "data": {"axis": a, "value": round(v * 32767 / (n - 1))}}
                     for a, v, n in (("x", x, 1280), ("y", y, 800))])

    def button(self, down, name="left"):
        self.events([{"type": "btn", "data": {"down": down, "button": name}}])

    def click(self, x, y):
        self.move(x, y)
        time.sleep(0.15)
        self.button(True)
        self.button(False)

    def wheel(self, x, y, notches):
        self.move(x, y)
        time.sleep(0.2)
        name = "wheel-down" if notches > 0 else "wheel-up"
        for _ in range(abs(notches)):
            self.button(True, name)
            self.button(False, name)
            time.sleep(0.15)

    def drag(self, x0, y0, x1, y1):
        self.move(x0, y0)
        time.sleep(0.4)
        self.button(True)
        for i in range(1, 11):
            self.move(x0 + (x1 - x0) * i / 10, y0 + (y1 - y0) * i / 10)
            time.sleep(0.08)
        self.button(False)

    def shot(self, name):
        ppm = os.path.abspath(f"{self.out}/{name}.ppm")
        self.qmp({"execute": "screendump", "arguments": {"filename": ppm}})
        for _ in range(50):
            if os.path.exists(ppm):
                break
            time.sleep(0.1)
        data = open(ppm, "rb").read()
        os.unlink(ppm)
        toks, pos = [], 0
        while len(toks) < 4:
            while data[pos] in b" \t\r\n":
                pos += 1
            start = pos
            while data[pos] not in b" \t\r\n":
                pos += 1
            toks.append(data[start:pos])
        w, h = int(toks[1]), int(toks[2])
        px = data[pos + 1:pos + 1 + w * h * 3]
        raw = b"".join(b"\0" + px[y * w * 3:(y + 1) * w * 3] for y in range(h))

        def chunk(t, b):
            return struct.pack(">I", len(b)) + t + b + struct.pack(">I", zlib.crc32(t + b) & 0xffffffff)
        with open(f"{self.out}/{name}.png", "wb") as f:
            f.write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0))
                    + chunk(b"IDAT", zlib.compress(raw, 6)) + chunk(b"IEND", b""))
        return w, h, px

    # -- the session
    def setup(self):
        say("machine:", self.run("uname -m; cat /usr/lib/rouge/kit/source-commit; . /etc/os-release; echo $IMAGE_VERSION $VERSION_ID")[1].strip().replace("\n", " "))
        self.run("mkdir -p /run/i39 && chmod 755 /run/i39")
        self.push(f"{HERE}/guest.py", "/run/i39/guest.py")

    def create(self):
        rc, out = self.run(f"NEWPASSWORD='{self.pw}' rouge-accounts create {self.user} --size {self.size} >/dev/null 2>&1", 300)
        say("account created rc", rc)
        _, o = self.run(f"id -u {self.user}; id -g {self.user}")
        self.uid, gid = o.split()[-2:]
        u = self.user
        self.mgr = (f"setpriv --reuid={self.uid} --regid={gid} --init-groups -- env -i PATH=/usr/bin:/bin HOME=/home/{u} "
                    f"XDG_RUNTIME_DIR=/run/user/{self.uid} DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/{self.uid}/bus LANG=en_US.UTF-8")

    def signin(self):
        rc, _ = self.run(f"PASSWORD='{self.pw}' rouge-accounts signin {self.user} >/dev/null 2>&1", 180)
        rc2, out = self.run(f"rouge-session start {self.user} 2>&1 | tail -3", 180)
        say("signin rc", rc, "session rc", rc2)
        self.wait(lambda: any(w["mapped"] for w in self.windows() if w["app"] == "com.rougeos.Tasks"), 90)
        time.sleep(5)

    def signout(self):
        rc, out = self.run(f"rouge-session stop {self.user} 2>&1 | tail -3", 180)
        rc2, out2 = self.run(f"rouge-accounts signout {self.user} 2>&1 | tail -3", 180)
        say("session stop rc", rc, "signout rc", rc2, "mounted:", self.run(f"findmnt -rn /home/{self.user} | wc -l")[1].strip())

    def windows(self):
        got = self.guest("windows", f"/run/user/{self.uid}")
        return got if isinstance(got, list) else []

    def window(self, app):
        return next((w for w in self.windows() if w["app"] == app and w["mapped"]), None)

    def wait(self, ok, seconds=30, every=1.0):
        end = time.time() + seconds
        while True:
            got = ok()
            if got or time.time() >= end:
                return got
            time.sleep(every)

    def sock(self, app):
        return f"/run/user/{self.uid}/app/{app}/inspect.sock"

    def launch(self, app, typed, seconds=90):
        self.run(f"{self.mgr} systemctl --user set-environment KIT_INSPECT={self.sock(app)}")
        self.key("spc", "meta_l")
        time.sleep(1)
        self.type(typed)
        time.sleep(1)
        self.key("ret")
        got = self.wait(lambda: self.window(app), seconds)
        if not got:
            self.shot("launch-failed")
            self.key("esc")
        self.run(f"{self.mgr} systemctl --user unset-environment KIT_INSPECT")
        self.wait(lambda: (self.window(app) or {}).get("focused"), 15)
        time.sleep(3)
        return self.window(app)

    def gone(self, app):
        return self.wait(lambda: self.window(app) is None and app not in self.run(f"{self.mgr} flatpak ps --columns=application 2>&1")[1], 30)

    def tree(self, app):
        got = self.guest("tree", self.sock(app))
        return got if isinstance(got, list) else []

    def node(self, app, node_id):
        return next((n for n in self.tree(app) if n["id"] == node_id), None)

    def value(self, app, node_id):
        return self.guest("value", self.sock(app), node_id)

    def center(self, app, node):
        w = self.window(app)
        x, y, wd, ht = node["bounds"]
        return w["x"] + x + wd / 2, w["y"] + y + ht / 2

    def press_node(self, app, node_id):
        n = self.node(app, node_id)
        assert n, f"no node {node_id}"
        self.click(*self.center(app, n))
        time.sleep(1)
