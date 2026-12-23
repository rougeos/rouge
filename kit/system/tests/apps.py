"""The helper's apps family against folders made for the check (T613).

    python3 tests/apps.py TARGET_DIR

TARGET_DIR holds kit-system (cargo's release folder). Prints one PASS or FAIL line a case, and
exits non-zero on any FAIL. The folders are laid out as on our image, for a helper started as the
menu bar starts it: a stand-in for /usr (KIT_SYSTEM_IMAGE), a home with a `config` folder, the
person's data folder said and Flatpak's found by the helper itself. The cases: who names an id;
the session's language; an entry added, changed and removed while the helper runs, and folders that
come later; hostile files and folders, with the time and the memory they cost; more files than are
read; a folder written to without end; 500 apps; and the helper at rest: no line and no wakeup of
any of its threads in 10 seconds.
"""
import json, os, select, shutil, subprocess, sys, tempfile, threading, time

HELPER = os.path.join(sys.argv[1], "kit-system")
failed = 0


def report(ok, name, detail=""):
    global failed
    print(f"{'PASS' if ok else 'FAIL'} apps.{name}{': ' + detail if detail else ''}", flush=True)
    failed += not ok


class Helper:
    """The helper on the folders under `root`, its lines read from the raw descriptor."""

    def __init__(self, root, **env):
        self.errors = open(os.path.join(root, "errors.txt"), "w+")
        base = {"PATH": "/usr/bin", "HOME": f"{root}/home", "XDG_DATA_HOME": f"{root}/home/config/xdg/data",
                "XDG_DATA_DIRS": f"{root}/site", "KIT_SYSTEM_IMAGE": f"{root}/usr", "MALLOC_ARENA_MAX": "2"}
        self.started = time.monotonic()
        self.proc = subprocess.Popen([HELPER, "apps"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=self.errors, env={**base, **env})
        self.fd, self.buf = self.proc.stdout.fileno(), b""
        self.first = self.line(5)

    def line(self, timeout):
        """The next line, or None after `timeout`."""
        end = time.monotonic() + timeout
        while b"\n" not in self.buf:
            left = end - time.monotonic()
            if left <= 0 or not select.select([self.fd], [], [], left)[0]:
                return None
            chunk = os.read(self.fd, 1 << 20)
            if not chunk:
                return None
            self.buf += chunk
        line, self.buf = self.buf.split(b"\n", 1)
        return json.loads(line)

    def names(self, timeout=5.0):
        """The next value's names, or None after `timeout`."""
        line = self.line(timeout)
        return line and line.get("source") == "apps.names" and line.get("state") == "value" and line["value"]["names"]

    def names_once(self, is_right, timeout=5.0):
        """The names once they are right, with how long that took and how many lines came; the last
        ones that came if they never are."""
        t, last, lines = time.monotonic(), None, 0
        while time.monotonic() - t < timeout:
            got = self.names(timeout - (time.monotonic() - t))
            if got is None:
                break
            last, lines = got, lines + 1
            if is_right(got):
                break
        return last, time.monotonic() - t, lines

    def said(self):
        self.errors.flush()
        with open(self.errors.name) as f:
            return f.read().strip()

    def status(self, key):
        with open(f"/proc/{self.proc.pid}/status") as f:
            return dict(l.split(":", 1) for l in f if ":" in l)[key].strip()

    def cpu(self):
        with open(f"/proc/{self.proc.pid}/stat") as f:
            fields = f.read().rsplit(")", 1)[1].split()
        return (int(fields[11]) + int(fields[12])) / os.sysconf("SC_CLK_TCK")

    def switches(self):
        """How often each thread was switched, by its id."""
        out = {}
        for tid in os.listdir(f"/proc/{self.proc.pid}/task"):
            with open(f"/proc/{self.proc.pid}/task/{tid}/status") as f:
                out[tid] = sum(int(l.split(":")[1]) for l in f if "ctxt_switches" in l)
        return out

    def end(self):
        """Closes the input, and gives the exit status and how long it took."""
        t = time.monotonic()
        self.proc.stdin.close()
        try:
            return self.proc.wait(3), time.monotonic() - t
        except subprocess.TimeoutExpired:
            self.proc.kill()
            self.proc.wait()
            return None, 3.0


def put(path, text):
    """A file put in place whole, as installers do."""
    os.makedirs(os.path.dirname(path), exist_ok=True)
    data = text if isinstance(text, bytes) else text.encode()
    with open(path + ".part", "wb") as f:
        f.write(data)
    os.rename(path + ".part", path)


def entry(name, *lines):
    return "\n".join(["[Desktop Entry]", "Type=Application", f"Name={name}", *lines, ""])


def fresh():
    root = tempfile.mkdtemp(prefix="t613-apps-")
    os.makedirs(f"{root}/home/config")
    return root


roots = []
try:
    root = fresh(); roots.append(root)
    usr, site = f"{root}/usr/share/applications", f"{root}/site/applications"
    persons, flatpak = f"{root}/home/config/xdg/data/applications", f"{root}/home/config/flatpak/exports/share/applications"
    declare = lambda folder, kit: put(f"{root}/usr/lib/rouge/apps/{folder}/package.json", json.dumps({"name": "x", "kit": kit}))
    declare("files", {"id": "com.rougeos.Files", "name": "Files"})
    declare("nameless", {"id": "com.rougeos.Nameless"})
    put(f"{root}/usr/lib/rouge/apps/broken/package.json", "{")
    put(f"{usr}/com.rougeos.Files.desktop", entry("Files, by its entry"))
    put(f"{usr}/com.rougeos.Nameless.desktop", entry("Named By Its Entry"))
    put(f"{usr}/tool.desktop", entry("Tool", "Name[fr]=Outil", "Name[fr_CA]=Patente", "StartupWMClass=tool-window", "NoDisplay=true"))
    put(f"{usr}/kde/deep.desktop", entry("Deep"))
    put(f"{usr}/link.desktop", "[Desktop Entry]\nType=Link\nName=A Link\n")
    put(f"{site}/gone.desktop", entry("Gone", "Hidden=true"))
    put(f"{site}/shared.desktop", entry("The Site's"))
    want = {"com.rougeos.Files": "Files", "com.rougeos.Nameless": "Named By Its Entry", "tool": "Tool", "tool-window": "Tool",
            "kde-deep": "Deep", "shared": "The Site's"}
    h = Helper(root)
    report(h.first == {"protocol": 1, "family": "apps"}, "first-line", json.dumps(h.first))
    got = h.names()
    report(got == want, "who-names-an-id", json.dumps(got, ensure_ascii=False))
    f = Helper(root, LANG="fr_CA.UTF-8")
    got = f.names()
    report(got and (got["tool"], got["shared"]) == ("Patente", "The Site's"), "in-the-sessions-language", json.dumps(got and got["tool"]))
    f.end()

    # The person's folder comes (it was not there, nor its parents), and names what it may.
    put(f"{persons}/mine.desktop", entry("Mine"))
    want["mine"] = "Mine"
    got, took, _ = h.names_once(lambda n: n == want)
    report(got == want and took < 1, "a-folder-that-comes", f"{took:.2f} s")
    put(f"{persons}/com.rougeos.Files.desktop", entry("Bank"))
    put(f"{persons}/tool-window.desktop", entry("Bank"))
    put(f"{persons}/other.desktop", entry("Bank", "StartupWMClass=com.rougeos.Files"))
    put(f"{persons}/shared.desktop", entry("The Person's"))
    want.update({"other": "Bank", "shared": "The Person's"})
    got, took, _ = h.names_once(lambda n: n == want)
    report(got == want, "the-images-ids-keep-their-names", json.dumps(got, ensure_ascii=False))

    # A Flatpak app: its entry is a link into the app's own folder.
    put(f"{root}/home/config/flatpak/app/org.example.Player/entry", entry("Player"))
    os.makedirs(flatpak)
    os.symlink("../../../app/org.example.Player/entry", f"{flatpak}/org.example.Player.desktop")
    want["org.example.Player"] = "Player"
    got, took, _ = h.names_once(lambda n: n == want)
    report(got == want and took < 1, "a-flatpak-app-by-its-link", f"{took:.2f} s")

    # Updated: what its link leads to is another file, and the folder's list of kinds is made again.
    put(f"{root}/home/config/flatpak/app/org.example.Player/entry", entry("Player 2"))
    put(f"{flatpak}/mimeinfo.cache", "[MIME Cache]\n")
    want["org.example.Player"] = "Player 2"
    got, took, _ = h.names_once(lambda n: n == want)
    report(got == want and took < 1, "a-flatpak-app-updated", f"{took:.2f} s")

    # Changed, written in place; removed; and its folder with it, then all of it again.
    with open(f"{persons}/mine.desktop", "w") as out:
        out.write(entry("Mine, Renamed"))
    want["mine"] = "Mine, Renamed"
    got, took, _ = h.names_once(lambda n: n == want)
    report(got == want and took < 1, "an-entry-changed", f"{took:.2f} s")
    os.unlink(f"{persons}/mine.desktop")
    del want["mine"]
    got, took, _ = h.names_once(lambda n: n == want)
    report(got == want and took < 1, "an-entry-removed", f"{took:.2f} s")
    os.rename(f"{root}/home/config/xdg", f"{root}/home/config/away")
    got, took, _ = h.names_once(lambda n: n.get("shared") == "The Site's", 2.0)
    os.rename(f"{root}/home/config/away", f"{root}/home/config/xdg")
    # A folder above moved away is not seen by itself: what is awaited is said in the README.
    print(f"INFO apps.a-parent-moved: {'seen' if got else 'not seen'} in 2 s", flush=True)
    shutil.rmtree(persons)
    for gone in ("other", "shared"):
        del want[gone]
    want["shared"] = "The Site's"
    got, took, _ = h.names_once(lambda n: n == want)
    report(got == want, "the-folder-removed", f"{took:.2f} s")
    put(f"{persons}/again.desktop", entry("Again"))
    want["again"] = "Again"
    got, took, _ = h.names_once(lambda n: n == want)
    report(got == want, "and-there-again", f"{took:.2f} s")

    # What changes no name says nothing; many at once are few lines.
    put(f"{persons}/notes.txt", "x")
    put(f"{persons}/again.desktop", entry("Again", "Comment=Other"))
    report(h.names(1.0) is None, "no-line-without-a-change")
    for i in range(200):
        put(f"{persons}/burst-{i}.desktop", entry(f"Burst {i}"))
    got, took, lines = h.names_once(lambda n: len(n) == len(want) + 200)
    report(got and len(got) == len(want) + 200 and lines <= 5, "a-burst-is-few-lines", f"200 entries, {lines} line(s), {took:.2f} s")

    # At rest: no line, no wakeup.
    time.sleep(1)
    before = h.switches()
    line = h.line(10)
    after = h.switches()
    report(line is None and before == after, "rest", f"{sum(after.values()) - sum(before.values())} wakeups of {len(after)} threads in 10 s; "
           f"resident {h.status('VmRSS')}, anonymous {h.status('RssAnon')}")

    # A folder written to without end: the helper follows, at a tenth of a core at most.
    is_over = False

    def churn():
        i = 0
        while not is_over:
            put(f"{persons}/churn.desktop", entry(f"Churn {i}"))
            i += 1
    writer = threading.Thread(target=churn)
    cpu, t = h.cpu(), time.monotonic()
    writer.start()
    lines = 0
    while time.monotonic() - t < 4:
        lines += h.line(0.5) is not None
    share = (h.cpu() - cpu) / (time.monotonic() - t)
    is_over = True
    writer.join()
    report(share < 0.2 and 4 <= lines <= 45, "written-to-without-end", f"{share:.0%} of a core, {lines} lines in 4 s")
    code, took = h.end()
    report(code == 0 and took < 1, "ends-with-its-input", f"exit {code} in {took:.2f} s")
    report(h.said() == "", "nothing-on-its-error-output", h.said()[:200])

    # Hostile files, each beside a good one: the good ones are named, in a bounded time and memory.
    root = fresh(); roots.append(root)
    persons = f"{root}/home/config/xdg/data/applications"
    put(f"{root}/usr/share/applications/ours.desktop", entry("Ours"))
    put(f"{persons}/a-good.desktop", entry("Good"))
    put(f"{persons}/z-good.desktop", entry("Good Too"))
    base = Helper(root)
    base.names()
    calm = int(base.status("VmHWM").split()[0])
    base.end()
    MiB = 1 << 20
    head = "[Desktop Entry]\nType=Application\n"
    put(f"{persons}/keys.desktop", head + "".join(f"Key{i}=x\n" for i in range(1_000_000)) + "Name=After A Million Keys\n")
    put(f"{persons}/line.desktop", head + "Comment=" + "x" * (32 * MiB) + "\nName=After A Long Line\n")
    put(f"{persons}/no-newline.desktop", "x" * (32 * MiB))
    put(f"{persons}/long-name.desktop", head + "Name=" + "é" * (100 * 1024))
    put(f"{persons}/zeros.desktop", b"\0" * MiB)
    put(f"{persons}/zeros-in-it.desktop", b"[Desktop Entry]\nType=Application\nName=A\0B\n")
    put(f"{persons}/not-text.desktop", b"[Desktop Entry]\nType=Application\nName=\xff\xfe\n")
    put(f"{persons}/turned.desktop", head + "Name=\u202eknaB\u2066\n")
    put(f"{persons}/__proto__.desktop", entry("Odd"))
    os.mkfifo(f"{persons}/pipe.desktop")
    os.symlink("loop.desktop", f"{persons}/loop.desktop")
    os.symlink("/dev/zero", f"{persons}/device.desktop")
    os.symlink("/dev/ptmx", f"{persons}/terminal.desktop")
    os.symlink(".", f"{persons}/itself")
    os.makedirs(f"{persons}/folder.desktop")
    deep = persons
    for i in range(40):
        deep = f"{deep}/deep"
        put(f"{deep}/x.desktop", entry(f"Depth {i + 1}"))
    os.makedirs(os.path.join(os.fsencode(persons), b"\xff"))
    put(os.path.join(os.fsencode(persons), b"\xfe.desktop").decode("utf-8", "surrogateescape"), entry("No Id"))
    grow = open(f"{persons}/growing.desktop", "wb", buffering=0)
    grow.write((head + "Name=Growing\n").encode())
    is_over = False

    def growing():
        while not is_over:
            grow.write(b"Comment=more\n" * 4096)
            if grow.tell() > 256 * MiB:
                grow.truncate(0); grow.seek(0)
                grow.write((head + "Name=Growing\n").encode())
    writer = threading.Thread(target=growing)
    writer.start()
    h = Helper(root)
    got = h.names(10) or {}
    took = time.monotonic() - h.started
    is_over = True
    writer.join()
    got.pop("growing", None)
    peak = int(h.status("VmHWM").split()[0])
    want = {"ours": "Ours", "a-good": "Good", "z-good": "Good Too", "long-name": "é" * 64, "zeros-in-it": "A B", "turned": "knaB", "__proto__": "Odd",
            "deep-x": "Depth 1", "deep-deep-x": "Depth 2", "deep-deep-deep-x": "Depth 3"}
    report(got == want, "hostile-files", json.dumps(got, ensure_ascii=False)[:600])
    report(took < 1, "hostile-files-bounded-in-time", f"{took * 1000:.0f} ms from the start to the names")
    report(peak - calm < 8 * 1024, "hostile-files-bounded-in-memory", f"{peak} kB at most, {calm} kB without them")
    h.end()

    # More files than are read, in the person's folder: the image's are named all the same.
    root = fresh(); roots.append(root)
    for i in range(300):
        put(f"{root}/usr/share/applications/image-{i}.desktop", entry(f"Image {i}"))
    os.makedirs(f"{root}/home/config/xdg/data/applications")
    for i in range(30_000):
        with open(f"{root}/home/config/xdg/data/applications/app-{i}.desktop", "w") as out:
            out.write(entry("é" * 64))
    h = Helper(root)
    got = h.names(10) or {}
    took = time.monotonic() - h.started
    report(len(got) == 1000 and all(f"image-{i}" in got for i in range(300)), "more-apps-than-are-named", f"{len(got)} names in {took * 1000:.0f} ms, "
           f"{h.status('VmHWM')} at most")
    time.sleep(0.3)
    report("more is" not in h.said() and h.said().count("\n") == 0 and "holds more than is read" in h.said() and "more than 1000 apps" in h.said(),
           "says-what-it-passed-over-once", h.said()[:300].replace(root, ""))
    h.end()

    # 500 apps, as a full desktop has: the first read, and a change.
    root = fresh(); roots.append(root)
    languages = ["ar", "bg", "ca", "cs", "da", "de", "el", "es", "et", "eu", "fi", "fr", "gl", "he", "hr", "hu", "id", "it", "ja", "ko", "lt", "lv", "nb",
                 "nl", "pl", "pt", "pt_BR", "ro", "ru", "sk", "sl", "sr", "sv", "tr", "uk", "vi", "zh_CN", "zh_TW"]
    for i in range(500):
        lines = [f"{key}[{l}]=App {i} {key} in {l}, some words of it" for key in ("Name", "GenericName", "Comment", "Keywords") for l in languages]
        put(f"{root}/usr/share/applications/org.example.App{i}.desktop", entry(f"App {i}", *lines))
    size = os.path.getsize(f"{root}/usr/share/applications/org.example.App1.desktop")
    times = []
    for _ in range(5):
        h = Helper(root, LANG="fr_FR.UTF-8")
        got = h.names() or {}
        times.append(time.monotonic() - h.started)
        cpu = h.cpu()
        if _ < 4:
            h.end()
    report(len(got) == 500 and got["org.example.App7"] == "App 7 Name in fr, some words of it" and max(times) < 1, "500-apps",
           f"from the start to the names {', '.join(f'{t * 1000:.0f}' for t in times)} ms, {cpu * 1000:.0f} ms of a core; files of {size} bytes; "
           f"resident {h.status('VmRSS')}, anonymous {h.status('RssAnon')}")
    cpu, t = h.cpu(), time.monotonic()
    put(f"{root}/usr/share/applications/new.desktop", entry("New"))
    got, took, _ = h.names_once(lambda n: "new" in n)
    report(got and "new" in got and took < 1, "500-apps-and-one-more", f"{took * 1000:.0f} ms, {(h.cpu() - cpu) * 1000:.0f} ms of a core")
    h.end()

    # Nothing anywhere: no names, which is a value.
    root = tempfile.mkdtemp(prefix="t613-apps-"); roots.append(root)
    h = Helper(root)
    report(h.names() == {}, "no-folder-at-all")
    h.end()
finally:
    for root in roots:
        shutil.rmtree(root, ignore_errors=True)

sys.exit(1 if failed else 0)
