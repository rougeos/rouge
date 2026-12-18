"""The canvas keeps what was chosen across a restart (apps/canvas/src/state.ts): started as the owner
starts it (`kit-canvas dev`, with hot reload), the entry, the filter, the appearance, the size, the
background and the zoom are changed through the window, the canvas is stopped, started again on
the same state file, and must show all six as they were left.

Run inside a headless session (tests/lib/session.sh), from kit/: test/restart.sh does both.
"""
import json, os, subprocess, sys, tempfile, time

KIT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import Inspect, InspectError  # noqa: E402

NODE = os.environ.get("KIT_NODE", "node")
CLI = os.path.join(KIT, "packages", "canvas", "node", "cli.mjs")
INPUT = os.path.join(KIT, "tests", "lib", "input.sh")
FOLDER = os.path.join(KIT, "packages", "components")
failures = []


def check(name, ok, detail):
    print(("PASS " if ok else "FAIL ") + name + ": " + json.dumps(detail)[:600], flush=True)
    if not ok:
        failures.append(name)


def walk(n):
    yield n
    for c in n.get("children", []):
        yield from walk(c)


class Canvas:
    def __init__(self, state, n):
        self.sock = os.path.join(tempfile.gettempdir(), f"kit-canvas-restart-{os.getpid()}-{n}.sock")
        if os.path.exists(self.sock):
            os.remove(self.sock)
        env = dict(os.environ, KIT_CANVAS_STATE=state, KIT_INSPECT=self.sock, KIT_CANVAS_CONTROL="off", RUNE_CPU_FIRST="only")
        env.pop("KIT_CANVAS_MODE", None)
        self.err = open(state + f".{n}.err", "w")
        self.p = subprocess.Popen([NODE, CLI, "dev", FOLDER, "--size", "1200x760"], cwd=KIT, env=env,
                                  stdout=subprocess.DEVNULL, stderr=self.err, start_new_session=True)
        self.inspect = Inspect(self.sock)
        end = time.time() + 60
        while time.time() < end:
            try:
                if any((x.get("id") or "").startswith("entry:") for x in walk(self.inspect.call("tree"))):
                    break
            except (OSError, InspectError):
                pass
            if self.p.poll() is not None:
                raise RuntimeError("canvas exited: " + open(state + f".{n}.err").read()[-1500:])
            time.sleep(0.2)
        self.idle()

    def idle(self):
        try:
            self.inspect.call("idle", wait=10, timeout=3)
        except InspectError:
            pass
        time.sleep(0.3)

    def tree(self):
        return self.inspect.call("tree")

    def node(self, id):
        return next((x for x in walk(self.tree()) if x.get("id") == id), None)

    def press(self, id):
        self.inspect.call("act", id=id, action="press")
        self.idle()

    def selected_entry(self):
        rows = [x for x in walk(self.tree()) if (x.get("id") or "").startswith("entry:") and "selected" in (x.get("states") or [])]
        return rows[0]["id"][len("entry:"):] if rows else None

    def pick(self, select, label):
        """Opens a select by its trigger and presses the option with this label."""
        self.press(select)
        opt = next((x for x in walk(self.tree()) if x.get("role") == "option" and x.get("label") == label), None)
        if not opt or not opt.get("id"):
            raise RuntimeError(f"no option {label!r} in {select}")
        self.press(opt["id"])

    def shown(self):
        """What the window shows: the entry, the filter, the appearance and the three selects."""
        t = list(walk(self.tree()))
        by = {x.get("id"): x for x in t if x.get("id")}
        val = lambda id: (by.get(id) or {}).get("value")
        # A select's trigger shows the chosen option's label as its text.
        chosen = lambda id: next((x.get("label") for x in walk(by.get(id) or {}) if x.get("role") == "text"), None)
        dark = next((x.get("label") for x in t if x.get("role") == "radio" and "checked" in (x.get("states") or []) and x.get("label") in ("Light", "Dark")), None)
        return {"entry": self.selected_entry(), "filter": val("canvas-filter"), "appearance": dark,
                "size": chosen("size"), "background": chosen("background"), "scale": chosen("scale")}

    def stop(self):
        self.p.terminate()
        try:
            self.p.wait(10)
        except subprocess.TimeoutExpired:
            os.killpg(self.p.pid, 9)
            self.p.wait()
        for p in (self.sock, self.sock + ".renderer"):
            if os.path.exists(p):
                os.remove(p)


def main():
    work = tempfile.mkdtemp(prefix="kit-canvas-restart-")
    state = os.path.join(work, "state.json")
    a = Canvas(state, 1)
    try:
        first = a.shown()
        # An entry other than the one shown first, found by the filter.
        a.press("canvas-filter")
        subprocess.run([INPUT, "type", "twins"], check=True, timeout=10)
        a.idle()
        rows = [x["id"] for x in walk(a.tree()) if (x.get("id") or "").startswith("entry:")]
        # The icon twins entry if the filter finds it: the slowest of the library's entries to
        # draw (about 0.5 s a snapshot, now the 500 controls of the old performance entry are
        # gone, T145), so the zoom glides over many slow frames, which once held the save back
        # until the glide ended.
        others = [r for r in rows if r[len("entry:"):] != first["entry"]]
        target = next((r for r in others if r.endswith("#IconTwins")), others[0])
        a.press(target)
        a.press("appearance-dark")
        a.pick("size", "800×600")
        a.pick("background", "Checker")
        a.pick("scale", "200%")
        # The zoom glides to 200%; the state file is written 150 ms after the last step.
        end = time.time() + 10
        while a.shown()["scale"] != "200%" and time.time() < end:
            time.sleep(0.2)
        time.sleep(0.5)
        before = a.shown()
        # A hot update that remounts the Canvas (a hook added, as when a change to Canvas.tsx
        # lands while the owner's canvas is open) keeps what was chosen. It once put back the
        # settings read at launch, and saved them. The file is restored however the test ends.
        src = os.path.join(KIT, "apps", "canvas", "src", "Canvas.tsx")
        orig = open(src).read()
        hook = "  useEffect(() => saveSettings(settings), [settings]);"
        try:
            open(src, "w").write(orig.replace(hook, "  useState(0); // restart.py: a remount\n" + hook, 1))
            time.sleep(3)
            a.idle()
        finally:
            open(src, "w").write(orig)
        time.sleep(3)
        a.idle()
        remounted = a.shown()
        check("canvas.hot-update-keeps", remounted == before, {"before": before, "after the remount": remounted})
        time.sleep(0.5)
        saved = json.load(open(state)) if os.path.exists(state) else None
    finally:
        a.stop()
    check("canvas.state-saved", bool(saved) and saved.get("selected") == before["entry"], {"shown": before, "saved": saved})
    b = Canvas(state, 2)
    try:
        after = b.shown()
    finally:
        b.stop()
    for k in before:
        check(f"canvas.restart-keeps.{k}", after[k] == before[k] and before[k] != first.get(k) if k != "filter" else after[k] == before[k],
              {"first": first.get(k), "left": before[k], "after restart": after[k]})
    print(f"{len(failures)} failures" + (": " + ", ".join(failures) if failures else ""))
    sys.exit(1 if failures else 0)


main()
