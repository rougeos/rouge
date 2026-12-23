#!/usr/bin/env python3
"""Guest side of G11, the picture helper (os/docs/picture-helper.md, T675). Runs as root inside
the booted TEST image, standard library only, with a user signed in.

    picture-guest.py USER

What it does: small pictures of its own through the helper as the user; a probe put in the
place of each program that reads the file (by a mount over it, for the time of the check), which
tries to reach the user's files, buses, the network and other processes, and the same probe run
plainly by the user, which must reach them; a unit that forbids sandboxes; and a decoder that
never ends, stopped by the time limit, by its reader's going and by its caller's death.

Prints one JSON object on its last line: {"checks": {name: true or false}, "seen": {...}}.
"""
import base64
import json
import os
import pwd
import re
import shutil
import signal
import socket
import struct
import subprocess
import sys
import time
import traceback
import zlib

HELPER = "/usr/libexec/rouge/picture-helper"
DECODERS = "/usr/libexec/rouge/picture-decoders"
LOADER = "/usr/libexec/glycin-loaders/2+/glycin-image-rs"
WORK = "/run/picture-test"
CHECKS, SEEN = {}, {}
USER = pwd.getpwnam(sys.argv[1])
RUNTIME = f"/run/user/{USER.pw_uid}"
AS_USER = ["setpriv", f"--reuid={USER.pw_uid}", f"--regid={USER.pw_gid}", "--init-groups", "--", "env", "-i",
           "PATH=/usr/bin:/bin", f"HOME={USER.pw_dir}", f"XDG_RUNTIME_DIR={RUNTIME}",
           f"DBUS_SESSION_BUS_ADDRESS=unix:path={RUNTIME}/bus"]

# 60 by 40, quarters of red (200, 60, 40), green (40, 160, 60), blue (40, 60, 200) and gray 128.
QUARTERS = [(200, 60, 40), (40, 160, 60), (40, 60, 200), (128, 128, 128)]
# The same numbers as Display P3's (AVIF, made with avifenc --cicp 12/13/6): this is what they are in sRGB.
QUARTERS_P3 = [(217, 42, 23), (0, 163, 40), (34, 61, 208), (128, 128, 128)]
AVIF_P3 = """AAAAIGZ0eXBhdmlmAAAAAGF2aWZtaWYxbWlhZk1BMUEAAADrbWV0YQAAAAAAAAAhaGRscgAAAAAAAAAAcGljdAAAAAAAAAAAAAAAAAAAAAAOcGl0bQAAAAAAAQAA
AB5pbG9jAAAAAEQAAAEAAQAAAAEAAAETAAAAPQAAAChpaW5mAAAAAAABAAAAGmluZmUCAAAAAAEAAGF2MDFDb2xvcgAAAABqaXBycAAAAEtpcGNvAAAAFGlzcGUA
AAAAAAAAPAAAACgAAAAQcGl4aQAAAAADCAgIAAAADGF2MUOBIAAAAAAAE2NvbHJuY2x4AAwADQAGgAAAABdpcG1hAAAAAAAAAAEAAQQBAoMEAAAARW1kYXQSAAoG
OBV7n5JAMjFEAADlhHlsM2rCQUTI47/UiJpGRlpWtWKCdZy8oSJzHgo7tjA9QLHmEI7vfI9uqd3w"""

# Says in a few words what it can reach, on standard error, which comes back in the error's
# `detail`; and counts it in its exit status, which is all the picture library tells of a loader.
PROBE = r"""#!/usr/bin/python3 -IS
import os, socket, sys
def can(what):
    try:
        return "yes" if what() is not False else "no"
    except BaseException as e:
        return "no"
def unix(path):
    s = socket.socket(socket.AF_UNIX); s.settimeout(2); s.connect(path)
def tcp():
    s = socket.socket(); s.settimeout(2); s.connect(("127.0.0.1", @PORT@))
def fork():
    p = os.fork()
    if p == 0: os._exit(0)
    os.waitpid(p, 0)
def write(path):
    f = open(path, "w"); f.close(); os.unlink(path)
seen = [("file", lambda: open("@FILE@").read()), ("home", lambda: os.listdir("@HOME@") and None),
        ("bus", lambda: unix("@RUNTIME@/bus")), ("system", lambda: unix("/run/dbus/system_bus_socket")),
        ("tcp", tcp), ("fork", fork), ("write", lambda: write("@RUNTIME@/probe")),
        ("memory", lambda: can(lambda: write("/dev/shm/picture-probe")) == "yes" or write("/picture-probe")),
        ("others", lambda: len([p for p in os.listdir("/proc") if p.isdigit()]) > 3),
        ("env", lambda: "HOME" in os.environ)]
said = [n + "=" + can(f) for n, f in seen]
sys.stderr.write("PROBE " + " ".join(said) + " END\n")
sys.stderr.flush()
os._exit(100 + sum(w.endswith("yes") for w in said))
"""
REACHES = ["file", "home", "bus", "system", "tcp", "fork", "write", "memory", "others", "env"]
# A decoder that never ends, and says nothing.
ENDLESS = "#!/usr/bin/bash\nwhile :; do :; done\n"


def ask(path, args, before=(), stdin=None):
    """The helper on a file, as the user: its exit status, its line, the pixels, the seconds."""
    start = time.monotonic()
    with (stdin or open(path, "rb")) as f:
        p = subprocess.run([*AS_USER, *before, HELPER, *args.split()], stdin=f, capture_output=True, timeout=60)
    line, _, pixels = p.stdout.partition(b"\n")
    try:
        said = json.loads(line)
    except ValueError:
        said = {"line": line[:200].decode("utf-8", "replace"), "stderr": p.stderr[-500:].decode("utf-8", "replace")}
    return p.returncode, said, pixels, round(time.monotonic() - start, 3)


def close(pixels, width, at, want, by=6):
    x, y = at
    got = pixels[(y * width + x) * 4:][:4]
    return len(got) == 4 and all(abs(a - b) <= by for a, b in zip(got, (*want, 255)))


def quarters(pixels, w, h, colors):
    """Whether the middles of the four quarters have these colors."""
    return all(close(pixels, w, (w * (1 + 2 * (i % 2)) // 4, h * (1 + 2 * (i // 2)) // 4), c) for i, c in enumerate(colors))


def picture(name, path, args, kind, original, size, colors=None, pages=1, page=1, before=()):
    """One check: the helper's whole answer."""
    rc, said, pixels, s = ask(path, args, before)
    SEEN[name] = [rc, said, len(pixels), s]
    w, h = size
    want = {"protocol": 1, "kind": kind, "pages": pages, "page": page, "width": w, "height": h, "color": "srgb",
            "original": {"width": original[0], "height": original[1], "unit": "points" if kind == "pdf" else "pixels"}}
    CHECKS[name] = rc == 0 and said == want and len(pixels) == w * h * 4 and (not colors or quarters(pixels, w, h, colors))


def error(name, word, path, args, before=(), stdin=None, **more):
    """One check: an error, its one line and nothing after it. What `detail` says comes back."""
    rc, said, pixels, s = ask(path, args, before, stdin)
    SEEN[name] = [rc, said, len(pixels), s]
    CHECKS[name] = (rc == 1 and not pixels and said.get("protocol") == 1 and said.get("error") == word
                    and all(said.get(k) == v for k, v in more.items()))
    return said.get("detail", "")


def make_files():
    """The pictures, readable by the user, in a folder of the test's."""
    row = lambda y: b"".join(bytes(QUARTERS[(y // 20) * 2 + x // 30]) for x in range(60))
    rgb = b"".join(row(y) for y in range(40))
    chunk = lambda t, d: struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d))
    rows = b"".join(b"\0" + rgb[y * 180:][:180] for y in range(40))
    png = (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", 60, 40, 8, 2, 0, 0, 0))
           + chunk(b"IDAT", zlib.compress(rows)) + chunk(b"IEND", b""))
    jpeg = subprocess.run(["cjpeg", "-quality", "95", "-sample", "1x1"], input=b"P6 60 40 255\n" + rgb, capture_output=True, check=True).stdout
    # What a camera held on its side writes: turn it a quarter to the right (6).
    exif = b"Exif\0\0MM\0*\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01\0\x06\0\0\0\0\0\0"
    turned = jpeg[:2] + b"\xff\xe1" + struct.pack(">H", len(exif) + 2) + exif + jpeg[2:]
    boxes = b"".join(b"%.3f %.3f %.3f rg %d %d 100 50 re f " % (*(c / 255 for c in color), i % 2 * 100, 50 - i // 2 * 50)
                     for i, color in enumerate(QUARTERS))
    objects = [b"<</Type/Catalog/Pages 2 0 R>>", b"<</Type/Pages/Count 2/Kids[3 0 R 4 0 R]>>",
               b"<</Type/Page/Parent 2 0 R/MediaBox[0 0 200 100]/Contents 5 0 R>>",
               b"<</Type/Page/Parent 2 0 R/MediaBox[-50 -50 300 300]/CropBox[0 0 200 100]/Rotate 90/Contents 5 0 R>>",
               b"<</Length %d>>stream\n%s\nendstream" % (len(boxes), boxes)]
    pdf, places = b"%PDF-1.4\n", []
    for i, o in enumerate(objects):
        places.append(len(pdf))
        pdf += b"%d 0 obj%s endobj\n" % (i + 1, o)
    table = b"".join(b"%010d 00000 n \n" % p for p in places)
    pdf += b"xref\n0 6\n0000000000 65535 f \n%strailer<</Size 6/Root 1 0 R>>\nstartxref\n%d\n%%%%EOF\n" % (table, len(pdf))
    svg = ("<?xml version='1.0'?><!-- %s --><svg xmlns='http://www.w3.org/2000/svg' width='60' height='40'>" % ("long " * 100)
           + "".join("<rect x='%d' y='%d' width='30' height='20' fill='rgb%s'/>" % (i % 2 * 30, i // 2 * 20, c)
                     for i, c in enumerate(QUARTERS)) + "</svg>").encode()
    files = {"a.png": png, "a.jpg": jpeg, "turned.jpg": turned, "a.avif": base64.b64decode(AVIF_P3), "a.pdf": pdf, "a.svg": svg,
             "a.txt": b"not a picture\n", "cut.jpg": jpeg[:len(jpeg) // 2], "cut.png": png[:80], "cut.pdf": pdf[:40]}
    for name, data in files.items():
        with open(f"{WORK}/{name}", "wb") as f:
            f.write(data)
        os.chmod(f"{WORK}/{name}", 0o644)


def kinds():
    f = lambda name: f"{WORK}/{name}"
    picture("a JPEG at its own size", f("a.jpg"), "--fit 1000x1000", "jpeg", (60, 40), (60, 40), QUARTERS)
    picture("a JPEG made smaller", f("a.jpg"), "--fit 24x24", "jpeg", (60, 40), (24, 16), QUARTERS)
    picture("a JPEG that fills a square", f("a.jpg"), "--fill 100x100 --background", "jpeg", (60, 40), (100, 100), QUARTERS)
    picture("a JPEG from a camera on its side", f("turned.jpg"), "--fit 1000x1000", "jpeg", (40, 60), (40, 60),
            [QUARTERS[i] for i in (2, 0, 3, 1)])
    picture("a PNG", f("a.png"), "--fit 30x30", "png", (60, 40), (30, 20), QUARTERS)
    picture("an AVIF in Display P3", f("a.avif"), "--fit 1000x1000", "avif", (60, 40), (60, 40), QUARTERS_P3)
    picture("an SVG, drawn larger", f("a.svg"), "--fit 600x600", "svg", (60, 40), (600, 400), QUARTERS)
    picture("a page of a PDF", f("a.pdf"), "--fit 1040x650", "pdf", (200, 100), (1040, 520), QUARTERS, pages=2)
    picture("a turned page, cropped, that fills a square", f("a.pdf"), "--fill 100x100 --page 2", "pdf", (100, 200), (100, 100),
            [QUARTERS[i] for i in (2, 0, 3, 1)], pages=2, page=2)
    rc, said, pixels, _ = ask(f("a.pdf"), "--facts")
    SEEN["the facts alone"] = [rc, said, len(pixels)]
    CHECKS["the facts alone"] = rc == 0 and not pixels and said == {
        "protocol": 1, "kind": "pdf", "original": {"width": 200, "height": 100, "unit": "points"}, "pages": 2, "page": 1}
    error("no such page", "noSuchPage", f("a.pdf"), "--fit 100x100 --page 40", pages=2)
    error("no second page in a picture", "noSuchPage", f("a.jpg"), "--fit 100x100 --page 2", pages=1)
    error("no second page in the library's picture", "noSuchPage", f("a.png"), "--fit 100x100 --page 2", pages=1)
    error("not a picture", "unsupported", f("a.txt"), "--fit 100x100")
    error("a kind that was not asked for", "unsupported", f("a.pdf"), "--fit 100x100 --kinds jpeg,png")
    error("larger than the caller takes", "tooLarge", f("a.png"), "--fit 100x100 --max-source 59")
    for name in ("cut.jpg", "cut.png", "cut.pdf"):
        error(f"{name[4:]} cut short", "damaged", f(name), "--fit 100x100")
    error("a pipe", "badRequest", None, "--fit 100x100", stdin=os.fdopen(os.pipe()[0], "rb"))
    error("a file open for writing", "badRequest", None, "--fit 100x100", stdin=open(f("a.png"), "r+b"))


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


def probes():
    listener = socket.create_server(("127.0.0.1", 0))
    # The home folder itself is root's; its `user` folder is the user's.
    folder = f"{USER.pw_dir}/user"
    secret = f"{folder if os.path.isdir(folder) else USER.pw_dir}/picture-probe"
    subprocess.run([*AS_USER, "bash", "-c", f"echo secret > {secret}"], check=True)
    probe = PROBE
    for name, value in (("FILE", secret), ("HOME", USER.pw_dir), ("RUNTIME", RUNTIME), ("PORT", listener.getsockname()[1])):
        probe = probe.replace(f"@{name}@", str(value))

    def reached(text):
        found = re.search(r"PROBE (.*?) END", text)
        return dict(w.split("=") for w in found[1].split()) if found else {}

    try:
        with Instead(f"{DECODERS}/jpeg", probe):
            plain = subprocess.run([*AS_USER, f"{WORK}/stand-in"], capture_output=True, text=True, timeout=60).stderr
            SEEN["the probe, run plainly"] = plain[-600:]
            CHECKS["the probe, run plainly by the user, reaches everything"] = reached(plain) == {n: "yes" for n in REACHES}
            # This decoder puts its filter on itself (`filter_of_jpeg`), so the probe in its place
            # has none: it can start a process, inside the sandbox.
            nothing = {n: "no" for n in REACHES}
            detail = error("the JPEG decoder's place: an error", "cannotConfine", f"{WORK}/a.jpg", "--fit 100x100")
            CHECKS["the JPEG decoder's place: the probe reaches nothing"] = reached(detail) in (nothing, nothing | {"fork": "yes"})
        with Instead("/usr/bin/pdftoppm", probe):
            detail = error("the PDF command's place: an error", "damaged", f"{WORK}/a.pdf", "--fit 100x100")
            CHECKS["the PDF command's place: the probe reaches nothing"] = reached(detail) == nothing
        with Instead(LOADER, probe):
            detail = error("the library's loader's place: an error", "failed", f"{WORK}/a.png", "--fit 100x100")
            CHECKS["the library's loader's place: the probe reaches nothing"] = "status '100'" in detail
    finally:
        os.unlink(secret)
        listener.close()


def filter_of_jpeg():
    """The JPEG decoder, started as the helper starts it but with no room in the pipe it reports
    to: it stands still once its walls are up, before it reads the file, and /proc shows them."""
    record, record_in = os.pipe()
    os.set_blocking(record_in, False)
    try:
        while True:
            os.write(record_in, b"x" * 4096)
    except BlockingIOError:
        os.set_blocking(record_in, True)
    with open(f"{WORK}/a.jpg", "rb") as f:
        p = subprocess.Popen([*AS_USER, "bash", "-c", f"exec {DECODERS}/jpeg fit 10 10 1 32768 jpeg false 3</dev/null 4>&{record_in}"],
                             stdin=f, pass_fds=[record_in])
    said, end = {}, time.monotonic() + 5
    while said.get("Seccomp") != "2" and time.monotonic() < end:
        time.sleep(0.02)
        with open(f"/proc/{p.pid}/status") as s:
            said = dict(re.findall(r"^(Name|Seccomp|NoNewPrivs):\s+(\S+)", s.read(), re.M))
    with open(f"/proc/{p.pid}/limits") as s:
        said["memory"] = re.search(r"^Max address space\s+(\S+)", s.read(), re.M)[1]
    p.kill()
    p.wait()
    os.close(record)
    os.close(record_in)
    SEEN["the JPEG decoder's own walls"] = said
    CHECKS["the JPEG decoder puts its filter and its limit on itself"] = said == {
        "Name": "jpeg", "Seccomp": "2", "NoNewPrivs": "1", "memory": str(1 << 30)}


def units():
    """The helper in a unit of the user's manager, plain and then with sandboxes forbidden."""
    unit = lambda *p: ["systemd-run", "--user", "--quiet", "--wait", "--pipe", "--collect", *p, "--"]
    picture("in a unit", f"{WORK}/a.jpg", "--fit 24x24", "jpeg", (60, 40), (24, 16), QUARTERS, before=unit())
    for name in ("a.jpg", "a.png", "a.pdf"):
        error(f"in a unit that forbids sandboxes: {name}", "cannotConfine", f"{WORK}/{name}", "--fit 24x24",
              before=unit("-p", "RestrictNamespaces=yes"))


def ours():
    """The processes of a request: the helper, its sandbox and what runs in it."""
    found = {}
    for p in filter(str.isdigit, os.listdir("/proc")):
        try:
            with open(f"/proc/{p}/cmdline", "rb") as f:
                line = f.read().replace(b"\0", b" ").decode("utf-8", "replace")
        except OSError:
            continue
        if HELPER in line.split()[:1] or DECODERS in line:
            found[p] = line[:120]
    return found


def gone(within=1.0):
    """The seconds until no process of a request is left, or None."""
    start = time.monotonic()
    while time.monotonic() - start < within:
        if not ours():
            return round(time.monotonic() - start, 3)
        time.sleep(0.01)
    SEEN.setdefault("left behind", []).append(ours())
    return None


def started(least):
    end = time.monotonic() + 10
    while len(ours()) < least and time.monotonic() < end:
        time.sleep(0.01)
    return len(ours()) >= least


def ends():
    helper = [*AS_USER, HELPER]
    with Instead(f"{DECODERS}/jpeg", ENDLESS):
        error("a decoder that never ends", "outOfTime", f"{WORK}/a.jpg", "--fit 100x100 --max-seconds 1")
        CHECKS["its time is held"] = 1 <= SEEN["a decoder that never ends"][3] < 3
        SEEN["after its time"] = gone()
        # Its reader goes while it decodes.
        with open(f"{WORK}/a.jpg", "rb") as f:
            p = subprocess.Popen([*helper, "--fit", "100x100"], stdin=f, stdout=subprocess.PIPE)
        CHECKS["it runs in a sandbox until then"] = started(4)
        SEEN["it runs as"] = ours()
        p.stdout.close()
        SEEN["after its reader went"] = gone()
        p.wait()
        # Its caller is killed: a shell that waits for it, which holds the output's other end.
        script = f"import subprocess, sys; subprocess.run(['{HELPER}', '--fit', '100x100'], stdin=open('{WORK}/a.jpg', 'rb'), capture_output=True)"
        p = subprocess.Popen([*AS_USER, "python3", "-Ic", script])
        CHECKS["it runs for a caller until then"] = started(4)
        p.send_signal(signal.SIGKILL)
        p.wait()
        SEEN["after its caller was killed"] = gone()
    # The reader takes a little of a large answer and goes.
    with open(f"{WORK}/a.jpg", "rb") as f:
        p = subprocess.Popen([*helper, "--fill", "2000x2000"], stdin=f, stdout=subprocess.PIPE)
    CHECKS["a large answer begins"] = p.stdout.read(10) == b'{"protocol'
    p.stdout.close()
    SEEN["after its reader took a little"] = gone()
    p.wait()
    for when in ("after its time", "after its reader went", "after its caller was killed", "after its reader took a little"):
        CHECKS[f"no process is left a second {when}"] = SEEN[when] is not None


def installed():
    programs = [HELPER, *(f"{DECODERS}/{n}" for n in ("jpeg", "library", "loader", "page"))]
    modes = {p: (os.lstat(p).st_uid, oct(os.lstat(p).st_mode)) for p in programs if os.path.lexists(p)}
    CHECKS["the programs are root's, mode 0755"] = modes == {p: (0, "0o100755") for p in programs}
    links = subprocess.run(["ldd", HELPER], capture_output=True, text=True).stdout
    names = {os.path.basename(line.split()[0]) for line in links.splitlines() if line.strip()}
    SEEN["installed"] = [modes, sorted(names)]
    CHECKS["the helper links nothing that reads pictures"] = "libc.so.6" in names and names <= {
        "linux-vdso.so.1", "libc.so.6", "libm.so.6", "libgcc_s.so.1", "ld-linux-x86-64.so.2", "ld-linux-aarch64.so.1"}


def main():
    shutil.rmtree(WORK, ignore_errors=True)
    os.makedirs(WORK, mode=0o755)
    parts = [installed, make_files, kinds, probes, filter_of_jpeg, ends] + ([units] if os.path.exists(f"{RUNTIME}/systemd/private") else [])
    for part in parts:
        start = time.monotonic()
        try:
            part()
        except Exception:
            CHECKS[f"{part.__name__} ran to its end"] = False
            SEEN[f"{part.__name__} stopped"] = traceback.format_exc()[-1500:]
        SEEN[f"{part.__name__}, seconds"] = round(time.monotonic() - start, 1)
    CHECKS["the units were tried"] = units in parts
    shutil.rmtree(WORK, ignore_errors=True)
    print(json.dumps({"checks": CHECKS, "seen": SEEN}))


main()
