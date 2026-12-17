"""The first frame is the settled frame (D70; docs/backend.md, "Motion"): every canvas entry of
the components and the prototypes (the folders the snapshot runner renders), switched to in a
running canvas by a press on its row in the sidebar, as a person does, draws in its first frame
the picture it settles on. Nothing fades in, slides or grows on its way there.

Each switch is sampled from the press until the window is idle (tests/lib/frames.py, `watch`):
every sample must show the old entry or the settled picture of the new one, with no element
entering, leaving or moving. What an entry declares as moving on purpose (`moving` in its
settings: element ids, or `true` for an entry that plays by itself) is left out.

Used by tests/conformance/run.py (`--only first-frame`); run alone with
`python3 tests/lib/first_frame.py ["part of a name|another"]` inside a session. Linux."""
import json, os, shutil, signal, subprocess, time

from kitapp import NODE, RUN, line_call
from frames import Window, watch

KIT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
FOLDERS = [os.path.join(KIT, "packages", "components"), os.path.join(KIT, "apps", "prototypes")]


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


def run(check,folders=FOLDERS, only=None, name="first-frame.entries"):
    c = Canvas(os.path.join(RUN, "first-frame"), folders)
    try:
        es = c.entries()
        if only:
            es = [e for e in es if any(o in f"{e['group']}/{e['title']}" for o in only)]
        failed, passed, skipped, first = [], 0, [], True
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
                continue
            fname = "".join(ch if ch.isalnum() else "_" for ch in label)[:80]
            try:
                r = watch(c.win, lambda: c.call("act", id=row, action="press"), fname, e.get("moving") or ())
            except Exception as x:  # noqa: BLE001
                r = {"ok": False, "error": str(x)}
            if r["ok"]:
                passed += 1
            else:
                failed.append({"entry": label, **r})
        check(name, not failed and passed > 0,
              {"passed": passed, "failed": len(failed), "skipped_moving": skipped, "failures": failed})
        if not only:
            popover(c, check, es)
        return {"passed": passed, "failed": failed, "skipped": skipped}
    finally:
        c.stop()


if __name__ == "__main__":
    import sys
    only = sys.argv[1].split("|") if len(sys.argv) > 1 and sys.argv[1] else None
    res = run(lambda n, ok, seen: print("PASS" if ok else "FAIL", n, f"passed {seen['passed']}, failed {seen['failed']}"), only=only)
    print(json.dumps(res, indent=1, default=str))
