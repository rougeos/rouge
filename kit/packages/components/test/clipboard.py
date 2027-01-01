#!/usr/bin/env python3
"""Files and text through the clipboard (T3076; kit/docs/protocol.md, `copy`, `readClipboard`,
`watchClipboard`), in test/app/clipboard.tsx under our compositor, with real presses and keys. Two
instances of the app, and a program of another kind that speaks Wayland itself (clipboard_peer.py):

- `files-across`: files copied with a key in one app are read in another, by a key, from a menu and by
  a button, with their names as the text;
- `files-out`: a program that is not ours gets the same list, and the names;
- `mistakes`: a copy of a path that is not a whole one, and of no file, is rejected, and what was
  copied stays;
- `orders`: files copied over a text, and the list offered before or after its text, are read whole;
- `not-pressed`: a read is refused outside a press, a key or a command: as the app starts, after an
  await, and from the backend itself six seconds after the last key;
- `text-over-files`: a text copied in another program takes the place of the files;
- `kinds`: what useClipboard says follows a copy made elsewhere, once the window has the keyboard;
- `our-text`: a text that one app copies is read as text with no files;
- `bad-list`: of a list with lines that name no local file, those are left out;
- `long-list`, `long-text`: more than 1 MiB of names, or of text, is refused and said; the whole of the
  allowed length is read;
- `offered-spelling`, `files-without-text`: kinds in another spelling are read; files are given when
  their text is not;
- `changed-meanwhile`: what another program copies during a read is read whole, never mixed;
- `held`: ten asks while a read waits get its one answer, in one answer's time;
- `silent`: a program that never answers: the read is refused, and the app draws and answers meanwhile;
- `gone`: once the program that copied is gone, there is nothing.

And on sway, one app of two windows, where the second wholly covers the first, which sway then gives no
frames (T3135): what is asked of the clipboard goes through the window in front.

- `front.covered`: a copy, a read and what is offered are answered;
- `front.elsewhere`: the same with the first window on another desktop;
- `front.copy-then-close`: a copy whose window closes in the same turn is made, and answered;
- `front.read-then-close`: a read whose window closes in the same turn is answered, and the next one too;
- `front.first-closed`: the same with the app's first window closed.

    python3 packages/components/test/clipboard.py   # after building test/app/clipboard.tsx

On macOS, by hand or a hosted job: one app, the system's pasteboard and posted keys (`clipboard.mac.…`).

UNJUDGED without our compositor's binary, except where the run must have one (painter.py).
Exit status: the number of failures."""
import json
import unicodedata
from urllib.parse import unquote
import os, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from compositor import COMPOSITOR, ask  # noqa: E402
from edit_menu import OursHand  # noqa: E402
from kitapp import App, InspectError, find, send_input  # noqa: E402
from reading import out  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "clipboard.mjs")
PEER = os.path.join(HERE, "clipboard_peer.py")
# Evdev's codes.
CTRL, G, T, R, L, U, B, M, N, J, K, O = 29, 34, 20, 19, 38, 22, 48, 50, 49, 36, 37, 24
URIS, TEXT = "text/uri-list", "text/plain;charset=utf-8"
MIB = 1 << 20


def until(look, want, timeout=8.0):
    """What `look()` gives once it is `want`, or after `timeout` seconds."""
    end = time.time() + timeout
    while True:
        seen = look()
        if seen == want or time.time() > end:
            return seen
        time.sleep(0.05)


class Desk:
    """Our compositor, and what is on it."""

    def __init__(self, work, side, files):
        self.work, self.side, self.files, self.procs, self.apps, self.n = work, side, files, [], [], 0

    def request(self, req):
        return ask(self.side.ctl, req)

    def windows(self):
        return {w["id"]: w for w in self.request({"cmd": "windows"})["windows"] if w["mapped"]}

    def new_window(self, before):
        found = until(lambda: bool(set(self.windows()) - before), True, 20)
        assert found, "no window"
        return (set(self.windows()) - before).pop()

    def app(self):
        before = set(self.windows())
        env = {**self.side.env, "CLIP_FILES": json.dumps(self.files), "KIT_OVERLAY_SURFACES": "1", "KIT_NEW_INSTANCE": "1"}
        app = App(bundle=BUNDLE, size="460x420", cwd=KIT, env=env, n=len(self.apps))
        self.apps.append(app)
        app.wait_first_frame(30)
        app.wait_sockets()
        app.window = self.new_window(before)
        self.focus(app.window)
        return app

    def focus(self, window):
        self.request({"cmd": "test_focus", "id": window})
        assert until(lambda: self.windows()[window]["focused"], True), "the window did not get the keyboard"

    def hand(self, app):
        return OursHand(self.request, self.windows()[app.window])

    def key(self, app, code):
        self.focus(app.window)
        app.inspect.idle(5)
        self.hand(app).key(code, CTRL)

    def press(self, app, id, focus=True):
        """A press in the middle of `id`. Not `focus` with a menu open: the keyboard is the menu's."""
        if focus:
            self.focus(app.window)
        x, y, w, h = find(app.tree(), id)["bounds"]
        self.hand(app).press(x + w / 2, y + h / 2)

    def read(self, app, by="key"):
        """What one read gives, asked by a key, from the menu bar or by the button."""
        before = int(out(app, "reads"))
        if by == "key":
            self.key(app, R)
        elif by == "button":
            self.press(app, "read")
        else:
            self.press(app, "bar-clip")
            assert until(lambda: bool(find(app.tree(), "bar-clip-menu-clip.read")), True), "the menu did not open"
            app.inspect.idle(5)
            self.press(app, "bar-clip-menu-clip.read", focus=False)
        # (A source that is silent is waited for 1.5 s.)
        assert until(lambda: out(app, "reads"), str(before + 1)) == str(before + 1), "the read was not answered"
        said = out(app, "read")
        return said if said.startswith("error") else json.loads(said)

    def peer(self, mode, *args):
        """The other program, with the keyboard: `offer` with a dict of kind to bytes, None, or
        (bytes, release path), `later` the same copied at its first key, or `read` with kinds."""
        if mode in ("offer", "later"):
            self.n += 1
            spec = {}
            for i, (kind, data) in enumerate(args[0].items()):
                release = None
                if isinstance(data, tuple):
                    data, release = data
                if data is not None:
                    path = os.path.join(self.work, f"offer-{self.n}-{i}")
                    with open(path, "wb") as f:
                        f.write(data)
                    data = path
                spec[kind] = data if release is None else [data, release]
            args = [json.dumps(spec)]
        before = set(self.windows())
        said = os.path.join(self.work, f"peer-{len(self.procs)}.log")
        with open(said, "w") as log:
            proc = subprocess.Popen([sys.executable, PEER, mode, *args], env={**os.environ, **self.side.env}, stdout=log, stderr=subprocess.STDOUT)
        self.procs.append(proc)
        proc.said = lambda: open(said).read().split("\n")
        try:
            proc.window = self.new_window(before)
        except AssertionError:
            raise AssertionError(f"the program showed no window: {proc.said()}") from None
        self.focus(proc.window)
        if mode == "offer":
            assert until(lambda: "copied" in proc.said(), True), proc.said()
        return proc

    def end_peer(self, proc):
        proc.kill()
        proc.wait()
        assert until(lambda: proc.window in self.windows(), False) is False, "the program's window stayed"

    def end(self):
        for proc in self.procs:
            if proc.poll() is None:
                proc.kill()
                proc.wait()
        for app in self.apps:
            app.stop()


def judge(name, got, want):
    check(f"clipboard.{name}", got == want, {"got": got, "want": want} if got != want else got)


def uris(*paths):
    return "".join(f"file://{p}\r\n" for p in paths).encode()


def checks(desk):
    files = desk.files
    names = "a b.txt\né#?%.txt"
    whole = {"files": files, "text": names}

    b = desk.app()
    until(lambda: out(b, "start") != "none", True)
    a = desk.app()

    desk.key(a, G)
    copied = until(lambda: out(a, "copy"), "files")
    desk.focus(b.window)
    kinds = until(lambda: out(b, "kinds"), "files,text")
    got = [copied, kinds, desk.read(b), desk.read(b, "menu"), desk.read(b, "button"), desk.read(a)]
    judge("files-across", got, ["files", "files,text", whole, whole, whole, whole])

    desk.key(a, M)
    relative = until(lambda: out(a, "copy").startswith("error: ") and "absolute" in out(a, "copy"), True)
    desk.key(a, N)
    empty = until(lambda: "empty" in out(a, "copy"), True)
    desk.focus(b.window)
    judge("mistakes", [relative, empty, desk.read(b)], [True, True, whole])

    reader = desk.peer("read", URIS, TEXT)
    desk.hand(a).key(R)
    want = [f"read {URIS} {uris(files[0].replace(' ', '%20'), '/tmp/clip/%C3%A9%23%3F%25.txt').hex()}", f"read {TEXT} {names.encode().hex()}"]
    got = until(lambda: [l for l in reader.said() if l.startswith("read ")], want)
    judge("files-out", got, want)
    desk.end_peer(reader)

    desk.key(b, L)
    late = until(lambda: out(b, "late"), "error: notPressed")
    # The backend's own refusal, by its own words: six seconds after the key that asked for it.
    unasked = "error: readClipboard: notPressed"
    desk.key(b, U)
    said = until(lambda: out(b, "late"), unasked, 10.0)
    judge("not-pressed", [out(b, "start"), late, said], [unasked, "error: notPressed", unasked])

    # B has the keyboard no more: what it says of the clipboard is as it was, until it has it again.
    other = desk.peer("offer", {TEXT: b"elsewhere"})
    desk.focus(b.window)
    kinds = until(lambda: out(b, "kinds"), ",text")
    judge("kinds", kinds, ",text")
    judge("text-over-files", desk.read(b), {"files": [], "text": "elsewhere"})
    desk.end_peer(other)
    desk.focus(b.window)
    got = [until(lambda: out(b, "kinds"), ","), desk.read(b)]
    judge("gone", got, [",", {"files": [], "text": None}])

    desk.key(a, T)
    copied = until(lambda: out(a, "copy"), "text")
    desk.focus(b.window)
    judge("our-text", [copied, until(lambda: out(b, "kinds"), ",text"), desk.read(b)], ["text", ",text", {"files": [], "text": "words"}])

    def offered(offers):
        peer = desk.peer("offer", offers)
        desk.focus(b.window)
        app_kinds = ("files" if any(k.lower() == URIS for k in offers) else "") + "," + ("text" if any(k.startswith("text/plain") for k in offers) else "")
        assert until(lambda: out(b, "kinds"), app_kinds) == app_kinds, ("kinds", out(b, "kinds"), app_kinds)
        seen = desk.read(b)
        desk.end_peer(peer)
        desk.focus(b.window)
        assert until(lambda: out(b, "kinds"), ",") == ",", "the copy stayed"
        return seen

    # Both ways between the two, in both orders: a text, then files over it, and back.
    got = []
    for writer, other in ((a, b), (b, a)):
        desk.key(writer, T)
        until(lambda: out(writer, "copy"), "text")
        desk.focus(other.window)
        got.append(desk.read(other))
        desk.key(writer, G)
        until(lambda: out(writer, "copy"), "files")
        desk.focus(other.window)
        got.append(desk.read(other))
    # And the kinds of another program's, in the order Files offers them and the other way.
    one = uris("/one")
    got += [offered({URIS: one, TEXT: b"one"}), offered({TEXT: b"one", URIS: one})]
    judge("orders", got, [{"files": [], "text": "words"}, whole] * 2 + [{"files": ["/one"], "text": "one"}] * 2)

    bad = (b"# a list\r\nhttps://example.org/a\r\nfile://elsewhere/etc/x\r\nfile:///ok%20one\r\nfile:relative\r\nfile:///a%00b\r\n"
           b"file:///a%2Fb\r\nfile:///half%2\r\nfile://localhost/two\r\n")
    judge("bad-list", offered({URIS: bad}), {"files": ["/ok one", "/two"], "text": None})

    # 1024 names that count 1024 bytes each, 16 of them for the file, are the most.
    line = "/" + "n" * 1007
    most = offered({URIS: uris(*[line] * 1024)})
    over = offered({URIS: uris(*[line] * 1025)})
    judge("long-list", [most, over], [{"files": 1024, "text": None}, "error: tooLarge"])
    most = offered({TEXT: b"t" * MIB})
    over = offered({TEXT: b"t" * (MIB + 1)})
    judge("long-text", [most, over], [{"files": [], "text": MIB}, "error: tooLarge"])

    # Kinds are asked for as they are offered, and a space before `charset` is the same kind.
    judge("offered-spelling", offered({"Text/URI-List": one, "text/plain; charset=UTF-8": b"one"}), {"files": ["/one"], "text": "one"})
    # Files that came are given without a text that did not, or that is too long.
    got = [offered({URIS: one, TEXT: None}), offered({URIS: one, TEXT: b"t" * (MIB + 1)})]
    judge("files-without-text", got, [{"files": ["/one"], "text": None}] * 2)

    # Another copy is made while the list is on its way: nothing of the first is mixed with it.
    release = os.path.join(desk.work, "release")
    second = desk.peer("later", {URIS: uris("/two"), TEXT: b"two"})
    first = desk.peer("offer", {URIS: (one, release), TEXT: b"one"})
    desk.focus(b.window)
    until(lambda: out(b, "kinds"), "files,text")
    before = int(out(b, "reads"))
    desk.key(b, R)
    asked = until(lambda: f"asked {URIS}" in first.said(), True)
    desk.focus(second.window)
    desk.hand(second).key(B)
    copied = until(lambda: "copied" in second.said(), True)
    # (A press in B, after which the desktop gives it what is copied now.)
    desk.focus(b.window)
    desk.hand(b).key(B, CTRL)
    until(lambda: out(b, "beats"), "1", 1.0)
    open(release, "w").close()
    until(lambda: int(out(b, "reads")) - before, 1)
    judge("changed-meanwhile", [asked, copied, json.loads(out(b, "read")) if not out(b, "read").startswith("error") else out(b, "read")],
          [True, True, {"files": ["/two"], "text": "two"}])
    desk.end_peer(first)
    desk.end_peer(second)
    desk.focus(b.window)
    assert until(lambda: out(b, "kinds"), ",") == ",", "the copy stayed"

    silent = desk.peer("offer", {URIS: None, TEXT: b"x"})
    desk.focus(b.window)
    until(lambda: out(b, "kinds"), "files,text")
    before = int(out(b, "reads"))
    desk.key(b, R)
    asked = until(lambda: f"asked {URIS}" in silent.said(), True)
    # The app goes on while it waits: another key of its is heard and drawn.
    desk.hand(b).key(B, CTRL)
    meanwhile = [until(lambda: out(b, "beats"), "2", 1.0), int(out(b, "reads")) - before]
    answered = until(lambda: int(out(b, "reads")) - before, 1)
    said = out(b, "read")
    judge("silent", [asked, meanwhile, answered, said], [True, ["2", 0], 1, "error: noAnswer"])
    # A held Paste: ten asks while the one read waits for the silent program take one answer's time.
    before, sources, began = int(out(b, "reads")), silent.said().count(f"asked {URIS}"), time.time()
    for _ in range(10):
        desk.hand(b).key(R, CTRL)
    answered = until(lambda: int(out(b, "reads")) - before, 10, 30.0)
    took = time.time() - began
    got = [answered, out(b, "read"), silent.said().count(f"asked {URIS}") - sources <= 2, took < 6]
    check("clipboard.held", got == [10, "error: noAnswer", True, True], {"got": got, "took": round(took, 1), "asked": silent.said().count(f"asked {URIS}") - sources})
    desk.end_peer(silent)


def sway_windows(app):
    """The app's windows on sway by title: each one's id and rectangle."""
    tree = json.loads(subprocess.run(["swaymsg", "-t", "get_tree", "-r"], capture_output=True, text=True, timeout=5).stdout)
    found, stack = {}, [tree]
    while stack:
        n = stack.pop()
        if n.get("pid") == app.p.pid and n.get("type") in ("con", "floating_con"):
            r = n["rect"]
            found[n["name"]] = {"id": n["id"], "box": [r["x"], r["y"], r["x"] + r["width"], r["y"] + r["height"]]}
        stack += n.get("nodes", []) + n.get("floating_nodes", [])
    return found


def sway(window, *what):
    subprocess.run(["swaymsg", f"[con_id={window['id']}]", *what], capture_output=True, timeout=5, check=True)


def front(files):
    """Two windows of one app on sway, `b` wholly over `a`."""
    env = {"CLIP_FILES": json.dumps(files), "CLIP_TWO": "1", "KIT_NEW_INSTANCE": "1"}
    app = App(bundle=BUNDLE, size=None, cwd=KIT, env=env)
    titles = ["Clipboard a", "Clipboard b"]

    def key(code):
        # (Of the window in front alone: a covered one that has something to draw never comes to rest.)
        shown = sway_windows(app)
        if "Clipboard a" in shown:
            app.inspect.idle(5, surface="b" if "Clipboard b" in shown else "a")
        else:
            # With the first window closed the renderer does not call the other at rest: what follows waits
            # for its own answer.
            time.sleep(0.5)
        # (A virtual keyboard says its held modifiers itself: 4 is Control.)
        send_input(f"key {CTRL} down\nmods 4\nkey {code} down\nkey {code} up\nmods 0\nkey {CTRL} up\n")

    def cover():
        """`a`, and `b` over it with the keyboard; both are there first."""
        assert until(lambda: sorted(sway_windows(app)), titles, 20) == titles, ("windows", sway_windows(app))
        time.sleep(0.5)
        now = sway_windows(app)
        a, b = now["Clipboard a"], now["Clipboard b"]
        sway(a, "move", "position", "60", "80")
        sway(b, "move", "position", "40", "40")
        sway(b, "focus")
        time.sleep(0.5)
        now = sway_windows(app)
        a, b = now["Clipboard a"]["box"], now["Clipboard b"]["box"]
        assert b[0] <= a[0] and b[1] <= a[1] and b[2] >= a[2] and b[3] >= a[3], ("a is not covered", a, b)

    def said(name, want):
        return until(lambda: out(app, name), want, 6.0)

    def read():
        before = int(out(app, "reads"))
        key(R)
        said("reads", str(before + 1))
        return out(app, "read") if out(app, "reads") == str(before + 1) else "not answered"

    def round_trip(code, copied, kinds, want):
        key(code)
        got = [said("copy", copied), said("kinds", kinds), read()]
        return got == [copied, kinds, want], {"got": got, "want": [copied, kinds, want]}

    words = '{"files":[],"text":"words"}'
    whole = json.dumps({"files": files, "text": "a b.txt\né#?%.txt"}, separators=(",", ":"), ensure_ascii=False)
    try:
        app.wait_first_frame(30)
        app.wait_sockets()
        cover()
        check("clipboard.front.covered", *round_trip(T, "text", ",text", words))
        sway(sway_windows(app)["Clipboard a"], "move", "container", "to", "workspace", "9")
        time.sleep(0.5)
        check("clipboard.front.elsewhere", *round_trip(G, "files", "files,text", whole))
        # (Back to this workspace, and under `b` again.)
        sway(sway_windows(app)["Clipboard a"], "move", "container", "to", "workspace", "current")
        cover()
        key(J)
        got = [said("copy", "parting"), sorted(sway_windows(app)), read()]
        want = ["parting", titles[:1], '{"files":[],"text":"parting"}']
        check("clipboard.front.copy-then-close", got == want, {"got": got, "want": want})
        key(O)
        cover()
        before = int(out(app, "reads"))
        key(K)
        got = [said("reads", str(before + 1)), out(app, "read"), sorted(sway_windows(app)), read()]
        want = [str(before + 1), '{"files":[],"text":"parting"}', titles[:1], '{"files":[],"text":"parting"}']
        check("clipboard.front.read-then-close", got == want, {"got": got, "want": want})
        key(O)
        cover()
        sway(sway_windows(app)["Clipboard a"], "kill")
        assert until(lambda: sorted(sway_windows(app)), titles[1:]) == titles[1:], ("a stayed", sway_windows(app))
        check("clipboard.front.first-closed", *round_trip(T, "text", ",text", words))
    except (AssertionError, InspectError) as e:
        check("clipboard.front.stuck", False, {"why": str(e)})
    finally:
        app.stop()


# macOS's codes for the keys of the same letters.
MAC_G, MAC_R = 5, 15
MAC_NAMES = ("not-pressed", "copy", "read", "elsewhere")
# The files on the pasteboard, as any app of the system reads them.
MAC_FILES = """import AppKit
for item in NSPasteboard.general.pasteboardItems ?? [] {
    print(item.string(forType: .fileURL) ?? "no file url: \\(item.types.map { $0.rawValue })")
}
"""


def composed(value):
    """macOS gives a path's accents apart from their letters (NFD): the same file, compared as one form."""
    return unicodedata.normalize("NFC", value)


def mac():
    """On macOS, with one app and the system's own pasteboard, and keys posted through the system."""
    from mac_input import main as run
    files = ["/tmp/clip/a b.txt", "/tmp/clip/é#?%.txt"]
    names = "a b.txt\né#?%.txt"
    utf8 = {**os.environ, "LANG": "en_US.UTF-8", "LC_CTYPE": "UTF-8"}
    def said(*argv):
        done = subprocess.run(argv, capture_output=True, text=True, env=utf8, timeout=30)
        return done.stdout.strip() if done.returncode == 0 else f"exit {done.returncode}: {done.stderr.strip()[-500:]}"

    # The pasteboard gives another program the URL of a file that is there, and none of one that is not.
    os.makedirs("/tmp/clip", exist_ok=True)
    for name in files:
        open(name, "a").close()

    def ask(window, verdict):
        app = window.app
        seen = until(lambda: out(app, "start"), "error: readClipboard: notPressed")
        verdict("not-pressed", seen == "error: readClipboard: notPressed", seen)
        window.post("cmdkey", MAC_G)
        got = [until(lambda: out(app, "copy"), "files"), said("pbpaste"), said("swift", "-e", MAC_FILES)]
        there = [composed(unquote(u)) for u in got[2].splitlines()]
        want = ["files", names, ["file://" + f for f in files]]
        copied = [got[0], got[1], there] == want, {"got": got, "want": want}
        window.post("cmdkey", MAC_R)
        until(lambda: out(app, "reads"), "1")
        got = [out(app, "read"), out(app, "kinds")]
        verdict("read", [composed(got[0]), got[1]] == [json.dumps({"files": files, "text": names}, separators=(",", ":"), ensure_ascii=False), "files,text"], got)
        subprocess.run(["pbcopy"], input="elsewhere", text=True, env=utf8, timeout=30)
        window.post("cmdkey", MAC_R)
        until(lambda: out(app, "reads"), "2")
        got = [out(app, "read"), until(lambda: out(app, "kinds"), ",text")]
        verdict("elsewhere", got == ['{"files":[],"text":"elsewhere"}', ",text"], got)
        verdict("copy", *copied)

    return run("clipboard.mac", MAC_NAMES, BUNDLE, "460x420", ask, {"CLIP_FILES": json.dumps(files)})


def main():
    from several_windows import Ours
    if not os.path.exists(BUNDLE):
        check("clipboard.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (its part builds it)")
        return len(failures)
    front(["/tmp/clip/a b.txt", "/tmp/clip/é#?%.txt"])
    if not os.access(COMPOSITOR, os.X_OK):
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("clipboard", False, {"error": "no compositor, and this run must have one"})
        else:
            print("UNJUDGED clipboard: SKIPPED, no compositor (KIT_COMPOSITOR)", flush=True)
        return len(failures)
    os.makedirs(os.path.join(KIT, "build"), exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="cl-", dir=os.path.join(KIT, "build")) as work:
        desk = Desk(work, Ours(work), ["/tmp/clip/a b.txt", "/tmp/clip/é#?%.txt"])
        try:
            checks(desk)
        except AssertionError as e:
            seen = {n: {r: out(app, r) for r in ("kinds", "read", "reads", "copy", "start", "late", "beats")} for n, app in enumerate(desk.apps)}
            check("clipboard.stuck", False, {"why": str(e), "apps": seen})
        finally:
            desk.end()
            desk.side.end()
    return len(failures)


if __name__ == "__main__":
    sys.exit(mac() if sys.platform == "darwin" else main())
