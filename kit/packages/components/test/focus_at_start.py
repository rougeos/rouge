"""A field that asks for the focus at start (T353): the window of test/app/focusAtStart.tsx, whose
TextInput has shouldAutoFocus, once the window is the active one:

- first: the field is in the window's first frame;
- later: the field is mounted half a second after the first frame, as an app's is once its data
  has loaded;

each under the test session's compositor (sway) and under ours (desktop/compositor, headless, with
its test input; the binary as painter.py finds it, else that half is UNJUDGED). In each case the
field is focused (the inspect tree's `focused` state) within 3 s of the window being active, and
"hi" typed at the keyboard lands in it (the app's "fs-typed: hi" line).

Linux, in the headless session:

    python3 packages/components/test/focus_at_start.py   # after building test/app/focusAtStart.tsx

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, shutil, signal, socket, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App  # noqa: E402
from behaviour import check, failures, focused  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "focusAtStart.mjs")
COMPOSITOR = os.environ.get("KIT_COMPOSITOR") or os.path.join(KIT, "target", "compositor", "rouge-compositor")
# evdev codes of the keys typed under our compositor.
KEY_H, KEY_I = 35, 23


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


def typed(a):
    try:
        return [l.split("fs-typed: ", 1)[1].strip() for l in open(a.err_path, errors="replace") if "fs-typed: " in l]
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

    def type_hi(self, a):
        subprocess.run(["wtype", "hi"], capture_output=True, timeout=5)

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

    def type_hi(self, a):
        for code in (KEY_H, KEY_I):
            ask(self.ctl, {"cmd": "test_key", "code": code})
            time.sleep(0.05)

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


def case(host, mode):
    name = f"focus-at-start.{host.name}.{mode}"
    a = None
    try:
        a = App(bundle=BUNDLE, size="420x300", painter="cpu", n=0, cwd=os.path.dirname(BUNDLE),
                env={"FOCUS_TEST_MODE": mode, "KIT_APP_ID": "io.rouge.FocusAtStartTest", **host.env()})
        a.wait_first_frame(60)
        a.wait_sockets()
        is_active = wait(lambda: host.active(a), 10)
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


def ids(a):
    out, stack = [], [a.tree()]
    while stack:
        n = stack.pop()
        out.append(n.get("id"))
        stack += n.get("children") or []
    return out


def main():
    for mode in ("first", "later"):
        case(Sway(), mode)
    if not os.access(COMPOSITOR, os.X_OK):
        print(f"UNJUDGED focus-at-start.ours: no compositor binary at {COMPOSITOR}", flush=True)
    else:
        for mode in ("first", "later"):
            ours = Ours()
            try:
                case(ours, mode)
            finally:
                ours.stop()
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
