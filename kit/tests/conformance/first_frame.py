"""The first frame is the settled frame (D70; docs/backend.md, "Motion"): every canvas entry of
the components and the prototypes (the folders the snapshot runner renders), switched to in a
running canvas by a press on its row in the sidebar, as a person does, draws in its first frame
the picture it settles on. Nothing fades in, slides or grows on its way there.

Each switch is sampled from the press until the window is idle (tests/lib/frames.py, `watch`):
every sample must show the old entry or the settled picture of the new one, with no element
entering, leaving or moving. What an entry declares as moving on purpose (`moving` in its
settings: element ids, or `true` for an entry that plays by itself) is left out.

A sample that breaks the rule keeps its pictures (the first five of a run, FAILURES_KEPT): the
bad frame, the frame sampled before it and the settled picture, with `sample.json`, in a folder
of its own under `first-frame-failures/`, in the CI job's log folder (`build/ci-logs` of the
repository, uploaded as the job's logs artifact) when there is one, else in the check's run
folder (docs/backend.md, "Motion").

Used by tests/conformance/run.py (`--only first-frame`); run alone with
`python3 tests/conformance/first_frame.py ["part of a name|another"]` inside a session. Linux."""
import json, os, shutil, signal, subprocess, sys, time

# Run alone, the shared helpers are not on the path yet (run.py puts them there).
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "lib"))
from kitapp import NODE, RUN, line_call, pointer
from frames import Window, watch

KIT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
FOLDERS = [os.path.join(KIT, "packages", "components"), os.path.join(KIT, "apps", "prototypes")]
# The CI job's log folder, as the container sees it (tests/ci/box.sh mounts the repository at
# /src; the workflow makes the folder and uploads it as kit-logs-<suite>-<arch>).
CI_LOGS = os.path.join(KIT, "..", "build", "ci-logs")
FAILURES_KEPT = 5


def keep_failure(folder, n, label, shown_before, k):
    """Keeps bad sample `k` of a switch to entry `label` (frames.watch's `kept`) as folder
    `n`: bad.png, previous.png, settled.png and sample.json."""
    out = os.path.join(folder, f"{n:02}-{''.join(ch if ch.isalnum() else '_' for ch in label)[:60]}")
    os.makedirs(out, exist_ok=True)
    for src, dst in ((k["shot"], "bad.png"), (k["previous"], "previous.png"), (k["settled"], "settled.png")):
        shutil.copyfile(src, os.path.join(out, dst))
    with open(os.path.join(out, "sample.json"), "w") as f:
        json.dump({"entry": label, "shown_before": shown_before, "sample": k["sample"], "t_ms": k["t"], "frame": k["frame"],
                   "previous_is": "the picture before the switch" if k["sample"] == 1 else f"sample {k['sample'] - 1}",
                   "difference_from_settled": k["between"], "unsettled": k["unsettled"]}, f, indent=1)
    return out


class Canvas:
    """The canvas in dev mode on `folders`, as the owner starts it, with its inspect and control
    sockets in `run`."""

    def __init__(self, run, folders=FOLDERS, dark=False):
        shutil.rmtree(run, ignore_errors=True)
        os.makedirs(run)
        self.sock = os.path.join(run, "inspect.sock")
        self.control = os.path.join(run, "control.sock")
        env = dict(os.environ, KIT_CANVAS_DARK="1" if dark else "0", KIT_INSPECT=self.sock, KIT_CANVAS_CONTROL=self.control,
                   XDG_STATE_HOME=os.path.join(run, "state"))
        self.p = subprocess.Popen([NODE, os.path.join(KIT, "packages", "canvas", "node", "cli.mjs"), "dev", *folders], cwd=KIT, env=env,
                                  stdout=open(os.path.join(run, "canvas.log"), "w"), stderr=subprocess.STDOUT, start_new_session=True)
        self.win = Window(self.sock, os.path.join(run, "shots"))

    def call(self, op, **kw):
        return self.win.call(op, **kw)

    def entries(self):
        """The entries as the control API lists them, with their `moving` setting."""
        for _ in range(900):
            try:
                es = (line_call(self.control, {"op": "entries"}, 30).get("ok") or {}).get("entries") or []
                if es:
                    return es
            except Exception:
                pass
            time.sleep(0.2)
        raise RuntimeError("the canvas listed no entries")

    def stop(self):
        try:
            os.killpg(self.p.pid, signal.SIGTERM)
            self.p.wait(10)
        except Exception:
            pass


def popover(c, check, es):
    """The popover of the "Components/Popover" entry closes and opens again with no frame on the
    way (the components' test app has none; its other popups are checked there,
    packages/components/test/settled.py)."""
    e = next((e for e in es if e["group"] == "Components/Popover"), None)
    if not e:
        return
    c.call("act", id=f"entry:{e['id']}", action="press")
    c.call("idle", timeout=5)
    time.sleep(0.5)
    escape = lambda: subprocess.run([os.path.join(KIT, "tests", "lib", "input.sh"), "key", "Escape"], check=True, timeout=10)
    closed = watch(c.win, escape, "popover-closes")
    opened = watch(c.win, lambda: c.call("act", id="pop-trigger", action="press"), "popover-opens")
    check("first-frame.popover", closed["ok"] and opened["ok"], {"closes": closed, "opens": opened})


def window():
    """The canvas window's place on the output (the session shows one window)."""
    tree = json.loads(subprocess.run(["swaymsg", "-t", "get_tree", "-r"], capture_output=True, text=True, timeout=5).stdout)
    stack = [tree]
    while stack:
        n = stack.pop()
        if n.get("pid") and n.get("type") in ("con", "floating_con"):
            return n["rect"]
        stack += n.get("nodes", []) + n.get("floating_nodes", [])
    return None


def walk(n):
    yield n
    for ch in n.get("children") or []:
        yield from walk(ch)


def under_pointer(c, check, es):
    """A menu that opens under a resting pointer lights no row until the pointer moves (AppKit;
    T067): the "Menu: submenu" entry is shown with the pointer resting where its submenu's first
    row appears, and must draw its settled picture from its first frame; a move of the pointer
    then lights that row."""
    e = next((e for e in es if e["title"] == "Menu: submenu"), None)
    if not e:
        return
    other = next(o for o in es if o is not e and o.get("moving") is not True)
    c.call("act", id=f"entry:{e['id']}", action="press")
    menus = []
    for _ in range(20):  # the entry opens its submenu a moment after the menu
        c.call("idle", timeout=5)
        menus = [n for n in walk(c.call("tree")) if n.get("role") == "menu"]
        if len(menus) > 1:
            break
        time.sleep(0.1)
    rows = [n for n in walk(menus[-1]) if n.get("role") == "menuitem"] if len(menus) > 1 else []
    w = window()
    if not rows or not w:
        check("first-frame.menu-under-pointer", False, {"menus": len(menus), "window": w})
        return
    b = rows[0]["bounds"]
    x, y = w["x"] + b[0] + b[2] / 2, w["y"] + b[1] + b[3] / 2
    c.call("act", id=f"entry:{other['id']}", action="press")
    c.call("idle", timeout=5)
    pointer("move", int(x), int(y))
    time.sleep(0.5)
    r = watch(c.win, lambda: c.call("act", id=f"entry:{e['id']}", action="press"), "menu-under-pointer")
    lit = lambda: "highlighted" in (c.call("node", id=rows[0]["id"]).get("states") or [])
    before = lit()
    pointer("move", int(x) + 3, int(y))
    time.sleep(0.3)
    c.call("idle", timeout=5)
    after = lit()
    check("first-frame.menu-under-pointer", r["ok"] and after and not before,
          {"watch": r, "lit_before_move": before, "lit_after_move": after, "row": rows[0].get("label")})


def run(check,folders=FOLDERS, only=None, name="first-frame.entries"):
    c = Canvas(os.path.join(RUN, "first-frame"), folders)
    try:
        es = c.entries()
        # The pointer rests outside the window, whatever an earlier check left it on, so what was
        # run before does not decide what an entry draws (T067).
        pointer("move", 0, 0)
        if only:
            es = [e for e in es if any(o in f"{e['group']}/{e['title']}" for o in only)]
        # Hidden entries (checks' fixtures) have a row only while Show hidden is on: turned on
        # from the sidebar's foot, as the owner would, so every entry is switched to.
        if any(e.get("hidden") for e in es):
            c.call("act", id="canvas-show-hidden", action="press")
            c.call("idle", timeout=5)
        failed, passed, skipped, first = [], 0, [], True
        failures = os.path.join(CI_LOGS if os.path.isdir(CI_LOGS) else c.win.out, "first-frame-failures")
        shutil.rmtree(failures, ignore_errors=True)
        kept, shown = 0, None
        for e in es:
            label = f"{e['group']}/{e['title']}"
            if e.get("moving") is True:
                skipped.append(label)
                continue
            row = f"entry:{e['id']}"
            if first:
                # Something to switch from: the first entry, shown once (the canvas may open on
                # any entry, the one shown last).
                c.call("act", id=row, action="press")
                c.call("idle", timeout=5)
                time.sleep(0.5)
                first = False
                shown = label
                continue
            fname = "".join(ch if ch.isalnum() else "_" for ch in label)[:80]
            try:
                r = watch(c.win, lambda: c.call("act", id=row, action="press"), fname, e.get("moving") or (), keep=True)
            except Exception as x:  # noqa: BLE001
                r = {"ok": False, "error": str(x)}
            for k in r.pop("kept", []):
                if kept < FAILURES_KEPT:
                    kept += 1
                    r.setdefault("pictures", []).append(os.path.relpath(keep_failure(failures, kept, label, shown, k), os.path.join(KIT, "..")))
            shown = label
            if r["ok"]:
                passed += 1
            else:
                failed.append({"entry": label, **r})
        check(name, not failed and passed > 0,
              {"passed": passed, "failed": len(failed), "skipped_moving": skipped, "failures": failed})
        if not only:
            popover(c, check, es)
            under_pointer(c, check, es)
        return {"passed": passed, "failed": failed, "skipped": skipped}
    finally:
        c.stop()


if __name__ == "__main__":
    only = sys.argv[1].split("|") if len(sys.argv) > 1 and sys.argv[1] else None
    res = run(lambda n, ok, seen: print("PASS" if ok else "FAIL", n, f"passed {seen['passed']}, failed {seen['failed']}" if "passed" in seen else json.dumps(seen, default=str)[:400]), only=only)
    print(json.dumps(res, indent=1, default=str))
