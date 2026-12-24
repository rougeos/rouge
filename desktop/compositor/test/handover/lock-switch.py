# T1360: the lock over a real change of terminals, on a virtual card. Not a part of the repository's checks.
import fcntl, importlib.util, json, mmap, os, re, socket, struct, sys, time
card, binary, trial = sys.argv[1:4]
spec = importlib.util.spec_from_file_location("trial", trial)
m = importlib.util.module_from_spec(spec)
spec.loader.exec_module(m)
COVER, bad = (15, 15, 18), []


def check(ok, what):
    print(("PASS " if ok else "FAIL ") + what, flush=True)
    if not ok:
        bad.append(what)


class Colors(m.Pictures):
    def black(self, fb):
        """What 240 points of it, none in its middle, are: "cover", or up to three colors."""
        about = bytearray(struct.pack("26I", fb, *[0] * 25))
        try:
            fcntl.ioctl(self.fd, 0xC06864CE, about)
            _, w, h, _, _, handle, _, _, _, pitch, *_ = struct.unpack("26I", about)
            got = bytearray(struct.pack("IIi", handle, os.O_CLOEXEC, -1))
            fcntl.ioctl(self.fd, 0xC00C642D, got)
            fcntl.ioctl(self.fd, 0x40086409, struct.pack("II", handle, 0))
            shared = struct.unpack("IIi", got)[2]
            try:
                with mmap.mmap(shared, pitch * h, mmap.MAP_SHARED, mmap.PROT_READ) as p:
                    c = {tuple(p[a:a + 3][::-1]) for y in range(16) for x in range(16) if not (6 <= x <= 9 and 6 <= y <= 9)
                         for a in [(y * h // 16 + h // 32) * pitch + (x * w // 16 + w // 32) * 4]}
            finally:
                os.close(shared)
            return "cover" if all(max(abs(a - b) for a, b in zip(q, COVER)) <= 1 for q in c) else str(sorted(c)[:3])
        except (OSError, ValueError) as e:
            return f"unread: {e}"


def ask(name, req):
    s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    s.settimeout(5)
    s.connect(f"/run/user/0/{name}.control")
    s.sendall((json.dumps(req) + "\n").encode())
    data = b""
    while not data.endswith(b"\n"):
        got = s.recv(65536)
        if not got:
            break
        data += got
    s.close()
    return json.loads(data)


def start(name, vt, options, permit=None):
    """On terminal vt, without going there; `permit`: the credential's text."""
    unit = f"rouge-lock-{name}"
    m.out("systemctl", "stop", unit)
    m.out("systemctl", "reset-failed", unit)
    log = f"{m.RUN}/{name}.log"
    m.put(log, "")
    props = ["Type=notify", "TimeoutStartSec=20", "RuntimeMaxSec=240", "User=root", "PAMName=login", f"TTYPath=/dev/tty{vt}", "StandardInput=tty-force",
             f"StandardOutput=append:{log}", f"StandardError=append:{log}", "CapabilityBoundingSet=", "TimeoutStopSec=5"]
    if permit is not None:
        props.append(f"SetCredential=permit:{permit}")
    env = ["XDG_SESSION_TYPE=wayland", "XDG_SESSION_CLASS=user", "LIBSEAT_BACKEND=logind", "NO_COLOR=1", "ROUGE_COMPOSITOR_LOG=info"]
    code, said = m.out("systemd-run", "--quiet", "--no-block", f"--unit={unit}", *(f"-p{p}" for p in props), *(f"--setenv={e}" for e in env), "/bin/sh", "-c",
                       f"PATH={m.RUN}/bin:$PATH; export PATH; exec {m.RUN}/bin/{name} --no-shell-folders --control --socket {name} --drm-device {card} {options}")
    ready = m.until(lambda: m.out("systemctl", "show", "--value", "-p", "ActiveState", unit)[1] == "active", 22, 0.05)
    if code or not ready:
        check(False, f"{name} is ready: {said}\n" + m.text(log)[-1500:])


def front(vt):
    m.order_vt(vt)
    return m.until(lambda: m.active_vt() == vt, 5)


def lock(name):
    return ask(name, {"cmd": "lock_state"})["lock"]


def settled(name, want, limit=3):
    m.until(lambda: all(lock(name)[k] == v for k, v in want.items()), limit, 0.02)
    s = lock(name)
    return all(s[k] == v for k, v in want.items()), s


def boot(s):
    return int((time.clock_gettime(time.CLOCK_BOOTTIME) + s) * 1e6)


os.makedirs(f"{m.RUN}/bin", exist_ok=True)
for n in ("one", "two"):
    os.symlink(binary, f"{m.RUN}/bin/{n}")
m.put(f"{m.RUN}/bin/systemctl", "#!/bin/sh\nexit 0\n")
os.chmod(f"{m.RUN}/bin/systemctl", 0o700)
back = m.active_vt()
start("one", 9, "--start open")
front(9)
time.sleep(1)
s = lock("one")
check(s["stage"] == "open" and s["in_front"], f"the one in front, started open: {s}")
STATE = f"/sys/kernel/debug/dri/{re.sub(r'[^0-9]', '', card)}/state"
watch = m.Watch(STATE, card)
watch.pictures = Colors(card)
watch.start()


def planes():
    """How many planes of the card show something: the pointer has one of its own."""
    return len(re.findall(r"^plane\[.*\n\tcrtc=(?!\(null\))", m.text(STATE), re.M))


def shown_since(t, name="two"):
    """The pictures of `name` that the card showed since t, each once in a row."""
    got = [x[1][6] for x in list(watch.seen) if x[0] >= t and x[1][1] and x[1][4] == name]
    return [g for i, g in enumerate(got) if not i or got[i - 1] != g]


def turn(what, permit, wait, want, order=None, away=False):
    """Two starts behind one, waits, and comes to the front."""
    front(9)
    start("two", 10, "", permit)
    s = lock("two")
    check(s["stage"] == "locked" and not s["in_front"] and s["shown"], f"{what}: behind, it is locked: {s}")
    if order:
        ask("two", order)
    time.sleep(wait)
    t = time.monotonic()
    front(10)
    ok, s = settled("two", {"stage": want, "in_front": True, "shown": want == "locked"})
    time.sleep(0.5)
    seen = shown_since(t)
    check(ok and not s["may_open"], f"{what}: in front for the first time: {want}: {s}")
    check(bool(seen) and ("cover" not in seen if want == "open" else seen == ["cover"]), f"{what}: what the card showed of it, from its first picture on: {seen}")


turn("a good permission", boot(30), 1, "open")
print("open, planes that show something:", planes())
for i in range(3):
    front(9)
    ok, s = settled("two", {"stage": "locked", "in_front": False, "shown": True})
    check(ok, f"another session in front ({i + 1}): locked: {s}")
    time.sleep(0.5)
    t = time.monotonic()
    front(10)
    ok, s = settled("two", {"stage": "locked", "in_front": True, "shown": True})
    time.sleep(0.5)
    seen = shown_since(t)
    check(ok and seen == ["cover"], f"back in front ({i + 1}): locked, and the card showed of it: {seen}: {s}")
check(planes() == 1, f"locked, one plane of the card shows something, so the pointer is in none: {planes()}")
r = ask("two", {"cmd": "unlock"})
check(not r["ok"] and lock("two")["stage"] == "locked", f"the control socket does not open it: {r}")
turn("one whose time has passed behind", boot(3), 5, "locked")
turn("none", "none", 0.2, "locked")
turn("no credential", None, 0.2, "locked")
turn("a good one, and an order to lock behind", boot(30), 0.5, "locked", {"cmd": "lock"})
# Started in front, as a session with no sign-in screen does.
for what, permit, want in (("a good permission", boot(30), "open"), ("none", "none", "locked")):
    m.out("systemctl", "stop", "rouge-lock-two")
    front(10)
    t = time.monotonic()
    start("two", 10, "", permit)
    ok, s = settled("two", {"stage": want, "in_front": True, "shown": want == "locked"})
    time.sleep(0.5)
    seen = shown_since(t)
    # Its screen is set up with a black picture first, as ever.
    seen = seen[1:] if seen[:1] == ["[(0, 0, 0)]"] else seen
    check(ok and bool(seen) and ("cover" not in seen if want == "open" else seen == ["cover"]), f"started in front, {what}: {want}, and the card showed of it: {seen}: {s}")
front(9)
s = lock("one")
check(s["stage"] == "open", f"the one that was started open is open after all of it: {s}")
print("the longest look between two reads of the card's state, ms:", round(max(g for _, g in watch.gaps) * 1000, 1))
print("the lock's lines of the last start:", *[l[-150:] for l in m.text(f"{m.RUN}/two.log").splitlines() if "lock" in l], sep="\n  ")
front(back)
for n in ("one", "two"):
    m.out("systemctl", "stop", f"rouge-lock-{n}")
print(f"{len(bad)} failing")
sys.exit(1 if bad else 0)
