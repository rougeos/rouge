#!/usr/bin/env python3
"""An app that runs without a window (T486; docs/app-structure.md, "An app that runs without a
window"), on sway and on our compositor.

The app (test/app/lifetime.tsx, built by behaviour.sh) renders its window as a `<Window>` holding
a page of rows, and takes commands on a socket (open, close, quit, state). It is started in a
folder whose package.json declares `kit.runsWithoutWindow`, or one that does not. Checked:

- **kept**: the person's close (sway's `kill`) leaves the process running with no window, tells
  the app (its `onClose`), and sends no `closing`.
- **reopen**: the app renders its `<Window>` again: the window is back with its content (the
  inspect tree holds the page) and its first frame is on screen within REOPEN_MS of the command;
  REOPENS times, closed by the person between. The reopen's times and the cold start's are in the
  PASS line, the same measure: from the ask (the command; the process's start) to the first frame
  with the content on screen.
- **memory**: the kept process's private memory (smaps' Private_Dirty) with no window, under
  KEPT_PRIVATE_KB; its figure with the window open is in the line.
- **cycles**: a page of 1,000 buttons opened and closed 60 times, kept between: from close 40 to
  60 the memory in use grows within IN_USE_ROOM_KB and the private memory within PRIVATE_ROOM_KB,
  and after the last close the private memory is within LEVEL_ROOM_KB of the windowless start's
  (T541: nothing of a closed window is kept, its room in the core's tables included).
- **list-cycles**: a list of 1,000 rows built from a template, opened and closed 30 times: the
  memory in use after the last close is within IN_USE_ROOM_KB of the tenth close's, and the
  private memory within PRIVATE_ROOM_KB (T541: a list that goes takes its rows with it).
- **rest**: a page of 1,000 buttons opened and closed REST_CLOSES times, kept between, its
  private memory read with no collection of the check's own (what the machine holds): after the
  last close within REST_ROOM_KB of the REST_FROM-th, each read after a collection at rest (T541:
  the framework collects the worker's heap at the last close; react's release.ts). Its cycles
  reopen at once, which holds each of their closes' collection.
- **quit**: its own `quit()` with its window open, then with none: `closing` with `quit`, status 0.
- **quit-command** (T2754): the Quit command of an app that runs without a window closes its windows as
  the person does, and ends nothing: the process stays, told of the window's close and of no `closing`,
  with no window and then again. `.key`: Command-Q does the same, though the app's shortcut table has no
  Quit (the framework gives the key by the declaration). `.stays`: a window that may not close stays. `.work`: with work under
  way the app is told of the close, not asked to quit, and what it then shows stays.
- **ours.quit** (T3032): `onClose` is told why. The app (test/app/severalWindows.tsx, built by
  behaviour.sh) has three windows, kept and not (`.plain`). `.desktop`: one closed by the person is
  `closed`; the two the desktop then closes for a quit are `quit`, and an app that ends with them ends
  with `closing` `quit`. `.command`: the app's own Quit command gives `quit`. `.stays`: a window that
  may not close stays, and its later close by the person is `closed`. `.work`: with work under way the
  word holds through the wait. `.older`: to a client from before the word it is `closed`, as it was.
  `.framed`: in the compositor's own frame too.
- **ended**: SIGTERM with no window: `closing` with `ended`, status 0.
- **gone** (T809): the app's thread ends by an error nothing catches. With no window the process
  ends with status 1, so that its unit starts it again; under an open window it stays, the window
  drawn busy, and ends with status 1 once the person closes it.
- **stays** (T858): with `isClosable={false}` and `isMinimizable={false}`, said from the first
  commit, the person's close leaves the window up and tells the app nothing (no `onClose`, no
  `closing`), for a kept app and for one that is not (`.plain`); once the app says it may, the
  close is as any other. An app that does not answer has no say (`.stuck`): the first close it
  refuses finds it so, and the next one closes the window. Nor has one whose thread has ended
  (`.gone`). The close is seen to reach the window by the backend's trace.
  Under our compositor (`ours.stays`; `ours.stays.framed`, in the compositor's own frame): the
  window's close and minimize are drawn disabled, a press on that close is refused by the app, and
  both are live again once the app says so. With `.stuck`, once it is found stuck: the next press
  closes the window.
  `ours.told`, how the compositor comes to know it, each with the order forced and no wait for time:
  - `order`: in the compositor's frame, told before the commit of the window's first picture, and
    before the first commit after the app says that it may (the app's own requests).
  - `while-busy`: in that frame, said for the first time in the batch that ends a stall, while the
    window is still drawn busy: drawn disabled once the app answers.
  - `reopened`: a window whose shape could not be told (KIT_TEST_SHAPE_FAILS): the next one's is.
  - `older`: a compositor from before the request (KIT_TEST_SHAPE_VERSION) is told nothing, and
    nothing is kept as told.
  `ours.busy.late-answer`: the app answers just as its wait was read as too long
  (KIT_TEST_LATE_ANSWER): the window is not drawn busy after it, and its close is refused still.
  `ours.busy.some-answered`: the app answers one press after a stall, and is held by the next: that
  one's wait is counted from the answer, not from the first press.
- **work** (T858): the app has work under way (`setUnfinishedWork`).
  - `quit`: its Quit asks it (`onQuitRequest`, once a Quit) and it goes on, then its own `quit()`
    ends it, with `closing` `quit` and 0; with no work left, Quit ends it at once.
  - `close.plain`: the close of the one window of an app that ends with it asks too, and the window
    stays; `close.command`: its Close Window command closes as the person does.
  - `ended`: SIGTERM does not ask: `closing` `ended`, 0.
  - `stuck`: an app that has not reached the question after 3 s ends at the next close.
  - `handover`: a kept app answers its window's close with another `<Window>`: the window on sway is
    the same one throughout, with the new content. `handover.none`: it answers with none, and the
    window goes. `handover.ignored`: it does not answer, and the window goes within a second, the app
    told once.
- **start** (T1055): the app's first work, announced after a quit was accepted and before the app is
  told, an order the check forces (KIT_TEST_HOLD_CLOSING): the answer is no, the app starts nothing (no
  file is made), and a second try after its line was cleared is told no as well. It then ends as always.
  - Accepted by the Quit command (`quit`), by the close of the one window of an app that ends with it (`close`), by the app's own
    `quit()` (`own-quit`) and by SIGTERM (`ended`).
  - Before that, in each: the first announcement is told yes, holds a Quit, and once that is canceled
    and the work over, the next is told yes again.
- **line** (T858): while that work lasts the app has one line in the login service's list, here a
  stand-in's (login_stand_in.py): of the kind `shutdown`, `block-weak`, with its id and its summary.
  - `text`: a new summary takes its line before the old one goes, and three in a row end with the
    last, no two lines asked for within a second.
  - `over`: the work over, the line is gone and the app goes on. `killed`: the app killed, it is gone.
    `gone`: so it is once the app's thread has ended, its window still open.
  - `refused`: a service that refuses a new summary leaves the line there was, and is asked again with
    the next one. The log says so once, and a Quit still asks the app.
  - `sandboxed`: an app in a sandbox asks for none.
  - `short` (T1257): work that ends at once never reaches the service, and a burst of SAVES[0] or a
    series of SAVES[1] starts one thread at most. The calls' times are in the line.
  - `lasting`: work that stays set, its text changed after CHANGES_AFTER_MS, is asked for once, after
    ASKS_AFTER_S, with the second text; the line stays, and goes with the work and not with the
    thread's wait.
  - `rest`: the thread stays after the work and then ends; for REST_S after that, none.
  - `late`: the work ends while a new text's request is on its way: the old line goes before the
    answer, and the line that comes is let go.
  - `again`: it ends and begins again meanwhile: the old stretch's line is let go before the new
    one is asked for.
  - `next` (T1282): work that begins NEXT_GAP_S after other work ended, FIRST_S long, is listed while
    it lasts (LASTS_S), whatever was asked a moment before: with the same text and with another.
- **windowless**: started with `--windowless`, it has no window until it renders one.
- **refused**: `--windowless` for an app that does not declare it, and the interface thread for
  one that does: the start ends with status 1 and one line saying why.
- **unchanged**: the same app, not declaring it, with its content in a `<Window>`: the close ends
  the process with `closing` `closed` and status 0, as before.
- **ours**: under our compositor, its polite close leaves the process and no mapped window, and
  the app's reopen maps one again.
- **ours.closes** (T668, T766): a see-through window (its title bar hidden) with a strip of the
  window's material, closed and opened again OURS_CLOSES times in one process. The app lives on,
  and each new window is told what is its own: its radius, and the opaque region beside its strip, which is
  wider at every second opening. A request to a window that is gone ended the process, with a
  segmentation fault or the compositor's refusal, but only when the next window was made at the
  same address. So the app's own requests are read too, which do not depend on that: what was
  told for a window goes before the window does, and nothing is asked of a surface that is gone.
- **early-close** (T569): the person closes the window a start opened before the app has rendered
  (it holds its first render HOLD_MS, and keeps a window key as Files does; the window's trace,
  KIT_TRACE_WINDOW, is in the line). Started by the launcher, and by the bus (`.by-bus`):
  - a kept app is told once (its `onClose`), stays with no window, its `<Window>` not rendered and
    its key gone; then a second launch (a start as its desktop entry makes it; an Activate on the
    bus) shows one window (`.again`);
  - closed and launched again, both before it renders (`.held-start`, `.held-bus`): one window,
    shown once it renders, its onClose called once before; closed, and an action asked, both
    before it renders (`.held-echo`, `.held-show`, each by the launcher's start and the bus's):
    the action reaches it after its onClose, and the close stands unless the action shows it;
  - an app that is not kept (`.plain`) is told as it renders (`closing`, `closed`), retires its
    key and ends, with 0.
  A window is not shown before its content (T590): these cases run with that hold off, under the
  checks' KIT_TEST_SHOW_BEFORE_CONTENT, and their names end `.unheld` (`.again` after it). With
  the hold, `null-first.no-flash`: a first render of nothing, then the `<Window>`, and the window
  is never mapped before that render (`mapped_before_render_ms` <= 0) and stays mapped after it;
  `.unheld`, its old form: mapped well before the render, never unmapped. `hidden-start` runs held.
- **declared** (T561): started with no `--size` and no `--title-bar`, the window takes the
  package.json's `kit.size` and `kit.titleBar`: at a plain start, after a start with no window,
  and at a reopen after the person's close; a flag goes over them. The size on sway and on ours,
  the title bar on ours (its `decorated`: the compositor's frame).

Our compositor's binary as for the painter's check (painter.py): KIT_COMPOSITOR, or
target/compositor/rouge-compositor; without one its half prints UNJUDGED, except on arm64 in the
workflow, where a missing one is a FAIL. Linux, in the shard's sway session:

    python3 packages/components/test/lifetime.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, shutil, signal, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from login_stand_in import Login  # noqa: E402
from kitapp import App, CLI, NODE, PAINTER_ENV, find, line_call, window_rect  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
from driving import chord  # noqa: E402
from shape import OBJECT, outlived, requests, told_first  # noqa: E402
from threads import of_threads  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "lifetime.mjs")
SEVERAL = os.path.join(HERE, "app", "dist", "severalWindows.mjs")
SEVERAL_KEPT = {"id": "com.rougeos.test.Several", "runsWithoutWindow": True, "titleBar": "hidden", "size": [380, 280], "minSize": [280, 180]}
SEVERAL_PLAIN = {"id": "com.rougeos.test.SeveralPlain", "titleBar": "hidden", "size": [380, 280], "minSize": [280, 180]}
# How long something that must not happen is waited for.
QUIET_S = 0.4
KEPT = {"id": "com.rougeos.test.Lifetime", "runsWithoutWindow": True}
PLAIN = {"id": "com.rougeos.test.Lifetime"}
# The first size and the title bar an app declares (T561): not kit's default, nor the 400 by 300
# the other checks pass as a flag.
DECLARED_SIZE = [520, 340]
DECLARED = {"size": DECLARED_SIZE, "titleBar": "hidden"}
REOPENS = 5
# T569: apps of their own ids, for a second launch that reaches them (the others own no name); one
# kept, one not.
EARLY = {"id": "com.rougeos.test.LifetimeEarly", "runsWithoutWindow": True, "actions": [{"name": "echo", "input": "text"}, {"name": "show"}]}
EARLY_PLAIN = {"id": "com.rougeos.test.LifetimeEarlyPlain"}
# How long the app holds its first render, so that the close lands before it has drawn: its window
# is mapped well within this of the start, and closed at once.
HOLD_MS = 1500
# A reopen's first frame, its content mounted again: 5.1 to 10.7 ms in the workflow's container
# on the remote machine (arm64), against 48 to 57 ms for a cold start there (tests/bench/
# lifetime.py). The bound is for a loaded runner, still under any cold start.
REOPEN_MS = 50
# The kept process's private memory with no window. Set from this check's own figure in the
# workflow's container (see the PASS line), with room argued in the docs (docs/ci.md, `lifetime`).
KEPT_PRIVATE_KB = 48 * 1024
# How long the process is watched after its window's close before it counts as kept.
KEPT_WAIT_S = 1.0
OURS_CLOSES = 8
OURS_CLOSED_S = 0.5
# How long the app of `stays.stuck` holds its thread: past the busy limit (1 s) and the closes.
STUCK_MS = 6000
# The kept memory is read once it is steady: two reads STEADY_GAP_S apart within STEADY_WITHIN of
# each other, for at most STEADY_FOR_S. Not the renderer's idle: that is asked of a window, and
# here the app has closed its window on purpose. The renderer keeps the closed window's host, and
# idle needs a frame presented with nothing stale; a closed window presents no frame (on the CPU
# painter there is no offscreen fallback either: it needs a GPU). Whether idle then holds depends
# on when the app's unmount lands against the window's teardown: it timed out on arm64
# behaviour-2 (run 51085737390), and 3 times in 5 on the remote container pinned to 4 CPUs, never
# at 2 CPUs nor with the unmount delayed 300 ms past the close (run 20261222-163256-585e).
# 200 ms is longer than the unmount and the frees after it take in the container (the kept check
# has already seen the content unmounted); 1% of about 33 MB is 330 kB, under any change that
# matters to a bound of 48 MB; 5 s is the wait the idle had.
STEADY_GAP_S = 0.2
STEADY_WITHIN = 0.01
STEADY_FOR_S = 5.0
# The cycles case (T541): a page of CYCLES_ROWS buttons, each with its handler, opened and closed
# BUTTON_CLOSES times, kept between. It levels off by the 20th close, the allocator keeping freed
# memory on pages a live allocation holds; so it is judged where it has levelled. A leak at each
# close shows as growth of what is in use from close LATE_FROM to the last, within IN_USE_ROOM_KB
# (below); what a closed window keeps once (the core's room for its largest tree) shows in the
# private memory at the last close over the windowless start's, within LEVEL_ROOM_KB. Each is read
# after two forced collections and the release the backend asks of the allocator once the tree is
# empty (closing.rs), RELEASE_WAIT_S being past its 200 ms. Private memory over the start, on the
# remote machine's container (docs/ci.md, `lifetime`; job 13 of T541): ten runs 20.1 to 24.1 MB;
# with the reconciler keeping removed descendants, 170 MB; with the core's node map kept, 47.1 to
# 50.8 MB (that fault is bounded: no growth from close 40 to 60; since T581 the map's slots are
# small, about 0.1 MB in all, and a map kept is not seen here).
CYCLES = 30
CYCLES_ROWS = 1000
BUTTON_CLOSES = 60
LATE_FROM = 40
LEVEL_ROOM_KB = 34 * 1024
RELEASE_WAIT_S = 0.5
# The list cycles case (T541): a list of LIST_ROWS rows that the core builds from a template,
# opened and closed CYCLES times; what is in use after the last close is within IN_USE_ROOM_KB of
# the LIST_FROM-th close's, past what the first windows leave loaded.
LIST_ROWS = 1000
LIST_FROM = 10
# The room of both cases for what is in use (T696): the native allocations' bytes (the allocator's
# own count) and the worker's JavaScript heap, over 20 closes in each, so 100 KB a close. Not the
# private memory, which has a wide room of its own (below): it also counts free pages, held at one
# reading and given back at the other. In 49 readings of each case on the workflow's runners
# (2026-12-23) it grew by up to 4.3 MB (list-cycles) and 7.6 MB (cycles) with nothing kept, while
# what is in use grew by 0.2 to 0.8 MB and -0.7 to 0.3 MB. With the faults of T541 put back, what
# is in use grew by 17.9 MB (each list's scratch tree kept) and 23.5 MB (the reconciler keeping
# removed descendants) at the least (docs/ci.md, `lifetime`). Since T566 a row's node is small, and a
# scratch tree kept is 3.8 MB over those closes: list-cycles also asks that none is kept.
IN_USE_ROOM_KB = 2 * 1024
# The room of both cases for the private memory over the same 20 closes, wide enough for the free
# pages' swing (7.6 MB at most in those readings): it is there for memory mapped outside the
# allocator and the script heap, which the count above does not see, from 0.8 MB a close.
PRIVATE_ROOM_KB = 16 * 1024
# The rest case (T541): the page of the cycles case, its memory read as it is, with no collection
# of the check's own: the worker's heap is what the framework's collection at rest gave back
# (react's release.ts). Without it Files held 115 to 123 MB at its 60th close, 40 to 43 with it.
# Close 10 to 60, on the remote machine's container: seven runs +2.4 to +4.5 MB (heap pages 7.7 to
# 8.5 MB), and seven more +2.9 to +9.2 MB (job 19); with the collection off (job 16), ten runs +30.9 to +62.3 MB, and with a full
# collection in its place (job 18), seven runs +25.5 to +61.2 MB: a room 6.8 MB above the worst
# good run, 14.9 MB below the lowest run with it off and 9.5 MB below the lowest with a full one.
REST_CLOSES = 60
REST_FROM = 10
REST_ROOM_KB = 16 * 1024


def folder(work, name, kit):
    """A folder whose package.json declares `kit`, for the app to start in."""
    d = os.path.join(work, name)
    os.mkdir(d)
    with open(os.path.join(d, "package.json"), "w") as f:
        json.dump({"name": "lifetime-" + name, "private": True, "kit": kit}, f)
    return d


class Started:
    def __init__(self, work, label, kit, args=(), env=None, wait_frame=True, size="400x300", wait_ready=True):
        self.out = os.path.join(work, f"{label}.jsonl")
        self.sock = os.path.join(work, f"{label}.sock")
        self.dir = folder(work, label, kit)
        self.a = App(bundle=BUNDLE, size=size, n=0, painter="cpu", cwd=self.dir, args=args,
                     env={"LIFETIME_OUT": self.out, "LIFETIME_SOCK": self.sock, **(env or {})})
        if not wait_ready:
            return
        if wait_frame:
            self.a.wait_first_frame(30)
        if not wait_for(lambda: os.path.exists(self.sock) or self.a.p.poll() is not None, 30, 0.01) or self.a.p.poll() is not None:
            raise RuntimeError("the app did not start: " + open(self.a.err_path, errors="replace").read()[-1500:])
        self.a.wait_sockets()

    @property
    def pid(self):
        return self.a.p.pid

    def cmd(self, c, timeout=10):
        return line_call(self.sock, {"cmd": c}, timeout)

    def events(self):
        try:
            return [json.loads(l) for l in open(self.out) if l.strip()]
        except (OSError, ValueError):  # not written yet, or half a line
            return []

    def closings(self):
        return [e["reason"] for e in self.events() if e.get("event") == "closing"]

    def alive(self):
        return self.a.p.poll() is None

    def ended(self, timeout=5):
        try:
            return self.a.p.wait(timeout)
        except subprocess.TimeoutExpired:
            return None

    def private_kb(self):
        for line in open(f"/proc/{self.pid}/smaps_rollup"):
            if line.startswith("Private_Dirty:"):
                return int(line.split()[1])

    def stop(self):
        self.a.stop()

    def steady_private_kb(self):
        """Private memory once two reads STEADY_GAP_S apart agree within STEADY_WITHIN; the last
        read if they never do within STEADY_FOR_S (the bound then judges it)."""
        end = time.monotonic() + STEADY_FOR_S
        last = self.private_kb()
        while time.monotonic() < end:
            time.sleep(STEADY_GAP_S)
            now = self.private_kb()
            if last and abs(now - last) <= STEADY_WITHIN * last:
                return now
            last = now
        return last


def traced(err_path):
    """The window's trace (KIT_TRACE_WINDOW) on an app's log, one short text a step: its side
    (b, the backend; a, the app), what, and its fields; a check's line holds 300 characters."""
    out = []
    try:
        lines = open(err_path, errors="replace").readlines()
    except OSError:
        return out
    for line in lines:
        if '"trace-window"' in line:
            try:
                t = json.loads(line[line.index("{"):])
            except ValueError:
                continue
            fields = " ".join(f"{k}={json.dumps(v)}" for k, v in t.items() if k not in ("event", "side", "what", "at"))
            out.append(f"{t.get('side', '?')[0]}:{t.get('what')} {fields}".strip())
    return out


def bus_owner(name):
    """The process that owns `name` on the session bus, or None."""
    p = subprocess.run(["gdbus", "call", "--session", "--dest", "org.freedesktop.DBus", "--object-path", "/org/freedesktop/DBus",
                        "--method", "org.freedesktop.DBus.GetConnectionUnixProcessID", name], capture_output=True, text=True, timeout=10)
    return int(p.stdout.strip().strip("(),").split()[-1].rstrip(",")) if p.returncode == 0 else None


def activate(name):
    """An Activate on the bus, as a launcher of the session sends it: its status."""
    p = subprocess.run(["gdbus", "call", "--session", "--dest", name, "--object-path", "/" + name.replace(".", "/"), "--method",
                        "org.freedesktop.Application.Activate", "{}"], capture_output=True, text=True, timeout=15)
    return p.returncode


class Early:
    """One start of the app for T569's checks, by the launcher or by the bus (a bus service file
    whose command is the launcher's plain start, as an app's own unit runs it): its files, and its
    process once it owns its name."""

    def __init__(self, work, label, kit, env, by_bus):
        self.id = kit["id"]
        self.dir = folder(work, label, kit)
        self.out, self.sock, self.key = (os.path.join(self.dir, n) for n in ("events.jsonl", "app.sock", "window.key"))
        self.err_path = os.path.join(self.dir, "app.err")
        app_env = {"LIFETIME_OUT": self.out, "LIFETIME_SOCK": self.sock, "LIFETIME_KEY": self.key, "LIFETIME_HOLD_MS": str(HOLD_MS),
                   "KIT_TRACE_WINDOW": "1", **PAINTER_ENV["cpu"], **env}
        self.proc, self.service = None, None
        if by_bus:
            script = os.path.join(self.dir, "start.sh")
            with open(script, "w") as f:
                f.write("#!/bin/sh\n")
                for k, v in {**{k: os.environ.get(k, "") for k in ("WAYLAND_DISPLAY", "XDG_RUNTIME_DIR", "DBUS_SESSION_BUS_ADDRESS", "PATH", "HOME")}, **app_env}.items():
                    f.write(f"export {k}='{v}'\n")
                f.write(f"unset KIT_NEW_INSTANCE\ncd '{self.dir}'\nexec '{NODE}' '{CLI}' start --bundle '{BUNDLE}' --size 400x300 2>'{self.err_path}'\n")
            os.chmod(script, 0o755)
            services = os.path.join(os.environ["XDG_RUNTIME_DIR"], "dbus-1", "services")
            os.makedirs(services, exist_ok=True)
            self.service = os.path.join(services, self.id + ".service")
            with open(self.service, "w") as f:
                f.write(f"[D-BUS Service]\nName={self.id}\nExec={script}\n")
            subprocess.run(["gdbus", "call", "--session", "--dest", "org.freedesktop.DBus", "--object-path", "/org/freedesktop/DBus",
                            "--method", "org.freedesktop.DBus.ReloadConfig"], capture_output=True, timeout=10)
            self.started = activate(self.id)
            self.pid = wait_for(lambda: bus_owner(self.id), 10, 0.01)
        else:
            e = {k: v for k, v in dict(os.environ, **app_env).items() if k != "KIT_NEW_INSTANCE"}
            self.proc = subprocess.Popen([NODE, CLI, "start", "--bundle", BUNDLE, "--size", "400x300"], cwd=self.dir, env=e,
                                         stdout=subprocess.DEVNULL, stderr=open(self.err_path, "w"))
            self.started = 0
            self.pid = self.proc.pid

    def events(self, kind=None):
        try:
            evs = [json.loads(l) for l in open(self.out) if l.strip()]
        except (OSError, ValueError):  # not written yet, or half a line
            return []
        return [e for e in evs if kind is None or e.get("event") == kind]

    def rendered_at(self):
        return next((e["at"] for e in self.events("render")), None)

    def alive(self):
        if self.proc:
            return self.proc.poll() is None
        return bool(self.pid) and os.path.exists(f"/proc/{self.pid}") and open(f"/proc/{self.pid}/stat").read().rsplit(")", 1)[1].split()[0] != "Z"

    def cmd(self, c):
        return line_call(self.sock, {"cmd": c}, 10)

    def stop(self):
        if self.service and os.path.exists(self.service):
            os.remove(self.service)
        if self.alive():
            try:
                os.kill(self.pid, signal.SIGTERM)
            except OSError:
                pass
        if self.proc:
            try:
                self.proc.wait(5)
            except subprocess.TimeoutExpired:
                self.proc.kill()
        wait_for(lambda: bus_owner(self.id) is None, 5, 0.05)


def early_close(work, side, env, windows, close):
    """T569 on one compositor: the person closes the window a start opened before the app has
    rendered (it holds its first render HOLD_MS). `windows(e)` the app's mapped windows,
    `close(e, w)` the person's close of one.

    A window is not shown before its content (T590), so a close before the first render can only
    be staged with that hold off: those cases run under the checks' KIT_TEST_SHOW_BEFORE_CONTENT
    and are named `.unheld`, for X11, Windows and any app the owner lets show a window first."""
    unheld = dict(env, KIT_TEST_SHOW_BEFORE_CONTENT="1")

    def closed_early(e):
        """Waits for the window and for the app's window key (written before its first render, as
        Files writes its own), closes the window at once, waits for it to go: (it went, the time
        of the close)."""
        w = wait_for(lambda: next(iter(windows(e)), None), 10, 0.002)
        if not w or not wait_for(lambda: os.path.exists(e.key), 5, 0.002):
            return False, None
        closed_at = time.time() * 1000
        close(e, w)
        gone = wait_for(lambda: not windows(e), 5, 0.005)
        return bool(gone), closed_at

    def after_render(e, closed_at):
        rendered = wait_for(e.rendered_at, HOLD_MS / 1000 + 10, 0.02)
        wait_for(lambda: os.path.exists(e.sock) or not e.alive(), 10, 0.01)
        return round(rendered - closed_at) if rendered and closed_at else None

    def again(e, how):
        """A second launch: a start, as the app's desktop entry starts it, or an Activate on the bus."""
        if how == "bus":
            return activate(e.id)
        p = subprocess.run([NODE, CLI, "start", "--bundle", BUNDLE, "--size", "400x300"], cwd=e.dir, capture_output=True, text=True, timeout=20,
                           env={k: v for k, v in dict(os.environ, **env).items() if k != "KIT_NEW_INSTANCE"})
        return p.returncode

    def kept_and_told(e, label, closed_ms):
        time.sleep(KEPT_WAIT_S)
        state = e.cmd("state") if e.alive() else {}
        told = len(e.events("window-closed"))
        check(label, closed_ms is not None and closed_ms > 0 and e.alive() and told == 1 and state.get("isRendered") is False
              and not windows(e) and not os.path.exists(e.key) and not e.events("closing"),
              {"trace": traced(e.err_path), "render_after_close_ms": closed_ms, "alive": e.alive(), "onClose": told,
               "rendered": state.get("isRendered"), "windows": len(windows(e)), "key": os.path.exists(e.key)})

    def reopened(e, label, how, extra=None):
        code = again(e, how)
        back = wait_for(lambda: windows(e), 5, 0.02)
        time.sleep(0.3)
        state = e.cmd("state") if e.alive() else {}
        check(label, code == 0 and back is not None and len(windows(e)) == 1 and state.get("isRendered") is True and os.path.exists(e.key),
              {"status": code, "windows": len(windows(e)), "rendered": state.get("isRendered"), "key": os.path.exists(e.key),
               "launches": [x["launch"]["kind"] for x in e.events("launch")], **(extra or {}), "trace": traced(e.err_path)[-3:]})

    # Closed, then the app renders and is told; then a second launch (a start, or the bus's).
    for by_bus, how in ((False, "start"), (True, "bus")):
        name = f"lifetime.{side}.early-close" + (".by-bus" if by_bus else "") + ".unheld"
        e = Early(work, f"{side}-early-{how}", EARLY, unheld, by_bus)
        try:
            gone, closed_at = closed_early(e)
            kept_and_told(e, name, after_render(e, closed_at) if gone else None)
            reopened(e, f"{name}.again", how)
        finally:
            e.stop()

    def launches_after(e):
        """The app's onClose came before every launch it handled (all came after the close)."""
        told = [x["at"] for x in e.events("window-closed")]
        return bool(told) and all(x["at"] >= told[0] for x in e.events("launch"))

    # Closed, and a second launch, both before the app renders: the window the app mounts is told
    # of the close first (onClose, once), then the launch shows it: one window.
    for how in ("start", "bus"):
        e = Early(work, f"{side}-held-{how}", EARLY, unheld, False)
        try:
            gone, closed_at = closed_early(e)
            code = again(e, how)
            again_at = time.time() * 1000
            closed_ms = after_render(e, closed_at) if gone else None
            shown = wait_for(lambda: windows(e), 5, 0.02)
            time.sleep(KEPT_WAIT_S)
            state = e.cmd("state") if e.alive() else {}
            rendered = e.rendered_at()
            check(f"lifetime.{side}.early-close.held-{how}.unheld",
                  closed_ms is not None and closed_ms > 0 and rendered is not None and again_at < rendered and code == 0 and shown is not None
                  and len(windows(e)) == 1 and state.get("isRendered") is True and len(e.events("window-closed")) == 1
                  and launches_after(e) and os.path.exists(e.key),
                  {"trace": traced(e.err_path), "status": code, "windows": len(windows(e)), "rendered": state.get("isRendered"),
                   "launches": [x["launch"]["kind"] for x in e.events("launch")], "onClose": len(e.events("window-closed"))})
        finally:
            e.stop()

    # Closed, and an action asked on the bus, both before the app renders (the app started by the
    # launcher, or by the bus; an action has no other route): the action reaches the app after
    # its onClose. One that shows nothing (`echo`) leaves the close standing; one that shows the
    # app (`show`) opens one window.
    for by_bus, how in ((False, "start"), (True, "bus")):
        for action, params, shows in (("echo", "[<'held'>]", False), ("show", "[]", True)):
            e = Early(work, f"{side}-held-{action}-{how}", EARLY, unheld, by_bus)
            try:
                gone, closed_at = closed_early(e)
                p = subprocess.run(["gdbus", "call", "--session", "--dest", e.id, "--object-path", "/" + e.id.replace(".", "/"), "--method",
                                    "org.freedesktop.Application.ActivateAction", action, params, "{}"], capture_output=True, text=True, timeout=15)
                again_at = time.time() * 1000
                closed_ms = after_render(e, closed_at) if gone else None
                rendered = e.rendered_at()
                if shows:
                    wait_for(lambda: windows(e), 5, 0.02)
                time.sleep(KEPT_WAIT_S)
                state = e.cmd("state") if e.alive() else {}
                actions = [x["launch"] for x in e.events("launch") if x["launch"]["kind"] == "action"]
                want = [{"kind": "action", "name": action, **({"input": "held"} if action == "echo" else {})}]
                check(f"lifetime.{side}.early-close.held-{action}" + (".by-bus" if by_bus else "") + ".unheld",
                      closed_ms is not None and closed_ms > 0 and rendered is not None and again_at < rendered and p.returncode == 0
                      and actions == want and len(e.events("window-closed")) == 1 and launches_after(e) and e.alive()
                      and len(windows(e)) == (1 if shows else 0) and state.get("isRendered") is shows and os.path.exists(e.key) is shows,
                      {"trace": traced(e.err_path), "status": p.returncode, "actions": actions, "onClose": len(e.events("window-closed")),
                       "windows": len(windows(e)), "rendered": state.get("isRendered"), "key": os.path.exists(e.key)})
            finally:
                e.stop()

    # A first render of nothing at a visible start (the app reads its data first), then the
    # `<Window>` after the hold: the start window stays mapped until that `<Window>` takes it,
    # with no unmapping between; a close made meanwhile is told to it, and it opens closed.
    def mapped_while(e, seconds):
        """Whether the app has a window mapped, every 20 ms for `seconds`."""
        seen, end = [], time.time() + seconds
        while time.time() < end:
            seen.append(bool(windows(e)))
            time.sleep(0.02)
        return seen

    # Held (the default): the window is never mapped before its first render, and once mapped it
    # stays. Unheld: the start window is mapped well before the `<Window>` came, and never
    # unmapped from then on.
    for is_held in (True, False):
        e = Early(work, f"{side}-null-first" + ("" if is_held else "-unheld"), EARLY, dict(env if is_held else unheld, LIFETIME_NULL_FIRST="1"), False)
        try:
            first = wait_for(lambda: next(iter(windows(e)), None), HOLD_MS / 1000 + 10, 0.002)
            mapped_at = time.time() * 1000
            seen = mapped_while(e, 1.0 if is_held else HOLD_MS / 1000 + 1.0)
            rendered = e.rendered_at()
            before = round(rendered - mapped_at) if rendered else None
            check(f"lifetime.{side}.early-close.null-first.no-flash" + ("" if is_held else ".unheld"),
                  bool(first) and all(seen) and before is not None and (before <= 0 if is_held else before > HOLD_MS / 2),
                  {"trace": traced(e.err_path), "mapped_first": bool(first), "samples": len(seen), "mapped_samples": sum(seen),
                   "mapped_before_render_ms": before})
        finally:
            e.stop()

    # An app that wants no window for its start says so with `<Window isShown={false}>`: the start
    # window is unmapped once and stays so; a launch after it shows the window (the tree asks for that
    # one, which no request does).
    e = Early(work, f"{side}-hidden-start", EARLY, dict(env, LIFETIME_HIDDEN_START="1", LIFETIME_HOLD_MS="0"), False)
    try:
        wait_for(lambda: len(e.events("launch")) >= 1 or not e.alive(), 10, 0.01)
        hidden = wait_for(lambda: not windows(e), 5, 0.005)
        seen = mapped_while(e, 1.5)
        asked = lambda: [t for t in traced(e.err_path) if t.startswith("a:request")]
        before = asked()
        code = activate(e.id) if wait_for(lambda: bus_owner(e.id), 5, 0.05) else None
        shown = wait_for(lambda: next(iter(windows(e)), None), 10, 0.005)
        check(f"lifetime.{side}.early-close.hidden-start", bool(hidden) and not any(seen) and code == 0 and bool(shown)
              and before == ["a:request open=false"] and asked() == before,
              {"trace": traced(e.err_path), "hidden": bool(hidden), "mapped_samples": sum(seen), "activate": code, "shown": bool(shown)})
    finally:
        e.stop()
    e = Early(work, f"{side}-null-first-close", EARLY, dict(unheld, LIFETIME_NULL_FIRST="1"), False)
    try:
        gone, closed_at = closed_early(e)
        kept_and_told(e, f"lifetime.{side}.early-close.null-first.unheld", after_render(e, closed_at) if gone else None)
    finally:
        e.stop()

    # An app that is not kept: closed before its first render, it is told as it renders
    # (`closing`, `closed`), retires its window and ends with 0.
    for by_bus in (False, True):
        e = Early(work, f"{side}-plain-{'bus' if by_bus else 'start'}", EARLY_PLAIN, unheld, by_bus)
        try:
            gone, closed_at = closed_early(e)
            ended = wait_for(lambda: not e.alive(), HOLD_MS / 1000 + 5, 0.02)
            code = e.proc.wait(5) if e.proc and ended else None
            check(f"lifetime.{side}.early-close.plain" + (".by-bus" if by_bus else "") + ".unheld",
                  gone and bool(ended) and (by_bus or code == 0) and [x["reason"] for x in e.events("closing")] == ["closed"] and not os.path.exists(e.key),
                  {"trace": traced(e.err_path), "ended": bool(ended), "status": code, "closing": [x["reason"] for x in e.events("closing")],
                   "key": os.path.exists(e.key), "rendered": e.rendered_at() is not None})
        finally:
            e.stop()


def sway_windows(pid):
    """The windows sway shows of the process `pid`."""
    if not pid:
        return []
    tree = json.loads(subprocess.run(["swaymsg", "-t", "get_tree", "-r"], capture_output=True, text=True, timeout=5).stdout)
    out, stack = [], [tree]
    while stack:
        n = stack.pop()
        if n.get("pid") == pid and n.get("type") in ("con", "floating_con"):
            out.append(n["rect"])
        stack += n.get("nodes", []) + n.get("floating_nodes", [])
    return out


def sway_close(pid):
    r = subprocess.run(["swaymsg", f"[pid={pid}] kill"], capture_output=True, text=True, timeout=10)
    if r.returncode:
        raise RuntimeError(f"swaymsg kill: {r.stdout}{r.stderr}")


def has_page(s):
    """The window's content is in the inspect tree."""
    try:
        return find(s.a.tree(), "page") is not None
    except Exception:
        return False


def median(xs):
    xs = sorted(xs)
    return xs[len(xs) // 2] if xs else None


def kept_on_sway(work):
    s = Started(work, "sway-kept", KEPT)
    try:
        cold_ms = round(s.a.first["ms"] - s.a.spawn_ms, 1)
        open_kb = s.private_kb()
        reopens, problems, kept_kb, first_outside = [], [], None, None
        for i in range(REOPENS):
            before = len([e for e in s.events() if e.get("event") == "window-closed"])
            sway_close(s.pid)
            time.sleep(KEPT_WAIT_S)
            closed = len([e for e in s.events() if e.get("event") == "window-closed"]) - before
            if i == 0:
                check("lifetime.sway.kept", s.alive() and window_rect(s.pid) is None and closed == 1 and reasons(s) == ["closed"] and not s.closings() and not s.cmd("state")["isRendered"],
                      {"alive": s.alive(), "window": window_rect(s.pid), "onClose": reasons(s), "closing": s.closings()})
                kept_kb = s.steady_private_kb()
            if not s.alive():
                problems.append(f"round {i}: the process ended at the close")
                break
            t = time.monotonic()
            r = s.cmd("open")
            outside = round((time.monotonic() - t) * 1000, 1)
            shown = wait_for(lambda: window_rect(s.pid), 5, 0.02)
            if not shown or not has_page(s):
                problems.append(f"round {i}: window {shown}, page {has_page(s)}")
            reopens.append(r.get("ms"))
            if i == 0:
                first_outside = outside
        check("lifetime.sway.reopen", not problems and all(m is not None and m <= REOPEN_MS for m in reopens),
              {"reopen_ms": reopens, "median_ms": median(reopens), "first_outside_ms": first_outside,
               "cold_start_ms": cold_ms, "bound_ms": REOPEN_MS, "problems": problems})
        check("lifetime.sway.memory", kept_kb is not None and kept_kb <= KEPT_PRIVATE_KB,
              {"kept_private_kb": kept_kb, "open_private_kb": open_kb, "bound_kb": KEPT_PRIVATE_KB})
        # Asked to quit with its window open.
        s.cmd("quit")
        code = s.ended()
        check("lifetime.sway.quit.open", code == 0 and s.closings() == ["quit"], {"status": code, "closing": s.closings()})
    finally:
        s.stop()
    return cold_ms


def ends_on_sway(work):
    s = Started(work, "sway-quit-windowless", KEPT)
    try:
        sway_close(s.pid)
        wait_for(lambda: window_rect(s.pid) is None, 5, 0.02)
        time.sleep(0.2)
        s.cmd("quit")
        code = s.ended()
        check("lifetime.sway.quit.windowless", code == 0 and s.closings() == ["quit"], {"status": code, "closing": s.closings()})
    finally:
        s.stop()
    s = Started(work, "sway-ended", KEPT)
    try:
        sway_close(s.pid)
        wait_for(lambda: window_rect(s.pid) is None, 5, 0.02)
        time.sleep(0.2)
        t = time.monotonic()
        os.kill(s.pid, signal.SIGTERM)
        code = s.ended()
        ms = round((time.monotonic() - t) * 1000)
        check("lifetime.sway.ended.windowless", code == 0 and s.closings() == ["ended"], {"status": code, "ms": ms, "closing": s.closings()})
    finally:
        s.stop()


def quit_command_on_sway(work):
    """T2754: `quit-command`, above."""
    s = Started(work, "sway-quit-command", KEPT)
    try:
        s.cmd("askquit")
        gone = bool(wait_for(lambda: window_rect(s.pid) is None, 5, 0.02))
        # Again, with none open. (A process that ended instead is found by the line below, not by a
        # command that nothing hears.)
        time.sleep(0.5)
        if s.alive():
            s.cmd("askquit")
            time.sleep(0.5)
        seen = {"gone": gone, "alive": s.alive(), "told": reasons(s), "closing": s.closings()}
        check("lifetime.sway.quit-command.closes", seen == {"gone": True, "alive": True, "told": ["quit"], "closing": []}, seen)
    finally:
        s.stop()
    # By the key itself, in an app whose shortcut table names no Quit.
    s = Started(work, "sway-quit-key", KEPT, env={"LIFETIME_KEYS": "1"})
    try:
        time.sleep(0.3)
        chord("ctrl", "q")
        gone = bool(wait_for(lambda: window_rect(s.pid) is None, 5, 0.02))
        time.sleep(0.5)
        seen = {"gone": gone, "alive": s.alive(), "told": reasons(s), "closing": s.closings()}
        check("lifetime.sway.quit-command.key", seen == {"gone": True, "alive": True, "told": ["quit"], "closing": []}, seen)
    finally:
        s.stop()
    s = Started(work, "sway-quit-command-stays", KEPT, env={"LIFETIME_STAYS": "1"})
    try:
        s.cmd("askquit")
        time.sleep(0.8)
        seen = {"window": window_rect(s.pid) is not None, "alive": s.alive(), "told": count(s, "window-closed"), "closing": s.closings()}
        check("lifetime.sway.quit-command.stays", seen == {"window": True, "alive": True, "told": 0, "closing": []}, seen)
    finally:
        s.stop()
    s = working(work, "quit-command", KEPT, {"LIFETIME_HANDOFF": "1"})
    try:
        s.cmd("askquit")
        wait_for(lambda: count(s, "window-closed") >= 1, 5, 0.02)
        time.sleep(KEPT_WAIT_S)
        seen = {"window": window_rect(s.pid) is not None, "alive": s.alive(), "asked": count(s, "quit-request"),
                "transfer": find(s.a.tree(), "transfer") is not None, "closing": s.closings()}
        check("lifetime.sway.quit-command.work", seen == {"window": True, "alive": True, "asked": 0, "transfer": True, "closing": []}, seen)
    finally:
        s.stop()


def gone_on_sway(work):
    s = Started(work, "sway-gone-windowless", KEPT)
    try:
        sway_close(s.pid)
        wait_for(lambda: window_rect(s.pid) is None, 5, 0.02)
        time.sleep(0.2)
        s.cmd("throw")
        code = s.ended()
        check("lifetime.sway.gone.windowless", code == 1 and s.closings() == [], {"status": code, "closing": s.closings()})
    finally:
        s.stop()
    s = Started(work, "sway-gone-window", KEPT)
    try:
        s.cmd("throw")
        time.sleep(0.5)
        stayed = s.alive() and window_rect(s.pid) is not None
        sway_close(s.pid)
        code = s.ended()
        check("lifetime.sway.gone.window", stayed and code == 1 and s.closings() == [], {"stayed_with_its_window": stayed, "status": code, "closing": s.closings()})
    finally:
        s.stop()


def refused_close(s, n=1):
    """The person's close, waited for until the backend has refused it `n` times in all."""
    sway_close(s.pid)
    return bool(wait_for(lambda: sum("close-refused" in t for t in traced(s.a.err_path)) >= n, 5, 0.02))


def may(s):
    w = s.a.inspect.call("window")
    return [w["closable"], w["minimizable"]]


def stays_on_sway(work):
    for name, kit in (("stays", KEPT), ("stays.plain", PLAIN)):
        s = Started(work, "sway-" + name.replace(".", "-"), kit, env={"LIFETIME_STAYS": "1", "KIT_TRACE_WINDOW": "1"})
        try:
            seen = {"at_first": may(s), "refused": refused_close(s)}
            time.sleep(KEPT_WAIT_S)
            stayed = s.alive() and window_rect(s.pid) is not None
            seen.update(stayed=stayed, told=s.cmd("state")["closes"] if stayed else None, closing=s.closings())
            ok = seen["at_first"] == [False, False] and seen["refused"] and stayed and seen["told"] == 0 and seen["closing"] == []
            if ok:
                s.cmd("free")
                ok = bool(wait_for(lambda: may(s) == [True, True], 5, 0.02))
                seen["freed"] = ok
                sway_close(s.pid)
                if kit is KEPT:
                    gone = bool(wait_for(lambda: window_rect(s.pid) is None, 5, 0.02))
                    told = bool(wait_for(lambda: s.cmd("state")["closes"] == 1, 5, 0.02))
                    seen["then"] = {"closed": gone, "told": told, "alive": s.alive(), "closing": s.closings()}
                    ok = ok and gone and told and s.alive() and s.closings() == []
                else:
                    code = s.ended()
                    seen["then"] = {"status": code, "closing": s.closings()}
                    ok = ok and code == 0 and s.closings() == ["closed"]
            check(f"lifetime.sway.{name}", ok, seen)
        finally:
            s.stop()
    s = Started(work, "sway-stays-stuck", KEPT, env={"LIFETIME_STAYS": "1", "LIFETIME_BLOCK_MS": str(STUCK_MS), "KIT_TRACE_WINDOW": "1"})
    try:
        s.cmd("block")
        blocked = time.monotonic()
        seen = {"refused": refused_close(s)}
        seen["found_busy"] = bool(wait_for(lambda: s.a.inspect.call("busy")["shown"], 4, 0.02))
        up = window_rect(s.pid) is not None
        sway_close(s.pid)
        closed = bool(wait_for(lambda: window_rect(s.pid) is None, 2, 0.02))
        seen.update(up_until_then=up, closed=closed, after_s=round(time.monotonic() - blocked, 1),
                    still_stuck=not any(e.get("event") == "unblocked" for e in s.events()), alive=s.alive())
        check("lifetime.sway.stays.stuck", all((seen["refused"], seen["found_busy"], up, closed, seen["still_stuck"], seen["alive"])), seen)
    finally:
        s.stop()
    s = Started(work, "sway-stays-gone", KEPT, env={"LIFETIME_STAYS": "1"})
    try:
        s.cmd("throw")
        gone = bool(wait_for(lambda: s.a.inspect.call("busy")["gone"], 5, 0.02))
        sway_close(s.pid)
        code = s.ended()
        check("lifetime.sway.stays.gone", gone and code == 1, {"thread_gone": gone, "status": code})
    finally:
        s.stop()


def sway_ids(pid):
    """Sway's numbers for the windows of the process: a window made again has another."""
    tree = json.loads(subprocess.run(["swaymsg", "-t", "get_tree", "-r"], capture_output=True, text=True, timeout=5).stdout)
    out, stack = [], [tree]
    while stack:
        n = stack.pop()
        if n.get("pid") == pid and n.get("type") in ("con", "floating_con"):
            out.append(n["id"])
        stack += n.get("nodes", []) + n.get("floating_nodes", [])
    return out


def reasons(s):
    """What each `onClose` was given, in order (T3032)."""
    return [e.get("reason") for e in s.events() if e.get("event") == "window-closed"]


def count(s, event):
    return sum(e.get("event") == event for e in s.events())


def working(work, name, kit, env=None):
    s = Started(work, "sway-work-" + name, kit, env={"KIT_TRACE_WINDOW": "1", **(env or {})})
    s.cmd("work")
    return s


def work_on_sway(work):
    s = Started(work, "sway-work-quit", PLAIN)
    try:
        s.cmd("work")
        asked = []
        for n in (1, 2):
            if not s.alive():
                break
            s.cmd("askquit")
            wait_for(lambda: count(s, "quit-request") >= n, 5, 0.02)
            time.sleep(0.3)
            asked.append([count(s, "quit-request"), s.alive(), window_rect(s.pid) is not None])
        told = s.closings()
        if s.alive():
            s.cmd("quit")
        code = s.ended()
        check("lifetime.sway.work.quit", asked == [[1, True, True], [2, True, True]] and told == [] and code == 0 and s.closings() == ["quit"],
              {"asked": asked, "closing_before": told, "status": code, "closing": s.closings()})
    finally:
        s.stop()
    s = working(work, "over", PLAIN)
    try:
        s.cmd("done")
        s.cmd("askquit")
        code = s.ended()
        check("lifetime.sway.work.quit.over", code == 0 and s.closings() == ["quit"] and count(s, "quit-request") == 0,
              {"status": code, "closing": s.closings(), "asked": count(s, "quit-request")})
    finally:
        s.stop()
    s = working(work, "close", PLAIN)
    try:
        sway_close(s.pid)
        wait_for(lambda: count(s, "quit-request") >= 1, 5, 0.02)
        time.sleep(0.3)
        seen = {"asked": count(s, "quit-request"), "stayed": s.alive() and window_rect(s.pid) is not None, "closing_before": s.closings()}
        if seen["stayed"]:
            s.cmd("done")
            s.cmd("closewindow")
        code = s.ended()
        seen.update(status=code, closing=s.closings())
        check("lifetime.sway.work.close.plain", seen["asked"] == 1 and seen["stayed"] and seen["closing_before"] == [], seen)
        check("lifetime.sway.work.close.command", code == 0 and s.closings() == ["closed"], seen)
    finally:
        s.stop()
    s = working(work, "ended", PLAIN)
    try:
        os.kill(s.pid, signal.SIGTERM)
        code = s.ended()
        check("lifetime.sway.work.ended", code == 0 and s.closings() == ["ended"] and count(s, "quit-request") == 0,
              {"status": code, "closing": s.closings(), "asked": count(s, "quit-request")})
    finally:
        s.stop()
    s = working(work, "stuck", PLAIN, {"LIFETIME_BLOCK_MS": str(STUCK_MS)})
    try:
        s.cmd("block")
        blocked = time.monotonic()
        sway_close(s.pid)
        time.sleep(1.0)
        sway_close(s.pid)
        time.sleep(2.5)
        stayed = s.alive() and window_rect(s.pid) is not None
        sway_close(s.pid)
        code = s.ended(2)
        after = round(time.monotonic() - blocked, 1)
        check("lifetime.sway.work.stuck", stayed and code == 0 and after * 1000 < STUCK_MS, {"stayed": stayed, "status": code, "after_s": after})
    finally:
        s.stop()
    for name, how in (("handover", "1"), ("handover.none", ""), ("handover.ignored", "ignore")):
        s = working(work, name.replace(".", "-"), KEPT, {"LIFETIME_HANDOFF": how})
        try:
            before = sway_ids(s.pid)
            sway_close(s.pid)
            t, ids = time.monotonic(), []
            while time.monotonic() - t < KEPT_WAIT_S:
                now = sway_ids(s.pid)
                if not ids or ids[-1] != now:
                    ids.append(now)
            seen = {"before": before, "after": ids, "told": count(s, "window-closed"), "closing": s.closings(), "alive": s.alive()}
            ok = len(before) == 1 and seen["told"] == 1 and seen["closing"] == [] and seen["alive"]
            if how == "1":
                seen["content"] = {n: find(s.a.tree(), n) is not None for n in ("transfer", "page")}
                ok = ok and ids == [before] and seen["content"] == {"transfer": True, "page": False}
                # The work is over and the app takes its window away.
                s.cmd("done")
                seen["then_gone"] = bool(wait_for(lambda: window_rect(s.pid) is None, 5, 0.02))
                ok = ok and seen["then_gone"] and s.alive()
            else:
                ok = ok and ids[-1] == []
            check(f"lifetime.sway.work.{name}", ok, seen)
        finally:
            s.stop()


def starts_on_sway(work):
    """T1055: `start`, above."""
    for name, kit, end, reason in (
        ("quit", PLAIN, lambda s: s.cmd("askquit"), "quit"),
        ("close", PLAIN, lambda s: sway_close(s.pid), "closed"),
        ("own-quit", PLAIN, lambda s: s.cmd("quit"), "quit"),
        ("ended", PLAIN, lambda s: os.kill(s.pid, signal.SIGTERM), "ended"),
    ):
        told = os.path.join(work, f"start-{name}-told")
        s = Started(work, "sway-start-" + name, kit, env={"KIT_TEST_HOLD_CLOSING": told})
        made = os.path.join(s.dir, "transfer")

        def start():
            may = line_call(s.sock, {"cmd": "start", "to": made})["mayStart"]
            is_made = os.path.exists(made)
            if is_made:
                os.remove(made)
            s.cmd("done")
            return [may, is_made]

        try:
            before = [start()]
            s.cmd("work")
            s.cmd("askquit")
            wait_for(lambda: count(s, "quit-request") >= 1, 5, 0.02)
            s.cmd("done")
            before.append(start())
            end(s)
            is_held = bool(wait_for(lambda: "closing-held-back" in open(s.a.err_path, errors="replace").read(), 5, 0.01))
            after = [start(), start()] if is_held else None
            untold = s.closings()
            open(told, "w").close()
            code = s.ended()
            check(f"lifetime.sway.start.{name}",
                  before == [[True, True]] * 2 and after == [[False, False]] * 2 and count(s, "quit-request") == 1 and untold == [] and code == 0 and s.closings() == [reason],
                  {"before": before, "after": after, "asked": count(s, "quit-request"), "status": code, "closing_before": untold, "closing": s.closings()})
        finally:
            s.stop()


# work_line.rs: ASKS_AFTER, and STAYS_FOR, after which the thread ends.
ASKS_AFTER_S = 0.1
STAYS_FOR_S = 5.0
CHANGES_AFTER_MS = 80
REST_S = 10
# The two stretches of `next`, and the time between them.
FIRST_S, NEXT_GAP_S, LASTS_S = 0.16, 0.04, 0.45
# The pieces of `short`: how many, and how far apart in ms.
SAVES = ((1000, 0), (96, 20))


def line_threads(pid):
    """The app's threads that ask for its line, by their ids."""
    return [tid for tid, name in of_threads(pid, "comm").items() if name.strip() == "kit-work-line"]


def saving_on_sway(work, login, started, a_line):
    """T1257, T1282: `line.short`, `.lasting`, `.rest`, `.late`, `.again` and `.next`."""
    s = started("saving", login, {"KIT_TRACE_WINDOW": "1"})

    def threads_started():
        return sum('"work-line-thread"' in l for l in open(s.a.err_path, errors="replace"))

    def no_thread():
        return bool(wait_for(lambda: not line_threads(s.pid), STAYS_FOR_S + 10, 0.05))

    try:
        seen, figures = [], {}
        for count, gap in SAVES:
            is_alone = no_thread()
            threads, came = threads_started(), login.came
            took = line_call(s.sock, {"cmd": "saves", "count": count, "gap": gap}, 60)
            # Past the time a piece of work that had stayed would be asked for.
            time.sleep(10 * ASKS_AFTER_S)
            figures[f"{count}@{gap}ms"] = {"threads": threads_started() - threads, "requests": login.came - came, "us": [took["median"], took["p95"]]}
            seen.append(is_alone and threads_started() - threads <= 1 and login.came == came)
        check("lifetime.sway.line.short", all(seen), figures)

        no_thread()
        came, before = login.came, len(login.calls)
        said_at = time.monotonic()
        changed = line_call(s.sock, {"cmd": "work", "summary": "Copying 214 photos", "then": "Copying 213 photos", "after": CHANGES_AFTER_MS})["ms"]
        taken = bool(wait_for(lambda: login.lines() == [a_line("Copying 213 photos")], 5, 0.005))
        there_after = time.monotonic() - said_at
        asked_after = login.calls[before]["at"] - said_at if len(login.calls) > before else None
        # Past the time a second line would be asked for.
        time.sleep(1.5)
        stands, requests = login.lines() == [a_line("Copying 213 photos")], login.came - came
        # A runner that held the text back until the first was on its way asks for both.
        is_once = requests == 1 or (changed >= ASKS_AFTER_S * 1000 - 5 and requests == 2)
        done_at = time.monotonic()
        s.cmd("done")
        over = bool(wait_for(lambda: login.lines() == [], STAYS_FOR_S / 2, 0.002))
        gone_after = time.monotonic() - done_at
        check("lifetime.sway.line.lasting", taken and stands and over and is_once and (asked_after or 0) >= ASKS_AFTER_S,
              {"requests": requests, "changed_after_ms": changed, "asked_after_ms": asked_after and round(asked_after * 1000), "there_after_ms": round(there_after * 1000),
               "gone_after_ms": round(gone_after * 1000), "lines": login.lines()})

        stayed = bool(line_threads(s.pid))
        ended = no_thread()
        ended_after = time.monotonic() - done_at
        threads, came, woke = threads_started(), login.came, []
        for _ in range(REST_S * 2):
            time.sleep(0.5)
            woke += line_threads(s.pid)
        check("lifetime.sway.line.rest", stayed and ended and ended_after >= STAYS_FOR_S and woke == [] and threads_started() == threads and login.came == came,
              {"stayed": stayed, "ended": ended, "ended_after_s": round(ended_after, 2), "threads_at_rest": len(set(woke)) + threads_started() - threads, "requests_at_rest": login.came - came})

        def held(then):
            """A line, then a new text whose answer is held while `then` runs."""
            line_call(s.sock, {"cmd": "work", "summary": "Copying 214 photos"})
            has_line = bool(wait_for(lambda: login.lines() == [a_line("Copying 214 photos")], 5, 0.02))
            login.answers.clear()
            came, before = login.came, len(login.calls)
            line_call(s.sock, {"cmd": "work", "summary": "Copying 213 photos"})
            is_asked = bool(wait_for(lambda: login.came == came + 1, 5, 0.02))
            seen = then()
            login.answers.set()
            is_answered = bool(wait_for(lambda: len(login.calls) == before + 1, 5, 0.02))
            return has_line and is_asked and is_answered, seen

        def end():
            s.cmd("done")
            return bool(wait_for(lambda: login.lines() == [], 2, 0.02))

        is_staged, is_gone_first = held(end)
        let_go = bool(wait_for(lambda: login.lines() == [], 2, 0.02))
        check("lifetime.sway.line.late", is_staged and is_gone_first and let_go,
              {"staged": is_staged, "gone_before_the_answer": is_gone_first, "late_one_let_go": let_go, "lines": login.lines()})

        def end_and_begin():
            s.cmd("done")
            line_call(s.sock, {"cmd": "work", "summary": "Copying 3 photos"})

        before = len(login.calls)
        is_staged, _ = held(end_and_begin)
        new = bool(wait_for(lambda: login.lines() == [a_line("Copying 3 photos")], 5, 0.02))
        opens = [c["open"] for c in login.calls[before:]]
        # The three: the line, the new text while it is open, and the new work's with none open.
        check("lifetime.sway.line.again", is_staged and new and opens == [0, 1, 0], {"staged": is_staged, "lines": login.lines(), "open_as_asked": opens})
        s.cmd("done")

        seen, figures = [], {}
        for name, then in (("same", "Copying 214 photos"), ("other", "Copying 3 photos")):
            came, began = login.came, time.monotonic()
            line_call(s.sock, {"cmd": "work", "summary": "Copying 214 photos"})
            first = bool(wait_for(lambda: login.lines() == [a_line("Copying 214 photos")], 5, 0.005))
            time.sleep(max(0, began + FIRST_S - time.monotonic()))
            s.cmd("done")
            time.sleep(NEXT_GAP_S)
            began, before = time.monotonic(), len(login.calls)
            line_call(s.sock, {"cmd": "work", "summary": then})
            listed = bool(wait_for(lambda: login.lines() == [a_line(then)], began + LASTS_S - time.monotonic(), 0.005))
            there = time.monotonic() - began
            # On, so that what an early or a late request would do is seen.
            wait_for(lambda: login.lines() == [a_line(then)], 3, 0.005)
            asked = login.calls[before]["at"] - began if len(login.calls) > before else None
            figures[name] = {"listed": listed, "asked_ms": asked and round(asked * 1000), "there_ms": round(there * 1000), "requests": login.came - came}
            seen.append(first and listed and (asked or 0) >= ASKS_AFTER_S and login.came - came == 2)
            s.cmd("done")
        check("lifetime.sway.line.next", all(seen), figures)
    finally:
        login.answers.set()
        s.stop()


def line_on_sway(work):
    """T858: `line`, above."""
    def said(s, summary):
        line_call(s.sock, {"cmd": "work", "summary": summary})

    def a_line(summary):
        return ["shutdown", PLAIN["id"], summary, "block-weak"]

    def started(name, login, env=None):
        return Started(work, "sway-line-" + name, PLAIN, env={"DBUS_SYSTEM_BUS_ADDRESS": login.address, **(env or {})})

    login = Login(work, "login")
    try:
        s = started("kept", login)
        try:
            quiet = list(login.calls)
            said(s, "Copying 214 photos")
            taken = bool(wait_for(lambda: login.lines() == [a_line("Copying 214 photos")], 5, 0.02))
            check("lifetime.sway.line", quiet == [] and taken, {"before": quiet, "lines": login.lines()})
            for n in (213, 212, 211):
                said(s, f"Copying {n} photos")
            last = bool(wait_for(lambda: login.lines() == [a_line("Copying 211 photos")], 8, 0.02))
            calls = list(login.calls)
            apart = [round(b["at"] - a["at"], 2) for a, b in zip(calls, calls[1:])]
            # A little under a second: each is timed as it reaches the service, not as it leaves the app.
            check("lifetime.sway.line.text", last and len(calls) > 1 and all(c["open"] == 1 for c in calls[1:]) and min(apart, default=0) >= 0.8,
                  {"lines": login.lines(), "asked": [c["args"][2] for c in calls], "apart_s": apart, "open_as_asked": [c["open"] for c in calls]})
            s.cmd("done")
            over = bool(wait_for(lambda: login.lines() == [], 5, 0.02))
            check("lifetime.sway.line.over", over and s.alive(), {"lines": login.lines(), "alive": s.alive()})
            said(s, "Copying 3 photos")
            again = bool(wait_for(lambda: login.lines() == [a_line("Copying 3 photos")], 5, 0.02))
            os.kill(s.pid, signal.SIGKILL)
            check("lifetime.sway.line.killed", again and bool(wait_for(lambda: login.lines() == [], 5, 0.02)), {"again": again, "lines": login.lines()})
        finally:
            s.stop()
        s = started("gone", login)
        try:
            said(s, "Copying 214 photos")
            taken = bool(wait_for(lambda: len(login.lines()) == 1, 5, 0.02))
            s.cmd("throw")
            gone = bool(wait_for(lambda: login.lines() == [], 5, 0.02))
            check("lifetime.sway.line.gone", taken and gone and s.alive(), {"taken": taken, "lines": login.lines(), "alive": s.alive()})
        finally:
            s.stop()
        root = os.path.join(work, "sandbox-root")
        os.mkdir(root)
        with open(os.path.join(root, ".flatpak-info"), "w") as f:
            f.write(f"[Application]\nname={PLAIN['id']}\n")
        s = started("sandboxed", login, {"KIT_TEST_ROOT": root})
        try:
            before = len(login.calls)
            said(s, "Copying 214 photos")
            s.cmd("askquit")
            asked = bool(wait_for(lambda: count(s, "quit-request") == 1, 5, 0.02))
            time.sleep(10 * ASKS_AFTER_S)
            check("lifetime.sway.line.sandboxed", asked and len(login.calls) == before, {"asked": asked, "calls": len(login.calls) - before})
        finally:
            s.stop()
        s = started("refused", login)
        try:
            before = len(login.calls)
            said(s, "Copying 214 photos")
            taken = bool(wait_for(lambda: len(login.lines()) == 1, 5, 0.02))
            login.refuses = True
            for n, summary in enumerate(("Copying 213 photos", "Copying 212 photos"), 2):
                said(s, summary)
                wait_for(lambda: len(login.calls) - before == n, 5, 0.02)
            s.cmd("askquit")
            asked = bool(wait_for(lambda: count(s, "quit-request") == 1, 5, 0.02))
            log = lambda: [l.strip() for l in open(s.a.err_path, errors="replace") if "login service" in l]
            lines = wait_for(log, 5, 0.02) or []
            check("lifetime.sway.line.refused", taken and len(login.calls) - before == 3 and login.lines() == [a_line("Copying 214 photos")]
                  and asked and s.alive() and len(lines) == 1 and "not allowed here" in lines[0],
                  {"calls": len(login.calls) - before, "lines": login.lines(), "asked": asked, "alive": s.alive(), "log": lines})
        finally:
            s.stop()
        login.refuses = False
        saving_on_sway(work, login, started, a_line)
    finally:
        login.stop()


def settled_kb(s):
    """The kept process's private memory with no window, after two forced collections (the app's
    `memory` command) and the allocator's release (RELEASE_WAIT_S), once steady; with the
    collection's figures and the native side's (the core's tables, the allocator's bytes)."""
    js = s.cmd("memory")
    time.sleep(RELEASE_WAIT_S)
    kb = s.steady_private_kb()
    native = s.a.inspect.call("memory")
    return kb, {"heap_kb": js.get("heapUsedKb"), "host_nodes": js.get("nodes"), "tree_nodes": native["tree"]["nodes"],
                "template": native["tree"].get("template"), "malloc": native.get("malloc")}


def in_use_growth(a, b):
    """From the settled reading `a` to `b`: the growth of what is in use, with its two parts."""
    native = round((b["malloc"]["in_use"] - a["malloc"]["in_use"]) / 1024)
    heap = b["heap_kb"] - a["heap_kb"]
    return native + heap, {"in_use_growth_kb": native + heap, "in_use_room_kb": IN_USE_ROOM_KB, "native_kb": native, "script_heap_kb": heap}


def one_cycle(s):
    """The window opened by the app and closed by the person; its first frame's time."""
    r = s.cmd("open", 30)
    if not wait_for(lambda: window_rect(s.pid), 10, 0.02):
        raise RuntimeError("no window after open")
    sway_close(s.pid)
    wait_for(lambda: window_rect(s.pid) is None, 10, 0.02)
    wait_for(lambda: not s.cmd("state")["isRendered"], 10, 0.02)
    return r.get("ms")


def cycles_on_sway(work):
    """BUTTON_CLOSES opens and closes of a page of CYCLES_ROWS buttons, kept with no window between."""
    s = Started(work, "sway-cycles", KEPT, args=["--windowless"], env={"LIFETIME_ROWS": str(CYCLES_ROWS)}, wait_frame=False)
    try:
        time.sleep(KEPT_WAIT_S)
        start_kb, start = settled_kb(s)
        t = time.monotonic()
        opens = [one_cycle(s) for _ in range(LATE_FROM)]
        late_kb, late = settled_kb(s)
        opens += [one_cycle(s) for _ in range(BUTTON_CLOSES - LATE_FROM)]
        last_kb, last = settled_kb(s)
        secs = round(time.monotonic() - t, 1)
        growth_kb, parts = in_use_growth(late, last)
        check("lifetime.sway.cycles", growth_kb <= IN_USE_ROOM_KB and last_kb - late_kb <= PRIVATE_ROOM_KB and last_kb - start_kb <= LEVEL_ROOM_KB,
              {**parts, "start_kb": start_kb, f"close_{LATE_FROM}_kb": late_kb, f"close_{BUTTON_CLOSES}_kb": last_kb,
               "private_growth_kb": last_kb - late_kb, "private_room_kb": PRIVATE_ROOM_KB, "over_start_kb": last_kb - start_kb, "level_room_kb": LEVEL_ROOM_KB,
               "median_open_ms": median([m for m in opens if m is not None]), "s": secs})
        # Whole, past the verdict line's length: the collection's and the native side's figures.
        print("  lifetime.sway.cycles " + json.dumps({"start": start, "late": late, "last": last}), flush=True)
    finally:
        s.stop()


def list_cycles_on_sway(work):
    """CYCLES opens and closes of a list of LIST_ROWS rows built from a template, kept with no
    window between: what a list that goes leaves behind (T541)."""
    s = Started(work, "sway-list-cycles", KEPT, args=["--windowless"], env={"LIFETIME_LIST": str(LIST_ROWS)}, wait_frame=False)
    try:
        time.sleep(KEPT_WAIT_S)
        t = time.monotonic()
        for _ in range(LIST_FROM):
            one_cycle(s)
        from_kb, at_from = settled_kb(s)
        for _ in range(CYCLES - LIST_FROM):
            one_cycle(s)
        last_kb, last = settled_kb(s)
        secs = round(time.monotonic() - t, 1)
        growth_kb, parts = in_use_growth(at_from, last)
        kept = last["template"]["scratches"]
        check("lifetime.sway.list-cycles", growth_kb <= IN_USE_ROOM_KB and last_kb - from_kb <= PRIVATE_ROOM_KB and kept == 0,
              {**parts, "lists_kept": kept, f"close_{LIST_FROM}_kb": from_kb, f"close_{CYCLES}_kb": last_kb, "private_growth_kb": last_kb - from_kb, "private_room_kb": PRIVATE_ROOM_KB, "s": secs})
        print("  lifetime.sway.list-cycles " + json.dumps({"from": at_from, "last": last}), flush=True)
    finally:
        s.stop()


def rest_on_sway(work):
    """REST_CLOSES opens and closes of the cycles case's page, kept with no window between, read
    with no collection of the check's own."""
    s = Started(work, "sway-rest", KEPT, args=["--windowless"], env={"LIFETIME_ROWS": str(CYCLES_ROWS)}, wait_frame=False)

    def rest_kb():
        time.sleep(RELEASE_WAIT_S)
        return s.steady_private_kb()

    try:
        time.sleep(KEPT_WAIT_S)
        start_kb = rest_kb()
        t = time.monotonic()
        for _ in range(REST_FROM):
            one_cycle(s)
        from_kb = rest_kb()
        at_from = s.cmd("rest")
        for _ in range(REST_CLOSES - REST_FROM):
            one_cycle(s)
        last_kb = rest_kb()
        last = s.cmd("rest")
        secs = round(time.monotonic() - t, 1)
        # Each cycle reopens at once, so its close's collection is held (react's release.ts); the
        # reads wait past it, so each read follows one.
        check("lifetime.sway.rest", last_kb - from_kb <= REST_ROOM_KB and at_from.get("releases", 0) >= 1 and last.get("releases", 0) > at_from.get("releases", 0),
              {"start_kb": start_kb, f"close_{REST_FROM}_kb": from_kb, f"close_{REST_CLOSES}_kb": last_kb, "growth_kb": last_kb - from_kb,
               "room_kb": REST_ROOM_KB, "collections": last.get("releases"), "held": last.get("held"), "max_collection_ms": last.get("maxMs"), "s": secs})
        print("  lifetime.sway.rest " + json.dumps({"from": at_from, "last": last}), flush=True)
    finally:
        s.stop()


def windowless_on_sway(work):
    s = Started(work, "sway-windowless", KEPT, args=["--windowless"], wait_frame=False)
    try:
        time.sleep(KEPT_WAIT_S)
        none_at_start = s.alive() and window_rect(s.pid) is None and not s.cmd("state")["isRendered"]
        r = s.cmd("open")
        shown = wait_for(lambda: window_rect(s.pid), 5, 0.02)
        check("lifetime.sway.windowless", none_at_start and bool(shown) and has_page(s) and r.get("ms") is not None,
              {"no_window_at_start": none_at_start, "window": shown, "first_frame_ms": r.get("ms")})
    finally:
        s.stop()


def sized(rect):
    """A window's size, [width, height], from sway's rect or our compositor's answer."""
    return [rect["width"], rect["height"]] if rect else None


def declared_on_sway(work):
    """T561: the declared first size, at each way of starting, with no --size."""
    s = Started(work, "sway-declared", {**PLAIN, **DECLARED}, size=None)
    try:
        w = window_rect(s.pid)
        check("lifetime.sway.declared.start", sized(w) == DECLARED_SIZE, {"window": sized(w), "declared": DECLARED_SIZE})
    finally:
        s.stop()
    s = Started(work, "sway-declared-flag", {**PLAIN, **DECLARED}, size="600x400")
    try:
        w = window_rect(s.pid)
        check("lifetime.sway.declared.flag", sized(w) == [600, 400], {"window": sized(w), "flag": [600, 400], "declared": DECLARED_SIZE})
    finally:
        s.stop()
    s = Started(work, "sway-declared-windowless", {**KEPT, **DECLARED}, args=["--windowless"], wait_frame=False, size=None)
    try:
        time.sleep(KEPT_WAIT_S)
        s.cmd("open")
        w = wait_for(lambda: window_rect(s.pid), 5, 0.02)
        check("lifetime.sway.declared.windowless", sized(w) == DECLARED_SIZE, {"window": sized(w), "declared": DECLARED_SIZE})
        sway_close(s.pid)
        wait_for(lambda: window_rect(s.pid) is None, 5, 0.02)
        time.sleep(0.2)
        s.cmd("open")
        w = wait_for(lambda: window_rect(s.pid), 5, 0.02)
        check("lifetime.sway.declared.reopen", s.alive() and sized(w) == DECLARED_SIZE, {"alive": s.alive(), "window": sized(w), "declared": DECLARED_SIZE})
    finally:
        s.stop()


def refused(work):
    for label, kit, args, env, needle in (
        ("refused-windowless", PLAIN, ["--windowless"], {}, "--windowless is for an app that runs without a window"),
        ("refused-interface", KEPT, [], {"KIT_THREAD": "interface"}, "runs its JavaScript in a worker"),
    ):
        d = folder(work, label, kit)
        p = subprocess.run([NODE, CLI, "start", "--bundle", BUNDLE, "--size", "400x300", *args], cwd=d, env=dict(os.environ, **env),
                           capture_output=True, text=True, timeout=60)
        check(f"lifetime.{label}", p.returncode == 1 and needle in p.stderr and len(p.stderr.strip().splitlines()) == 1,
              {"status": p.returncode, "stderr": p.stderr.strip()[-300:]})


def unchanged_on_sway(work, kept_cold_ms):
    s = Started(work, "sway-plain", PLAIN)
    try:
        cold_ms = round(s.a.first["ms"] - s.a.spawn_ms, 1)
        sway_close(s.pid)
        code = s.ended()
        check("lifetime.sway.unchanged", code == 0 and s.closings() == ["closed"] and not [e for e in s.events() if e.get("event") == "window-closed"],
              {"status": code, "closing": s.closings(), "cold_start_ms": cold_ms, "kept_cold_start_ms": kept_cold_ms})
    finally:
        s.stop()


def on_ours(work):
    name = "lifetime"
    rt = os.path.join(work, name)
    os.mkdir(rt, 0o700)
    env = dict(os.environ, XDG_RUNTIME_DIR=rt, ROUGE_COMPOSITOR_TEST_INPUT="1")
    env.pop("WAYLAND_DISPLAY", None)
    env.pop("NOTIFY_SOCKET", None)
    log_path = os.path.join(rt, "compositor.log")
    log = open(log_path, "w")
    comp = subprocess.Popen([COMPOSITOR, "--headless", "--size", "1200x800", "--scale", "1", "--renderer", "pixman",
                             "--socket", name, "--control", "--no-shell-folders"], cwd=KIT, env=env, stdout=log, stderr=subprocess.STDOUT)
    ctl = os.path.join(rt, name + ".control")
    try:
        if not wait_for(lambda: os.path.exists(ctl), 15):
            check("lifetime.ours.start", False, {"log": open(log_path, errors="replace").read()[-1500:]})
            return

        def mapped():
            return [w for w in ask(ctl, {"cmd": "windows"}).get("windows", []) if w.get("mapped")]

        ours = {"XDG_RUNTIME_DIR": rt, "WAYLAND_DISPLAY": name}
        declared_on_ours(ours, mapped, ctl, work)
        stays_on_ours(ours, mapped, ctl, work)
        told_on_ours(ours, mapped, ctl, work)
        closes_on_ours(ours, mapped, ctl, work)
        quits_on_ours(ours, mapped, ctl, work)
        early_close(work, "ours", ours, lambda e: [w for w in mapped() if w.get("app_id") == e.id], lambda e, w: ask(ctl, {"cmd": "close", "id": w["id"]}))
        s = Started(work, "ours-kept", KEPT, env=ours)
        try:
            w = wait_for(lambda: next(iter(mapped()), None), 10)
            if not w:
                check("lifetime.ours.kept", False, "our compositor shows no window of the app")
                return
            r = ask(ctl, {"cmd": "close", "id": w["id"]})
            time.sleep(KEPT_WAIT_S)
            check("lifetime.ours.kept", s.alive() and not mapped() and not s.closings() and not r.get("error"),
                  {"alive": s.alive(), "mapped": mapped(), "closing": s.closings(), "close": r})
            a = s.cmd("open")
            back = wait_for(lambda: next(iter(mapped()), None), 5, 0.02)
            check("lifetime.ours.reopen", bool(back) and has_page(s) and a.get("ms") is not None,
                  {"window": back, "first_frame_ms": a.get("ms")})
        finally:
            s.stop()
    finally:
        comp.send_signal(signal.SIGTERM)
        try:
            comp.wait(10)
        except subprocess.TimeoutExpired:
            comp.kill()
        log.close()
        saved = os.path.join(KIT, "tests", "results", "lifetime")
        os.makedirs(saved, exist_ok=True)
        shutil.copy(log_path, os.path.join(saved, "compositor.log"))


def stays_on_ours(ours, mapped, ctl, work):
    """T858: `ours.stays` and `ours.stays.stuck`, above."""
    shown = lambda: next(iter(mapped()), None)
    drawn_off = lambda: ((shown() or {}).get("shape") or {}).get("disabled")
    both = ["close", "minimize"]
    env = {**ours, "LIFETIME_STAYS": "1", "LIFETIME_CONTROLS": "1", "LIFETIME_BLOCK_MS": str(STUCK_MS), "KIT_TRACE_WINDOW": "1"}
    # With the app's own title bar, and in the compositor's frame.
    for name, kit in (("stays", {**KEPT, **DECLARED}), ("stays.stuck", {**KEPT, **DECLARED}), ("stays.framed", KEPT), ("stays.framed.stuck", KEPT)):
        s = Started(work, "ours-" + name.replace(".", "-"), kit, env=env, size=None)
        try:
            seen = {"off": bool(wait_for(lambda: drawn_off() == both, 10, 0.02))}
            w = shown() or {}
            seen["framed"] = bool(w.get("decorated")) == ("framed" in name)
            # A press on the close button where the window says it is, as the person's.
            place = (8, -14) if w.get("decorated") else (w.get("shape") or {}).get("controls")
            if not (seen["off"] and seen["framed"] and place):
                check(f"lifetime.ours.{name}", False, {**seen, "window": w})
                continue
            x, y = place
            press = lambda: ask(ctl, {"cmd": "test_click", "x": w["x"] + x + 7, "y": w["y"] + y})
            if not name.endswith("stuck"):
                press()
                seen["refused"] = bool(wait_for(lambda: any("close-refused" in t for t in traced(s.a.err_path)), 5, 0.02))
                seen["stayed"] = bool(shown()) and drawn_off() == both
                s.cmd("free")
            else:
                s.cmd("block")
                press()
            # Live again: the app said so, or it was found stuck.
            seen["live"] = bool(wait_for(lambda: drawn_off() == [], 5, 0.02))
            press()
            seen["gone"] = bool(wait_for(lambda: shown() is None, 5, 0.02))
            seen["alive"] = s.alive()
            check(f"lifetime.ours.{name}", all(seen.values()), {**seen, "trace": traced(s.a.err_path)[-6:]})
        finally:
            s.stop()
            wait_for(lambda: shown() is None, 5, 0.02)


def told_on_ours(ours, mapped, ctl, work):
    """T858: the cases of `ours.told` and `ours.busy`, above."""
    shown = lambda: next(iter(mapped()), None)
    drawn_off = lambda: ((shown() or {}).get("shape") or {}).get("disabled")
    both = ["close", "minimize"]
    go = os.path.join(work, "held")

    def press(x, y):
        w = shown()
        ask(ctl, {"cmd": "test_click", "x": w["x"] + x, "y": w["y"] + y})

    def refusals(s):
        return sum("close-refused" in t for t in traced(s.a.err_path))

    def lines(s, what):
        return sum(f'"what":"{what}"' in l for l in open(s.a.err_path, errors="replace"))

    def case(name, kit, env, judge):
        s = None
        try:
            s = Started(work, "ours-" + name.replace(".", "-"), kit, env={**ours, "KIT_TRACE_WINDOW": "1", "LIFETIME_STAYS": "1", **env}, size=None)
            seen = judge(s)
            ok = all(v for v in seen.values() if isinstance(v, bool)) and s.alive()
            check(f"lifetime.ours.{name}", ok, seen if ok else {**seen, "alive": s.alive(), "window": shown(), "trace": traced(s.a.err_path)[-6:]})
        except Exception as e:  # noqa: BLE001
            check(f"lifetime.ours.{name}", False, repr(e))
        finally:
            if os.path.exists(go):
                os.remove(go)
            if s:
                s.stop()
            wait_for(lambda: shown() is None, 5, 0.02)

    def order(s):
        drawn = bool(wait_for(lambda: drawn_off() == both, 10, 0.02))
        asked = requests(s.a.err_path)
        window = next(OBJECT.findall(args)[1][1] for _, _, what, args in asked if what == "get_xdg_surface")
        first, has_picture = [], False
        for kind, id_, what, args in asked:
            if what == "set_disabled_controls":
                first.append(f"{what}({args})")
            elif (kind, id_, what) == ("wl_surface", window, "attach"):
                has_picture = not args.startswith("nil")
            elif (kind, id_, what) == ("wl_surface", window, "commit") and has_picture:
                break
        is_freed_first, freed = told_first(s.a, lambda: s.cmd("free"), "set_disabled_controls", 0)
        return {"drawn_off": drawn, "before_first_picture": first == ["set_disabled_controls(3)"], "before_next_commit": is_freed_first,
                "live": bool(wait_for(lambda: drawn_off() == [], 5, 0.02)), "first": first, "freed": freed}

    def while_busy(s):
        busy = lambda: s.a.inspect.call("busy")
        wait_for(lambda: shown() and busy()["unanswered_events"] == 0, 10, 0.02)
        live, stalls = drawn_off() != both, len(busy()["stalls"])
        line_call(s.sock, {"cmd": "hold", "until": go, "stays": True}, 10)
        # The first button of the page.
        press(40, 28)
        is_busy = bool(wait_for(lambda: busy()["shown"], 10, 0.02))
        open(go, "w").close()
        # The stall ends as the batch is applied: the app's thread is held on, and answers nothing else.
        applied = bool(wait_for(lambda: len(busy()["stalls"]) > stalls, 10, 0.02))
        os.remove(go)
        return {"live": live, "busy": is_busy, "applied": applied, "off": bool(wait_for(lambda: drawn_off() == both, 5, 0.02)),
                "pressed": bool(wait_for(lambda: any(e.get("event") == "press" for e in s.events()), 5, 0.02))}

    def late_answer(s):
        off = bool(wait_for(lambda: drawn_off() == both, 10, 0.02))
        x, y = shown()["shape"]["controls"]
        waits, answers = lines(s, "read-late"), lines(s, "answered-late")
        line_call(s.sock, {"cmd": "hold", "until": go}, 10)
        press(x + 7, y)
        refused = bool(wait_for(lambda: refusals(s) == 1, 5, 0.02))
        read = bool(wait_for(lambda: lines(s, "read-late") > waits, 10, 0.02))
        open(go, "w").close()
        answered = bool(wait_for(lambda: lines(s, "answered-late") > answers, 10, 0.02))
        # The watchdog has done what it does and is parked again: what is shown now stays.
        busy = wait_for(lambda: (lambda b: b if b["watcher"]["parked"] else None)(s.a.inspect.call("busy")), 10, 0.02) or {}
        press(x + 7, y)
        again = bool(wait_for(lambda: refusals(s) == 2, 5, 0.02))
        return {"off": off, "refused": refused, "read_late": read, "answered": answered, "is_live": busy.get("shown") is False and busy.get("busy") is False,
                "refused_again": again, "stayed": shown() is not None, "off_still": drawn_off() == both}

    def some_answered(s):
        busy = lambda: s.a.inspect.call("busy")
        presses = lambda: [e["row"] for e in s.events() if e.get("event") == "press"]
        wait_for(lambda: shown() and busy()["unanswered_events"] == 0, 10, 0.02)
        before = len(busy()["stalls"])
        # Each button's middle, as the inspect tree has it.
        rows = [find(s.a.tree(), name) for name in ("press-1", "press-2")]
        line_call(s.sock, {"cmd": "hold", "until": go}, 10)
        for r in rows:
            x, y, w, h = r["bounds"]
            press(x + w / 2, y + h / 2)
        is_busy = bool(wait_for(lambda: busy()["shown"], 10, 0.02))
        open(go, "w").close()
        one = bool(wait_for(lambda: len(busy()["stalls"]) > before, 10, 0.02))
        stall = busy()["stalls"][before] if one else {"at": 0, "ms": 0}
        again = wait_for(lambda: busy()["since"], 10, 0.02) or 0
        open(go + "-press", "w").close()
        free = bool(wait_for(lambda: busy()["unanswered_events"] == 0 and not busy()["shown"], 10, 0.02))
        os.remove(go + "-press")
        # Both are whole milliseconds, cut.
        return {"busy": is_busy, "one_answered": one, "from_the_answer": again >= stall["at"] + stall["ms"] - 2, "free": free,
                "both_pressed": presses() == ["Row 1", "Row 2"], "stall": stall, "since": again}

    def reopened(s):
        failed = bool(wait_for(lambda: lines(s, "shape-fails") == 1, 10, 0.02))
        untold = drawn_off() == []
        s.cmd("close")
        gone = bool(wait_for(lambda: shown() is None, 5, 0.02))
        s.cmd("open")
        return {"failed": failed, "untold": untold, "gone": gone, "off": bool(wait_for(lambda: drawn_off() == both, 5, 0.02))}

    def older(s):
        told = wait_for(lambda: s.a.inspect.call("window").get("shape"), 10, 0.02) or {}
        press(8 + 7, -14)
        return {"refused": bool(wait_for(lambda: refusals(s) == 1, 5, 0.02)), "untold": told.get("disabled") == [], "drawn_live": drawn_off() == [], "told": told}

    case("told.order", KEPT, {"WAYLAND_DEBUG": "client"}, order)
    case("told.while-busy", KEPT, {"LIFETIME_STAYS": "0", "LIFETIME_ROWS": "3", "KIT_BUSY_MS": "500"}, while_busy)
    case("busy.late-answer", {**KEPT, **DECLARED}, {"LIFETIME_CONTROLS": "1", "KIT_BUSY_MS": "500", "KIT_TEST_LATE_ANSWER": "1"}, late_answer)
    case("busy.some-answered", KEPT, {"LIFETIME_STAYS": "0", "LIFETIME_ROWS": "3", "LIFETIME_HOLD_PRESS": go + "-press", "KIT_BUSY_MS": "1500",
                                      "KIT_INPUT_HOLD": "0", "KIT_HOLD_TRACE": "1"}, some_answered)
    case("told.reopened", KEPT, {"KIT_TEST_SHAPE_FAILS": "1"}, reopened)
    case("told.older", KEPT, {"KIT_TEST_SHAPE_VERSION": "2"}, older)


def closes_on_ours(ours, mapped, ctl, work):
    """T668, T766: what `ours.closes` says above."""
    def told(w):
        now = next((x for x in mapped() if x["id"] == w["id"]), None) or {}
        return {"radius": (now.get("shape") or {}).get("radius"), "opaque": now.get("opaque")}

    s = Started(work, "ours-closes", {**KEPT, **DECLARED}, env={**ours, "LIFETIME_MATERIAL": "1", "WAYLAND_DEBUG": "client"}, size=None)
    first, lines, ok = [], [], True
    try:
        for i in range(OURS_CLOSES + 1):
            w = wait_for(lambda: next(iter(mapped()), None), 10, 0.02)
            if not w:
                ok = False
                lines.append(f"no window at opening {i}")
                break
            if i < 2:
                # What the first window of each width is told, once it has settled.
                time.sleep(0.5)
                first.append(told(w))
            elif not wait_for(lambda: told(w) == first[i % 2], 3, 0.05):
                ok = False
                lines.append(f"opening {i}: {told(w)}")
            if i == OURS_CLOSES:
                break
            ask(ctl, {"cmd": "close", "id": w["id"]})
            wait_for(lambda: not mapped(), 5, 0.02)
            # Past what a close still does: the app empties the window's tree, and the memory is
            # given back (closing.rs, RELEASE_AFTER).
            time.sleep(OURS_CLOSED_S)
            if not s.alive():
                ok = False
                lines.append(f"ended after close {i + 1} with {s.a.p.poll()}")
                break
            try:
                s.cmd("open")
            except (OSError, ValueError) as e:
                ok = False
                lines.append(f"ended at opening {i + 1} with {s.ended()}: {e!r}")
                break
        ok = ok and len(first) == 2 and all(f["radius"] is not None and f["opaque"] for f in first) and first[0]["opaque"] != first[1]["opaque"]
        asked = outlived(s.a.err_path)
        ok = ok and min(asked["made"].values()) > OURS_CLOSES and not asked["kept"] and not asked["late"]
        check("lifetime.ours.closes", ok, {"closes": i, "first": first, "wrong": lines[:4], **asked, "log": [] if ok else open(s.a.err_path, errors="replace").read().splitlines()[-3:]})
    finally:
        s.stop()
        wait_for(lambda: not mapped(), 5, 0.05)


def several(work, label, kit, env):
    """severalWindows.tsx with the windows a, b and c open: its process, how it is told to do
    something, and what has happened to it: each `onClose` as "id reason", each `onClosing`."""
    sock, out = os.path.join(work, f"{label}.sock"), os.path.join(work, f"{label}.jsonl")
    a = App(bundle=SEVERAL, size="400x300", n=0, painter="cpu", cwd=folder(work, label, kit),
            env={**env, "KIT_TRACE_WINDOW": "1", "SEVERAL_SOCK": sock, "SEVERAL_OUT": out, "SEVERAL_IDS": "a,b,c"})

    def events():
        try:
            return [json.loads(l) for l in open(out) if l.strip()]
        except (OSError, ValueError):  # not written yet, or half a line
            return []

    def seen():
        es = events()
        return ([f"{e['id']} {e.get('reason')}" for e in es if e.get("event") == "window-closed"],
                [e["reason"] for e in es if e.get("event") == "closing"])

    if not wait_for(lambda: os.path.exists(sock) or a.p.poll() is not None, 30, 0.01) or a.p.poll() is not None:
        raise RuntimeError("the app did not start: " + open(a.err_path, errors="replace").read()[-1500:])
    return a, lambda **c: line_call(sock, c, 10), seen


def quits_on_ours(ours, mapped, ctl, work):
    """T3032: `ours.quit`, above."""
    titled = lambda: {w["title"]: w for w in mapped()}
    names = lambda: sorted(titled())

    def close(name, quit=False):
        """The desktop asks a window to close: for the person's close of it, or for a quit of the app."""
        w = titled()[f"Window {name}"]
        r = ask(ctl, {"cmd": "close", "id": w["id"], "quit": quit})
        assert not r.get("error"), r

    def left(*ids):
        return bool(wait_for(lambda: names() == [f"Window {i}" for i in ids], 5, 0.02))

    def case(name, kit, judge, env=()):
        a = None
        try:
            a, cmd, seen = several(work, "quits-" + name.replace(".", "-"), kit, {**ours, **dict(env)})
            if not left("a", "b", "c"):
                raise RuntimeError(f"not three windows: {names()}")
            got, want = judge(a, cmd, seen)
            check(f"lifetime.ours.quit.{name}", got == want, {"got": got, "want": want, **({} if got == want else {"trace": traced(a.err_path)[-6:]})})
        except Exception as e:  # noqa: BLE001
            check(f"lifetime.ours.quit.{name}", False, repr(e))
        finally:
            if a:
                a.stop()
            wait_for(lambda: not mapped(), 5, 0.02)

    def state(a, seen, is_ended=False):
        """After QUIET_S: what was told, and whether the process goes on."""
        if is_ended:
            try:
                a.p.wait(5)
            except subprocess.TimeoutExpired:
                pass
        time.sleep(QUIET_S)
        return (*seen(), a.p.poll())

    def desktop(is_kept):
        def judge(a, cmd, seen):
            close("c")
            left("a", "b")
            close("a", quit=True)
            close("b", quit=True)
            left()
            got = state(a, seen, is_ended=not is_kept)
            return got, (["c closed", "a quit", "b quit"], [], None) if is_kept else (["c closed", "a quit"], ["quit"], 0)
        return judge

    def command(is_kept):
        def judge(a, cmd, seen):
            cmd(cmd="askquit")
            left()
            told, closing, code = state(a, seen, is_ended=not is_kept)
            return (sorted(told), closing, code), (["a quit", "b quit", "c quit"], [], None) if is_kept else ([], ["quit"], 0)
        return judge

    def stays(is_kept):
        def judge(a, cmd, seen):
            close("c")
            left("a", "b")
            cmd(cmd="fixed", id="b", to=True)
            wait_for(lambda: ((titled().get("Window b") or {}).get("shape") or {}).get("disabled") == ["close"], 5, 0.02)
            close("a", quit=True)
            close("b", quit=True)
            left("b")
            time.sleep(QUIET_S)
            cmd(cmd="fixed", id="b", to=False)
            wait_for(lambda: ((titled().get("Window b") or {}).get("shape") or {}).get("disabled") == [], 5, 0.02)
            close("b")
            left()
            got = state(a, seen, is_ended=not is_kept)
            return got, (["c closed", "a quit", "b closed"], [], None) if is_kept else (["c closed", "a quit"], ["closed"], 0)
        return judge

    def work_under_way(a, cmd, seen):
        cmd(cmd="work", id="a")
        close("a", quit=True)
        left("b", "c")
        return state(a, seen), (["a quit"], [], None)

    def older(a, cmd, seen):
        close("a", quit=True)
        left("b", "c")
        return state(a, seen), (["a closed"], [], None)

    for is_kept, suffix, kit in ((True, "", SEVERAL_KEPT), (False, ".plain", SEVERAL_PLAIN)):
        case("desktop" + suffix, kit, desktop(is_kept))
        case("command" + suffix, kit, command(is_kept))
        case("stays" + suffix, kit, stays(is_kept))
    case("work", SEVERAL_KEPT, work_under_way)
    case("older", SEVERAL_KEPT, older, env={"KIT_TEST_SHAPE_VERSION": "4"}.items())
    # In the compositor's own frame, where nothing else is told through the window's shape.
    s = Started(work, "ours-quit-framed", KEPT, env={**ours, "KIT_TRACE_WINDOW": "1"}, size=None)
    try:
        w = wait_for(lambda: next(iter(mapped()), None), 10, 0.02)
        time.sleep(QUIET_S)
        ask(ctl, {"cmd": "close", "id": w["id"], "quit": True})
        wait_for(lambda: reasons(s), 5, 0.02)
        seen = {"framed": bool(w.get("decorated")), "told": reasons(s), "alive": s.alive()}
        check("lifetime.ours.quit.framed", seen == {"framed": True, "told": ["quit"], "alive": True}, seen)
    finally:
        s.stop()
        wait_for(lambda: not mapped(), 5, 0.02)


def declared_on_ours(ours, mapped, ctl, work):
    """T561 under our compositor: the declared size and the title bar it hides, at the start and
    at the reopen after the close; --title-bar shown goes over the declared hidden."""
    def window():
        return wait_for(lambda: next(iter(mapped()), None), 10, 0.02)

    def seen(w):
        return {"size": sized(w), "decorated": (w or {}).get("decorated")}

    s = Started(work, "ours-declared", {**KEPT, **DECLARED}, env=ours, size=None)
    try:
        w = window()
        check("lifetime.ours.declared.start", sized(w) == DECLARED_SIZE and w.get("decorated") is False, {**seen(w), "declared": DECLARED})
        if w:
            ask(ctl, {"cmd": "close", "id": w["id"]})
            wait_for(lambda: not mapped(), 5, 0.02)
            time.sleep(0.2)
            s.cmd("open")
            w = window()
            check("lifetime.ours.declared.reopen", sized(w) == DECLARED_SIZE and w.get("decorated") is False, {**seen(w), "declared": DECLARED})
    finally:
        s.stop()
        wait_for(lambda: not mapped(), 5, 0.05)
    s = Started(work, "ours-declared-flag", {**PLAIN, **DECLARED}, args=["--title-bar", "shown"], env=ours, size=None)
    try:
        w = window()
        check("lifetime.ours.declared.flag", sized(w) == DECLARED_SIZE and w.get("decorated") is True, {**seen(w), "flag": "shown", "declared": DECLARED})
    finally:
        s.stop()
        wait_for(lambda: not mapped(), 5, 0.05)


def main():
    if not os.path.exists(BUNDLE):
        check("lifetime.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (behaviour.sh builds it)")
        return len(failures)
    work = tempfile.mkdtemp(prefix="kit-lifetime-", dir="/tmp")
    try:
        kept_cold = kept_on_sway(work)
        ends_on_sway(work)
        quit_command_on_sway(work)
        gone_on_sway(work)
        stays_on_sway(work)
        work_on_sway(work)
        starts_on_sway(work)
        line_on_sway(work)
        windowless_on_sway(work)
        declared_on_sway(work)
        early_close(work, "sway", {}, lambda e: sway_windows(e.pid), lambda e, w: sway_close(e.pid))
        cycles_on_sway(work)
        list_cycles_on_sway(work)
        rest_on_sway(work)
        refused(work)
        unchanged_on_sway(work, kept_cold)
        if os.access(COMPOSITOR, os.X_OK):
            on_ours(work)
        elif os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("lifetime.ours.compositor", False, f"no compositor at {os.path.relpath(COMPOSITOR, KIT)}, and this run must have one (arm64 in the workflow)")
        else:
            print(f"UNJUDGED lifetime.ours: SKIPPED, no compositor at {os.path.relpath(COMPOSITOR, KIT)} (KIT_COMPOSITOR; the kit workflow builds it with every run of kit's jobs, T437)", flush=True)
    finally:
        shutil.rmtree(work, ignore_errors=True)
    print(f"{len(failures)} failures", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
