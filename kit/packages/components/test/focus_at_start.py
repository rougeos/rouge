"""A field that asks for the focus at start (T353): the window of test/app/focusAtStart.tsx, whose
TextInput has shouldAutoFocus, once the window is the active one:

- first: the field is in the window's first frame;
- later: the field is mounted half a second after the first frame, as an app's is once its data
  has loaded;
- taken: another field has the focus (given by the inspect) when the field is mounted 1.5 s
  after the first frame: the focus stays on the other, and what is typed lands there;
- scoped: a field that asks, first in the tree but inside a container that ignores focus at start
  (`ignoresAutoFocus`), and the field after it outside: the outside one takes the focus;
- list: a list that asks (List's `shouldAutoFocus`, the panel a window starts in; T094) has the
  focus;
- list-scoped: that list first in the tree inside a container that ignores focus at start, and a
  field after it outside: the field takes the focus, the list does not;
- replaced: a field that asks and has the focus is replaced by another that asks, in one change
  (Enter): the new one has the focus and what is typed next lands in it (T1629);
- replaced-button: the same where a focused button, pressed, makes way for the field;
- moved: the field that asks is replaced, and the app moves the focus elsewhere in the same change:
  the focus is where the app put it;
- kept: the field that asks is replaced while the focus is in another field: it stays there;
- twice-window: as `replaced`, in the app's second window, with another change right behind it, which
  that window has not taken the first one before (KIT_TEST_HOLD_SHARES, the checks' build): the new
  one has the focus all the same (T2486);
- page-same, page-other, page-gone: a focused button, pressed with Space, goes away with its page,
  which a field that asks and (same: under the same testID; other: under another; gone: none) a
  switched-off button replace, before one more button: the field has the focus and what is typed
  lands in it, and Tab goes from it past the switched-off button to the last one (T3002);
- page-off: the button stays and is only switched off as the field comes: it keeps the keyboard;
- twice-surface: the same in a shell surface, under sway alone;

each under the test session's compositor (sway) and under ours (desktop/compositor, headless, with
its test input; the binary as painter.py finds it, else that half is UNJUDGED). In each case the
field is focused (the inspect tree's `focused` state) within 3 s of the window being active, and
"hi" typed at the keyboard lands in it (the app's "fs-typed: hi" line); in `taken`, it is not.

Then the canvas, under sway, with an entry whose field asks for the focus (written for the check
under tests/results, so no such entry is in the canvas's own list): an entry is a preview, and its
field does not take the focus at start, so the canvas keeps its keys (D switches the appearance,
Down chooses the next entry):

- canvas.launch: the canvas opened on that entry;
- canvas.switch: the canvas opened on another entry, then switched to it with nothing focused
  (the inspect's press, as the control interface switches);
- canvas.focused: the focused canvas (a task's preview) on that entry, where D is the key.

Linux, in the headless session:

    python3 packages/components/test/focus_at_start.py   # after building test/app/focusAtStart.tsx

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, shutil, signal, socket, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App  # noqa: E402
from checks import check, failures  # noqa: E402
from reading import focused  # noqa: E402
from waits import at_rest  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "focusAtStart.mjs")
COMPOSITOR = os.environ.get("KIT_COMPOSITOR") or os.path.join(KIT, "target", "compositor", "rouge-compositor")
# evdev codes of the keys typed under our compositor.
KEY_H, KEY_I, KEY_ENTER, KEY_SPACE, KEY_TAB = 35, 23, 28, 57, 15
# What shows the field, by the inspect's name of it, and what the app is started with.
TWICE = {"twice-window": ("b", {}), "twice-surface": ("focus-panel", {"KIT_SHELL": "1"})}
MODES = ("first", "later", "taken", "scoped", "list", "list-scoped", "replaced", "replaced-button", "moved", "kept", "twice-window",
         "page-same", "page-other", "page-gone", "page-off")


def ask(path, req, timeout=10):
    with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as s:
        s.settimeout(timeout)
        s.connect(path)
        s.sendall((json.dumps(req) + "\n").encode())
        buf = b""
        while not buf.endswith(b"\n"):
            chunk = s.recv(4096)
            if not chunk:
                break
            buf += chunk
    return json.loads(buf)


def wait(pred, timeout):
    end = time.time() + timeout
    while time.time() < end:
        v = pred()
        if v:
            return v
        time.sleep(0.05)
    return pred()


def typed(a, mark="fs-typed: "):
    try:
        return [l.split(mark, 1)[1].strip() for l in open(a.err_path, errors="replace") if mark in l]
    except OSError:
        return []


class Sway:
    name = "sway"

    def env(self):
        return {}

    def active(self, a):
        tree = json.loads(subprocess.run(["swaymsg", "-t", "get_tree", "-r"], capture_output=True, text=True, timeout=5).stdout)
        stack = [tree]
        while stack:
            n = stack.pop()
            if n.get("pid") == a.p.pid:
                return bool(n.get("focused"))
            stack += n.get("nodes", []) + n.get("floating_nodes", [])
        return False

    def second(self, id):
        """(The window that opened last has the keyboard.)"""

    def type_hi(self, a):
        subprocess.run(["wtype", "hi"], capture_output=True, timeout=5)

    def enter(self, a):
        subprocess.run(["wtype", "-k", "Return"], capture_output=True, timeout=5)

    def space(self, a):
        subprocess.run(["wtype", "-k", "space"], capture_output=True, timeout=5)

    def tab(self, a):
        subprocess.run(["wtype", "-k", "Tab"], capture_output=True, timeout=5)

    def stop(self):
        pass


class Ours:
    name = "ours"

    def __init__(self):
        self.work = tempfile.mkdtemp(prefix="kit-focus-")
        self.rt = os.path.join(self.work, "rt")
        os.mkdir(self.rt, 0o700)
        self.socket = "kit-focus"
        self.ctl = os.path.join(self.rt, self.socket + ".control")
        env = dict(os.environ, XDG_RUNTIME_DIR=self.rt, ROUGE_COMPOSITOR_TEST_INPUT="1")
        for k in ("WAYLAND_DISPLAY", "NOTIFY_SOCKET", "SWAYSOCK"):
            env.pop(k, None)
        self.log_path = os.path.join(self.rt, "compositor.log")
        self.log = open(self.log_path, "w")
        self.comp = subprocess.Popen([COMPOSITOR, "--headless", "--size", "1280x800", "--scale", "1", "--renderer", "pixman",
                                      "--socket", self.socket, "--control", "--no-shell-folders"],
                                     cwd=KIT, env=env, stdout=self.log, stderr=subprocess.STDOUT)
        if not wait(lambda: os.path.exists(self.ctl), 20):
            raise RuntimeError("our compositor did not start: " + open(self.log_path, errors="replace").read()[-1500:])

    def env(self):
        return {"WAYLAND_DISPLAY": self.socket, "XDG_RUNTIME_DIR": self.rt, "SWAYSOCK": ""}

    def active(self, a):
        ws = ask(self.ctl, {"cmd": "windows"}).get("windows") or []
        return any(w.get("focused") and w.get("mapped", True) for w in ws)

    def second(self, id):
        for w in ask(self.ctl, {"cmd": "windows"}).get("windows") or []:
            if w.get("title") == "Second":
                ask(self.ctl, {"cmd": "test_focus", "id": w["id"]})

    def type_hi(self, a):
        for code in (KEY_H, KEY_I):
            ask(self.ctl, {"cmd": "test_key", "code": code})
            time.sleep(0.05)

    def enter(self, a):
        ask(self.ctl, {"cmd": "test_key", "code": KEY_ENTER})

    def space(self, a):
        ask(self.ctl, {"cmd": "test_key", "code": KEY_SPACE})

    def tab(self, a):
        ask(self.ctl, {"cmd": "test_key", "code": KEY_TAB})

    def stop(self):
        self.comp.send_signal(signal.SIGTERM)
        try:
            self.comp.wait(10)
        except subprocess.TimeoutExpired:
            self.comp.kill()
        self.log.close()
        saved = os.path.join(KIT, "tests", "results", "focus-at-start")
        os.makedirs(saved, exist_ok=True)
        shutil.copy(self.log_path, os.path.join(saved, "compositor.log"))
        shutil.rmtree(self.work, ignore_errors=True)


def twice(host, mode, name):
    """The field gives way to another, and two more changes come before what shows it takes any."""
    shows, env = TWICE[mode]
    held = os.path.join(KIT, "tests", "results", f"held-{host.name}-{mode}")
    os.makedirs(os.path.dirname(held), exist_ok=True)
    a = App(bundle=BUNDLE, size=None, painter="cpu", n=0, cwd=os.path.dirname(BUNDLE),
            env={"FOCUS_TEST_MODE": "twice", "KIT_APP_ID": "com.rougeos.FocusAtStartTest", "KIT_TEST_HOLD_SHARES": held, **env, **host.env()})

    def nodes():
        found, stack = {}, [a.inspect.call("tree", surface=shows)]
        while stack:
            n = stack.pop()
            found[n.get("id")] = n.get("states") or []
            stack += n.get("children") or []
        return found

    def has(id):
        return bool(wait(lambda: "focused" in nodes().get(id, []), 5))

    try:
        a.wait_first_frame(60)
        a.wait_sockets()
        host.second(shows)
        had = has("fs-turn-0")
        host.enter(a)
        # Not asked anything meanwhile: an answer may have it drawn, and the old field's focus is gone with that.
        time.sleep(0.5)
        came = wait(lambda: {"fs-turn-1", "fs-changes-2"} <= set(nodes()), 5)
        has_focus = has("fs-turn-1")
        host.type_hi(a)
        got = wait(lambda: "hi" in typed(a, "fs-turn-1-typed: "), 3)
        check(name, bool(had and came and has_focus and got),
              {"focused first": had, "all changes came": bool(came), "nodes": nodes(), "typed": typed(a, "fs-turn-1-typed: ")})
    finally:
        a.stop()
        if os.path.exists(held):
            os.remove(held)


def case(host, mode):
    name = f"focus-at-start.{host.name}.{mode}"
    a = None
    try:
        if mode in TWICE:
            twice(host, mode, name)
            return
        a = App(bundle=BUNDLE, size="420x300", painter="cpu", n=0, cwd=os.path.dirname(BUNDLE),
                env={"FOCUS_TEST_MODE": mode, "KIT_APP_ID": "com.rougeos.FocusAtStartTest", **host.env()})
        a.wait_first_frame(60)
        a.wait_sockets()
        is_active = wait(lambda: host.active(a), 10)
        if mode in ("replaced", "replaced-button", "moved", "kept"):
            replacing(host, a, mode, name, bool(is_active))
            return
        if mode.startswith("page-"):
            paged(host, a, mode, name, bool(is_active))
            return
        if mode == "list":
            has_focus = wait(lambda: [i for i in focused(a) if str(i).startswith("fs-list")], 3)
            check(name, bool(is_active) and bool(has_focus), {"window active": bool(is_active), "focused": focused(a)})
            return
        if mode == "list-scoped":
            has_focus = wait(lambda: [i for i in focused(a) if str(i).startswith("fs-field")], 3)
            inside = [i for i in focused(a) if str(i).startswith("fs-inside-list")]
            check(name, bool(is_active) and bool(has_focus) and not inside, {"window active": bool(is_active), "focused": focused(a)})
            return
        if mode == "scoped":
            came = wait(lambda: any(str(n).startswith("fs-field") for n in ids(a)), 5)
            has_focus = wait(lambda: [i for i in focused(a) if str(i).startswith("fs-field")], 3)
            inside = [i for i in focused(a) if str(i).startswith("fs-inside")]
            host.type_hi(a)
            got = wait(lambda: "hi" in typed(a), 3)
            check(name, bool(is_active) and came and bool(has_focus) and not inside and bool(got) and not typed(a, "fs-inside-typed: "),
                  {"window active": bool(is_active), "focused": focused(a), "typed": typed(a), "typed inside": typed(a, "fs-inside-typed: ")})
            return
        if mode == "taken":
            # Another field has the focus before fs-field comes: fs-field leaves it there, and
            # what is typed lands in the other.
            a.inspect.act("fs-other", "focus")
            had = wait(lambda: [i for i in focused(a) if str(i).startswith("fs-other")], 3)
            came = wait(lambda: any(str(n).startswith("fs-field") for n in ids(a)), 5)
            time.sleep(1)
            kept = [i for i in focused(a) if str(i).startswith("fs-other")] and not [i for i in focused(a) if str(i).startswith("fs-field")]
            host.type_hi(a)
            got = wait(lambda: "hi" in typed(a, "fs-other-typed: "), 3)
            check(name, bool(is_active) and bool(had) and came and bool(kept) and bool(got) and not typed(a),
                  {"window active": bool(is_active), "other focused first": bool(had), "field came": came,
                   "focused": focused(a), "typed in other": typed(a, "fs-other-typed: "), "typed in field": typed(a)})
            return
        # The field is there (at once, or after its half second), then focused.
        wait(lambda: any(n == "fs-field" or str(n).startswith("fs-field") for n in ids(a)), 5)
        has_focus = wait(lambda: [i for i in focused(a) if str(i).startswith("fs-field")], 3)
        host.type_hi(a)
        got = wait(lambda: "hi" in typed(a), 3)
        check(name, bool(is_active) and bool(has_focus) and bool(got),
              {"window active": bool(is_active), "focused": focused(a), "typed": typed(a)})
    except Exception as e:
        check(name, False, {"error": str(e)[:800]})
    finally:
        if a:
            a.stop()


def replacing(host, a, mode, name, is_active):
    """An element gives way to a field that asks for the focus, in one change, on Enter."""
    def has(prefix):
        return wait(lambda: [i for i in focused(a) if str(i).startswith(prefix)], 3)

    def comes(prefix):
        return wait(lambda: any(str(n).startswith(prefix) for n in ids(a)), 5)

    before, after, line = {
        "replaced": ("fs-turn-0", "fs-turn-1", "fs-turn-1-typed: "),
        "replaced-button": ("fs-button", "fs-asked", "fs-asked-typed: "),
        "moved": ("fs-turn-0", "fs-turn-1", None),
        "kept": ("fs-other", "fs-turn-1", "fs-other-typed: "),
    }[mode]
    if mode not in ("replaced", "moved"):
        a.inspect.act(before, "focus")
    had = has(before)
    # A button is pressed through the inspect interface: Return is not its key.
    if mode == "replaced-button":
        a.inspect.act(before, "press")
    else:
        host.enter(a)
    came = comes(after)
    want = {"kept": before, "moved": "fs-elsewhere"}.get(mode, after)
    has_focus = has(want)
    got = True
    if line:
        host.type_hi(a)
        got = wait(lambda: "hi" in typed(a, line), 3)
    check(name, is_active and bool(had) and came and bool(has_focus) and bool(got),
          {"window active": is_active, "focused first": bool(had), "field came": came, "focused": focused(a), "typed": typed(a, line) if line else None})


def paged(host, a, mode, name, is_active):
    """The focused button is pressed, and its page gives way to one with a field that asks."""
    def has(prefix):
        return wait(lambda: [i for i in focused(a) if str(i) == prefix], 3)

    a.inspect.act("fs-go", "focus")
    had = has("fs-go")
    host.space(a)
    came = wait(lambda: any(str(n) == "fs-asked" for n in ids(a)), 5)
    # What the focus comes to is judged once the press's change has settled.
    time.sleep(0.5)
    has_focus = has("fs-go" if mode == "page-off" else "fs-asked")
    host.type_hi(a)
    got = wait(lambda: "hi" in typed(a, "fs-asked-typed: "), 1 if mode == "page-off" else 3)
    seen = {"window active": is_active, "focused first": bool(had), "field came": bool(came), "focused": focused(a), "typed": typed(a, "fs-asked-typed: ")}
    passed_on = True
    if mode != "page-off":
        # The switched-off button is a new one: it never had the keyboard, so it is no stop.
        host.tab(a)
        passed_on = has("fs-bar")
        seen["after Tab"] = focused(a)
    check(name, is_active and bool(had) and bool(came) and bool(has_focus) and bool(got) == (mode != "page-off") and bool(passed_on), seen)


def ids(a):
    out, stack = [], [a.tree()]
    while stack:
        n = stack.pop()
        out.append(n.get("id"))
        stack += n.get("children") or []
    return out


CANVAS_CLI = os.path.join(KIT, "packages", "canvas", "node", "cli.mjs")
CANVAS_WORK = os.path.join(KIT, "tests", "results", "focus-at-start")
CANVAS_ENTRIES = os.path.join(CANVAS_WORK, "entries")
CANVAS_ENTRY = """import { entry } from "@rouge-kit/canvas";
import { TextInput } from "@rouge-kit/components";

export const Asks = entry("Asks for the focus", () => <TextInput label="Asks" shouldAutoFocus testID="fa-field" />);
export const Plain = entry("Plain", () => <TextInput label="Plain" testID="fa-plain" />);
export const Third = entry("Third", () => <TextInput label="Third" testID="fa-third" />);
"""
ASKS, PLAIN = "focus.canvas.tsx#Asks", "focus.canvas.tsx#Plain"


class Canvas:
    """The canvas window (`kit-canvas dev` on the check's entries), as the owner opens it, or the
    focused canvas (a task's preview) with `focus`."""

    def __init__(self, selected, focus=False):
        from kitapp import Inspect
        self.state = os.path.join(CANVAS_WORK, "state.json")
        json.dump({"selected": selected, "dark": False}, open(self.state, "w"))
        self.sock = os.path.join(tempfile.gettempdir(), f"kit-focus-at-start-{os.getpid()}.sock")
        for p in (self.sock, self.sock + ".renderer"):
            if os.path.exists(p):
                os.remove(p)
        env = dict(os.environ, KIT_CANVAS_STATE=self.state, KIT_INSPECT=self.sock, KIT_CANVAS_CONTROL="off", RUNE_CPU_FIRST="only")
        for k in ("KIT_CANVAS_MODE", "KIT_CANVAS_SESSION", "KIT_CANVAS_SESSION_NAME", "KIT_TRACE"):
            env.pop(k, None)
        if focus:
            env.update(KIT_CANVAS_MODE="focus", KIT_CANVAS_FOCUS=json.dumps({"tid": "T0", "entries": [selected], "folder": CANVAS_WORK}))
        self.err = open(os.path.join(CANVAS_WORK, "canvas.err"), "a")
        self.p = subprocess.Popen(["node", CANVAS_CLI, "dev", CANVAS_ENTRIES, "--size", "1000x700"], cwd=KIT, env=env,
                                  stdout=subprocess.DEVNULL, stderr=self.err, start_new_session=True)
        self.ins = Inspect(self.sock)
        shown = wait(lambda: self.has("fa-"), 90)
        if not shown:
            raise RuntimeError("the canvas showed no entry: " + open(os.path.join(CANVAS_WORK, "canvas.err"), errors="replace").read()[-1500:])
        self.settle(1.5)

    def tree(self):
        try:
            return self.ins.call("tree")
        except Exception:
            return {}

    def nodes(self):
        stack, out = [self.tree()], []
        while stack:
            n = stack.pop()
            out.append(n)
            stack += n.get("children") or []
        return out

    def has(self, prefix):
        return any(str(n.get("id") or "").startswith(prefix) for n in self.nodes())

    def focused(self):
        return [n.get("id") for n in self.nodes() if "focused" in (n.get("states") or [])]

    def selected(self):
        r = [n["id"][len("entry:"):] for n in self.nodes() if str(n.get("id") or "").startswith("entry:") and "selected" in (n.get("states") or [])]
        return r[0] if r else None

    def dark(self):
        try:
            return json.load(open(self.state)).get("dark")
        except (OSError, ValueError):
            return None

    def settle(self, s=0.8):
        at_rest("focus-at-start.idle", lambda: self.ins.idle(3))
        time.sleep(s)

    def stop(self):
        self.p.terminate()
        try:
            self.p.wait(10)
        except subprocess.TimeoutExpired:
            os.killpg(self.p.pid, 9)
            self.p.wait()
        self.err.close()


def canvas_keys(c, name, has_list):
    """The entry Asks shown: its field has no focus, D switches the appearance, and (with the
    entry list) Down chooses the next entry."""
    shown = c.selected() if has_list else ASKS
    field = [i for i in c.focused() if str(i).startswith("fa-field")]
    d0 = c.dark()
    subprocess.run(["wtype", "d"], capture_output=True, timeout=5)
    switched = wait(lambda: c.dark() not in (None, d0), 3)
    seen = {"shown": shown, "focused": c.focused(), "dark": [d0, c.dark()]}
    ok = shown == ASKS and not field and bool(switched)
    if has_list:
        subprocess.run(["wtype", "-k", "Down"], capture_output=True, timeout=5)
        moved = wait(lambda: c.selected() not in (None, ASKS), 3)
        seen["after Down"] = c.selected()
        ok = ok and bool(moved)
    check(name, ok, seen)


def canvas_cases():
    shutil.rmtree(CANVAS_WORK, ignore_errors=True)
    os.makedirs(CANVAS_ENTRIES)
    open(os.path.join(CANVAS_ENTRIES, "focus.canvas.tsx"), "w").write(CANVAS_ENTRY)
    for name, selected, focus in (("launch", ASKS, False), ("switch", PLAIN, False), ("focused", ASKS, True)):
        c = None
        try:
            c = Canvas(selected, focus)
            if name == "switch":
                c.ins.call("act", id="entry:" + ASKS, action="press")
                c.settle(1.5)
            canvas_keys(c, f"focus-at-start.canvas.{name}", not focus)
        except Exception as e:
            check(f"focus-at-start.canvas.{name}", False, {"error": str(e)[:800]})
        finally:
            if c:
                c.stop()


def main():
    for mode in (*MODES, "twice-surface"):
        case(Sway(), mode)
    if not os.access(COMPOSITOR, os.X_OK):
        # As painter.py: on arm64 the workflow always builds it and leaves `required` beside it.
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("focus-at-start.ours.compositor", False, f"no compositor at {os.path.relpath(COMPOSITOR, KIT)}, and this run must have one (arm64 in the workflow)")
        else:
            print(f"UNJUDGED focus-at-start.ours: no compositor binary at {COMPOSITOR}", flush=True)
    else:
        for mode in MODES:
            ours = Ours()
            try:
                case(ours, mode)
            finally:
                ours.stop()
    canvas_cases()
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
