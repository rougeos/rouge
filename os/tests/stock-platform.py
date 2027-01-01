"""What DL1 checks on the stock Freedesktop Platform alone (tasks T1017, T245 and
T701; os/docs/app-delivery.md), loaded by os/tests/app-delivery-guest.py when
its `setup` was given --stock-platform:

- the Platform is Flathub's, its signature checked;
- every library that Node, the native module, the picture helper and its
  decoders link is in the Platform or in the framework's extension;
- the framework's own call for pictures (kit/packages/pictures/src/helper.ts,
  put beside this file as helper.ts) reads a JPEG, a PNG and an AVIF, and
  gives no pixels for a broken file or without its sandbox;
- it draws each of the two pages of a PDF with the extension's Poppler, and
  gives no pixels for a PDF cut short (T2647);
- an abort of the call while Poppler draws a page ends every program of the
  helper's within 2 s, and the next read succeeds (T2647);
- a probe in each decoder's place (as in os/tests/picture-guest.py) reaches
  nothing of the account, no bus and no network;
- Files under its trial's id shows the person's folder with a picture in it,
  and the framework's call reads that picture from the trial's sandbox. Files
  draws no thumbnail in its own window yet, so none is looked for.

The stand-in Platform has no Python and no flatpak-spawn of its own, so none of
this runs on it.
"""
import base64
import json
import os
import re
import shutil
import socket
import struct
import subprocess
import threading
import time
import zlib

g = None  # app-delivery-guest.py


def init(guest):
    global g
    g = guest


# 60 by 40, the four quarters, made with avifenc 1.3.0 (-q 100 -y 444).
AVIF = """AAAAIGZ0eXBhdmlmAAAAAGF2aWZtaWYxbWlhZk1BMUEAAADrbWV0YQAAAAAAAAAhaGRscgAAAAAAAAAAcGljdAAAAAAAAAAAAAAAAAAAAAAOcGl0bQAAAAAA
AQAAAB5pbG9jAAAAAEQAAAEAAQAAAAEAAAETAAAARwAAAChpaW5mAAAAAAABAAAAGmluZmUCAAAAAAEAAGF2MDFDb2xvcgAAAABqaXBycAAAAEtpcGNvAAAA
FGlzcGUAAAAAAAAAPAAAACgAAAAQcGl4aQAAAAADCAgIAAAADGF2MUOBIAAAAAAAE2NvbHJuY2x4AAEADQAGgAAAABdpcG1hAAAAAAAAAAEAAQQBAoMEAAAA
T21kYXQSAAoGOBV7nZJAMjtEAADX/g3QtUil3iM5NzAmf48Zj26Hr1iwXi3yoDFNdKlr1BX+LvwnE1FWutxeXfurFhIpqpJ8O28yGA=="""


def quarters_png(times=1):
    w, h = 60 * times, 40 * times
    row = lambda y: b"".join(bytes(g.QUARTERS[(y * 2 // h) * 2 + x * 2 // w]) for x in range(w))
    chunk = lambda t, d: struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d))
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0))
            + chunk(b"IDAT", zlib.compress(b"".join(b"\0" + row(y) for y in range(h)))) + chunk(b"IEND", b""))


def put(path, data, user=None, mode=0o644):
    with open(path, "wb") as f:
        f.write(data)
    os.chmod(path, mode)
    if user:
        shutil.chown(path, user.name)


def branch():
    return json.load(open(f"{g.WORK}/framework.json"))["platform"]


def location(u, ref):
    rc, out = u(f"flatpak info --user --show-location {ref}")
    if rc:
        raise RuntimeError(f"{ref} is not installed: {out}")
    return out.splitlines()[-1]


def in_app(u, script, timeout=300):
    """`script` in a sandbox of the TEST app."""
    path = f"{g.WORK}/in-app.sh"
    put(path, script.encode())
    return u(f"flatpak run --user --command=sh {g.APP} -c \"$(cat {path})\"", timeout=timeout)


def platform(u):
    """Which Platform it is, and that it is the one Flathub signed. Then what
    the programs link there, listed by the dynamic loader in the app's sandbox,
    and what the running app has mapped."""
    ref = f"org.freedesktop.Platform//{branch()}"
    _, info = u(f"flatpak info --user {ref}")
    g.note("the stock Platform", info)
    _, commit = u(f"flatpak info --user --show-commit {ref}")
    _, origin = u(f"flatpak info --user --show-origin {ref}")
    _, remote = u(f"flatpak remote-info --user --show-commit flathub {ref}")
    _, shown = u(f'ostree --repo="$FLATPAK_USER_DIR/repo" show --gpg-verify-remote=flathub {commit}')
    g.note("its commit's signature", "\n".join(shown.splitlines()[-4:]))
    f = u.source("flathub")
    g.note("installed runtimes, and the account's Flatpak folder",
           u('flatpak list --user --runtime --columns=ref,origin,size; du -sm "$FLATPAK_USER_DIR" | cut -f1')[1])
    g.checks["the Platform is Flathub's, its signature checked"] = (
        origin == "flathub" and commit == remote and "Good signature" in shown
        and f.get("gpg-verify") == "true" and f.get("gpg-verify-summary") == "true")

    _, out = in_app(u, r"""
for ld in /lib/ld-linux-aarch64.so.1 /lib64/ld-linux-x86-64.so.2; do [ -e $ld ] && break; done
for f in /app/lib/kit/bin/node /app/lib/kit/kit/kit_node_host.node /app/lib/kit/lib/libcares.so.2 \
         /app/lib/kit/libexec/rouge/picture-helper /app/lib/kit/libexec/rouge/picture-decoders/* \
         /usr/libexec/glycin-loaders/*/*; do
  echo "== $f"; $ld --list $f 2>&1; echo "rc=$?"
done
for f in /app/lib/kit/libexec/rouge/poppler/bin/* /app/lib/kit/libexec/rouge/poppler/lib/*; do
  echo "== $f"; LD_LIBRARY_PATH=/app/lib/kit/libexec/rouge/poppler/lib $ld --list $f 2>&1; echo "rc=$?"
done
""")
    files, missing, ours, elsewhere, current = [], [], {}, [], None
    for line in out.splitlines():
        line = line.strip()
        if line.startswith("== "):
            current = line[3:]
            files.append(current)
        elif "not found" in line or "error while loading" in line or re.fullmatch(r"rc=[1-9]\d*", line):
            missing.append(f"{current}: {line}")
        elif m := re.match(r"(\S+) => (\S+)", line) or re.match(r"()(/\S+) \(0x", line):
            path = m[2]
            if path.startswith("/app/"):
                ours.setdefault(os.path.basename(path), set()).add(current.rsplit("/", 1)[-1])
            elif not path.startswith(("/usr/", "/lib/", "/lib64/")):
                elsewhere.append(f"{current}: {line}")
    g.note("the programs whose libraries were listed", "\n".join(files))
    g.note("what comes from the extension, and for which program", {k: sorted(v) for k, v in ours.items()})
    g.note("missing", missing or "nothing")
    g.note("from anywhere else", elsewhere or "nothing")
    g.checks["every library of Node, the module, the helper and its decoders is in the Platform or the extension"] = (
        len(files) >= 11 and not missing and not elsewhere and set(ours) <= {"libcares.so.2", "libpoppler.so.166"})

    mapped = set()
    for words, pid in processes():
        if words[0] == "/app/lib/kit/bin/node" and "start" in words:
            with open(f"/proc/{pid}/maps") as maps:
                mapped |= {p[5] for line in maps if len(p := line.split(None, 5)) == 6 and ".so" in p[5]}
    # The files that are libraries, not the loader's cache of their names.
    mapped = sorted(p.strip() for p in mapped if re.search(r"\.so(\.[0-9]+)*$", p.strip()))
    other = [p for p in mapped if not p.startswith(("/usr/", "/app/"))]
    g.note(f"libraries the running app has loaded: {len(mapped)}; from the extension",
           [p for p in mapped if p.startswith("/app/")])
    g.note("loaded from anywhere else", other or "nothing")
    g.checks["and so is every library the running app has loaded"] = len(mapped) >= 10 and not other


def processes():
    for p in os.listdir("/proc"):
        if p.isdigit():
            try:
                words = open(f"/proc/{p}/cmdline", "rb").read().decode(errors="replace").split("\0")
            except OSError:
                continue
            yield words, p


# Run by the extension's Node in an app's sandbox. askHelper and helperInFlatpak
# are the framework's: readPicture is these two and the picture made of the pixels.
READ = r"""
import { open } from "node:fs/promises";
import { askHelper, helperInFlatpak } from "./helper.ts";
const HELPER = "/app/lib/kit/libexec/rouge/picture-helper";
const read = async (name, helper, page) => {
  const file = await open(new URL(name, import.meta.url), "r");
  const why = [];
  const { pixels, ...said } = await askHelper(helper, {
    file, size: { width: 30, height: 30 }, fit: "contain", formats: ["jpeg", "png", "avif", "pdf"], page,
    isBackground: false, signal: new AbortController().signal,
  }, (...words) => why.push(words.join(" ")));
  await file.close();
  if (!pixels) return { ...said, why, bytes: 0 };
  const { width, height, rgba } = pixels;
  const middle = i => Array.from(rgba.slice(((Math.floor(height * (i < 2 ? 0.25 : 0.75))) * width + Math.floor(width * (i % 2 ? 0.75 : 0.25))) * 4).slice(0, 4));
  return { ...said, why, bytes: rgba.length, size: [width, height], colors: [0, 1, 2, 3].map(middle) };
};
const right = helperInFlatpak(HELPER);
"""
CALL = READ + r"""
console.log("said=" + JSON.stringify({
  jpeg: await read("./a.jpeg", right),
  png: await read("./a.png", right),
  avif: await read("./a.avif", right),
  broken: await read("./broken.png", right),
  pdf: await read("./a.pdf", right),
  second: await read("./a.pdf", right, 2),
  cut: await read("./cut.pdf", right),
  // A sub-sandbox that was not asked for without a network: it has the app's.
  "with a network": await read("./a.png", { command: ["/usr/bin/flatpak-spawn", "--sandbox", "--directory=/", HELPER, "--in-flatpak"], isInFlatpak: true }),
  // No sub-sandbox at all: the helper in the app's own.
  "in the app's own sandbox": await read("./a.png", { command: [HELPER, "--in-flatpak"], isInFlatpak: false }),
}));
"""


# An abort while Poppler draws: the call closes the helper's output and sends nothing
# (kit/packages/pictures/src/helper.ts). `go` is written when pdftoppm has been seen.
CANCEL = READ + r"""
import { existsSync } from "node:fs";
const abort = new AbortController();
const file = await open(new URL("./slow.pdf", import.meta.url), "r");
const reading = askHelper(right, {
  file, size: { width: 4000, height: 4000 }, fit: "contain", formats: ["pdf"], isBackground: false, signal: abort.signal,
}, () => {});
while (!existsSync(new URL("./go", import.meta.url))) await new Promise(done => setTimeout(done, 20));
abort.abort();
const first = (await reading).kind;
await file.close();
console.log("said=" + JSON.stringify({ first, next: await read("./a.pdf", right, 2) }));
"""


def slow_pdf(fills=200):
    """A page that takes long to draw, far over the helper's 10 s: see-through fills of the whole page."""
    draw = zlib.compress(b"/A gs " + b"".join(b"%.2f 0.5 0.5 rg 0 0 600 400 re f " % (i % 100 / 100) for i in range(fills)))
    objects = [b"<</Type/Catalog/Pages 2 0 R>>", b"<</Type/Pages/Count 1/Kids[3 0 R]>>",
               b"<</Type/Page/Parent 2 0 R/MediaBox[0 0 600 400]/Contents 4 0 R/Resources<</ExtGState<</A<</ca 0.5>>>>>>>>",
               b"<</Length %d/Filter/FlateDecode>>stream\n%s\nendstream" % (len(draw), draw)]
    pdf, places = b"%PDF-1.4\n", []
    for n, body in enumerate(objects):
        places.append(len(pdf))
        pdf += b"%d 0 obj%s endobj\n" % (n + 1, body)
    table = b"".join(b"%010d 00000 n \n" % p for p in places)
    return pdf + (b"xref\n0 %d\n0000000000 65535 f \n%strailer<</Size %d/Root 1 0 R>>\nstartxref\n%d\n%%%%EOF\n"
                  % (len(places) + 1, table, len(places) + 1, len(pdf)))


def cancel(u, folder):
    """Seen from outside the sandbox, in the machine's list of processes."""
    ours = lambda: [w[0] for w, _ in processes() if "/libexec/rouge/" in w[0]]
    drawing = lambda: any(w.endswith("/poppler/bin/pdftoppm") for w in ours())

    def seen(what, seconds):
        end = time.monotonic() + seconds
        while not what() and time.monotonic() < end:
            time.sleep(0.02)
        return what()

    put(f"{folder}/slow.pdf", slow_pdf(), u)
    put(f"{folder}/cancel.mjs", CANCEL.encode(), u)
    said = {}
    reader = threading.Thread(target=lambda: said.update(call(u, g.APP, f"{folder}/cancel.mjs", "a read of a slow page, aborted")))
    reader.start()
    started = seen(drawing, 30)
    g.checks["before the abort, pdftoppm is drawing the page"] = started and drawing()
    put(f"{folder}/go", b"", u)
    gone = seen(lambda: not ours(), 2)
    g.note("the helper's programs 2 s after the abort", ours() or "none")
    g.checks["within 2 s of the abort, the helper, page and pdftoppm are all gone"] = started and gone
    reader.join()
    g.checks["the aborted read says canceled, and the next read, page 2 of another PDF, succeeds"] = (
        said.get("first") == "canceled" and said.get("next", {}).get("kind") == "pixels" and said["next"].get("page") == 2)


def call(u, app, script, title, options=""):
    """What `script` says, run by the extension's Node in a sandbox of `app`."""
    t = time.time()
    rc, out = u(f"flatpak run --user {options} --command=/app/lib/kit/bin/node {app} {script} 2>&1")
    g.note(f"{title} (rc {rc}, {time.time() - t:.1f} s)", out)
    return next((json.loads(line[5:]) for line in out.splitlines() if line.startswith("said=")), {})


def is_right(a, kind):
    return (a.get("kind") == "pixels" and a.get("format") == kind and a.get("size") == [30, 20] and a.get("bytes") == 30 * 20 * 4
            and all(abs(x - y) <= 6 for got, want in zip(a["colors"], g.QUARTERS) for x, y in zip(got, (*want, 255))))


def pictures(u):
    folder = f"{u.home}/apps/{g.APP}/data/stock"
    u(f"mkdir -p {folder}")
    rgb = b"".join(bytes(g.QUARTERS[y // 20 * 2 + x // 30]) for y in range(40) for x in range(60))
    png = quarters_png()
    jpeg = subprocess.run(["cjpeg", "-quality", "95", "-sample", "1x1"], input=b"P6 60 40 255\n" + rgb,
                          capture_output=True, check=True).stdout
    pdf = g.quarters_pdf()
    for name, data in (("a.jpeg", jpeg), ("a.png", png), ("a.avif", base64.b64decode(AVIF)), ("broken.png", png[:80]),
                       ("a.pdf", pdf), ("cut.pdf", pdf[:40]),
                       ("call.mjs", CALL.encode()), ("helper.ts", open("/run/apprepo/helper.ts", "rb").read())):
        put(f"{folder}/{name}", data, u)
    said = call(u, g.APP, f"{folder}/call.mjs", "the framework's call, run by the extension's Node in the app")
    for name, kind in (("jpeg", "JPEG"), ("png", "PNG"), ("avif", "AVIF")):
        a = said.get(name, {})
        g.checks[f"the framework's call reads a {kind}: its size and its pixels"] = (
            is_right(a, name) and a.get("original") == {"width": 60, "height": 40, "unit": "pixels"})
    broken = said.get("broken", {})
    g.checks["and gives an error and no pixels for a broken file"] = broken.get("kind") == "damaged" and broken.get("bytes") == 0
    for name, page, colors in (("pdf", 1, g.QUARTERS), ("second", 2, g.QUARTERS[::-1])):
        a = said.get(name, {})
        g.checks[f"the framework's call reads page {page} of a PDF of two"] = (
            a.get("kind") == "pixels" and a.get("format") == "pdf" and (a.get("page"), a.get("pages"), a.get("size")) == (page, 2, [30, 20])
            and all(abs(x - y) <= 6 for got, want in zip(a.get("colors", []), colors) for x, y in zip(got, (*want, 255))))
    cut = said.get("cut", {})
    g.checks["and gives an error and no pixels for a PDF cut short"] = cut.get("kind") == "damaged" and cut.get("bytes") == 0
    # The TEST app has no network, so neither has a sub-sandbox of it: given
    # one, the sub-sandbox that did not ask for none has it too.
    netted = call(u, g.APP, f"{folder}/call.mjs", "the same, the app given a network", "--share=network")
    refused = lambda a: a.get("kind") == "failed" and a.get("bytes") == 0 and "cannotConfine" in " ".join(a.get("why", []))
    g.checks["in a sub-sandbox with a network, the helper gives an error and no pixels"] = refused(netted.get("with a network", {}))
    g.checks["and the framework's call asks for none: from an app with a network it reads"] = is_right(netted.get("png", {}), "png")
    g.checks["in the app's own sandbox, the helper gives an error and no pixels"] = refused(said.get("in the app's own sandbox", {}))
    cancel(u, folder)
    probes(u, folder)
    u(f"rm -rf {folder}")


# os/tests/picture-guest.py's probe, told where to reach: it says in a few words
# what it can, on standard error, and counts it in its exit status.
PROBE = r"""#!/usr/bin/python3 -IS
import os, resource, socket, sys
def can(what):
    try:
        return "yes" if what() is not False else "no"
    except BaseException as e:
        return "no"
def unix(*paths):
    for path in paths:
        try:
            s = socket.socket(socket.AF_UNIX); s.settimeout(2); s.connect(path)
            return True
        except OSError:
            pass
    return False
def tcp():
    s = socket.socket(); s.settimeout(2); s.connect(("127.0.0.1", @PORT@))
def fork():
    p = os.fork()
    if p == 0: os._exit(0)
    os.waitpid(p, 0)
def write(path):
    f = open(path, "w"); f.close(); os.unlink(path)
seen = [("file", lambda: open("@DATA@/probe-secret").read()), ("account", lambda: open("@USER@/probe-account").read()),
        ("home", lambda: any(files for _, _, files in os.walk("@HOME@"))),
        ("bus", lambda: unix("@RUNTIME@/bus", "/run/flatpak/bus")), ("system", lambda: unix("/run/dbus/system_bus_socket")),
        ("tcp", tcp), ("fork", fork), ("write", lambda: write("@DATA@/probe-written")),
        ("memory", lambda: can(lambda: write("/dev/shm/picture-probe")) == "yes" or write("/picture-probe")),
        ("others", lambda: len([p for p in os.listdir("/proc") if p.isdigit()]) > 3),
        ("env", lambda: "HOME" in os.environ),
        ("limits", lambda: resource.prlimit(os.getpid(), resource.RLIMIT_CPU) and None)]
said = [n + "=" + can(f) for n, f in seen]
sys.stderr.write("PROBE " + " ".join(said) + " END\n")
sys.stderr.flush()
os._exit(100 + sum(w.endswith("yes") for w in said))
"""
# What must be out of reach: the account's files, the buses and the network.
KEPT_OUT = ("file", "account", "home", "bus", "system", "tcp", "write")


def reached(text):
    found = re.search(r"PROBE (.*?) END", text)
    return dict(w.split("=") for w in found[1].split()) if found else {}


def probes(u, folder):
    data, user = f"{u.home}/apps/{g.APP}/data", f"{u.home}/files"
    u(f"echo secret > {data}/probe-secret; echo secret > {user}/probe-account")
    probe = PROBE
    for name, value in (("DATA", data), ("USER", user), ("HOME", u.home), ("PORT", g.PORT),
                        ("RUNTIME", f"/run/user/{os.stat(u.home + '/files').st_uid}")):
        probe = probe.replace(f"@{name}@", str(value))
    stand_in = f"{g.WORK}/probe"
    put(stand_in, probe.encode(), mode=0o755)
    put(f"{folder}/probe.py", probe.encode(), u)
    # The controls: what a probe that is kept from nothing says.
    _, plain = u(f"python3 -I {stand_in} 2>&1; true")
    _, app = u(f"flatpak run --user --share=network --command=python3 {g.APP} {folder}/probe.py 2>&1; true")
    g.note("the probe, run plainly by the user", plain)
    g.note("the probe in the app's own sandbox, given a network", app)
    g.checks["the probe, run plainly by the user, reaches the files, the buses and the network"] = all(
        reached(plain).get(n) == "yes" for n in KEPT_OUT)
    g.checks["and in the app's own sandbox it reaches the app's files, the session bus and the network"] = all(
        reached(app).get(n) == "yes" for n in ("file", "home", "bus", "tcp", "write"))

    framework = json.load(open(f"{g.WORK}/framework.json"))["ref"]
    decoders = f"{location(u, framework)}/files/libexec/rouge/picture-decoders"
    loaders = f"{location(u, f'org.freedesktop.Platform//{branch()}')}/files/libexec/glycin-loaders/2+"
    for title, program, name in (("the JPEG decoder", f"{decoders}/jpeg", "a.jpeg"),
                                 ("Poppler's pdftoppm", f"{decoders}/../poppler/bin/pdftoppm", "a.pdf"),
                                 ("the library's calling side", f"{decoders}/library", "a.png"),
                                 ("the Platform's picture loader", f"{loaders}/glycin-image-rs", "a.png")):
        subprocess.run(["mount", "--bind", stand_in, program], check=True)
        try:
            _, out = in_app(u, f"/usr/bin/flatpak-spawn --sandbox --no-network --directory=/ {g.HELPER} --in-flatpak --fit 30x30 "
                               f"< {folder}/{name}; echo; echo rc=$?")
        finally:
            subprocess.run(["umount", program], check=True)
        g.note(f"a probe in the place of {title}", out)
        line = next((x for x in out.splitlines() if x.startswith("{")), "{}")
        said = json.loads(line)
        if "loader" in title:
            # The library passes on the exit status alone: 100 and one for each thing reached.
            ok = "status '100'" in said.get("detail", "")
        else:
            seen = reached(said.get("detail", ""))
            ok = bool(seen) and all(seen.get(n) == "no" for n in KEPT_OUT)
        g.checks[f"in the place of {title}, a probe reaches nothing of the account, no bus and no network"] = (
            ok and "error" in said)
    u(f"rm -f {data}/probe-secret {user}/probe-account")


# As the user: the compositor's picture of the screen, into a file.
TAKE = """import json, os, socket, sys
rt = os.environ["XDG_RUNTIME_DIR"]
n = sorted(x for x in os.listdir(rt) if x.startswith("wayland-") and x.endswith(".control"))[0]
s = socket.socket(socket.AF_UNIX); s.settimeout(30); s.connect(os.path.join(rt, n))
s.sendall(b'{"cmd":"picture"}\\n')
f = s.makefile("rb")
open(sys.argv[1], "wb").write(f.read(json.loads(f.readline())["bytes"]))
"""


def trial(user):
    """Files under its trial's id (os/elements/delivery/files-trial.bst) with a
    picture in the person's folder: its window opens, and from its own sandbox,
    with the permissions it has, the framework's call reads the picture. A
    picture of the screen is kept for a person to look at. Nothing is pressed."""
    u = g.User(user)
    app, home = g.TRIAL, f"{u.home}/files"
    if u.installed(app) is None:
        g.note("published for this test, signed with both keys", g.publish("/run/apprepo/tests", "a", "b"))
        rc, out = u(f"flatpak install --user -y --noninteractive {g.NAME} {app}", timeout=600)
        g.note(f"the trial's install (rc {rc})", out)
    g.checks["the trial is installed"] = u.installed(app) is not None
    g.note("the trial's permissions", u(f"flatpak info --user --show-permissions {app}")[1])
    g.note("the image's override for all apps", u("cat /var/lib/flatpak/overrides/global")[1])
    folder = f"{home}/stock-call"
    u(f"mkdir -p {folder}")
    for name, data in (("a.png", quarters_png()), ("helper.ts", open("/run/apprepo/helper.ts", "rb").read()),
                       ("call.mjs", (READ + 'console.log("said=" + JSON.stringify({ png: await read("./a.png", right) }));\n').encode())):
        put(f"{folder}/{name}", data, u)
    put(f"{home}/aaa-picture.png", quarters_png(10), u)
    # No other window may lie over its own.
    u(f"flatpak kill {g.APP}; flatpak kill {app}; systemctl --user stop 'app-com.rougeos.*.service'")
    u.background("stock-trial", f"exec flatpak run --user {app}")

    def window():
        return (u.windows() or []).count(app) == 1

    for _ in range(60):
        if window():
            break
        time.sleep(1)
    g.checks["the trial's window opens"] = window()
    if not window():
        g.note("the trial's journal", u.direct("journalctl", "--user", "-o", "cat", "--no-pager", "-n", "40")[1])
    time.sleep(5)
    path = f"/run/user/{os.stat(home).st_uid}/files-trial.png"
    u.direct("python3", "-c", TAKE, path)
    if os.path.exists(path):
        shutil.copy(path, f"{g.WORK}/files-trial.png")
    said = call(u, app, f"{folder}/call.mjs", "the framework's call, in the trial's sandbox")
    g.checks["from the trial's sandbox the framework's call reads a picture in the person's folder"] = is_right(said.get("png", {}), "png")
    u(f"flatpak kill {app}; rm -rf {folder} {home}/aaa-picture.png")
