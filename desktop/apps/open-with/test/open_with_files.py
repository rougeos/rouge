#!/usr/bin/env python3
"""`<OpenWithFiles>` (T2994) in a window under our compositor, with its real keys, over real files, apps' entries
and the person's list of choices. The app is test/app/files.tsx:

    cd desktop/apps/open-with
    node ../../../kit/packages/cli/node/cli.mjs build --entry test/app/files.tsx --css ../shell/src/app.css --out test/app/dist/files.mjs
    python3 test/open_with_files.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, shutil, sys, time, traceback

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", "..", "..", "kit"))
for folder in (("tests", "lib"), ("packages", "components", "test")):
    sys.path.insert(0, os.path.join(KIT, *folder))
from checks import check, failures  # noqa: E402
from focus_at_start import COMPOSITOR, Ours, ask, wait  # noqa: E402
from kitapp import App  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "files.mjs")
RESULTS = os.environ.get("KIT_JOB_FILES") or os.path.join(KIT, "tests", "results", "open-with-files")
# Not under /tmp: no app is given a file from there.
WORK = os.path.join(KIT, "tests", "results", "open-with-files", "work")
ENTER, ESC, UP, DOWN = 28, 1, 103, 108
# A file's kind goes by its name (kit/crates/core/src/opens.rs), in the test's own table of names.
GLOBS = "50:application/pdf:*.pdf\n50:image/png:*.png\n"
PREFIX = "open-with-org.example."


class Trial:
    """One case in an app and folders of its own."""

    def __init__(self, host, name, rows, files, default=None):
        self.host = host
        self.root = os.path.join(WORK, name)
        shutil.rmtree(self.root, ignore_errors=True)
        for folder in ("home/files", "data/applications", "installed/applications", "config", "run", "bin"):
            os.makedirs(os.path.join(self.root, folder))
        os.makedirs(os.path.join(self.root, "image", "mime"))
        with open(os.path.join(self.root, "image", "mime", "globs2"), "w") as f:
            f.write(GLOBS)
        for file in files:
            self.write(file)
        for app in ("Alpha", "Beta"):
            self.entry(app, self.program(app), "application/pdf;")
        self.choices = os.path.join(self.root, "config", "mimeapps.list")
        if default:
            with open(self.choices, "w") as f:
                f.write(f"[Default Applications]\napplication/pdf=org.example.{default}.desktop;\n")
        rows = [{**row, "paths": [self.file(file) for file in row["paths"]]} for row in rows]
        env = {"OW_ROWS": json.dumps(rows), "KIT_APP_ID": "com.rougeos.OpenWithTrial", "HOME": os.path.join(self.root, "home"),
               "XDG_DATA_HOME": os.path.join(self.root, "data"), "XDG_CONFIG_HOME": os.path.join(self.root, "config"),
               "XDG_DATA_DIRS": os.path.join(self.root, "installed"), "KIT_TEST_USER_MANAGER": "0",
               "KIT_TEST_IMAGE_SHARE": os.path.join(self.root, "image"),
               "KIT_TEST_OWN_FOLDER": os.path.join(self.root, "temporary"), **host.env()}
        env.setdefault("XDG_RUNTIME_DIR", os.path.join(self.root, "run"))
        self.a = App(bundle=BUNDLE, size="640x560", painter="cpu", n=0, cwd=os.path.dirname(HERE), env=env)
        self.a.wait_first_frame(60)
        self.a.wait_sockets()
        wait(lambda: host.active(self.a), 10)
        wait(lambda: self.focused() == ["files"], 10)

    def file(self, name):
        return os.path.join(self.root, "home", "files", name)

    def write(self, name):
        with open(self.file(name), "w") as f:
            f.write(name)

    def program(self, app):
        path = os.path.join(self.root, "bin", app)
        with open(path, "w") as f:
            f.write('#!/bin/sh\nprintf \'%s\\n\' "$@" >>"$0.got"\n')
        os.chmod(path, 0o755)
        return path

    def entry(self, app, program, kinds):
        with open(os.path.join(self.root, "installed", "applications", f"org.example.{app}.desktop"), "w") as f:
            f.write(f"[Desktop Entry]\nType=Application\nName={app}\nExec={program} %F\nMimeType={kinds}\n")

    def got(self, app):
        """The files the app was started with."""
        try:
            with open(os.path.join(self.root, "bin", app + ".got")) as f:
                return [os.path.basename(line) for line in f.read().splitlines()]
        except FileNotFoundError:
            return []

    def kept(self):
        try:
            with open(self.choices) as f:
                return f.read()
        except FileNotFoundError:
            return ""

    def tree(self):
        return self.a.inspect.call("tree")

    def nodes(self):
        found, stack = {}, [self.tree()]
        while stack:
            n = stack.pop()
            if n.get("id"):
                found[n["id"]] = n
            stack += n.get("children") or []
        return found

    def words(self):
        return json.dumps(self.tree(), ensure_ascii=False)

    def focused(self):
        return [id for id, n in self.nodes().items() if "focused" in (n.get("states") or [])]

    def chosen(self):
        return sorted(id[len(PREFIX):] for id, n in self.nodes().items() if id.startswith(PREFIX) and "selected" in (n.get("states") or []))

    def selected_file(self):
        return sorted(id for id, n in self.nodes().items() if id.startswith("files-") and "selected" in (n.get("states") or []))

    def key(self, code):
        ask(self.host.ctl, {"cmd": "test_key", "code": code})
        time.sleep(0.1)

    def said(self):
        with open(self.a.err_path, errors="replace") as f:
            return [json.loads(line.split("ow-said: ", 1)[1]) for line in f if "ow-said: " in line]

    def outcome(self):
        """What the app was told in the end."""
        ends = lambda: [s for s in self.said() if s["kind"] != "chosen"]
        wait(ends, 30)
        return (ends() or [{"kind": "nothing"}])[0]

    def dialog(self):
        """Return on the selected row, and the dialog it brings."""
        self.key(ENTER)
        came = wait(lambda: "open-with-confirm" in self.nodes() and "open-with-apps" in self.focused(), 15)
        if not came:
            with open(self.a.err_path, errors="replace") as f:
                raise RuntimeError(f"no dialog: {list(self.nodes())}; {f.read()[-2000:]}")
        time.sleep(0.3)

    def back(self):
        """The dialog is gone and the keyboard is on the list again, on the same row."""
        wait(lambda: "open-with-confirm" not in self.nodes() and self.focused() == ["files"], 5)
        return "open-with-confirm" not in self.nodes() and self.focused() == ["files"], {"focused": self.focused(), "selected": self.selected_file()}

    def picture(self, name):
        os.makedirs(RESULTS, exist_ok=True)
        self.a.inspect.snapshot(os.path.join(RESULTS, f"{name}.png"))

    def stop(self):
        self.a.stop()


def trial(host, name, rows, files, run, default=None):
    t = None
    try:
        t = Trial(host, name, rows, files, default)
        run(t)
    except Exception:
        check(f"open-with-files.{name}", False, traceback.format_exc()[-2500:])
    finally:
        if t:
            t.stop()


ONE = [{"id": "lease", "paths": ["Lease.pdf"]}]
ASKED = [{"id": "lease", "paths": ["Lease.pdf"], "isAsked": True}]
FILES = ["Lease.pdf"]


def cancel(t):
    t.dialog()
    words = t.words()
    check("open-with-files.suggested-only", "Suggested" in words and "Other Apps" not in words and "File type not listed" not in words, "Other Apps" in words)
    check("open-with-files.nothing-chosen", t.chosen() == [], t.chosen())
    t.picture("one-file")
    t.key(ENTER)
    check("open-with-files.return-with-nothing-chosen", "open-with-confirm" in t.nodes() and not t.said(), t.said())
    t.key(DOWN)
    first = t.chosen()
    t.key(DOWN)
    second = t.chosen()
    t.key(UP)
    check("open-with-files.arrows", first == ["Alpha"] and second == ["Beta"] and t.chosen() == ["Alpha"], (first, second, t.chosen()))
    t.key(ESC)
    said = t.outcome()
    back, how = t.back()
    check("open-with-files.escape-cancels", said == {"kind": "canceled"} and not t.got("Alpha") and not t.got("Beta") and t.kept() == "", (said, t.kept()))
    check("open-with-files.focus-back-to-the-row", back and t.selected_file() == ["files-lease"], how)


def once(t):
    t.dialog()
    t.key(DOWN)
    t.key(DOWN)
    t.key(ENTER)
    said = t.outcome()
    wait(lambda: t.got("Beta"), 10)
    check("open-with-files.return-opens-once", said.get("kind") == "answered" and said.get("appId") == "org.example.Beta" and [o["kind"] for o in said["opened"]] == ["delivered"] and "kept" not in said, said)
    check("open-with-files.once-keeps-nothing", t.got("Beta") == ["Lease.pdf"] and not t.got("Alpha") and t.kept() == "", (t.got("Beta"), t.kept()))
    check("open-with-files.chosen-said-first", [s["kind"] for s in t.said()] == ["chosen", "answered"], t.said())
    check("open-with-files.focus-back-after-open", *t.back())


def always_button(t):
    """Presses Always Open: Tab to it, since a file's Return is Open Once."""
    t.key(DOWN)
    seen = []
    for _ in range(6):
        t.key(15)
        seen.append(t.focused())
        if t.focused() == ["open-with-alternate"] or any(id.endswith("alternate") for id in t.focused()):
            t.key(57)
            return True
    check("open-with-files.tab-reaches-always", False, seen)
    return False


def always(t):
    t.dialog()
    if not always_button(t):
        return
    said = t.outcome()
    check("open-with-files.always.kept", said.get("kept") == {"kind": "saved", "didOthersChange": False} and [o["kind"] for o in said["opened"]] == ["delivered"]
          and "application/pdf=org.example.Alpha.desktop" in t.kept(), (said, t.kept()))
    t.back()
    t.key(ENTER)
    wait(lambda: len(t.got("Alpha")) == 2, 15)
    check("open-with-files.always.next-time-no-dialog", t.got("Alpha") == ["Lease.pdf", "Lease.pdf"] and "open-with-confirm" not in t.nodes(), (t.got("Alpha"), t.said()))


def not_kept(t):
    t.dialog()
    # Another program's line that the platform's tool cannot read, written while the dialog is up.
    with open(t.choices, "w") as f:
        f.write("[Default Applications]\nno known line\n")
    if not always_button(t):
        return
    said = t.outcome()
    wait(lambda: t.got("Alpha"), 10)
    check("open-with-files.not-kept.opened-is-opened", said.get("kind") == "answered" and [o["kind"] for o in said["opened"]] == ["delivered"] and t.got("Alpha") == ["Lease.pdf"], said)
    check("open-with-files.not-kept.kept-says-why", said.get("kept") == {"kind": "choicesUnreadable"} and "org.example.Alpha" not in t.kept(), (said.get("kept"), t.kept()))


def not_started(t):
    bad = os.path.join(t.root, "bin", "no-program")
    with open(bad, "w") as f:
        f.write("no program")
    os.chmod(bad, 0o755)
    t.entry("Alpha", bad, "application/pdf;")
    t.dialog()
    if not always_button(t):
        return
    said = t.outcome()
    check("open-with-files.not-started", [o["kind"] for o in said.get("opened", [])] == ["startFailed"] and said.get("kept", {}).get("kind") == "saved", said)


def no_app(t):
    t.key(ENTER)
    said = t.outcome()
    check("open-with-files.no-app", said == {"kind": "noApp", "fileKind": "image/png"} and "open-with-confirm" not in t.nodes() and t.focused() == ["files"], (said, t.focused()))


def several(t):
    t.dialog()
    check("open-with-files.several.sentence", "Choose an app for" in t.words() and "2" in t.words() and " files." in t.words(), t.words()[:0])
    t.picture("several-files")
    t.key(DOWN)
    t.key(ENTER)
    said = t.outcome()
    wait(lambda: len(t.got("Alpha")) == 2, 10)
    check("open-with-files.several.both-open", [o["kind"] for o in said.get("opened", [])] == ["delivered", "delivered"] and t.got("Alpha") == ["Lease.pdf", "Deed.pdf"], (said, t.got("Alpha")))


def several_kinds(t):
    t.key(ENTER)
    said = t.outcome()
    check("open-with-files.several-kinds", said == {"kind": "severalKinds"} and "open-with-confirm" not in t.nodes(), said)


def changed(name, change, want):
    def run(t):
        t.dialog()
        change(t)
        t.key(DOWN)
        t.key(ENTER)
        said = t.outcome()
        time.sleep(1)
        check(f"open-with-files.{name}", [o["kind"] for o in said.get("opened", [])] == [want] and not t.got("Alpha"), (said, t.got("Alpha")))
    return run


def replaced(t):
    """A folder of the same name: the one replacement that changes the kind, which goes by the name."""
    os.remove(t.file("Lease.pdf"))
    os.mkdir(t.file("Lease.pdf"))


def default_chosen(t):
    t.dialog()
    check("open-with-files.default-comes-chosen", t.chosen() == ["Beta"], t.chosen())
    t.key(ESC)
    said = t.outcome()
    check("open-with-files.cancel-keeps-the-default", said == {"kind": "canceled"} and "application/pdf=org.example.Beta.desktop" in t.kept() and not t.got("Beta"), (said, t.kept()))


def main():
    if not os.path.exists(COMPOSITOR):
        print(f"UNJUDGED open-with-files: no compositor at {COMPOSITOR}", flush=True)
        return 1
    host = Ours()
    try:
        trial(host, "cancel", ONE, FILES, cancel)
        trial(host, "once", ONE, FILES, once)
        trial(host, "always", ONE, FILES, always)
        trial(host, "not-kept", ONE, FILES, not_kept)
        trial(host, "not-started", ONE, FILES, not_started)
        trial(host, "no-app", [{"id": "photo", "paths": ["Photo.png"], "isAsked": True}], ["Photo.png"], no_app)
        trial(host, "several", [{"id": "both", "paths": ["Lease.pdf", "Deed.pdf"], "isAsked": True}], ["Lease.pdf", "Deed.pdf"], several)
        trial(host, "several-kinds", [{"id": "both", "paths": ["Lease.pdf", "Photo.png"], "isAsked": True}], ["Lease.pdf", "Photo.png"], several_kinds)
        trial(host, "deleted", ONE, FILES, changed("deleted", lambda t: os.remove(t.file("Lease.pdf")), "fileMissing"))
        trial(host, "moved", ONE, FILES, changed("moved", lambda t: os.rename(t.file("Lease.pdf"), t.file("Moved.pdf")), "fileMissing"))
        trial(host, "replaced", ONE, FILES, changed("replaced", replaced, "kindNotOpened"))
        trial(host, "default", ASKED, FILES, default_chosen, default="Beta")
    finally:
        host.stop()
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
