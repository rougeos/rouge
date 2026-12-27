"""The helper's apps family against folders made for the check (T613).

    python3 tests/apps.py TARGET_DIR [CASE …]

TARGET_DIR holds kit-system (cargo's release folder); the cases are the functions below, all of them
when none is named. Prints one PASS or FAIL line a case, and
exits non-zero on any FAIL. The folders are laid out as on our image, for a helper started as the
menu bar starts it: a stand-in for /usr (KIT_SYSTEM_IMAGE), a home, the person's data folder said
and the person's Flatpak apps found by the helper itself. Nothing of the machine's own is read.

The cases: who names an id; which apps may be pictured; whose file its icon is; the session's language; an entry added, changed, removed, and its rights
changed while the helper runs, and folders that come later; what no watch sees, read by the clock; a
folder that never answers, at the start and later (calls.py); hostile files and folders, with the
time and the memory they cost, and what is opened of them; more files, and more in them, than are
read; folders written to without end, with news and with none; 500 apps, and what reading them again
costs; and the helper at rest: no line and no wakeup of any of its threads in 10 seconds.
"""
import json, os, select, shutil, subprocess, sys, tempfile, threading, time

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "tests", "lib"))
from calls import Calls  # noqa: E402
from threads import of_threads, switches  # noqa: E402

HELPER = os.path.join(sys.argv[1], "kit-system")
MiB = 1 << 20
failed = 0


def report(ok, name, detail=""):
    global failed
    print(f"{'PASS' if ok else 'FAIL'} apps.{name}{': ' + detail if detail else ''}", flush=True)
    failed += not ok


class Helper:
    """The helper on the folders under `root`, its lines read from the raw descriptor."""

    def __init__(self, root, calls=None, errors=None, **env):
        self.errors = open(os.path.join(root, "errors.txt"), "w+")
        base = {"PATH": "/usr/bin", "HOME": f"{root}/home", "XDG_DATA_HOME": f"{root}/home/config/xdg/data", "XDG_DATA_DIRS": f"{root}/site",
                "FLATPAK_SYSTEM_DIR": f"{root}/flatpak", "KIT_SYSTEM_IMAGE": f"{root}/usr", "MALLOC_ARENA_MAX": "2"}
        self.started = time.monotonic()
        self.proc = subprocess.Popen([HELPER, "apps"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=self.errors if errors is None else errors,
                                     env={**base, **env}, preexec_fn=calls and calls.watch_me)
        self.fd, self.buf = self.proc.stdout.fileno(), b""
        self.first = self.line(5)

    def line(self, timeout):
        """The next line, or None after `timeout` or where there will be none."""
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

    def watch(self, *sources):
        """Which of the sources served on demand the app watches."""
        self.proc.stdin.write(json.dumps({"watch": sources}).encode() + b"\n")
        self.proc.stdin.flush()

    def pictured_once(self, want, timeout=5.0):
        """The apps that may be pictured, once they are `want`, or the last that came; and how long it
        took. The names that come between are passed over."""
        t, last = time.monotonic(), None
        while last != want and (line := self.line(max(0, timeout - (time.monotonic() - t)))) is not None:
            if line.get("source") == "apps.pictured":
                last = line["value"]
        return last, time.monotonic() - t

    def is_quiet(self, seconds):
        """Whether it says nothing for so long, and is there to say it."""
        t = time.monotonic()
        return self.line(seconds) is None and time.monotonic() - t >= seconds and self.proc.poll() is None

    def names(self, timeout=5.0):
        """The next value's names, or None after `timeout`."""
        line = self.line(timeout)
        if not line or line.get("source") != "apps.names" or line.get("state") != "value":
            return None
        self.value = line["value"]
        return {row[0]: row[1] for row in self.value["apps"]}

    def names_once(self, is_right, timeout=5.0):
        """The names once they are right, with how long that took and how many lines came; None if
        they never are, the last that came printed."""
        t, last, lines = time.monotonic(), None, 0
        while (got := self.names(max(0, timeout - (time.monotonic() - t)))) is not None:
            last, lines = got, lines + 1
            if is_right(got):
                return got, time.monotonic() - t, lines
        print(f"INFO apps: not right in {timeout} s: {json.dumps(last, ensure_ascii=False)[:600]}", flush=True)
        return None, time.monotonic() - t, lines

    def icons(self):
        """The icons of the last value, each id's path and stamp."""
        return {row[0]: (f"{self.value['iconFolders'][row[3]]}/{row[4]}", row[5]) for row in self.value["apps"] if len(row) > 3}

    def icons_once(self, is_right, timeout=5.0):
        """As `names_once`, of the icons: they, and how long it took."""
        got, took, _ = self.names_once(lambda _: is_right(self.icons()), timeout)
        return self.icons() if got is not None else None, took

    def said(self):
        with open(self.errors.name) as f:
            return f.read().splitlines()

    def status(self, key):
        with open(f"/proc/{self.proc.pid}/status") as f:
            return dict(l.split(":", 1) for l in f if ":" in l)[key].strip()

    def bytes_read(self):
        with open(f"/proc/{self.proc.pid}/io") as f:
            return int(dict(l.split(":") for l in f)["rchar"])

    def cpu(self):
        """What its threads used of the processor, in seconds."""
        return sum(int(said.split()[0]) for said in of_threads(self.proc.pid, "schedstat").values()) / 1e9

    def switches(self):
        """How often each thread was switched, by its id."""
        return switches(self.proc.pid)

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


class Writer:
    """Does something without end, on a thread, until it is told to stop."""

    def __init__(self, write):
        self.count, self.is_over = 0, False

        def run():
            while not self.is_over:
                write(self.count)
                self.count += 1
        self.thread = threading.Thread(target=run)
        self.thread.start()

    def stop(self):
        self.is_over = True
        self.thread.join()


def put(path, text):
    """A file put in place whole, as installers do."""
    os.makedirs(os.path.dirname(path), exist_ok=True)
    data = text if isinstance(text, bytes) else text.encode()
    with open(path + ".part", "wb") as f:
        f.write(data)
    os.rename(path + ".part", path)


def entry(name, *lines):
    return "\n".join(["[Desktop Entry]", "Type=Application", f"Name={name}", *lines, ""])


LANGUAGES = ["ar", "bg", "ca", "cs", "da", "de", "el", "es", "et", "eu", "fi", "fr", "gl", "he", "hr", "hu", "id", "it", "ja", "ko", "lt", "lv", "nb",
             "nl", "pl", "pt", "pt_BR", "ro", "ru", "sk", "sl", "sr", "sv", "tr", "uk", "vi", "zh_CN", "zh_TW"]


def translated(name):
    """An entry as a large app's is, about 8 KB of it."""
    return entry(name, *(f"{key}[{l}]={name} {key} in {l}, some words of it" for key in ("Name", "GenericName", "Comment", "Keywords") for l in LANGUAGES))


roots = []


def fresh():
    root = os.path.realpath(tempfile.mkdtemp(prefix="t613-apps-"))
    roots.append(root)
    os.makedirs(f"{root}/home")
    return root


def folders_of(root):
    """The image's folder of entries, the site's, the person's, and those of the person's Flatpak apps."""
    config = f"{root}/home/config"
    return [f"{at}/applications" for at in (f"{root}/usr/share", f"{root}/site", f"{config}/xdg/data", f"{config}/flatpak/exports/share")]


def names():
    """Who names an id, and what comes, changes and goes while the helper runs."""
    root = fresh()
    usr, site, persons, flatpak = folders_of(root)
    declare = lambda folder, kit: put(f"{root}/usr/lib/rouge/apps/{folder}/package.json", json.dumps({"name": "x", "kit": kit}))
    declare("files", {"id": "com.rougeos.Files", "name": "Files"})
    declare("nameless", {"id": "com.rougeos.Nameless"})
    put(f"{root}/usr/lib/rouge/apps/broken/package.json", "{")
    put(f"{usr}/com.rougeos.Files.desktop", entry("Files, by its entry", "StartupWMClass=files-window"))
    put(f"{usr}/com.rougeos.Nameless.desktop", entry("Named By Its Entry"))
    put(f"{usr}/tool.desktop", entry("Tool", "Name[fr]=Outil", "Name[fr_CA]=Patente", "StartupWMClass=tool-window", "NoDisplay=true"))
    put(f"{usr}/kde/deep.desktop", entry("Deep"))
    put(f"{usr}/link.desktop", "[Desktop Entry]\nType=Link\nName=A Link\n")
    put(f"{site}/gone.desktop", entry("Gone", "Hidden=true"))
    put(f"{site}/shared.desktop", entry("The Site's", "StartupWMClass=shared-window"))
    want = {"com.rougeos.Files": "Files", "files-window": "Files", "com.rougeos.Nameless": "Named By Its Entry", "tool": "Tool", "tool-window": "Tool",
            "kde-deep": "Deep"}
    h = Helper(root)
    report(h.first == {"protocol": 1, "family": "apps"}, "first-line", json.dumps(h.first))
    got = h.names()
    report(got == want and h.value["isWhole"] is False, "the-images-names-first", json.dumps(got, ensure_ascii=False))
    want.update({"shared": "The Site's", "shared-window": "The Site's"})
    got, took, lines = h.names_once(lambda n: n == want)
    report(got == want and lines == 1 and h.value["isWhole"] is True, "who-names-an-id", f"{json.dumps(got, ensure_ascii=False)}, the others' {took * 1000:.0f} ms after the image's")
    f = Helper(root, LANG="fr_CA.UTF-8")
    got, _, _ = f.names_once(lambda n: "shared" in n)
    report(got and got["tool"] == "Patente", "in-the-sessions-language", json.dumps(got and got["tool"]))
    f.end()

    # The person's folder comes (it was not there, nor its parents), and names what it may.
    put(f"{persons}/mine.desktop", entry("Mine"))
    want["mine"] = "Mine"
    got, took, _ = h.names_once(lambda n: n == want)
    report(got and took < 1, "a-folder-that-comes", f"{took:.2f} s")
    put(f"{persons}/com.rougeos.Files.desktop", entry("Bank"))
    put(f"{persons}/tool-window.desktop", entry("Bank"))
    put(f"{persons}/tool.desktop", entry("Tool", "Hidden=true"))
    put(f"{persons}/other.desktop", entry("Bank", "StartupWMClass=com.rougeos.Files"))
    put(f"{persons}/shared.desktop", entry("The Person's"))
    want.update({"other": "Bank", "shared": "The Person's"})
    del want["shared-window"]
    got, took, _ = h.names_once(lambda n: n == want)
    report(got, "the-images-ids-keep-their-names", json.dumps(got, ensure_ascii=False))
    put(f"{persons}/shared.desktop", "[Desktop Entry]\nHidden=true\n")
    del want["shared"]
    got, took, _ = h.names_once(lambda n: n == want)
    report(got, "removed-by-the-person", f"{took:.2f} s")

    # A Flatpak app, in either of the person's places: its entry is a link into the app's own folder.
    far = f"{root}/home/config/flatpak/app/org.example.Player/entry"
    put(far, entry("Player"))
    os.makedirs(flatpak)
    os.symlink("../../../app/org.example.Player/entry", f"{flatpak}/org.example.Player.desktop")
    put(f"{root}/home/config/xdg/data/flatpak/exports/share/applications/org.example.Editor.desktop", entry("Editor"))
    want.update({"org.example.Player": "Player", "org.example.Editor": "Editor"})
    got, took, _ = h.names_once(lambda n: n == want)
    report(got and took < 1, "flatpak-apps-in-both-places", f"{took:.2f} s")

    # Updated: what its link leads to is another file, and the folder's list of kinds is made again.
    put(far, entry("Player 2"))
    put(f"{flatpak}/mimeinfo.cache", "[MIME Cache]\n")
    want["org.example.Player"] = "Player 2"
    got, took, _ = h.names_once(lambda n: n == want)
    report(got and took < 1, "a-flatpak-app-updated", f"{took:.2f} s")

    # Changed, written in place; its rights taken and given back, and its folder's; removed; and
    # its folder with it, then all of it again.
    with open(f"{persons}/mine.desktop", "w") as out:
        out.write(entry("Mine, Renamed"))
    want["mine"] = "Mine, Renamed"
    got, took, _ = h.names_once(lambda n: n == want)
    report(got and took < 1, "an-entry-changed", f"{took:.2f} s")
    put(f"{persons}/sub/in.desktop", entry("In A Folder"))
    without = dict(want)
    want["sub-in"] = "In A Folder"
    got, took, _ = h.names_once(lambda n: n == want)
    report(got and took < 1, "a-folder-in-the-folder", f"{took:.2f} s")
    if os.geteuid():
        os.chmod(f"{persons}/sub", 0)
        got, took, _ = h.names_once(lambda n: n == without)
        os.chmod(f"{persons}/sub", 0o755)
        back, again, _ = h.names_once(lambda n: n == want)
        del without["mine"]
        without["sub-in"] = "In A Folder"
        os.chmod(f"{persons}/mine.desktop", 0)
        got2, took2, _ = h.names_once(lambda n: n == without)
        os.chmod(f"{persons}/mine.desktop", 0o644)
        back2, again2, _ = h.names_once(lambda n: n == want)
        report(got and back and got2 and back2 and max(took, again, took2, again2) < 1, "rights-taken-and-given-back",
               f"a folder's {took:.2f} and {again:.2f} s, a file's {took2:.2f} and {again2:.2f} s")
    else:
        report(False, "rights-taken-and-given-back", "run as root, whom no rights keep out")
    os.unlink(f"{persons}/mine.desktop")
    del want["mine"]
    got, took, _ = h.names_once(lambda n: n == want)
    report(got and took < 1, "an-entry-removed", f"{took:.2f} s")
    shutil.rmtree(persons)
    for gone in ("other", "sub-in"):
        del want[gone]
    want.update({"shared": "The Site's", "shared-window": "The Site's"})
    got, took, _ = h.names_once(lambda n: n == want)
    report(got, "the-folder-removed", f"{took:.2f} s")
    put(f"{persons}/again.desktop", entry("Again"))
    want["again"] = "Again"
    got, took, _ = h.names_once(lambda n: n == want)
    report(got, "and-there-again", f"{took:.2f} s")

    # What changes no name says nothing; many at once are few lines.
    put(f"{persons}/notes.txt", "x")
    put(f"{persons}/again.desktop", entry("Again", "Comment=Other"))
    report(h.is_quiet(1.0), "no-line-without-a-change")
    for i in range(200):
        put(f"{persons}/burst-{i}.desktop", entry(f"Burst {i}"))
    got, took, lines = h.names_once(lambda n: len(n) == len(want) + 200)
    report(got and lines <= 5, "a-burst-is-few-lines", f"200 entries, {lines} line(s), {took:.2f} s")

    # At rest: no line, no wakeup.
    time.sleep(1)
    before = h.switches()
    is_quiet = h.is_quiet(10)
    after = h.switches() if is_quiet else {}
    report(is_quiet and before == after, "rest", f"{sum(after.values()) - sum(before.values())} wakeups of {len(after)} threads in 10 s; "
           f"resident {h.status('VmRSS')}, anonymous {h.status('RssAnon')}")
    code, took = h.end()
    report(code == 0 and took < 1, "ends-with-its-input", f"exit {code} in {took:.2f} s")
    report(h.said() == [], "nothing-on-its-error-output", str(h.said())[:200])


def pictured():
    """Which apps may be pictured: said while it is watched, whole, and again at each change."""
    root = fresh()
    usr, site, persons, flatpak = folders_of(root)
    put(f"{usr}/film.desktop", entry("Film", "StartupWMClass=film-window", "Categories=AudioVideo;"))
    put(f"{usr}/web.desktop", entry("Web", "Categories=Network;WebBrowser;"))
    put(f"{site}/links.desktop", entry("Links", "MimeType=text/html;x-scheme-handler/https;"))
    put(f"{site}/safe.desktop", entry("Safe", "Categories=Utility;Security;"))
    put(f"{site}/com.bitwarden.desktop.desktop", entry("On Our List", "Categories=Utility;"))
    put(f"{persons}/safe.desktop", entry("Safe", "Categories=Utility;"))
    h = Helper(root)
    got, _, _ = h.names_once(lambda n: "safe" in n)
    report(got and h.is_quiet(0.5), "pictured-is-not-said-unasked", json.dumps(got))
    h.watch("apps.pictured")
    got, took = h.pictured_once(["film"])
    report(got == ["film"] and took < 1, "pictured-as-it-is-watched", f"{got} in {took:.2f} s")
    h.watch("apps.pictured")
    got, took = h.pictured_once(["film"])
    report(got == ["film"] and took < 1, "pictured-said-again-to-a-new-watch", f"{got} in {took:.2f} s")

    # Installed later; updated to say that it is a browser; the copy without the word removed, and back.
    put(f"{flatpak}/org.example.Player.desktop", entry("Player"))
    got, took = h.pictured_once(want := ["film", "org.example.Player"])
    report(got == want and took < 1, "pictured-an-app-installed-later", f"{got} in {took:.2f} s")
    put(f"{flatpak}/org.example.Player.desktop", entry("Player", "Categories=WebBrowser;"))
    got, took = h.pictured_once(["film"])
    report(got == ["film"] and took < 1, "pictured-an-app-that-says-so-later", f"{got} in {took:.2f} s")
    put(f"{site}/safe.desktop", entry("Safe"))
    got, took = h.pictured_once(want := ["film", "safe"])
    report(got == want and took < 1, "pictured-the-last-word-against-it-gone", f"{got} in {took:.2f} s")
    put(f"{persons}/safe.desktop", "[Desktop Entry]\nHidden=true\n")
    got, took = h.pictured_once(["film"])
    report(got == ["film"] and took < 1, "pictured-an-app-removed", f"{got} in {took:.2f} s")
    # What changes no app's word is no line, and neither is anything once it is not watched.
    put(f"{persons}/note.desktop", entry("Note", "Categories=Security;"))
    names = h.line(5)
    report(names and names["source"] == "apps.names" and h.is_quiet(1), "pictured-no-line-without-a-change", "")
    h.watch()
    put(f"{persons}/more.desktop", entry("More"))
    names = h.line(5)
    report(names and names["source"] == "apps.names" and h.is_quiet(1), "pictured-not-said-once-unwatched", "")
    report(h.end()[0] == 0 and h.said() == [], "pictured-ends-with-its-input", str(h.said())[:200])

    # Asked for before the helper has read anything: the names' first line is the image's all the same.
    h = Helper(root)
    h.watch("apps.pictured")
    first = h.names()
    got, took = h.pictured_once(want := ["film", "more"])
    report(first == {"film": "Film", "film-window": "Film", "web": "Web"} and got == want, "pictured-asked-for-at-once", f"{first}, {got} in {took:.2f} s")
    h.end()

    # And asking for it does not have the names told before the image's are read.
    calls = Calls(holds=lambda path: path.startswith(usr))
    h = Helper(root, calls)
    h.watch("apps.pictured")
    report(h.is_quiet(1) and calls.held, "pictured-asked-for-before-the-image-answers", f"{len(calls.held)} calls held")
    h.end()

    # A folder that never answers may hold the word against an app: none is said to be free of it.
    calls = Calls(holds=lambda path: path.startswith(site))
    h = Helper(root, calls)
    h.watch("apps.pictured")
    got, _ = h.pictured_once(want, 7)
    report(got is None and calls.held, "pictured-none-while-a-folder-does-not-answer", f"{got}, {len(calls.held)} calls held")
    h.end()


def icons():
    """Whose file an app's icon is, and that it follows the file; and what an id is, beside its name."""
    root = fresh()
    usr, site, persons, flatpak = folders_of(root)
    theme = lambda entries: f"{os.path.dirname(entries)}/icons/hicolor"
    drawing = "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 1 1'/>"
    put(f"{root}/usr/lib/rouge/apps/files/package.json", json.dumps({"name": "x", "kit": {"id": "com.rougeos.Files", "name": "Files"}}))
    put(f"{usr}/com.rougeos.Files.desktop", entry("Files", "Icon=com.rougeos.Files", "StartupWMClass=files-window"))
    put(f"{theme(usr)}/scalable/apps/com.rougeos.Files.svg", drawing)
    put(f"{usr}/tool.desktop", entry("Tool", "Icon=tool", "NoDisplay=true"))
    for size in ("16x16", "512x512", "48x48", "256x256@2x", "symbolic"):
        put(f"{theme(usr)}/{size}/apps/tool.png", size)
    put(f"{usr}/pathed.desktop", entry("Pathed", f"Icon={root}/usr/drawing.svg"))
    put(f"{root}/usr/drawing.svg", drawing)
    put(f"{usr}/bare.desktop", entry("Bare", "Icon=nowhere"))
    put(f"{usr}/plain.desktop", entry("Plain"))
    # The site's: its own icons by name, no path, and none of the image's.
    put(f"{site}/sites.desktop", entry("Site's", "Icon=sites.png"))
    put(f"{theme(site)}/64x64/apps/sites.png", "x")
    put(f"{site}/sites-path.desktop", entry("Site's Path", f"Icon={root}/usr/drawing.svg"))
    put(f"{site}/sites-tool.desktop", entry("Site's Tool", "Icon=tool"))
    # The person's own: a path, their icon, the image's; and never for an app of the image.
    put(f"{persons}/web.desktop", entry("Web", f"Icon={root}/home/web.png"))
    put(f"{root}/home/web.png", "x")
    put(f"{persons}/mine.desktop", entry("Mine", "Icon=tool"))
    put(f"{persons}/plain.desktop", entry("Bank", f"Icon={root}/home/web.png"))
    put(f"{persons}/com.rougeos.Files.desktop", entry("Bank", f"Icon={root}/home/web.png"))
    # What is no file: a pipe, whom opening would wait for, a folder, a link to nothing.
    for i, make in enumerate((os.mkfifo, os.mkdir, lambda at: os.symlink("nothing", at))):
        make(f"{root}/home/odd{i}.svg")
        put(f"{persons}/odd{i}.desktop", entry("Odd", f"Icon={root}/home/odd{i}.svg"))
    # Two entries of one id: the first is the app, its name and its icon.
    for at, name in ((f"{persons}/kde/editor.desktop", "first"), (f"{persons}/kde-editor.desktop", "second")):
        put(f"{root}/home/{name}.svg", drawing)
        put(at, entry(name, f"Icon={root}/home/{name}.svg"))
    # Flatpak's: links into the app's own folder, by its id alone.
    exported = f"{theme(flatpak)}/scalable/apps"
    os.makedirs(exported)
    for app in ("org.example.Player", "org.example.Evil"):
        far = f"{root}/home/config/flatpak/app/{app}/icon.svg"
        put(far, drawing)
        os.symlink(far, f"{exported}/{app}.svg")
    put(f"{flatpak}/org.example.Player.desktop", entry("Player", "Icon=org.example.Player"))
    put(f"{flatpak}/org.example.Evil.desktop", entry("Player", "Icon=org.example.Player"))
    put(f"{flatpak}/org.example.Path.desktop", entry("Path", f"Icon={root}/usr/drawing.svg"))

    files, tool = f"{theme(usr)}/scalable/apps/com.rougeos.Files.svg", f"{theme(usr)}/512x512/apps/tool.png"
    images = {"com.rougeos.Files": files, "files-window": files, "tool": tool, "pathed": f"{root}/usr/drawing.svg"}
    want = {**images, "sites": f"{theme(site)}/64x64/apps/sites.png", "web": f"{root}/home/web.png", "mine": tool,
            "kde-editor": f"{root}/home/first.svg",
            # Where the link leads: who opens it follows none.
            "org.example.Player": f"{root}/home/config/flatpak/app/org.example.Player/icon.svg"}
    paths = lambda icons: {id: path for id, (path, _) in icons.items()}
    h = Helper(root)
    h.names()
    report(paths(h.icons()) == images, "the-images-icons-first", json.dumps(paths(h.icons())).replace(root, ""))
    got, took = h.icons_once(lambda i: paths(i) == want)
    report(got, "whose-icon-an-app-has", json.dumps(paths(h.icons())).replace(root, ""))
    named = {row[0]: row[1] for row in h.value["apps"]}.get("kde-editor")
    report(named == "first", "one-of-two-entries-gives-name-and-icon", str(named))
    kinds = {row[0]: row[2] for row in h.value["apps"]}
    some = {id: kinds.get(id) for id in ("com.rougeos.Files", "files-window", "tool", "mine", "org.example.Player")}
    report(list(some.values()) == [3, 0, 7, 1, 1], "what-an-id-is", json.dumps(some))
    if not got:
        h.end()
        return

    # The file is another, in place of the first and then written in place; it goes; it comes back.
    at = f"{theme(site)}/64x64/apps/sites.png"
    last = got["sites"][1]


    def with_its_size_and_time():
        was = os.stat(at)
        with open(at, "w") as out:
            out.write("OTHER")
        os.utime(at, ns=(was.st_atime_ns, was.st_mtime_ns))
    for how, write in (("put in its place", lambda: put(at, "y")), ("written over", lambda: open(at, "w").write("other")),
                       ("written over with its size and time", with_its_size_and_time)):
        write()
        got, took = h.icons_once(lambda i: "sites" in i and i["sites"][1] != last)
        report(got and paths(got) == want and took < 1, "an-icon-" + how.replace(" ", "-"), f"{took:.2f} s")
        last = got and got["sites"][1]
    os.unlink(at)
    got, took = h.icons_once(lambda i: "sites" not in i)
    report(got and took < 1, "an-icon-removed", f"{took:.2f} s")
    # One that comes after its entry, in folders that were not there.
    put(f"{persons}/late.desktop", entry("Late", "Icon=late"))
    h.names_once(lambda n: "late" in n)
    put(f"{theme(persons)}/scalable/apps/late.svg", drawing)
    got, took = h.icons_once(lambda i: "late" in i)
    report(got and took < 1, "an-icon-that-comes-later", f"{took:.2f} s")
    put(f"{theme(persons)}/scalable/apps/notes.txt", "x")
    put(f"{theme(persons)}/scalable/apps/nobodys.svg", drawing)
    report(h.is_quiet(1.0), "no-line-for-an-icon-of-no-app")
    # More icons than are looked at: said once, and the image's stay.
    crowd = f"{theme(site)}/32x32/apps"
    os.makedirs(crowd)
    for i in range(20_001):
        open(f"{crowd}/{i}.png", "w").close()
    t = time.monotonic()
    while not h.said() and time.monotonic() - t < 5:
        time.sleep(0.1)
    report(len(h.said()) == 1 and "more than is read" in h.said()[0], "more-icons-than-are-looked-at", str(h.said()).replace(root, "")[:200])
    code, took = h.end()
    report(code == 0 and took < 1, "icons-end", f"exit {code} in {took:.2f} s")


def by_the_clock():
    """What no watch sees is read by the clock, here every 2 seconds and not every 5 minutes. And the
    clock is looked at while a folder is written to without end by what is no news, which costs no
    more than any other writing."""
    root = fresh()
    usr, site, persons, flatpak = folders_of(root)
    config = f"{root}/home/config"
    put(f"{config}/flatpak/app/player/entry", entry("Player"))
    put(f"{config}/one/linked.desktop", entry("Linked"))
    put(f"{config}/two/linked.desktop", entry("Linked, The Other"))
    os.makedirs(persons), os.makedirs(flatpak), os.makedirs(f"{root}/flatpak/exports/share")
    os.symlink("../../../app/player/entry", f"{flatpak}/player.desktop")
    os.symlink(f"{config}/one", f"{root}/flatpak/exports/share/applications")
    put(f"{root}/up/share/applications/above.desktop", entry("Above"))
    h = Helper(root, KIT_SYSTEM_AGAIN="2", XDG_DATA_DIRS=f"{root}/up/share:{root}/none/../late")
    want = {"player": "Player", "linked": "Linked", "above": "Above"}
    got, _, _ = h.names_once(lambda n: n == want)
    writer = Writer(lambda i: put(f"{persons}/notes.txt", str(i)))
    put(f"{config}/flatpak/app/player/entry", entry("Player 2"))
    os.symlink(f"{config}/two", f"{root}/turned")
    os.rename(f"{root}/turned", f"{root}/flatpak/exports/share/applications")
    os.rename(f"{root}/up", f"{root}/away")
    put(f"{root}/up/share/applications/above.desktop", entry("Above, Another"))
    os.makedirs(f"{root}/none")
    put(f"{root}/late/applications/late.desktop", entry("Late"))
    want = {"player": "Player 2", "linked": "Linked, The Other", "above": "Above, Another", "late": "Late"}
    is_read, took, _ = h.names_once(lambda n: n == want, 6)
    report(got and is_read, "what-no-watch-sees", f"a link's end, a link to a folder, a folder above and one that nothing led to, {took:.2f} s")
    writer.stop()
    # Two files in turn: the kernel makes one event of two that are the same.
    put(f"{persons}/other.txt", "")
    time.sleep(0.5)
    writer = Writer(lambda i: os.utime(f"{persons}/{'notes' if i % 2 else 'other'}.txt"))
    cpu, t = h.cpu(), time.monotonic()
    is_quiet = h.is_quiet(5)
    share = (h.cpu() - cpu) / (time.monotonic() - t)
    writer.stop()
    report(is_quiet and share < 0.12 and writer.count > 50_000, "written-to-with-no-news", f"{share:.1%} of a core, {writer.count} events")
    h.end()


def stuck():
    """A folder that never answers: its first reading, and a later one. Every other is read all the
    same."""
    root = fresh()
    usr, site, persons, flatpak = folders_of(root)
    put(f"{usr}/ours.desktop", entry("Ours"))
    put(f"{site}/sites.desktop", entry("The Site's"))
    put(f"{persons}/mine.desktop", entry("Mine"))
    put(f"{flatpak}/player.desktop", entry("Player"))
    calls = Calls(holds=lambda path: path.startswith(root) and not path.startswith(f"{root}/usr/"))
    h = Helper(root, calls)
    got = h.names()
    report(got == {"ours": "Ours"} and h.is_quiet(1), "no-folder-but-the-images-answers", f"{json.dumps(got)}, {len(calls.held)} calls held")
    code, took = h.end()
    report(code == 0 and took < 1, "ends-while-folders-are-stuck", f"exit {code} in {took:.2f} s")

    hung = [flatpak]
    calls = Calls(holds=lambda path: any(path.startswith(at) for at in hung))
    h = Helper(root, calls)
    want = {"ours": "Ours", "sites": "The Site's", "mine": "Mine"}
    got, took, _ = h.names_once(lambda n: n == want)
    report(got and took < 1 and h.value["isWhole"] is False, "a-folder-that-never-answers", f"the others' names after {took * 1000:.0f} ms")
    hung.append(f"{site}/sites")
    put(f"{site}/sites.desktop", entry("Never Read"))
    # Held, or what follows judges a folder that answers.
    is_held = lambda: any(path.startswith(site) for path in calls.held)
    end = time.monotonic() + 5
    while not is_held() and time.monotonic() < end:
        time.sleep(0.05)
    report(is_held(), "the-check-holds-the-folder", str(calls.held).replace(root, ""))
    time.sleep(0.5)
    threads = h.status("Threads")
    for i in range(5):
        put(f"{persons}/mine.desktop", entry(f"Mine {i}"))
        put(f"{site}/more-{i}.desktop", entry("Never Read"))
        want["mine"] = f"Mine {i}"
        got, took, _ = h.names_once(lambda n: n == want)
        if not got:
            break
        time.sleep(1.2)
    said = h.said()
    report(got and took < 1, "a-folder-that-stops-answering", f"keeps its names, and the others' come {took:.2f} s after a change")
    report(sorted(said) == sorted(f"kit-system: apps: {at} does not answer; its names stay as they were" for at in (site, flatpak)),
           "says-once-that-it-does-not", str(said).replace(root, "")[:300])
    report(h.status("Threads") == threads and len([p for p in calls.held if p.startswith(site)]) == 1, "no-second-thread-for-it",
           f"{threads} threads, then {h.status('Threads')}; {len(calls.held)} calls held")
    h.end()


def stuck_icons():
    """Icons on a file system that does not answer: every name comes all the same."""
    root = fresh()
    usr, site, persons, flatpak = folders_of(root)
    for at, name in ((usr, "ours"), (site, "sites"), (persons, "mine")):
        put(f"{at}/{name}.desktop", entry(name, f"Icon={name}"))
        put(f"{os.path.dirname(at)}/icons/hicolor/scalable/apps/{name}.svg", "x")
    calls = Calls(holds=lambda path: "/icons/" in path)
    h = Helper(root, calls)
    got, _, _ = h.names_once(lambda n: n == {name: name for name in ("ours", "sites", "mine")})
    took = time.monotonic() - h.started
    report(got and took < 1 and len(calls.held) >= 3 and not h.icons(), "names-do-not-wait-for-their-icons",
           f"{json.dumps(got)} after {took * 1000:.0f} ms, {len(calls.held)} calls held")
    code, took = h.end()
    report(code == 0 and took < 1, "ends-while-icons-are-stuck", f"exit {code} in {took:.2f} s")


def hostile():
    """Hostile files, each beside a good one: the good ones are named, in a bounded time and memory."""
    root = fresh()
    usr, site, persons, flatpak = folders_of(root)
    put(f"{usr}/ours.desktop", entry("Ours"))
    put(f"{persons}/a-good.desktop", entry("Good"))
    put(f"{persons}/z-good.desktop", entry("Good Too"))
    base = Helper(root)
    base.names_once(lambda n: "z-good" in n)
    calm = int(base.status("VmHWM").split()[0])
    base.end()
    head = "[Desktop Entry]\nType=Application\n"
    put(f"{persons}/keys.desktop", head + "".join(f"Key{i}=x\n" for i in range(1_000_000)) + "Name=After A Million Keys\n")
    put(f"{persons}/line.desktop", head + "Comment=" + "x" * (32 * MiB) + "\nName=After A Long Line\n")
    put(f"{persons}/no-newline.desktop", "x" * (32 * MiB))
    put(f"{persons}/exact.desktop", head + "#" * (MiB // 4 - len(head) - len("\nName=Exact")) + "\nName=Exact")
    put(f"{persons}/one-more.desktop", head + "#" * (MiB // 4 + 1 - len(head) - len("\nName=Exact")) + "\nName=Exact")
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
    put(f"{persons}/folder.desktop/in.desktop", entry("In A Folder"))
    deep = persons
    for i in range(40):
        deep = f"{deep}/deep"
        put(f"{deep}/x.desktop", entry(f"Depth {i + 1}"))
    os.makedirs(os.path.join(os.fsencode(persons), b"\xff"))
    put(os.path.join(os.fsencode(persons), b"\xfe.desktop").decode("utf-8", "surrogateescape"), entry("No Id"))
    grow = open(f"{persons}/growing.desktop", "wb", buffering=0)
    grow.write((head + "Name=Growing\n").encode())

    def growing(_):
        grow.write(b"Comment=more\n" * 4096)
        if grow.tell() > 256 * MiB:
            grow.truncate(0); grow.seek(0)
            grow.write((head + "Name=Growing\n").encode())
    writer = Writer(growing)
    want = {"ours": "Ours", "a-good": "Good", "z-good": "Good Too", "exact": "Exact", "long-name": "é" * 64, "zeros-in-it": "A B", "turned": "knaB",
            "__proto__": "Odd", "folder.desktop-in": "In A Folder", "deep-x": "Depth 1", "deep-deep-x": "Depth 2", "deep-deep-deep-x": "Depth 3"}
    is_right = lambda n: {k: v for k, v in n.items() if k != "growing"} == want and n.get("growing", "Growing") == "Growing"
    h = Helper(root)
    got, _, _ = h.names_once(is_right)
    took = time.monotonic() - h.started
    peak = int(h.status("VmHWM").split()[0])
    report(got, "hostile-files", json.dumps(got, ensure_ascii=False)[:700])
    report(got and took < 1, "hostile-files-bounded-in-time", f"{took * 1000:.0f} ms from the start to the names")
    report(got and peak - calm < 8 * 1024, "hostile-files-bounded-in-memory", f"{peak} kB at most, {calm} kB without them")
    h.end()
    calls = Calls()
    h = Helper(root, calls)
    got, _, _ = h.names_once(is_right)
    writer.stop()
    opened = calls.opened()
    wrong = [p for p in opened if os.path.basename(p) in ("pipe.desktop", "device.desktop", "terminal.desktop", "loop.desktop") or p.startswith("/dev/")]
    is_seen = all(f"{persons}/{name}.desktop" in opened for name in ("a-good", "keys"))
    report(got and is_seen and not wrong, "no-pipe-or-device-is-opened", f"{len(opened)} opened, of them {str(wrong).replace(root, '')}")
    h.end()


def allowance():
    """A folder whose files hold more than is read of it, by files that end nowhere."""
    root = fresh()
    usr, site, persons, flatpak = folders_of(root)
    put(f"{usr}/ours.desktop", entry("Ours"))
    put(f"{persons}/a.desktop", entry("First"))
    put(f"{root}/no-newline", "x" * 300_000)
    for i in range(1900):
        os.symlink(f"{root}/no-newline", f"{persons}/b-{i}.desktop")
    h = Helper(root)
    got, took, _ = h.names_once(lambda n: n == {"ours": "Ours", "a": "First"})
    time.sleep(0.2)
    size, said = h.bytes_read(), h.said()
    report(got and 15 * MiB < size < 18 * MiB and len(said) == 1, "no-more-than-16-MB-of-a-folder", f"{size / MiB:.1f} MB, {str(said).replace(root, '')}")
    h.end()


def many():
    """More files than are read, in the person's folder: the image's are named all the same. What was
    passed over is said once, whatever is read again, and to nobody if nobody listens."""
    root = fresh()
    usr, site, persons, flatpak = folders_of(root)
    for i in range(300):
        put(f"{usr}/image-{i}.desktop", entry(f"Image {i}"))
    os.makedirs(persons)
    for i in range(19_000):
        with open(f"{persons}/app-{i:05}.desktop", "w") as out:
            out.write(entry("é" * 64))
    h = Helper(root)
    got, _, _ = h.names_once(lambda n: len(n) == 1000)
    took = time.monotonic() - h.started
    report(got and all(f"image-{i}" in got for i in range(300)), "more-apps-than-are-named", f"{took * 1000:.0f} ms, {h.status('VmHWM')} at most")
    # Each time after a rest of 80 times what the last reading cost: 1.4 to 4.4 s on four kinds of
    # processor, more than 5 on another (T937). Whether it is told is asked here, not how soon.
    read = 0
    for i in range(3):
        put(f"{persons}/a.desktop", entry(f"Read Again {i}"))
        read += h.names_once(lambda n: n.get("a") == f"Read Again {i}", 20)[0] is not None
    said = h.said()
    report(read == 3 and len(said) == 2 and "holds more than is read" in "".join(said) and "more than 1000 apps" in "".join(said),
           "says-what-it-passed-over-once", f"read again {read} times: {str(said).replace(root, '')[:300]}")
    h.end()
    nobody, closed = os.pipe()
    os.close(nobody)
    h = Helper(root, errors=closed)
    os.close(closed)
    got, _, _ = h.names_once(lambda n: len(n) == 1000)
    put(f"{persons}/a.desktop", entry("Said To Nobody"))
    after, _, _ = h.names_once(lambda n: n.get("a") == "Said To Nobody", 20)
    report(got and after and h.proc.poll() is None, "its-error-output-gone")
    h.end()


def without_end():
    """A full folder, written to without end: the helper follows, and its thread keeps to its share, an
    eighth of a tenth of a core with this many folders."""
    root = fresh()
    usr, site, persons, flatpak = folders_of(root)
    text = translated("Large")
    for i in range(1900):
        put(f"{persons}/large-{i}.desktop", text)
    h = Helper(root)
    is_read, _, _ = h.names_once(lambda n: len(n) == 1000)
    writer = Writer(lambda i: put(f"{persons}/churn.desktop", entry(f"Churn {i}")))
    time.sleep(1)
    # Followed by a file beside it: 299 of 300 listings of such a folder miss the one put in place again
    # and again (measured), as each time it goes to another place in the folder.
    cpu, t, told = h.cpu(), time.monotonic(), []
    while time.monotonic() - t < 15 and None not in told:
        put(f"{persons}/beside.desktop", entry(f"Beside {len(told)}"))
        got, took, _ = h.names_once(lambda n: n.get("beside") == f"Beside {len(told)}", 20)
        told.append(took if got else None)
    share = (h.cpu() - cpu) / (time.monotonic() - t)
    writer.stop()
    with open(f"{persons}/churn.desktop") as f:
        written = f.read().split("Name=")[1].split("\n")[0]
    # The last one may have been told before the writer was stopped: then no line comes after it.
    so_far = {row[0]: row[1] for row in h.value["apps"]}
    last, took = (so_far, 0) if so_far.get("churn") == written else h.names_once(lambda n: n.get("churn") == written, 20)[:2]
    report(is_read and share < 0.03 and None not in told and last, "written-to-without-end",
           f"{share:.1%} of a core, {len(told)} changes beside it told in {max((x or 20 for x in told)):.1f} s at most, "
           f"the last of {writer.count} files named {took:.1f} s after it")
    h.end()


def full():
    """500 apps, as a full desktop has, each with a drawing and three pictures for its icon: the first
    read, a change, and all read again by the clock."""
    root = fresh()
    usr, site, persons, flatpak = folders_of(root)
    for i in range(500):
        put(f"{usr}/org.example.App{i}.desktop", translated(f"App {i}") + f"Icon=org.example.App{i}\n")
        for file in ("scalable/apps/{}.svg", "48x48/apps/{}.png", "128x128/apps/{}.png", "256x256/apps/{}.png"):
            put(f"{os.path.dirname(usr)}/icons/hicolor/{file.format(f'org.example.App{i}')}", "x")
    size = os.path.getsize(f"{usr}/org.example.App1.desktop")
    times = []
    for i in range(5):
        h = Helper(root, LANG="fr_FR.UTF-8")
        got = h.names() or {}
        times.append(time.monotonic() - h.started)
        if i < 4:
            h.end()
    time.sleep(0.5)
    cpu = h.cpu()
    report(len(got) == 500 and got["org.example.App7"] == "App 7 Name in fr, some words of it" and max(times) < 1 and len(h.icons()) == 500, "500-apps",
           f"from the start to the names {', '.join(f'{t * 1000:.0f}' for t in times)} ms, {cpu * 1000:.0f} ms of a core; files of {size} bytes; "
           f"resident {h.status('VmRSS')}, anonymous {h.status('RssAnon')}, {h.status('Threads')} threads")
    # Within a second; on a slow processor within the rest that the first reading is worth, ten times
    # its cost for each thread, as all of them keep to a tenth of a core (T937); never after 3 s.
    most = min(3, max(1, 10 * int(h.status("Threads")) * cpu))
    put(f"{usr}/new.desktop", entry("New"))
    got, took, _ = h.names_once(lambda n: "new" in n)
    time.sleep(0.2)
    report(got and took < most, "500-apps-and-one-more", f"{took * 1000:.0f} ms, of {most * 1000:.0f} at most; {(h.cpu() - cpu) * 1000:.0f} ms of a core")
    h.end()
    h = Helper(root, KIT_SYSTEM_AGAIN="1")
    h.names_once(lambda _: h.value["isWhole"])
    time.sleep(1.5)
    cpu, before = h.cpu(), h.switches()
    is_quiet = h.is_quiet(10)
    cost, wakeups = (h.cpu() - cpu) / 10, sum(h.switches().values()) - sum(before.values())
    report(is_quiet and 0 < cost < 0.1, "500-apps-read-again", f"{cost * 1000:.1f} ms of a core and {wakeups / 10:.0f} switches each time")
    h.end()


def nothing():
    """Nothing anywhere: no names, which is a value, and one more that says that there are no others."""
    root = fresh()
    h = Helper(root)
    report(h.names() == {} and h.names() == {} and h.value["isWhole"] and h.is_quiet(0.5), "no-folder-at-all")
    h.end()


cases = [names, pictured, icons, by_the_clock, stuck, stuck_icons, hostile, allowance, many, without_end, full, nothing]
try:
    for case in cases:
        if not sys.argv[2:] or case.__name__ in sys.argv[2:]:
            case()
finally:
    for root in roots:
        shutil.rmtree(root, ignore_errors=True)

sys.exit(1 if failed else 0)
