#!/usr/bin/env python3
"""The Open With dialog (T2658) in a window under our compositor, with its real keys and pointer: a
trial of the design, not yet a part of any run. The app is test/app/openWith.tsx:

    cd desktop/apps/shell-questions
    node ../../../kit/packages/cli/node/cli.mjs build --entry test/app/openWith.tsx --css ../shell/src/app.css --out test/app/dist/openWith.mjs
    python3 test/open_with.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import os, sys, tempfile, time, traceback

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", "..", "..", "kit"))
for folder in (("tests", "lib"), ("packages", "components", "test")):
    sys.path.insert(0, os.path.join(KIT, *folder))
from checks import check, failures  # noqa: E402
from focus_at_start import COMPOSITOR, Ours, ask, wait  # noqa: E402
from kitapp import App  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "openWith.mjs")
FILES = os.environ.get("KIT_JOB_FILES") or os.path.join(KIT, "tests", "results", "open-with")
TAB, ENTER, SPACE, ESC, UP, DOWN = 15, 28, 57, 1, 103, 108
CODES = dict(zip("qwertyuiop", range(16, 26))) | dict(zip("asdfghjkl", range(30, 39))) | dict(zip("zxcvbnm", range(44, 51))) | dict(zip("1234567890", range(2, 12))) | {" ": SPACE}
PREFIX = "open-with-org.example."


class Dialog:
    """One case in an app of its own, from before the dialog comes."""

    def __init__(self, host, case):
        self.host = host
        self.go = os.path.join(tempfile.mkdtemp(prefix="ow-"), "go")
        self.a = App(bundle=BUNDLE, size="480x700", painter="cpu", n=0, cwd=os.path.dirname(HERE),
                     env={"OW_CASE": case, "OW_GO": self.go, "KIT_APP_ID": "com.rougeos.OpenWithTrial", **host.env()})
        self.a.wait_first_frame(60)
        self.a.wait_sockets()
        wait(lambda: host.active(self.a), 10)
        time.sleep(0.5)

    def come(self):
        """Has the dialog come, and returns as soon as it is in the tree, with the time it was asked for."""
        began = time.monotonic()
        open(self.go, "w").close()
        end = began + 10
        while time.monotonic() < end:
            if "open-with-confirm" in self.nodes():
                return began
            time.sleep(0.005)
        raise RuntimeError(f"no dialog: {list(self.nodes())}")

    def show(self):
        """The dialog, past its half second."""
        self.come()
        time.sleep(1)

    def nodes(self):
        found, stack = {}, [self.a.inspect.call("tree")]
        while stack:
            n = stack.pop()
            if n.get("id"):
                found[n["id"]] = n
            stack += n.get("children") or []
        return found

    def has(self, id, state):
        return state in (self.nodes().get(id, {}).get("states") or [])

    def focused(self):
        return [id for id, n in self.nodes().items() if "focused" in (n.get("states") or [])]

    def chosen(self):
        return sorted(id[len(PREFIX):] for id, n in self.nodes().items() if id.startswith(PREFIX) and "selected" in (n.get("states") or []))

    def chooses(self, name):
        wait(lambda: self.chosen() == [name], 3)
        return self.chosen() == [name]

    def rows(self):
        return [id for id in self.nodes() if id.startswith(PREFIX)]

    def is_whole(self, name):
        nodes = self.nodes()
        row, list_ = nodes.get(PREFIX + name), nodes.get("open-with-apps")
        if not row or not list_:
            return False, {"row": row and row["bounds"], "list": list_ and list_["bounds"]}
        (_, y, _, h), (_, top, _, height) = row["bounds"], list_["bounds"]
        return y >= top - 0.5 and y + h <= top + height + 0.5 and h > 0, {"row": row["bounds"], "list": list_["bounds"]}

    def key(self, code):
        ask(self.host.ctl, {"cmd": "test_key", "code": code})
        time.sleep(0.05)

    def type(self, text):
        # Past the time in which letters add up to one name.
        time.sleep(1.1)
        for letter in text:
            self.key(CODES[letter])

    def at(self, id):
        window = next(w for w in ask(self.host.ctl, {"cmd": "windows"})["windows"] if w.get("focused"))
        x, y, w, h = self.nodes()[id]["bounds"]
        return window["x"] + x + min(w / 2, 100), window["y"] + y + h / 2

    def button(self, x, y, state):
        ask(self.host.ctl, {"cmd": "test_button", "x": x, "y": y, "state": state})

    def click(self, id, times=1):
        x, y = self.at(id)
        for _ in range(times):
            self.button(x, y, "press")
            self.button(x, y, "release")
            time.sleep(0.05)

    def said(self):
        with open(self.a.err_path, errors="replace") as f:
            return [line.split("ow-said: ", 1)[1].strip() for line in f if "ow-said: " in line]

    def says(self, *lines):
        """These answers and no more, a second after the first of them."""
        wait(lambda: self.said(), 3)
        time.sleep(1)
        if self.said() != list(lines):
            with open(self.a.err_path, errors="replace") as f:
                print(f"NOTE said {self.said()}, the dialog is {'there' if 'open-with-confirm' in self.nodes() else 'gone'}, focus {self.focused()}; the app: {f.read()[-1500:]!r}", flush=True)
        return self.said() == list(lines)

    def stays(self):
        """No answer, and the dialog still there, a second on."""
        time.sleep(1)
        return not self.said() and "open-with-confirm" in self.nodes()

    def picture(self, name):
        os.makedirs(FILES, exist_ok=True)
        self.a.inspect.snapshot(os.path.join(FILES, f"{name}.png"))

    def stop(self):
        self.a.stop()


def trial(host, name, case, run):
    d = None
    try:
        d = Dialog(host, case)
        run(d)
    except Exception:
        check(f"open-with.{name}", False, traceback.format_exc()[-1500:])
    finally:
        if d:
            d.stop()


def file_keys(d):
    d.show()
    check("open-with.file.nothing-chosen", d.chosen() == [] and d.has("open-with-confirm", "disabled"), {"chosen": d.chosen(), "focused": d.focused()})
    check("open-with.file.list-has-keyboard", d.focused() == ["open-with-apps"], d.focused())
    d.picture("file")
    d.key(ENTER)
    check("open-with.file.return-with-nothing-chosen", d.stays(), d.said())
    d.click(PREFIX + "Preview")
    check("open-with.file.click-row", d.chooses("Preview") and not d.said(), (d.chosen(), d.said()))
    d.key(DOWN)
    down = d.chooses("Quill")
    d.key(DOWN)
    across = d.chooses("Browser")
    d.key(UP)
    up = d.chooses("Quill")
    check("open-with.file.arrows", down and across and up, (down, across, up, d.chosen()))
    d.type("bo")
    check("open-with.file.type-a-name", d.chooses("Books"), d.chosen())
    d.type("pl")
    check("open-with.file.type-another", d.chooses("Player"), d.chosen())
    d.key(ENTER)
    check("open-with.file.return-opens-once", d.says("open org.example.Player once"), d.said())


def file_double(d):
    d.show()
    d.click(PREFIX + "Quill", 2)
    check("open-with.file.double-press-once", d.says("open org.example.Quill once"), d.said())


def file_escape(d):
    d.show()
    d.key(ESC)
    check("open-with.file.escape", d.says("cancel"), d.said())


def link_first(d):
    began = d.come()
    d.key(ENTER)
    d.key(SPACE)
    soon = time.monotonic() - began
    check("open-with.link3.return-and-space-at-once", d.stays(), {"said": d.said(), "within_s": round(soon, 3)})
    check("open-with.link3.nothing-chosen", d.chosen() == [] and d.has("open-with-confirm", "disabled"), {"chosen": d.chosen(), "focused": d.focused()})
    check("open-with.link3.list-has-no-keyboard", "open-with-apps" not in d.focused(), d.focused())
    d.picture("link3")
    node = d.nodes()[PREFIX + "Studio"]
    said = node.get("label") or node.get("name") or ""
    check("open-with.link3.row-as-a-files", node["bounds"][3] == 36, node["bounds"])
    check("open-with.link3.heard", all(word in said for word in ("Studio", "Flathub", "org.example.Studio")), said)
    seen, at_list = [], None
    for _ in range(6):
        d.key(TAB)
        time.sleep(0.2)
        seen.append(d.focused())
        if d.focused() == ["open-with-apps"] and at_list is None:
            at_list = d.chosen()
            d.key(DOWN)
            check("open-with.link3.list-takes-focus-with-nothing-chosen", at_list == [] and d.chooses("Studio"), (at_list, d.chosen()))
    reached = {id for ids in seen for id in ids}
    check("open-with.link3.tab-reaches-all", {"open-with-apps", "open-with-cancel", "open-with-confirm"} <= reached, seen)
    d.click(PREFIX + "Beta", 2)
    check("open-with.link3.double-press-only-chooses", d.chooses("Beta") and d.stays(), (d.chosen(), d.said()))
    d.click("open-with-confirm")
    check("open-with.link3.choose-and-open", d.says("open org.example.Beta always"), d.said())


def link_early_click(d):
    began = d.come()
    d.click("open-with-confirm")
    d.click("open-with-cancel")
    soon = time.monotonic() - began
    check("open-with.link1.click-in-first-half-second", soon < 0.5 and d.stays(), {"said": d.said(), "within_s": round(soon, 3)})
    d.click("open-with-confirm")
    check("open-with.link1.click-after", d.says("open org.example.Studio always"), d.said())


def link_one_keys(d):
    began = d.come()
    d.key(ENTER)
    d.key(SPACE)
    soon = time.monotonic() - began
    check("open-with.link1.return-and-space-at-once", d.stays(), {"said": d.said(), "within_s": round(soon, 3)})
    check("open-with.link1.comes-chosen", d.chosen() == ["Studio"] and not d.has("open-with-confirm", "disabled"), d.chosen())
    d.key(ENTER)
    check("open-with.link1.return-opens-nothing", d.stays(), {"said": d.said(), "focused": d.focused()})
    d.picture("link1")
    d.key(ESC)
    check("open-with.link1.escape", d.says("cancel"), d.said())


def many_file(d):
    d.show()
    d.picture("many")
    check("open-with.long.mounts-near-view", 0 < len(d.rows()) < 60, f"{len(d.rows())} rows of 150 in the tree")
    whole, how = d.is_whole("App120")
    check("open-with.long.default-whole-at-open", d.chosen() == ["App120"] and whole, how)
    for _ in range(12):
        d.key(DOWN)
    d.chooses("App132")
    whole, how = d.is_whole("App132")
    check("open-with.long.arrows-down-whole", d.chosen() == ["App132"] and whole, how)
    for _ in range(20):
        d.key(UP)
    d.chooses("App112")
    whole, how = d.is_whole("App112")
    check("open-with.long.arrows-up-whole", d.chosen() == ["App112"] and whole, how)
    d.type("app007")
    d.chooses("App007")
    time.sleep(0.5)
    whole, how = d.is_whole("App007")
    check("open-with.long.typed-name-whole", d.chosen() == ["App007"] and whole, how)
    d.type("app150")
    d.chooses("App150")
    time.sleep(0.5)
    whole, how = d.is_whole("App150")
    check("open-with.long.last-whole", d.chosen() == ["App150"] and whole, how)
    d.picture("many-last")


def long_link(d):
    d.show()
    for _ in range(3):
        if d.focused() == ["open-with-apps"]:
            break
        d.key(TAB)
        time.sleep(0.2)
    halves = []
    for i in range(1, 13):
        d.key(DOWN)
        d.chooses(f"App{i}")
        time.sleep(0.2)
        whole, how = d.is_whole(f"App{i}")
        if not whole:
            halves.append((i, how))
    check("open-with.long.link-rows-whole", not halves and d.chosen() == ["App12"], (d.chosen(), halves))
    d.picture("link12-last")


def main():
    if not os.path.exists(COMPOSITOR):
        print(f"UNJUDGED open-with: no compositor at {COMPOSITOR}", flush=True)
        return 1
    host = Ours()
    try:
        for name, case, run in (("file.keys", "file", file_keys), ("file.double", "file", file_double), ("file.escape", "file", file_escape),
                                ("link3", "link3", link_first), ("link1.click", "link1", link_early_click), ("link1.keys", "link1", link_one_keys),
                                ("long.file", "many", many_file), ("long.link", "link12", long_link)):
            trial(host, name, case, run)
    finally:
        host.stop()
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
