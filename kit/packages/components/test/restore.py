#!/usr/bin/env python3
"""An app that is started again brings back the windows it had, by one launch `restore` that names them
(T426; docs/proposals/restoring-apps.md, "What step 4 built"). Under our compositor, headless. A first
session leaves the record: the app (app/restoreWindows.tsx) opens three windows, the third is closed and
the others are moved apart. Each check starts a new compositor over a copy of that record.

- `restore.back`: started by the desktop, the app is given `restore` alone, with the two windows from the
  front to the back. They come back where they were and in their order, the third stays closed, the one
  that had the keyboard has it, and none asks for attention.
- `.pressed`: started by a press, `activate` follows `restore` and opens nothing more, and the keyboard
  stays with the front window.
- `.with-open`: a folder that comes with the start is given after `restore`, once.
- `.while-busy`: one that comes while the handler of `restore` is at work waits for its answer.
- `.never-answered`: with a handler that never answers it waits 3 s.
- `.unknown`: a window that the app does not keep is passed over, and the desktop is told that it does not
  come, at once.
- `.one-window`: an app whose window has no `id` is given an empty list, and its window is where it was.
- `.refused`: a version of the app that answers `restore` with a refusal (as after going back to the
  image before) costs no window: the next one is given `restore` with them, and has them where they were,
  once.
- `.nothing`, `.new-session`: with nothing to bring back, the app is given its start's own launch alone.
- `.running`: a running app is given `restore` with the next launch after the person has taken the offer.
- `.without-press`: a call that says nobody pressed for it (the desktop's start of the last session's
  apps, T1806) is nothing to a running app that has its windows; the same call without the word is
  `activate`.
- `.for-the-call`: an app that the bus started for that very call, with nothing to bring back, is given
  it as its launch.
- `.silent`, `.gone`: a desktop that never answers the question, or closes on it, costs the launches 3 s
  at most.
- `.forgotten`: an app that asks which of its windows the desktop has forgotten (T1771) is told the one
  that was closed, and not the two that are offered to the person, of which no launch has told it.
- `.forgotten-no-record`, `.forgotten-old-desk`, `.forgotten-silent`: with no record of the last session,
  with a desktop that has only the protocol's first version, and with one that never answers, nobody
  knows; the launches are as they were.

The compositor's binary as for the painter's check (painter.py); without one an UNJUDGED line, except in
the workflow, where a missing one is a FAIL. Linux, on a session bus:

    python3 packages/components/test/restore.py     # after building test/app/restoreWindows.tsx

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, shutil, socket, struct, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
import shape  # noqa: E402
from checks import check, failures  # noqa: E402
from kitapp import App  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "restoreWindows.mjs")
APP = "com.rougeos.test.Restore"
BUS_PATH = "/com/rougeos/test/Restore"
SECTION = {"id": APP, "titleBar": "hidden", "size": [320, 220], "opens": ["inode/directory"]}
ROWS = ["a", "b", "c"]
# How long the launches wait for the windows (launches.rs), with room for a slow machine above it.
BACK_S = (2.8, 6)
# How long the app waits to hear which windows are forgotten (restore.rs), as above.
HELD_S = (5.8, 9)
# How long what must not come is looked for.
QUIET_S = 0.5
# The desktop's program of `running`: it takes the offer once the file is there.
OFFER = """import os, socket, sys, time
feed = socket.socket(fileno=int(os.environ["ROUGE_SHELL_FEED"]))
parent = os.getppid()
while os.getppid() == parent:
    if os.path.exists(sys.argv[1]):
        feed.sendall(b'{"restore":"open"}\\n')
        os.remove(sys.argv[1])
    time.sleep(0.02)
"""


class Desk:
    """A compositor over what the last one kept."""
    count = 0

    def __init__(self, work, offers=False, app=APP):
        Desk.count += 1
        self.app = app
        self.name = f"restore-{Desk.count}"
        os.environ.update(STATE_DIRECTORY=os.path.join(work, "state"), ROUGE_COMPOSITOR_TEST_PLACES_MS="50",
                          DBUS_SYSTEM_BUS_ADDRESS=f"unix:path={work}/no-bus")
        folder = None
        if offers:
            # A sign-in with Shift held: everything is offered, and nothing comes back by itself.
            folder, creds = (os.path.join(work, f"{self.name}-{d}") for d in ("shell.d", "creds"))
            os.mkdir(folder)
            os.mkdir(creds, 0o700)
            self.go = os.path.join(folder, "go")
            program = os.path.join(folder, "offer.py")
            with open(program, "w") as f:
                f.write(OFFER)
            with open(os.path.join(folder, "desk.shell"), "w") as f:
                f.write(f"command = {sys.executable} {program} {self.go}\nfeed = yes\nrestores = yes\n")
            with open(os.path.join(creds, "permit"), "w") as f:
                f.write(str(time.clock_gettime_ns(time.CLOCK_BOOTTIME) // 1000 + 15_000_000))
            os.environ.update(ROUGE_COMPOSITOR_TEST_SHIFT="1", CREDENTIALS_DIRECTORY=creds)
        try:
            self.comp, self.log, self.log_path, self.rt, self.ctl = shape.start(1, work, self.name, folder)
        finally:
            os.environ.pop("ROUGE_COMPOSITOR_TEST_SHIFT", None)
            os.environ.pop("CREDENTIALS_DIRECTORY", None)
        # The unit that the compositor takes each program that connects to be in.
        self.asked(cmd="test_units", entries=os.path.join(work, "entries"),
                   group=f"/user.slice/user-1000.slice/user@1000.service/app.slice/app-{app}-1.scope")

    def asked(self, **request):
        reply = ask(self.ctl, request)
        if reply.get("ok") is False:
            raise RuntimeError(f"{request}: {reply}")
        return reply

    def mapped(self):
        """The windows, from the front to the back."""
        return [w for w in self.asked(cmd="windows")["windows"] if w["mapped"]][::-1]

    def shown(self):
        """Their names from the front to the back, the one with the keyboard, and those that ask for attention."""
        ws = self.mapped()
        name = lambda w: w["title"].removeprefix("Window ")
        return ([name(w) for w in ws], next((name(w) for w in ws if w["focused"]), None), [name(w) for w in ws if w["attention"]])

    def rects(self):
        return {w["title"].removeprefix("Window "): (w["x"], w["y"], w["width"], w["height"]) for w in self.mapped()}

    def drag(self, key, to):
        """Moved by its title bar, pressed where no window in front of it covers it."""
        ws = self.mapped()
        n = next(n for n, w in enumerate(ws) if w["title"] == f"Window {key}")
        x, y, width = ws[n]["x"], ws[n]["y"], ws[n]["width"]
        free = next(p for p in range(x + width - 40, x + 100, -5)
                    if not any(o["x"] - 8 <= p < o["x"] + o["width"] + 8 and o["y"] - 8 <= y + 12 < o["y"] + o["height"] + 8 for o in ws[:n]))
        self.asked(cmd="test_drag", x=free, y=y + 12, to_x=free + to[0] - x, to_y=y + 12 + to[1] - y)
        if not wait_for(lambda: self.rects()[key][:2] == to, 5, 0.01):
            raise RuntimeError(f"{key} was not moved to {to}: {self.rects()}")

    def coming(self):
        """The names that the desktop still has to bring back for the app."""
        return [(e["name"] or {}).get("name") for e in self.asked(cmd="test_places")["restore"]["coming"] if e["app"] == self.app]

    def end(self):
        shape.stop(self.comp, self.log, self.log_path, f"{self.name}.log")


class Run:
    """The app, started on `desk`."""
    count = 0

    def __init__(self, work, desk, args=(), pressed=False, display=None, **env):
        Run.count += 1
        where = os.path.join(work, f"run-{Run.count}")
        os.mkdir(where)
        with open(os.path.join(where, "package.json"), "w") as f:
            json.dump({"name": "restore-windows", "private": True, "kit": SECTION}, f)
        self.out = os.path.join(where, "launches.jsonl")
        given = {"RESTORE_OUT": self.out, "RESTORE_ROWS": json.dumps(ROWS), "XDG_DATA_HOME": os.path.join(work, "apps", APP, "data"),
                 "XDG_RUNTIME_DIR": desk.rt, "WAYLAND_DISPLAY": display or desk.name, "XDG_ACTIVATION_TOKEN": desk.asked(cmd="test_token")["token"] if pressed else None}
        self.started = time.time()
        self.a = App(bundle=BUNDLE, size=None, painter="cpu", cwd=where, args=args, env={**given, **env})

    def launches(self):
        try:
            return [json.loads(l) for l in open(self.out) if l.endswith("\n")]
        except OSError:
            return []

    def kinds(self):
        return [l["kind"] for l in self.launches()]

    def given(self, n, timeout=10):
        """Its launches once there are `n`, and no more shortly after."""
        wait_for(lambda: len(self.launches()) >= n, timeout, 0.01)
        time.sleep(QUIET_S)
        return self.launches()

    def forgotten(self, timeout=12):
        """What it was told of the windows that it asked about, and when."""
        path = f"{self.out}.forgotten"
        wait_for(lambda: os.path.exists(path) and open(path).read().endswith("\n"), timeout, 0.01)
        said = json.loads(open(path).read()) if os.path.exists(path) else {"ids": "no answer", "at": 0}
        return said["ids"], said["at"] / 1000 - self.started

    def said(self):
        return [l for l in open(self.a.err_path, errors="replace").read().splitlines()][-12:]

    def stop(self):
        self.a.stop()


def judge(name, ok, seen, app=None):
    check(f"restore.{name}", bool(ok), seen if ok or app is None else {**seen, "log": app.said()})


def open_on_bus(folder):
    """The session's call on the running app, as a launcher makes it."""
    subprocess.run(["gdbus", "call", "--session", "--dest", APP, "--object-path", BUS_PATH, "--method",
                    "org.freedesktop.Application.Open", f"['file://{folder}']", "{}"], check=True, capture_output=True, timeout=10)


def activate_on_bus(is_without_press):
    """The session's `Activate` on the app, with the desktop's word that nobody pressed, or with none."""
    data = "{'x-rouge-without-press': <true>}" if is_without_press else "{}"
    return subprocess.run(["gdbus", "call", "--session", "--dest", APP, "--object-path", BUS_PATH, "--method",
                           "org.freedesktop.Application.Activate", data], capture_output=True, timeout=10).returncode == 0


class Record:
    """What a session leaves: the compositor's record and the app's session file."""

    def __init__(self, work):
        self.work = work
        self.saved = os.path.join(work, "saved")
        self.folders = ("state", "apps")

    def keep(self):
        shutil.rmtree(self.saved, ignore_errors=True)
        for folder in self.folders:
            shutil.copytree(os.path.join(self.work, folder), os.path.join(self.saved, folder))

    def put_back(self):
        for folder in self.folders:
            shutil.rmtree(os.path.join(self.work, folder))
            shutil.copytree(os.path.join(self.saved, folder), os.path.join(self.work, folder))
        # An end that a check forced is no fault of this one's.
        if os.path.exists(guard := os.path.join(self.work, "state", "guard.json")):
            os.remove(guard)


def leave(work, rows, one=False):
    """A session in which the app had `rows` open, moved apart, the first in front. Where they were."""
    desk = Desk(work)
    s = None
    try:
        if one:
            s = Run(work, desk, RESTORE_ONE="1")
            keys = ["one"]
        else:
            s = Run(work, desk, RESTORE_OPEN=json.dumps(ROWS))
            keys = ROWS
        if not wait_for(lambda: sorted(desk.rects()) == keys, 20, 0.02):
            raise RuntimeError(f"the windows did not open: {desk.rects()} {s.said()}")
        for gone in [k for k in keys if k not in rows and k != "one"]:
            desk.asked(cmd="close", id=next(w["id"] for w in desk.mapped() if w["title"] == f"Window {gone}"))
            if not wait_for(lambda: gone not in desk.rects(), 5, 0.02):
                raise RuntimeError(f"{gone} did not close")
        # From the back, so that the first ends in front.
        places = [(60, 80), (560, 360)]
        for n, key in reversed(list(enumerate(keys if one else rows))):
            desk.drag(key, places[n])
        front = "one" if one else rows[0]
        if desk.shown()[:2] != (["one"] if one else rows, front):
            raise RuntimeError(f"not the order that was meant: {desk.shown()}")
        was = desk.rects(), desk.shown()
        record = os.path.join(work, "state", "windows.json")
        names = ["window"] if one else [f"id/{k}" for k in rows]
        written = lambda: [e["name"]["name"] for e in json.load(open(record))["entries"]] if os.path.exists(record) else None
        if not wait_for(lambda: written() == names, 5, 0.02):
            raise RuntimeError(f"the record says {written()}, not {names}")
        # The compositor goes first: what is open then is what comes back.
        desk.end()
        desk = None
        return was
    finally:
        if s:
            s.stop()
        if desk:
            desk.end()


def on_a_desk(work, record, body, offers=False, without=()):
    record.put_back()
    for gone in without:
        os.remove(os.path.join(work, gone))
    desk = Desk(work, offers)
    runs = []
    try:
        def start(**how):
            runs.append(Run(work, desk, **how))
            return runs[-1]
        body(desk, start)
    except Exception as e:  # noqa: BLE001
        judge(f"{body.__name__.replace('_', '-')}.ran", False, {"error": repr(e)}, runs[-1] if runs else None)
    finally:
        for s in runs:
            s.stop()
        desk.end()


def run(work):
    entries = os.path.join(work, "entries")
    folder = os.path.join(work, "folder")
    for d in (entries, folder, os.path.join(work, "state"), os.path.join(work, "apps", APP, "data")):
        os.makedirs(d, 0o700)
    open(os.path.join(entries, APP + ".desktop"), "w").close()
    record = Record(work)
    rects, (order, keyboard, _) = leave(work, ["a", "b"])
    record.keep()

    def back(desk, start):
        s = start()
        got = s.given(1)
        wait_for(lambda: desk.rects() == rects and desk.shown()[1] == keyboard, 5, 0.02)
        judge("back", [(l["kind"], l.get("windows")) for l in got] == [("restore", order)] and desk.rects() == rects
              and desk.shown() == (order, keyboard, []), {"launches": got, "was": rects, "is": desk.rects(), "shown": desk.shown()}, s)

    def pressed(desk, start):
        s = start(pressed=True, RESTORE_OPEN=json.dumps(["c"]))
        got = s.given(2)
        wait_for(lambda: desk.rects() == rects, 5, 0.02)
        judge("pressed", s.kinds() == ["restore", "activate"] and desk.rects() == rects and desk.shown() == (order, order[0], []),
              {"launches": got, "is": desk.rects(), "shown": desk.shown()}, s)

    def with_open(desk, start):
        s = start(args=("--open", folder))
        got = s.given(2)
        judge("with-open", s.kinds() == ["restore", "open"] and got[1]["paths"] == [folder], {"launches": got}, s)

    def while_busy(desk, start):
        s = start(RESTORE_ANSWER="1500")
        s.given(1)
        open_on_bus(folder)
        got = s.given(2)
        after = (got[-1]["at"] - got[0]["at"]) / 1000
        judge("while-busy", s.kinds() == ["restore", "open"] and 1.4 <= after < BACK_S[0], {"launches": got, "after": after}, s)

    def never_answered(desk, start):
        s = start(args=("--open", folder), RESTORE_ANSWER="never")
        got = s.given(2)
        after = (got[-1]["at"] - got[0]["at"]) / 1000
        judge("never-answered", s.kinds() == ["restore", "open"] and BACK_S[0] <= after <= BACK_S[1], {"launches": got, "after": after}, s)

    def unknown(desk, start):
        s = start(RESTORE_ROWS=json.dumps(["a"]))
        got = s.given(1)
        wait_for(lambda: desk.coming() == [], 5, 0.02)
        judge("unknown", s.kinds() == ["restore"] and got[0]["windows"] == ["a", "b"] and sorted(desk.rects()) == ["a"] and desk.coming() == [],
              {"launches": got, "is": desk.rects(), "coming": desk.coming()}, s)

    def nothing(desk, start):
        s = start(args=("--open", folder))
        got = s.given(1)
        judge("nothing", s.kinds() == ["open"], {"launches": got}, s)
        s.stop()
        s = start()
        got = s.given(1)
        judge("nothing.activate", s.kinds() == ["activate"], {"launches": got}, s)

    def new_session(desk, start):
        os.remove(os.path.join(work, "apps", APP, "data", ".window-session"))
        s = start()
        got = s.given(1)
        judge("new-session", s.kinds() == ["activate"], {"launches": got}, s)

    def running(desk, start):
        s = start()
        s.given(1)
        before = s.kinds()
        open(desk.go, "w").close()
        offered = wait_for(lambda: not os.path.exists(desk.go) and sorted(desk.coming()) == ["id/a", "id/b"], 5, 0.02)
        time.sleep(QUIET_S)
        open_on_bus(folder)
        got = s.given(3)
        wait_for(lambda: desk.rects() == rects, 5, 0.02)
        judge("running", before == ["activate"] and offered and s.kinds() == ["activate", "restore", "open"] and desk.rects() == rects,
              {"before": before, "offered": bool(offered), "launches": got, "is": desk.rects()}, s)

    def without_press(desk, start):
        s = start()
        s.given(1)
        first = activate_on_bus(True)
        time.sleep(QUIET_S)
        quiet = s.kinds()
        second = activate_on_bus(False)
        got = s.given(2)
        judge("without-press", first and second and quiet == ["restore"] and s.kinds() == ["restore", "activate"] and desk.rects() == rects,
              {"answered": [first, second], "after the first": quiet, "launches": got}, s)

    def for_the_call(desk, start):
        s = start(args=("--from-bus",))
        called = wait_for(lambda: activate_on_bus(True), 8, 0.05)
        got = s.given(1)
        judge("for-the-call", called and s.kinds() == ["activate"], {"called": bool(called), "launches": got}, s)

    def hostile(how):
        def body(desk, start):
            proxy = Unkind(os.path.join(desk.rt, "unkind"), os.path.join(desk.rt, desk.name), how)
            try:
                s = start(args=("--open", folder), display="unkind")
                got = s.given(1)
                after = got[0]["at"] / 1000 - s.started if got else None
                in_time = after is not None and (BACK_S[0] <= after <= BACK_S[1] if how == "silent" else after < BACK_S[0])
                judge(how, s.kinds() == ["open"] and proxy.questions == 1 and in_time, {"launches": got, "after": after, "questions": proxy.questions}, s)
            finally:
                proxy.close()
        body.__name__ = how
        return body

    for body in (back, pressed, with_open, while_busy, never_answered, unknown, new_session, without_press):
        on_a_desk(work, record, body)
    # The session is there, and the desktop has no record to have windows for it from.
    on_a_desk(work, record, nothing, without=("state/windows.json",))
    on_a_desk(work, record, running, offers=True)
    on_a_desk(work, record, for_the_call, without=("apps/" + APP + "/data/.window-session",))
    for how in ("silent", "gone"):
        on_a_desk(work, record, hostile(how))

    ASKS = json.dumps(ROWS)

    def forgotten(desk, start):
        s = start(RESTORE_ASKS=ASKS)
        ids, _ = s.forgotten()
        got = s.given(1)
        judge("forgotten", ids == ["c"] and s.kinds() == ["activate"] and sorted(desk.coming()) == ["id/a", "id/b"],
              {"forgotten": ids, "launches": got, "coming": desk.coming()}, s)

    def forgotten_no_record(desk, start):
        s = start(RESTORE_ASKS=ASKS)
        ids, _ = s.forgotten()
        judge("forgotten-no-record", ids == "nobody knows", {"forgotten": ids}, s)

    def on_unkind(how, name, launches, within):
        def body(desk, start):
            proxy = Unkind(os.path.join(desk.rt, "unkind"), os.path.join(desk.rt, desk.name), how)
            try:
                s = start(display="unkind", RESTORE_ASKS=ASKS)
                ids, after = s.forgotten()
                got = s.given(1)
                judge(name, ids == "nobody knows" and within[0] <= after <= within[1] and s.kinds() == launches and (how != "old" or proxy.told_old),
                      {"forgotten": ids, "after": after, "launches": got, "told old": proxy.told_old}, s)
            finally:
                proxy.close()
        body.__name__ = name.replace("-", "_")
        return body

    # A version of the app that only refuses, between two that can use its windows (as after going back to
    # the image before and forward again, T2919).
    record.put_back()
    desk = Desk(work)
    s = Run(work, desk, RESTORE_REFUSES="1")
    asked = s.given(1)
    wait_for(lambda: "Refuses" in [w["title"] for w in desk.mapped()], 10, 0.02)
    time.sleep(QUIET_S)
    desk.end()
    s.stop()
    kept = [(e["name"] or {}).get("name") for e in json.load(open(os.path.join(work, "state", "windows.json")))["entries"]]
    desk = Desk(work)
    s = Run(work, desk)
    got = s.given(1)
    wait_for(lambda: desk.rects() == rects, 5, 0.02)
    left = os.path.exists(os.path.join(work, "apps", APP, "data", ".window-refused"))
    judge("refused", [(l["kind"], l.get("windows")) for l in got] == [("restore", ["a", "b"])] and desk.rects() == rects,
          {"asked of the refusing one": asked, "kept after it": kept, "launches after": got, "was": rects, "is": desk.rects(), "left": left}, s)
    s.stop()
    desk.end()

    on_a_desk(work, record, forgotten, offers=True)
    on_a_desk(work, record, forgotten_no_record, without=("state/windows.json",))
    on_a_desk(work, record, on_unkind("old", "forgotten-old-desk", ["restore"], (0, HELD_S[0])))
    on_a_desk(work, record, on_unkind("silent", "forgotten-silent", ["activate"], HELD_S))

    # An app with one window, whose name has no `id`.
    record.put_back()
    shutil.rmtree(os.path.join(work, "state"))
    os.mkdir(os.path.join(work, "state"), 0o700)
    rects, _ = leave(work, [], one=True)
    record.keep()

    def one_window(desk, start):
        s = start(RESTORE_ONE="1")
        got = s.given(1)
        wait_for(lambda: desk.rects() == rects, 5, 0.02)
        judge("one-window", [(l["kind"], l.get("windows")) for l in got] == [("restore", [])] and desk.rects() == rects and desk.shown()[2] == [],
              {"launches": got, "was": rects, "is": desk.rects(), "shown": desk.shown()}, s)

    on_a_desk(work, record, one_window)


class Unkind(shape.Proxy):
    """In front of the compositor: the connection that binds the protocol's manager is, from then on,
    `silent` (nothing of it goes on) or `gone` (closed on the app). `old`: the compositor offers the
    manager's first version alone."""
    MANAGER = b"rouge_restore_manager_v1"
    OFFERED = MANAGER + bytes(4) + struct.pack("=I", 2)
    FIRST = MANAGER + bytes(4) + struct.pack("=I", 1)

    def __init__(self, path, target, how):
        self.how, self.muted, self.questions, self.told_old = how, set(), 0, 0
        super().__init__(path, target, hold_first=False)

    def passing(self, data, n, from_client):
        if self.how == "old":
            self.told_old += not from_client and self.OFFERED in data
            return data if from_client else data.replace(self.OFFERED, self.FIRST)
        if from_client and self.MANAGER in data:
            self.muted.add(n)
            self.questions += 1
        if from_client and n in self.muted:
            if self.how == "gone":
                self.clients[n].shutdown(socket.SHUT_RDWR)
            return b""
        return data


def main():
    os.chdir(KIT)
    if not os.access(COMPOSITOR, os.X_OK):
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("restore", False, {"error": "no compositor, and this run must have one"})
        else:
            print("UNJUDGED restore: SKIPPED, no compositor (KIT_COMPOSITOR)", flush=True)
        return len(failures)
    # The app is its one process on the session bus, so that a later launch reaches it.
    os.environ.pop("KIT_NEW_INSTANCE", None)
    os.makedirs(os.path.join(KIT, "build"), exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="rs-", dir=os.path.join(KIT, "build")) as work:
        run(work)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
