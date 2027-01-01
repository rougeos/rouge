#!/usr/bin/env python3
"""Launches that reach a running app (T486; docs/app-structure.md, "Launches"), in the shard's
sway session and its session bus.

The app (test/app/launches.tsx, built by behaviour.sh) writes each launch it is given to a file.
It is started in a folder whose package.json declares its id, two actions (`quit`, and `echo`
with a text) and that it opens folders (`kit.opens`, T558), with or without
`kit.runsWithoutWindow`. The session sets KIT_NEW_INSTANCE=test for
every other check; these starts unset it. The calls on the bus are made with `gdbus`, as any
process of the session may make them. Checked:

- **owns**: a started app owns its id on the session bus, and is given its own start's launch.
- **second**: a second `kit-react start --open PATH` ends with 0 and starts nothing; the running
  app is given the open, its path made absolute against the start's folder and nothing folded (the
  path the bus would carry).
- **calls**: Activate, Open and ActivateAction from the bus reach the app as launches.
- **refused**: more than 256 URIs, a URI longer than 4096 bytes, a URI that is not a local file,
  an action the app does not export, an action's input that is not its own, a file to an app that
  opens folders, a path that cannot be read, and more than 10 calls in a second are each answered
  with the error of its name, and none reaches the app.
- **opens** (T558): an app that declares no kind refuses an open on the bus, and a start of it
  with `--open` ends with 1 and starts nothing; one that opens folders refuses a file from the
  command line; a folder reached through a link and `..` (`link/../x`) names the same path, as
  written, by the command line and by the bus, and the file system's folder, not the text's; an
  empty `--open` and one with no path are each refused with their line; a refused open leaves the
  focused window as it was (with an accepted open's, beside it). A name that is not UTF-8 reaches
  the app as its bytes, and the ones beside it as text, by the bus and by the command line, also
  relative to a folder of such a name; a real U+FFFD reaches it as text; one that is not there is
  refused with its odd bytes escaped. With no file-kind database (the checks' hook), an app
  that opens text refuses a text file and says why once.
- **odd** (T663): an app that runs without a window opens a file whose name is not UTF-8, as its
  first launch (the start begins again with the allocator's pools, which takes text alone) and
  while it runs, and finds that file by the bytes it is given.
- **within** (T630): an app that opens only what is in Files (`kit.opensWithin`), its account's
  folder reached through a link (made here: `linked`, a link to `account`, given as HOME). A folder
  outside, one that is not there, the account's own folder, a link in Files that leads out, a
  link outside that leads in and a path with `..` are each refused, on the bus and from the command
  line, in the same words, with no path in them nor anywhere in the app's log; Files and a folder in
  it are opened by the path as written and by the one it leads to. Asked of the app with no window,
  which stays without one, and with its window open behind another, which stays in front. (Not
  running: in from-bus.)
- **first** (T558): each visible start delivers one first launch, by the routes the others do not
  start it by: `--open` (the open), `--new-instance` beside a running process (an activate), and
  `kit-react dev` under the `.Devel` id (an activate), which finds data and cache folders of its
  own in a clean home, where the session has only the shared data folder (T894). A relative path from a folder that is not
  the app's (`--app`) opens what it names from there, cold and to the running app.
- **exec** (T558): the app started by its desktop entry's Exec line, as a launcher that does not
  use the bus runs it: no path is an activate, one and two are one open each; a kind the app does
  not declare is refused, with no window, running or not; two paths to an app not running are its
  first launch.
- **from-bus** (T558): started by the bus with `--from-bus`, as the image's unit starts an app:
  refused calls show nothing and run none of the app's code, a valid one after them is its one
  launch, two at once give the valid one, a start with no call acts as an activate after 250 ms;
  a start whose calls were all refused ends after its quiet time, status 0; bursts of valid opens
  sent across that end are each delivered once or answered `Ending`, and none hangs; and, with
  the window between the gate and the release held open (KIT_HOLD_BEFORE_RELEASE_MS), our
  launcher's open sent into it is answered `Ending`, sent again, and delivered once by the next
  process, the ending start exiting 0, a stop signal sent the instant the gate shut being the
  ending under way; a panic in the handler ends the start at once, status 0. The quiet times and the hold are the checks' (the
  `test-hooks` feature), not the shipped 10 s.
- **link** (T646, in from-bus): an app that is Settings by its id, and opens no file, is started by
  a link of the scheme it declares and is given it as its first launch, and another while it runs. A
  link with a blank, two links in one call, a link of another scheme and a file are each refused by
  their names, before it runs and while it does, and it is given none of them.
- **dialog** (T935, in from-bus): an app that is Files by its id, started by the bus, is asked for a file
  dialog by the desktop's portal service (a stand-in): it goes on at once with no window, and as it is
  stopped, its code not serving yet, it answers that the next process may have the request.
- **together**: two starts at once give one process, which is given both launches.
- **quitting**: a start while the app quits (its `quit` action; no unit, so nothing restarts it)
  gives a new process that owns the name.
- **new-instance**: KIT_NEW_INSTANCE=test starts a second process that owns nothing; the launcher
  refuses --new-instance for an app that runs without a window, outside dev mode and tests.
- **ending**: a call while the app ends (its closing held) is answered with an error that says it
  did not reach the app, and the app is given nothing more.
- **handoff** (T579): the stop signal the service manager sends as the name goes, sent here the
  moment the name is seen gone, is the closing already under way: the handlers run to their end,
  one closing, status 0. So it is when the closing was itself begun by a signal; a third signal
  then ends the process at once. Calls sent to the app's own connection every 5 ms across its end
  do not keep it: it ends within the closing's time, status 0. Launcher starts sent across an
  app's end are each delivered once, in the ending process or in the one that follows it.
- **activated**: with no process, a call to the name has the bus start the app (a bus service
  file, as the image's will name its unit), holds the call until the app owns its name, and the
  app is given it; its window takes the size its package.json declares (`kit.size`, T561), with
  no `--size` on the command the bus runs.
- **not-started** (T714): a start that ended before it owned its name. What an app's unit runs as
  it stops (`kit-react did-not-start`) answers each call the bus holds with
  `com.rougeos.Launch.DidNotStart` and the app's id, and the name goes with it. It takes nothing
  after an end with status 0, after a run that had its name (a launch held then is for the next
  start, and reaches it), when the user manager does not say, outside the app's unit, or while the
  app owns its name. A start from a terminal says at once that the app did not start, also when its
  program could not begin (`terminal-cannot-begin`), and
  does not take the end of a run before it for its own. One whose launch the app sent back, however
  long that took, sends it to the next (`terminal-sent-again`). One with no launch of its own is a
  success only when the manager says that the app has started (`terminal-windowless`). A file opened
  in it from another app is `startFailed`, at once (`opened-from-another`). The container runs no user
  manager: a stand-in answers for it here, and that the manager runs the two in turn is the image's
  to show.
  A start that finds the name still held for a process that has ended, reaped or not, as the unit's
  next may for what answered for the last, waits until the bus has dropped it and is the app
  (`name-of-an-ended-process`). The unit's own start fails when it cannot own its name, and a start
  that cannot tell whether it is that (`no-name`), where any other goes on without one.
- **loading** (T714): the launches a start by the bus gives the app while its code loads are
  answered once it has loaded; with `DidNotStart` if it fails, a start from a terminal ending with
  its line and status 1, also when its error cannot be written (`throw-unwritable`), or when it has no
  thread to serve its name (`unmade`); by the bus if the process dies; and as taken once the wait's bound has
  passed. A process told to end while its code loads answers `Ending` for the launches it had not
  handed the app, which never gets them, and a start from a terminal goes on as the next process,
  with its launch; those it had handed the app are answered as taken, and are its own. So are all of
  them when the person closes the app's window meanwhile (`closed.unheld`: a window shown before its
  content, which only the checks' KIT_TEST_SHOW_BEFORE_CONTENT makes here): sent again they would
  open it once more. An app handed its launches whose code fails later still answers `DidNotStart`
  (`given-throw`). Answers another thread has in hand as the process ends are sent before the
  connection is closed (`in-hand`, the order fixed by a hook).
- **copies** (T661): an installed app, each start of which is a sandbox of its own, tells its own
  copies by the folder Flatpak gives them: a second start is forwarded, a caller or an owner that is
  not listed is refused, a launch never reaches a program that took the name meanwhile, and a start
  that cannot list itself runs and says why.
- **kept**: an app that runs without a window, started with none, opens it on an Activate; a
  second start with none (the session's) asks nothing of it; a second start's open reaches it. The time from the call to its window's first frame is in the
  PASS line, and the cold start's to its own.
- **kept-release**: closed by the person, a kept app collects its heap once its window's tree is
  released (T541; react's release.ts): a collection RELEASE_AFTER_MS later when nothing comes
  first, none when an Activate arrives before it (its arrival holds it, before the app shows
  anything), none while the window is open, and the app's code sees no `gc` at any launch, in its
  realm or in a context it makes. Each round is judged by the time from the release's arming to
  the launch's arrival, as the app saw both; a round between the two (RELEASE_SURE_MS of either
  side) judges nothing. The collection's pause (`collect_ms`, its worst in the line) cannot fall
  while a window's frame is owed: it runs only with no window open nor claimed, a launch's arrival
  holding it. The main thread is not looked at: an app that runs without a window runs
  in the worker model only, so no code of the app runs there, and the launcher's realm on it was
  made before the flag was set and is given no `gc`.

Linux:

    python3 packages/components/test/launches.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import ctypes, faulthandler, fcntl, json, os, re, select, shutil, signal, socket, struct, subprocess, sys, tempfile, termios, threading, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures, not_judged  # noqa: E402
from kitapp import CLI, NODE, PAINTER_ENV, window_rect  # noqa: E402
from compositor import wait_for  # noqa: E402
from lifetime import sway_close  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "launches.mjs")
# In the box of its own, where only the checks that need a root or a user namespace run (T2800).
ROOTS = bool(os.environ.get("KIT_LAUNCH_ROOTS"))
ID = "com.rougeos.test.Launches"
PATH = "/com/rougeos/test/Launches"
ACTIONS = [{"name": "quit"}, {"name": "echo", "input": "text"}]
OPENS = ["inode/directory"]
PLAIN = {"id": ID, "actions": ACTIONS, "opens": OPENS}
KEPT = {"id": ID, "actions": ACTIONS, "opens": OPENS, "runsWithoutWindow": True}
# An app that declares no kind it opens.
NOTHING = {"id": ID, "actions": ACTIONS}
# The first size the bus-started app declares (kit.size, T561), not kit's default nor 400 by 300.
DECLARED_SIZE = [520, 340]
# The rate a caller is held to (kit_core::launch::MAX_PER_SECOND), per app process; every gdbus call
# of this check comes from the same control group, so the checks of one process pause past it.
PER_SECOND = 10
PER_SECOND_ALL = 50
# The collection at rest's wait (react's release.ts, RELEASE_AFTER_MS), and how far from it a
# launch must come for its round to judge: past the wait and the collection's own 15 ms at most
# (T541, job 17), or before it by a poll's and a call's start.
RELEASE_AFTER_MS = 50
RELEASE_SURE_MS = 15
# The gaps from the window's going to the next Activate: at once (before the wait ends), past the
# wait, well past it. A round that lands between is tried again, up to RELEASE_TRIES in all.
RELEASE_GAPS_S = (0.0, 0.08, 0.3)
RELEASE_TRIES = 6
# When the log is told where a run that has not ended is (`say_if_stuck`).
STUCK_AFTER_S = 225
# How long Python's own start of a program may take before it is looked at, and how often after
# that (`end_stuck_start`). A start takes milliseconds.
START_LIMIT_S = 10
# The starts of this run that stood still.
STOOD_STILL = []


def waiting(fd):
    """The bytes that wait in the pipe."""
    return struct.unpack("i", fcntl.ioctl(fd, termios.FIONREAD, bytes(4)))[0]


def end_stuck_start(frame, found):
    """Now and then a runner's kernel goes on counting a writer of a pipe that no process holds
    (T1633). Where that is the pipe by which Python learns whether a start worked, its read never
    ends, though the program runs or has run. This ends that read, and only that one: Python is in
    it, nothing waits in the pipe (a start that failed wrote why), and the child has ended, or runs
    its program and has no output pipe here (one that has is looked at again once it has ended,
    when what it wrote can be kept). /dev/null is put in the pipe's place, so the start returns as one that worked and
    the run's own status and output are kept: a second run would deliver its launch twice. What was
    found goes into `found`. Anything else is left alone, a start that just takes long included."""
    while frame and frame.f_code is not subprocess.Popen._execute_child.__code__:
        frame = frame.f_back
    # `errpipe_data` is there once Python reads the pipe.
    if not frame or "errpipe_data" not in frame.f_locals:
        return
    start, pipe = frame.f_locals["self"], frame.f_locals["errpipe_read"]
    if frame.f_locals["errpipe_data"] or waiting(pipe):
        return
    with open(f"/proc/{start.pid}/stat") as f:
        has_ended = f.read().rsplit(")", 1)[1].split()[0] == "Z"
    if not has_ended:
        if start.stdout or start.stderr:
            return
        # Before its program begins the child has this process's command line.
        with open(f"/proc/{start.pid}/cmdline", "rb") as theirs, open("/proc/self/cmdline", "rb") as ours:
            if theirs.read() in (b"", ours.read()):
                return

    def is_written_to(fd):
        """Of an empty pipe: whether somebody can still write to it."""
        try:
            return os.read(fd, 1) != b""
        except BlockingIOError:
            return True

    second = os.open(f"/proc/self/fd/{pipe}", os.O_RDONLY | os.O_NONBLOCK)
    seen = {"child": "ended" if has_ended else "running", "status_pipe_has_a_writer": is_written_to(second)}
    os.close(second)
    for name, out in (("stdout", start.stdout), ("stderr", start.stderr)):
        if not out:
            continue
        fd = out.fileno()
        seen[name] = {"bytes_waiting": waiting(fd)}
        # All that an ended program wrote is here. Where the output's pipe has such a writer too,
        # reading to its end would stand still next, so what waits is kept in a file in its place.
        os.set_blocking(fd, False)
        kept = os.memfd_create("kit-start")
        while True:
            try:
                chunk = os.read(fd, 65536)
            except BlockingIOError:
                seen[name]["has_a_writer"] = True
                break
            if not chunk:
                seen[name]["has_a_writer"] = False
                break
            os.write(kept, chunk)
        os.lseek(kept, 0, os.SEEK_SET)
        os.dup2(kept, fd)
        os.close(kept)
    null = os.open(os.devnull, os.O_RDONLY)
    os.dup2(null, pipe, inheritable=False)
    os.close(null)
    found.append(seen)


class Start(subprocess.Popen):
    """Every start of a program here (`subprocess.run` makes one too), with a limit on Python's own
    part of it and none on the program's run. The limit's signal reaches the main thread only, so a
    start from another thread has none."""

    def __init__(self, args, **kwargs):
        if threading.current_thread() is not threading.main_thread():
            super().__init__(args, **kwargs)
            return
        found = []
        signal.signal(signal.SIGALRM, lambda _, frame: end_stuck_start(frame, found))
        signal.setitimer(signal.ITIMER_REAL, START_LIMIT_S, START_LIMIT_S)
        try:
            super().__init__(args, **kwargs)
        finally:
            signal.setitimer(signal.ITIMER_REAL, 0)
        if found:
            STOOD_STILL.append({"program": [str(a)[-60:] for a in args[-4:]], **found[0]})
            # Twice in one run is the kernel's fault gone round; more than that is not let by.
            if len(STOOD_STILL) <= 2:
                not_judged("launches.start.stood-still", "Python's start of a program did not return and was ended (T1633)", STOOD_STILL[-1])
            else:
                check("launches.start.stands-still", False, STOOD_STILL)


subprocess.Popen = Start


def env(**extra):
    """The session's environment, without its KIT_NEW_INSTANCE, and with `extra`."""
    e = {k: v for k, v in os.environ.items() if k != "KIT_NEW_INSTANCE"}
    e.update(extra)
    return e


class Started:
    """One `kit-react start` of the app, in its own folder. Where it runs, its second starts run
    too: `under`, a command that becomes the start, and `inside`, variables of its environment."""

    def __init__(self, work, label, kit, args=(), extra=None, under=(), inside=None):
        self.under, self.inside = under, inside or {}
        self.dir = os.path.join(work, label)
        os.makedirs(self.dir, exist_ok=True)
        with open(os.path.join(self.dir, "package.json"), "w") as f:
            json.dump({"name": "launches-" + label, "private": True, "kit": kit}, f)
        self.out = os.path.join(self.dir, "launches.jsonl")
        self.err_path = os.path.join(self.dir, "app.err")
        self.err = open(self.err_path, "a")
        self.started = time.monotonic()
        self.p = subprocess.Popen([*under, NODE, CLI, "start", "--bundle", BUNDLE, "--size", "400x300", *args], cwd=self.dir,
                                  env=env(LAUNCHES_OUT=self.out, **PAINTER_ENV["cpu"], **self.inside, **(extra or {})),
                                  stdout=subprocess.DEVNULL, stderr=self.err)

    def again(self, *args, extra=None, timeout=20):
        """A second start in the same folder, to its end: its status and what it said."""
        p = subprocess.run([*self.under, NODE, CLI, "start", "--bundle", BUNDLE, "--size", "400x300", *args], cwd=self.dir,
                           env=env(LAUNCHES_OUT=self.out, **self.inside, **(extra or {})), capture_output=True, text=True, timeout=timeout)
        return p.returncode, p.stderr.strip()

    def events(self, kind=None):
        try:
            evs = [json.loads(l) for l in open(self.out) if l.strip()]
        except (OSError, ValueError):  # not written yet, or half a line
            return []
        return [e for e in evs if kind is None or e.get("event") == kind]

    def launches(self):
        return [e["launch"] for e in self.events("launch")]

    def wait_launches(self, n, timeout=10):
        return wait_for(lambda: len(self.launches()) >= n, timeout, 0.01)

    def stderr(self):
        return open(self.err_path, errors="replace").read()[-1500:]

    def stderr_all(self):
        return open(self.err_path, errors="replace").read()

    def alive(self):
        return self.p.poll() is None

    def stop(self):
        if self.alive():
            self.p.terminate()
            try:
                self.p.wait(5)
            except subprocess.TimeoutExpired:
                self.p.kill()


def gdbus(member, *args):
    """A call on the app's interface: its status and what gdbus said (an error's name in it)."""
    p = subprocess.run(["gdbus", "call", "--session", "--dest", ID, "--object-path", PATH, "--method",
                        f"org.freedesktop.Application.{member}", *args], capture_output=True, text=True, timeout=10)
    return p.returncode, (p.stdout + p.stderr).strip()


def owner_pid(name=ID):
    p = subprocess.run(["gdbus", "call", "--session", "--dest", "org.freedesktop.DBus", "--object-path", "/org/freedesktop/DBus",
                        "--method", "org.freedesktop.DBus.GetConnectionUnixProcessID", name], capture_output=True, text=True, timeout=10)
    if p.returncode:
        return None
    return int(p.stdout.strip().strip("(),").split()[-1].rstrip(","))


def pause():
    """Past the rate's second."""
    time.sleep(1.1)


def raw_call(sock, serial, dest, path, iface, member, sig="", body=b""):
    """One message on a bus connection, marshalled by hand (the container has no bus library for
    Python): little-endian, its header fields, its body."""
    b = bytearray(b"l\x01\x00\x01")
    pad = lambda n: b.extend(b"\0" * ((-len(b)) % n))
    def u32(v):
        pad(4)
        b.extend(struct.pack("<I", v))
    def text(v):
        u32(len(v.encode()))
        b.extend(v.encode() + b"\0")
    def sig_(v):
        b.append(len(v))
        b.extend(v.encode() + b"\0")
    u32(len(body))
    u32(serial)
    u32(0)
    start = len(b)
    for code, kind, value in [(1, "o", path), (2, "s", iface), (3, "s", member), (6, "s", dest)] + ([(8, "g", sig)] if sig else []):
        pad(8)
        b.append(code)
        sig_(kind)
        (sig_ if kind == "g" else text)(value)
    b[12:16] = struct.pack("<I", len(b) - start)
    pad(8)
    b.extend(body)
    sock.sendall(bytes(b))


def zombie_call(member="Activate"):
    """A call on a connection whose connecting process has exited and is not reaped (a zombie):
    the bus's process descriptor still names it, its group can still be read, its root cannot.
    The child connects, authenticates and says Hello, hands its socket over and exits; this
    process makes the call on it. What the bus answered, as bytes."""
    path = os.environ["DBUS_SESSION_BUS_ADDRESS"].split("unix:path=", 1)[1].split(",")[0]
    here, there = socket.socketpair(socket.AF_UNIX, socket.SOCK_STREAM)
    pid = os.fork()
    if pid == 0:
        try:
            s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
            s.connect(path)
            s.sendall(b"\0AUTH EXTERNAL " + str(os.getuid()).encode().hex().encode() + b"\r\n")
            s.recv(256)
            s.sendall(b"BEGIN\r\n")
            raw_call(s, 1, "org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus", "Hello")
            s.settimeout(2)
            s.recv(4096)
            socket.send_fds(there, [b"x"], [s.fileno()])
        finally:
            os._exit(0)
    try:
        _, fds, _, _ = socket.recv_fds(here, 1, 1)
        wait_for(lambda: open(f"/proc/{pid}/stat").read().rsplit(")", 1)[1].split()[0] == "Z", 5, 0.01)
        s = socket.socket(fileno=fds[0])
        raw_call(s, 2, ID, PATH, "org.freedesktop.Application", member, "a{sv}", b"\0" * 8)
        s.settimeout(0.5)
        said, end = b"", time.monotonic() + 3
        while time.monotonic() < end and b"Launch." not in said and b"l\x02" not in said:
            try:
                chunk = s.recv(4096)
            except socket.timeout:
                continue
            if not chunk:
                break
            said += chunk
        s.close()
        return said
    finally:
        os.waitpid(pid, 0)


def flood(unique, every=0.005):
    """Calls to `unique` (a connection's own name) every `every` seconds, on a connection of their
    own, a method its interface does not have, until the returned function is called; the answers
    are read and dropped. That function returns how many were sent."""
    import threading
    path = os.environ["DBUS_SESSION_BUS_ADDRESS"].split("unix:path=", 1)[1].split(",")[0]
    s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    s.connect(path)
    s.sendall(b"\0AUTH EXTERNAL " + str(os.getuid()).encode().hex().encode() + b"\r\n")
    s.recv(256)
    s.sendall(b"BEGIN\r\n")
    raw_call(s, 1, "org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus", "Hello")
    stop, sent = threading.Event(), [0]

    def read():
        s.settimeout(0.2)
        while not stop.is_set():
            try:
                if not s.recv(65536):
                    return
            except socket.timeout:
                continue
            except OSError:
                return

    def write():
        serial = 2
        while not stop.is_set():
            try:
                raw_call(s, serial, unique, PATH, "org.freedesktop.Application", "Flood")
            except OSError:
                return
            serial += 1
            sent[0] += 1
            time.sleep(every)

    threads = [threading.Thread(target=read, daemon=True), threading.Thread(target=write, daemon=True)]
    for t in threads:
        t.start()

    def end():
        stop.set()
        for t in threads:
            t.join(2)
        s.close()
        return sent[0]
    return end


def unique_of(name):
    p = subprocess.run(["gdbus", "call", "--session", "--dest", "org.freedesktop.DBus", "--object-path", "/org/freedesktop/DBus",
                        "--method", "org.freedesktop.DBus.GetNameOwner", name], capture_output=True, text=True, timeout=10)
    return None if p.returncode else p.stdout.strip().strip("(),").strip("'")


def gv_strings(xs):
    return "[" + ", ".join("'" + x.replace("\\", "\\\\").replace("'", "\\'") + "'" for x in xs) + "]"


def plain(work):
    s = Started(work, "plain", PLAIN)
    try:
        owned = wait_for(lambda: owner_pid() == s.p.pid, 30, 0.05)
        s.wait_launches(1)
        check("launches.owns", bool(owned) and s.launches()[:1] == [{"kind": "activate"}],
              {"owner_pid": owner_pid(), "pid": s.p.pid, "launches": s.launches(), "stderr": None if owned else s.stderr()})
        if not owned:
            return

        # A second start, with a relative path and a dot-dot in it: passed on as written.
        os.makedirs(os.path.join(s.dir, "folder", "x"), exist_ok=True)
        t = time.monotonic()
        code, said = s.again("--open", "folder/../folder/./x")
        ms = round((time.monotonic() - t) * 1000)
        s.wait_launches(2)
        want = {"kind": "open", "paths": [s.dir + "/folder/../folder/./x"]}
        check("launches.second", code == 0 and s.alive() and owner_pid() == s.p.pid and s.launches()[1:2] == [want],
              {"status": code, "said": said, "start_ms": ms, "launches": s.launches()[1:], "want": want})

        # From the bus: folders that are there (an open is checked against them).
        base = os.path.join(work, "calls")
        for d in ("a b", "c", "d"):
            os.makedirs(os.path.join(base, d), exist_ok=True)
        with open(os.path.join(base, "note.txt"), "w") as f:
            f.write("x")
        before = len(s.launches())
        r = [gdbus("Activate", "{}"), gdbus("Open", f"['file://{base}/a%20b/../c', 'file://localhost{base}/d']", "{}"),
             gdbus("ActivateAction", "echo", "[<'hello'>]", "{}")]
        s.wait_launches(before + 3)
        check("launches.calls", all(c == 0 for c, _ in r) and s.launches()[before:] == [
            {"kind": "activate"}, {"kind": "open", "paths": [f"{base}/a b/../c", f"{base}/d"]}, {"kind": "action", "name": "echo", "input": "hello"}],
            {"calls": r, "launches": s.launches()[before:]})

        # The word for a new window (T2760) reaches the app with its open.
        before = len(s.launches())
        code, said = gdbus("Open", f"['file://{base}/d']", "{'x-rouge-new-window': <true>}")
        s.wait_launches(before + 1)
        check("launches.calls.new-window", code == 0 and s.launches()[before:] == [{"kind": "open", "paths": [f"{base}/d"], "isInNewWindow": True}],
              {"said": said, "launches": s.launches()[before:]})

        # Refused, each with its name, and none reaches the app.
        pause()
        before = len(s.launches())
        cases = [
            ("too-many", "TooMany", ("Open", gv_strings([f"file:///f{i}" for i in range(257)]), "{}")),
            ("too-long", "TooLong", ("Open", gv_strings(["file:///" + "a" * 4096]), "{}")),
            ("not-a-file", "NotAFile", ("Open", "['https://example.com/']", "{}")),
            ("other-host", "NotAFile", ("Open", "['file://otherhost/etc']", "{}")),
            ("unknown-action", "UnknownAction", ("ActivateAction", "delete-everything", "[]", "{}")),
            ("bad-input", "BadInput", ("ActivateAction", "echo", "[]", "{}")),
            ("bad-escape", "BadPath", ("Open", "['file:///a%+f']", "{}")),
            ("encoded-slash", "BadPath", ("Open", "['file:///a%2Fb']", "{}")),
            ("raw-space", "BadPath", ("Open", "['file:///my report']", "{}")),
            # What the app opens (T558): folders, not a file; a path that is not there; a folder
            # beside a file, refused whole.
            ("a-file", "KindNotOpened", ("Open", f"['file://{base}/note.txt']", "{}")),
            ("unreadable", "Unreadable", ("Open", f"['file://{base}/not-there']", "{}")),
            ("one-of-two", "KindNotOpened", ("Open", f"['file://{base}/d', 'file://{base}/note.txt']", "{}")),
        ]
        answered = []
        for label, name, call in cases:
            # Within the rate a caller is held to, whatever the machine's speed: a call waits
            # until fewer than PER_SECOND - 1 were answered in the last second (each counted by
            # the app before its answer, so its answer's time is past its count's).
            while len([t for t in answered if time.monotonic() - t < 1.05]) >= PER_SECOND - 1:
                time.sleep(0.02)
            code, said = gdbus(*call)
            answered.append(time.monotonic())
            check(f"launches.refused.{label}", code != 0 and f"com.rougeos.Launch.{name}" in said, {"status": code, "said": said[-200:]})
        # A caller whose connecting process is a zombie: its root cannot be read, so it is not known.
        pause()
        said = zombie_call()
        check("launches.refused.zombie", b"com.rougeos.Launch.UnknownCaller" in said,
              {"said": said.decode("latin-1")[-160:]})
        time.sleep(0.3)
        check("launches.refused.none-reached", len(s.launches()) == before, {"launches": s.launches()[before:]})

        pause()
        answers = [gdbus("ActivateAction", "echo", "[<'n%d'>]" % i, "{}") for i in range(PER_SECOND + 2)]
        fast = [i for i, (c, said) in enumerate(answers) if c != 0 and "com.rougeos.Launch.TooFast" in said]
        ok = [i for i, (c, _) in enumerate(answers) if c == 0]
        check("launches.refused.too-fast", len(ok) <= PER_SECOND and fast and ok == list(range(len(ok))),
              {"accepted": len(ok), "refused": fast, "other": [a for a in answers if a[0] != 0 and "TooFast" not in a[1]][:2]})

        # A second instance, for tests: owns nothing, and the name stays the first's.
        second = Started(work, "plain-second", PLAIN, extra={"KIT_NEW_INSTANCE": "test"})
        wait_for(lambda: "first-frame" in second.stderr() or not second.alive(), 20, 0.05)
        time.sleep(0.3)
        check("launches.new-instance", second.alive() and s.alive() and owner_pid() == s.p.pid,
              {"second_alive": second.alive(), "owner_pid": owner_pid(), "first_pid": s.p.pid, "second_pid": second.p.pid,
               "stderr": None if second.alive() else second.stderr()})
        second.stop()

        # A start while the app quits: a new process, the name's new owner.
        pause()
        code, said = gdbus("ActivateAction", "quit", "[]", "{}")
        third = Started(work, "plain-third", PLAIN)
        quit_code = s.p.wait(5) if wait_for(lambda: not s.alive(), 5, 0.01) else None
        owned = wait_for(lambda: owner_pid() == third.p.pid, 15, 0.05)
        check("launches.quitting", code == 0 and quit_code == 0 and third.alive() and bool(owned),
              {"quit_call": [code, said], "first_status": quit_code, "new_alive": third.alive(), "owner_pid": owner_pid(),
               "new_pid": third.p.pid, "stderr": None if owned else third.stderr()})
        third.stop()

        # A call while the app ends (its closing held 150 ms): known not to have reached it.
        wait_for(lambda: owner_pid() is None, 10, 0.05)
        pause()
        ending = Started(work, "plain-ending", PLAIN, extra={"LAUNCHES_SLOW_CLOSING": "1"})
        wait_for(lambda: owner_pid() == ending.p.pid, 30, 0.05)
        ending.wait_launches(1)
        gdbus("ActivateAction", "quit", "[]", "{}")
        time.sleep(0.05)
        code, said = gdbus("Activate", "{}")
        ending.p.wait(5)
        known = any(n in said for n in ("org.freedesktop.DBus.Error.ServiceUnknown", "org.freedesktop.DBus.Error.NameHasNoOwner", "com.rougeos.Launch.Ending"))
        check("launches.ending", code != 0 and known and [l["kind"] for l in ending.launches()] == ["activate", "action"],
              {"status": code, "said": said[-200:], "launches": ending.launches()})
    finally:
        s.stop()


def handoff(work):
    """The ending of an app, as its Type=dbus unit sees it (T579): the name goes first, and the
    manager's stop signal follows at once. The check plays the manager."""
    wait_for(lambda: owner_pid() is None, 10, 0.05)
    pause()
    s = Started(work, "handoff-stop", PLAIN, extra={"LAUNCHES_SLOW_CLOSING": "1", "KIT_TRACE_WINDOW": "1"})
    try:
        wait_for(lambda: owner_pid() == s.p.pid, 30, 0.05)
        s.wait_launches(1)
        gdbus("ActivateAction", "quit", "[]", "{}")
        gone = wait_for(lambda: owner_pid() is None, 5, 0.001)
        signalled = False
        if gone and s.alive():
            os.kill(s.p.pid, signal.SIGTERM)
            signalled = True
        status = s.p.wait(5) if wait_for(lambda: not s.alive(), 5, 0.01) else None
        closings, done = s.events("closing"), s.events("closing-done")
        trace = "signal-in-closing" in open(s.err_path, errors="replace").read()
        check("launches.handoff.stop-in-closing", bool(gone) and signalled and status == 0 and len(closings) == 1 and len(done) == 1 and trace,
              {"name_gone": bool(gone), "signalled": signalled, "status": status, "closing": closings, "closing_done": done,
               "traced": trace, "stderr": None if status == 0 else s.stderr()})
    finally:
        s.stop()

    # The closing begun by a signal (a person's or a tool's), and the manager's stop as the name
    # goes: that second signal is the closing under way. A third ends the process at once.
    for label, thirds in (("signal-then-stop", False), ("third-signal", True)):
        wait_for(lambda: owner_pid() is None, 10, 0.05)
        pause()
        s = Started(work, f"handoff-{label}", PLAIN, extra={"LAUNCHES_SLOW_CLOSING": "1", "KIT_TRACE_WINDOW": "1"})
        try:
            wait_for(lambda: owner_pid() == s.p.pid, 30, 0.05)
            s.wait_launches(1)
            os.kill(s.p.pid, signal.SIGTERM)
            gone = wait_for(lambda: owner_pid() is None, 5, 0.001)
            signalled = bool(gone) and s.alive()
            if signalled:
                os.kill(s.p.pid, signal.SIGTERM)
            t = time.monotonic()
            if thirds and signalled:
                time.sleep(0.02)
                signalled = s.alive()
                if signalled:
                    os.kill(s.p.pid, signal.SIGTERM)
            status = s.p.wait(5) if wait_for(lambda: not s.alive(), 5, 0.002) else None
            ms = round((time.monotonic() - t) * 1000)
            closings, done = s.events("closing"), s.events("closing-done")
            trace = "signal-in-closing" in open(s.err_path, errors="replace").read()
            if thirds:
                # Its handlers take 150 ms: cut short by the third, which came 20 ms after the second.
                ok = signalled and status == -signal.SIGTERM and len(closings) == 1 and done == [] and trace and ms < 150
            else:
                ok = signalled and status == 0 and len(closings) == 1 and len(done) == 1 and trace
            check(f"launches.handoff.{label}", bool(gone) and ok,
                  {"name_gone": bool(gone), "signalled": signalled, "status": status, "closing": closings, "closing_done": done,
                   "traced": trace, "ms_from_second": ms, "stderr": None if ok else s.stderr()})
        finally:
            s.stop()

    # Calls to the app's own connection every 5 ms, from before its quit to past its end: the
    # reading after the release is bounded (bus.rs, DRAIN_WITHIN), so the process still ends
    # within the closing's time (CLOSING_BOUND 200 ms, and HELD_MARGIN's 300 ms past it).
    wait_for(lambda: owner_pid() is None, 10, 0.05)
    pause()
    s = Started(work, "handoff-flood", PLAIN, extra={"LAUNCHES_SLOW_CLOSING": "1"})
    end = None
    try:
        wait_for(lambda: owner_pid() == s.p.pid, 30, 0.05)
        s.wait_launches(1)
        unique = unique_of(ID)
        end = flood(unique) if unique else None
        time.sleep(0.2)
        t = time.monotonic()
        code, said = gdbus("ActivateAction", "quit", "[]", "{}")
        status = s.p.wait(5) if wait_for(lambda: not s.alive(), 5, 0.002) else None
        ms = round((time.monotonic() - t) * 1000)
        time.sleep(0.2)
        sent = end() if end else 0
        end = None
        done = s.events("closing-done")
        check("launches.handoff.drain-bounded", bool(unique) and code == 0 and status == 0 and len(done) == 1 and ms <= 500 and sent > 20,
              {"unique": unique, "quit": [code, said[-200:]], "status": status, "quit_to_exit_ms": ms, "closing_done": done, "calls_sent": sent,
               "stderr": None if status == 0 else s.stderr()})
    finally:
        if end:
            end()
        s.stop()

    # Starts across the end: each with its own folder, sent 25 ms apart (under the rate a caller
    # is held to) while the app quits after the third. Each is delivered once: to the ending
    # process if it came before its closing, else (answered Ending, sent again by the launcher)
    # to the process that one of them became.
    wait_for(lambda: owner_pid() is None, 10, 0.05)
    pause()
    a = Started(work, "handoff-across", PLAIN, extra={"LAUNCHES_SLOW_CLOSING": "1"})
    starts = []
    try:
        wait_for(lambda: owner_pid() == a.p.pid, 30, 0.05)
        a.wait_launches(1)
        folders = [os.path.join(a.dir, f"f{i}") for i in range(8)]
        for f in folders:
            os.makedirs(f, exist_ok=True)
        for i, f in enumerate(folders):
            if i == 3:
                gdbus("ActivateAction", "quit", "[]", "{}")
            starts.append(subprocess.Popen([NODE, CLI, "start", "--bundle", BUNDLE, "--size", "400x300", "--open", f], cwd=a.dir,
                                           env=env(LAUNCHES_OUT=a.out, **PAINTER_ENV["cpu"]), stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True))
            time.sleep(0.025)
        wait_for(lambda: not a.alive(), 5, 0.01)
        owner = wait_for(owner_pid, 15, 0.05)
        wait_for(lambda: sum(1 for p in starts if p.poll() is not None) >= len(starts) - 1, 20, 0.05)
        time.sleep(0.5)
        opened = [p for l in a.launches() if l["kind"] == "open" for p in l["paths"]]
        ended = [p for p in starts if p.poll() is not None]
        staying = [p for p in starts if p.poll() is None]
        said = [p.stderr.read()[-200:] for p in ended if p.returncode != 0]
        check("launches.handoff.across-the-end", sorted(opened) == sorted(folders) and all(p.returncode == 0 for p in ended)
              and len(staying) == 1 and owner == staying[0].pid and a.p.returncode == 0,
              {"opened": [os.path.basename(p) for p in opened], "statuses": [p.returncode for p in ended], "staying": [p.pid for p in staying],
               "owner": owner, "first_status": a.p.returncode, "said": said})
    finally:
        a.stop()
        for p in starts:
            if p.poll() is None:
                p.terminate()
                try:
                    p.wait(5)
                except subprocess.TimeoutExpired:
                    p.kill()


def together(work):
    a, b = Started(work, "together", PLAIN), Started(work, "together", PLAIN)
    try:
        ended = wait_for(lambda: (not a.alive()) or (not b.alive()), 30, 0.05)
        time.sleep(1)
        alive = [x for x in (a, b) if x.alive()]
        gone = [x for x in (a, b) if not x.alive()]
        one = alive[0] if len(alive) == 1 else None
        if one:
            one.wait_launches(2, 5)
        check("launches.together", bool(ended) and len(alive) == 1 and gone[0].p.returncode == 0 and owner_pid() == one.p.pid
              and one.launches() == [{"kind": "activate"}, {"kind": "activate"}],
              {"alive": len(alive), "ended_status": [x.p.returncode for x in gone], "owner_pid": owner_pid(),
               "launches": one.launches() if one else None, "stderr": [x.stderr()[-300:] for x in (a, b)]})
    finally:
        a.stop()
        b.stop()


def kept(work):
    s = Started(work, "kept", KEPT, args=["--windowless"])
    try:
        owned = wait_for(lambda: owner_pid() == s.p.pid, 30, 0.05)
        time.sleep(0.5)
        none_at_start = s.alive() and window_rect(s.p.pid) is None and s.launches() == []
        t = time.time() * 1000
        code, said = gdbus("Activate", "{}")
        shown = wait_for(lambda: s.events("shown"), 10, 0.005)
        # From the call (gdbus's own start included, a few ms) to the window's first frame.
        outside_ms = round(shown[0]["frameAt"] - t, 1) if shown else None
        window = wait_for(lambda: window_rect(s.p.pid), 5, 0.02)
        check("launches.kept.activate", bool(owned) and none_at_start and code == 0 and bool(shown) and bool(window),
              {"owned": bool(owned), "no_window_at_start": none_at_start, "call": [code, said], "window": window,
               "handler_to_first_frame_ms": shown[0]["ms"] if shown else None, "call_to_first_frame_ms": outside_ms,
               "stderr": None if window else s.stderr()})
        code, said = s.again("--windowless")
        time.sleep(0.3)
        check("launches.kept.windowless-second", code == 0 and s.launches() == [{"kind": "activate"}],
              {"status": code, "said": said, "launches": s.launches()})
        code, said = s.again("--open", "/tmp")
        s.wait_launches(2)
        check("launches.kept.second", code == 0 and s.launches()[1:] == [{"kind": "open", "paths": ["/tmp"]}],
              {"status": code, "said": said, "launches": s.launches()})
        code, said = s.again("--new-instance")
        check("launches.kept.new-instance-refused", code == 1 and "--new-instance is refused" in said and len(said.splitlines()) == 1,
              {"status": code, "said": said[-300:]})
    finally:
        s.stop()


def as_given(path):
    """A path as the app writes it down: text, or a Buffer when it is not UTF-8 (T663)."""
    try:
        return path.decode()
    except UnicodeDecodeError:
        return {"type": "Buffer", "data": list(path)}


def odd_names(work):
    """T663: an app of ours opens a file whose name is not text, not running and running."""
    base = os.path.join(work, "odd").encode()
    os.makedirs(base)
    files = [os.path.join(base, name) for name in (b"caf\xe9.bin", b"\xff\xfe %41.bin")]
    for f in files:
        with open(f, "wb") as out:
            out.write(b"x")
    wait_for(lambda: owner_pid() is None, 10, 0.05)
    s = Started(work, "odd-names", {**KEPT, "opens": ["application/octet-stream"]}, args=("--open", files[0]))
    try:
        wait_for(lambda: owner_pid() == s.p.pid, 30, 0.05)
        s.wait_launches(1)
        number = lambda f: os.stat(f).st_ino
        first = wait_for(lambda: s.events("odd"), 5, 0.02)
        check("launches.odd.first", s.launches() == [{"kind": "open", "paths": [as_given(files[0])]}] and bool(first) and first[0]["files"] == [number(files[0])],
              {"launches": s.launches(), "found": first, "want": number(files[0]), "stderr": s.stderr()[-300:]})
        code1, said1 = s.again("--files", files[1], files[0])
        s.wait_launches(2)
        escaped = "".join(chr(b) if chr(b).isalnum() and b < 128 or chr(b) in "/-._~" else f"%{b:02X}" for b in files[1])
        code2, said2 = gdbus("Open", f"['file://{escaped}']", "{}")
        wait_for(lambda: len(s.events("odd")) >= 3, 5, 0.02)
        check("launches.odd.running", code1 == 0 and code2 == 0
              and s.launches()[1:] == [{"kind": "open", "paths": [as_given(files[1]), as_given(files[0])]}, {"kind": "open", "paths": [as_given(files[1])]}]
              and [e["files"] for e in s.events("odd")[1:]] == [[number(files[1]), number(files[0])], [number(files[1])]],
              {"line": [code1, said1[-200:]], "bus": [code2, said2[-200:]], "launches": s.launches()[1:], "found": s.events("odd")})
    finally:
        s.stop()


def focused_pid():
    """The process of the window sway has focused."""
    tree = json.loads(subprocess.run(["swaymsg", "-t", "get_tree", "-r"], capture_output=True, text=True, timeout=5).stdout)
    stack = [tree]
    while stack:
        n = stack.pop()
        if n.get("focused"):
            return n.get("pid")
        stack += n.get("nodes", []) + n.get("floating_nodes", [])
    return None


def start_once(folder, *args):
    """A start of the app in `folder` with `args` (text or bytes), to its end: status, what it said."""
    cmd = [NODE, CLI, "start", "--bundle", BUNDLE, "--size", "400x300", *args]
    cmd = [a if isinstance(a, bytes) else a.encode() for a in cmd]
    p = subprocess.run(cmd, cwd=folder, env=env(LAUNCHES_OUT=os.path.join(os.fsdecode(folder), "launches.jsonl")), capture_output=True, timeout=20)
    return p.returncode, p.stderr.decode(errors="replace").strip()


def opens(work):
    """T558: what an app opens (kit.opens), checked before any of its code sees an open."""
    base = os.path.join(work, "opens")
    os.makedirs(os.path.join(base, "real", "sub"))
    os.makedirs(os.path.join(base, "real", "x"))
    os.symlink(os.path.join(base, "real", "sub"), os.path.join(base, "link"))
    note = os.path.join(base, "note.txt")
    with open(note, "w") as f:
        f.write("x")
    wait_for(lambda: owner_pid() is None, 10, 0.05)

    # An app that declares nothing: a start with an open starts nothing.
    d = os.path.join(work, "opens-nothing")
    os.makedirs(d)
    with open(os.path.join(d, "package.json"), "w") as f:
        json.dump({"name": "launches-opens-nothing", "private": True, "kit": NOTHING}, f)
    code, said = start_once(d, "--open", base)
    check("launches.opens.nothing-start", code == 1 and "opens no file or folder" in said and len(said.splitlines()) == 1
          and owner_pid() is None and not os.path.exists(os.path.join(d, "launches.jsonl")),
          {"status": code, "said": said[-300:], "owner_pid": owner_pid()})
    # Running, it refuses an open on the bus.
    s = Started(work, "opens-nothing-running", NOTHING)
    try:
        wait_for(lambda: owner_pid() == s.p.pid, 30, 0.05)
        s.wait_launches(1)
        code, said = gdbus("Open", f"['file://{base}/real']", "{}")
        time.sleep(0.3)
        check("launches.opens.nothing-bus", code != 0 and "com.rougeos.Launch.OpensNothing" in said and s.launches() == [{"kind": "activate"}],
              {"status": code, "said": said[-200:], "launches": s.launches()})
    finally:
        s.stop()
    wait_for(lambda: owner_pid() is None, 10, 0.05)
    pause()

    s = Started(work, "opens-folders", PLAIN)
    other = None
    try:
        wait_for(lambda: owner_pid() == s.p.pid, 30, 0.05)
        s.wait_launches(1)
        # A file from the command line, to an app that opens folders: refused, nothing sent.
        code, said = s.again("--open", note)
        time.sleep(0.3)
        check("launches.opens.file-refused", code == 1 and "is a file, which this app does not open; it opens inode/directory" in said
              and len(said.splitlines()) == 1 and s.launches() == [{"kind": "activate"}],
              {"status": code, "said": said[-300:], "launches": s.launches()})
        # Through a link and `..`, by the command line (relative to the start's folder) and by the
        # bus: the same path, as written; the link's parent's folder, which the text's is not.
        rel = os.path.relpath(base, s.dir) + "/link/../x"
        code1, said1 = s.again("--open", rel)
        code2, said2 = gdbus("Open", f"['file://{base}/link/../x']", "{}")
        s.wait_launches(3)
        by_line, by_bus = s.dir + "/" + rel, base + "/link/../x"
        got = s.launches()[1:]
        check("launches.opens.link-dotdot", code1 == 0 and code2 == 0 and got == [{"kind": "open", "paths": [by_line]}, {"kind": "open", "paths": [by_bus]}]
              and os.path.samefile(by_line, by_bus) and os.path.samefile(by_bus, os.path.join(base, "real", "x"))
              and not os.path.exists(os.path.normpath(by_bus)),
              {"line": [code1, said1[-200:]], "bus": [code2, said2[-200:]], "launches": got, "want": [by_line, by_bus]})
        # What names no path, or none that is there.
        for label, args, words in [("empty", ["--open", ""], "an empty path names nothing"), ("no-path", ["--open"], "--open needs a path after it"),
                                   ("not-utf8-missing", [b"--open", base.encode() + b"/caf\xff"], "/caf\\xFF could not be read"), ("a-flag", ["--open", "--windowless"], "a flag, not a path")]:
            code, said = start_once(s.dir, *args)
            check(f"launches.opens.refused.{label}", code == 1 and words in said and len(said.splitlines()) == 1, {"status": code, "said": said[-300:]})
        # Two sibling folders whose names Node reads alike: one ends in a byte that is not UTF-8,
        # the other in a real U+FFFD, each holding Item. A relative path names the one in the folder
        # the start was made in, as bytes or as text (T663); an absolute one is taken as it is.
        # The app is named by its folder in full (`--app`): from a folder whose name is not text,
        # Node cannot read a declaration in it either.
        for label, name in (("byte", b"cwd\xff"), ("char", "cwd\ufffd".encode())):
            odd = os.path.join(s.dir.encode(), name)
            os.makedirs(os.path.join(odd, b"Item"))
            before = len(s.launches())
            code, said = start_once(odd, "--app", s.dir, "--open", "Item")
            s.wait_launches(before + 1)
            check(f"launches.opens.cwd-not-utf8.{label}.relative", code == 0 and s.launches()[before:] == [{"kind": "open", "paths": [as_given(os.path.join(odd, b"Item"))]}],
                  {"status": code, "said": said[-300:], "launches": s.launches()[before:]})
            before = len(s.launches())
            code, said = start_once(odd, "--app", s.dir, "--open", f"{base}/real")
            s.wait_launches(before + 1)
            check(f"launches.opens.cwd-not-utf8.{label}.absolute", code == 0 and s.launches()[before:] == [{"kind": "open", "paths": [f"{base}/real"]}],
                  {"status": code, "said": said[-300:], "launches": s.launches()[before:]})
        check("launches.opens.refused.none-reached", len(s.launches()) == 7, {"launches": s.launches()[3:]})
        pause()

        # Names on the bus: one that is not UTF-8 is given as its bytes, and the ones beside it as
        # text, in their order; a real U+FFFD is text, delivered to the folder of that name.
        os.makedirs(os.path.join(base, "\ufffd"))
        odd = base.encode() + b"/\xff"
        os.makedirs(odd)
        known = len(s.launches())
        code1, said1 = gdbus("Open", f"['file://{base}/real', 'file://{base}/%FF', 'file://{base}/link']", "{}")
        code2, said2 = gdbus("Open", f"['file://{base}/%EF%BF%BD']", "{}")
        s.wait_launches(known + 2)
        got = s.launches()[known:]
        found = [e["files"] for e in s.events("odd")][-1:]
        check("launches.opens.name.not-text", code1 == 0 and got[:1] == [{"kind": "open", "paths": [f"{base}/real", as_given(odd), f"{base}/link"]}]
              and found == [[os.stat(odd).st_ino]],
              {"status": code1, "said": said1[-200:], "launches": got, "found": found, "want": os.stat(odd).st_ino})
        check("launches.opens.name.replacement-char", code2 == 0 and got[1:] == [{"kind": "open", "paths": [base + "/\ufffd"]}]
              and os.path.isdir(got[1]["paths"][0]),
              {"status": code2, "said": said2[-200:], "launches": got})
        pause()

        # A refused open leaves the focused window as it was: another window is focused, the
        # app is sent a file; then, beside it, an accepted open (whether sway gives focus to a
        # window brought forward with no activation token is its own).
        other = Started(work, "opens-other", PLAIN, extra={"KIT_NEW_INSTANCE": "test"})
        wait_for(lambda: window_rect(other.p.pid), 20, 0.05)
        time.sleep(0.3)
        before = focused_pid()
        reached = len(s.launches())
        code, said = gdbus("Open", f"['file://{note}']", "{}")
        time.sleep(0.3)
        after = focused_pid()
        # The same app, the same route, a moment later: an open it takes reaches it, so the
        # refused one was refused, not lost on the way.
        accepted, _ = gdbus("Open", f"['file://{base}/real']", "{}")
        s.wait_launches(reached + 1)
        time.sleep(0.3)
        check("launches.opens.raises-nothing", code != 0 and "KindNotOpened" in said and before == other.p.pid and after == before
              and accepted == 0 and s.launches()[reached:] == [{"kind": "open", "paths": [f"{base}/real"]}],
              {"refused": [code, said[-160:]], "focused_before": before, "focused_after": after, "other": other.p.pid, "app": s.p.pid,
               "after_an_accepted_open": {"status": accepted, "focused": focused_pid(), "launches": s.launches()[reached:]}})
    finally:
        if other:
            other.stop()
        s.stop()

    # With no database (KIT_TEST_MIME_DIR, an empty folder, in the checks' build only), every file
    # is application/octet-stream: an app that opens text refuses a text file, and says once why.
    wait_for(lambda: owner_pid() is None, 10, 0.05)
    pause()
    empty = os.path.join(base, "no-database")
    os.makedirs(empty)
    s = Started(work, "opens-no-database", {**PLAIN, "opens": ["text/plain"]}, extra={"KIT_TEST_MIME_DIR": empty})
    try:
        wait_for(lambda: owner_pid() == s.p.pid, 30, 0.05)
        s.wait_launches(1)
        said = [gdbus("Open", f"['file://{note}']", "{}") for _ in range(2)]
        time.sleep(0.3)
        lines = [l for l in s.stderr().splitlines() if "no MIME database at" in l]
        ok = all(c != 0 and "KindNotOpened" in t and "text/plain" not in t.split("which this app")[0] for c, t in said)
        check("launches.opens.no-database", ok and len(lines) == 1 and empty in lines[0] and s.launches() == [{"kind": "activate"}],
              {"calls": [[c, t[-200:]] for c, t in said], "log": lines, "launches": s.launches(), "hooks": None if lines else NO_HOOKS})
    finally:
        s.stop()


def first_launches(work):
    """Every visible start delivers one first launch (docs/app-structure.md, "Where they come
    from"), by the routes the other parts do not start the app by: `--open`, `--new-instance`
    beside a running one, and `kit-react dev` under the `.Devel` id."""
    folder = os.path.join(work, "first", "folder")
    os.makedirs(folder)
    wait_for(lambda: owner_pid() is None, 10, 0.05)
    s = Started(work, "first-open", PLAIN, args=("--open", folder))
    second = None
    try:
        wait_for(lambda: owner_pid() == s.p.pid, 30, 0.05)
        s.wait_launches(1)
        check("launches.first.open", s.launches() == [{"kind": "open", "paths": [folder]}], {"launches": s.launches(), "stderr": s.stderr()[-300:]})
        second = Started(work, "first-new-instance", PLAIN, args=("--new-instance",))
        second.wait_launches(1, 30)
        check("launches.first.new-instance", second.launches() == [{"kind": "activate"}] and owner_pid() == s.p.pid,
              {"launches": second.launches(), "owner_pid": owner_pid(), "first_pid": s.p.pid, "stderr": second.stderr()[-300:]})
    finally:
        if second:
            second.stop()
        s.stop()
    wait_for(lambda: owner_pid() is None, 10, 0.05)
    # A relative path, from a folder that is not the app's (`--app`), to an app that runs without
    # a window: it opens what the person named from theirs.
    # The app is `app` under the folder started from; under the app's own folder, `app` is another
    # app (a decoy, another id), which a start that read `--app app` from there would reach.
    decoy = ID + "Decoy"
    top = os.path.join(work, "first-relative")
    elsewhere = os.path.join(top, "elsewhere")
    app = os.path.join(elsewhere, "app")
    for d_, kit in ((app, KEPT), (os.path.join(app, "app"), {**KEPT, "id": decoy})):
        os.makedirs(d_)
        with open(os.path.join(d_, "package.json"), "w") as f:
            json.dump({"name": "launches-relative", "private": True, "kit": kit}, f)
    for f_ in ("f1", "f2"):
        os.makedirs(os.path.join(elsewhere, f_))
        os.makedirs(os.path.join(app, f_))
    out = os.path.join(top, "launches.jsonl")
    e = env(LAUNCHES_OUT=out, **PAINTER_ENV["cpu"])
    cmd = [NODE, CLI, "start", "--app", "app", "--bundle", BUNDLE, "--size", "400x300"]
    got = lambda: [json.loads(l)["launch"] for l in open(out) if '"launch"' in l] if os.path.exists(out) else []
    p = subprocess.Popen(cmd + ["--open", "f1"], cwd=elsewhere, env=e, stdout=subprocess.DEVNULL, stderr=open(os.path.join(top, "app.err"), "w"))
    try:
        wait_for(lambda: got() or p.poll() is not None, 30, 0.02)
        pid = owner_pid()
        check("launches.first.relative.cold", got() == [{"kind": "open", "paths": [elsewhere + "/f1"]}] and pid == p.pid
              and owner_pid(decoy) is None,
              {"launches": got(), "pid": pid, "start_pid": p.pid, "decoy_owner": owner_pid(decoy),
               "stderr": open(os.path.join(top, "app.err"), errors="replace").read()[-300:]})
        r = subprocess.run(cmd + ["--files", "f2"], cwd=elsewhere, env=e, capture_output=True, text=True, timeout=20)
        wait_for(lambda: len(got()) >= 2, 10, 0.02)
        check("launches.first.relative.running", r.returncode == 0 and got()[1:] == [{"kind": "open", "paths": [elsewhere + "/f2"]}]
              and owner_pid(decoy) is None,
              {"status": r.returncode, "said": r.stderr[-300:], "launches": got()[1:], "decoy_owner": owner_pid(decoy)})
    finally:
        p.terminate()
        try:
            p.wait(5)
        except subprocess.TimeoutExpired:
            p.kill()
    wait_for(lambda: owner_pid() is None and owner_pid(decoy) is None, 10, 0.05)
    pause()
    # `--app` through a link and `..`, relative and absolute: the app the system's folder holds
    # (the link followed, then `..`), not the one the text names.
    top = os.path.join(work, "first-app-link")
    caller, actual = os.path.join(top, "caller"), os.path.join(top, "actual")
    os.makedirs(os.path.join(actual, "leaf"))
    os.makedirs(caller)
    os.symlink(os.path.join(actual, "leaf"), os.path.join(caller, "link"))
    decoy = ID + "Lexical"
    for d_, kit in ((os.path.join(actual, "app"), KEPT), (os.path.join(caller, "app"), {**KEPT, "id": decoy})):
        os.makedirs(d_)
        with open(os.path.join(d_, "package.json"), "w") as f:
            json.dump({"name": "launches-app-link", "private": True, "kit": kit}, f)
    for how, app_arg in (("relative", "link/../app"), ("absolute", caller + "/link/../app")):
        e = env(LAUNCHES_OUT=os.path.join(top, f"{how}.jsonl"), **PAINTER_ENV["cpu"])
        p = subprocess.Popen([NODE, CLI, "start", "--app", app_arg, "--bundle", BUNDLE, "--size", "400x300"], cwd=caller, env=e,
                             stdout=subprocess.DEVNULL, stderr=open(os.path.join(top, f"{how}.err"), "w"))
        try:
            owner = wait_for(lambda: owner_pid() or owner_pid(decoy) or (p.poll() is not None and -1), 30, 0.05)
            check(f"launches.first.app-link.{how}", owner == p.pid and owner_pid(ID) == p.pid and owner_pid(decoy) is None,
                  {"owner": owner, "pid": p.pid, "decoy_owner": owner_pid(decoy),
                   "stderr": open(os.path.join(top, f"{how}.err"), errors="replace").read()[-300:]})
        finally:
            p.terminate()
            try:
                p.wait(5)
            except subprocess.TimeoutExpired:
                p.kill()
        wait_for(lambda: owner_pid() is None and owner_pid(decoy) is None, 10, 0.05)
    # Dev mode: the app's id with `.Devel`, one process too.
    d = os.path.join(work, "first-dev")
    os.makedirs(d)
    with open(os.path.join(d, "package.json"), "w") as f:
        json.dump({"name": "launches-first-dev", "private": True, "kit": PLAIN}, f)
    out = os.path.join(d, "launches.jsonl")
    home, shared = os.path.join(d, "home"), os.path.join(d, "shared")
    e = env(LAUNCHES_OUT=out, HOME=home, XDG_DATA_HOME=shared, **PAINTER_ENV["cpu"])
    e.pop("XDG_CACHE_HOME", None)
    p = subprocess.Popen([NODE, CLI, "dev", "--entry", os.path.join(HERE, "app", "launches.tsx"), "--css", os.path.join(HERE, "app", "app.css"),
                          "--size", "400x300"], cwd=d, env=e,
                         stdout=subprocess.DEVNULL, stderr=open(os.path.join(d, "app.err"), "w"))
    try:
        got = lambda: [json.loads(l)["launch"] for l in open(out) if '"launch"' in l] if os.path.exists(out) else []
        wait_for(lambda: got() or p.poll() is not None, 60, 0.05)
        check("launches.first.dev", got() == [{"kind": "activate"}] and owner_pid(ID + ".Devel") == p.pid,
              {"launches": got(), "owner_pid": owner_pid(ID + ".Devel"), "pid": p.pid,
               "stderr": open(os.path.join(d, "app.err"), errors="replace").read()[-300:]})
        found = [json.loads(l).get("folders") for l in open(out) if '"evaluated"' in l][:1]
        own = {"data": os.path.join(shared, ID + ".Devel", "data"), "cache": os.path.join(home, ".cache", ID + ".Devel", "cache")}
        check("launches.first.dev-folders", bool(found) and {k: found[0].get(k) for k in own} == own, {"found": found, "expected": own})
    finally:
        p.terminate()
        try:
            p.wait(5)
        except subprocess.TimeoutExpired:
            p.kill()


def exec_line(work):
    """T558: the app started by its desktop entry's Exec line (`kit-react service-files`), as a
    launcher that does not use the bus runs it, with the paths it opens in place of `%F`: none is
    an activate, one or two are one open of them all, a kind the app does not declare is refused
    with no window, running or not."""
    app, out = os.path.join(work, "exec-app"), os.path.join(work, "exec-files")
    os.makedirs(app)
    with open(os.path.join(app, "package.json"), "w") as f:
        json.dump({"name": "launches-exec", "private": True, "kit": PLAIN}, f)
    a, b_, note = (os.path.join(work, "exec", n) for n in ("a", "b", "note.txt"))
    os.makedirs(a)
    os.makedirs(b_)
    with open(note, "w") as f:
        f.write("x")
    made = subprocess.run([NODE, CLI, "service-files", "--installed", app, "--bundle", BUNDLE, "--launcher", CLI, "--out", out],
                          cwd=app, capture_output=True, text=True, timeout=20)
    entry = open(os.path.join(out, "applications", ID + ".desktop")).read() if made.returncode == 0 else ""
    line = next((l[5:] for l in entry.splitlines() if l.startswith("Exec=")), "")
    check("launches.exec.entry", line.endswith(" --files %F") and f"MimeType={OPENS[0]};" in entry, {"exec": line, "said": made.stderr[-200:]})
    if not line.endswith(" --files %F"):
        return
    launches_out = os.path.join(app, "launches.jsonl")

    def run(*paths, wait=True):
        """The Exec line with `paths` for %F, run as a launcher runs it (its program, the launcher,
        by Node): a Popen, or its end when `wait`."""
        argv = [NODE] + [t for tok in line.split() for t in (paths if tok == "%F" else (tok,))]
        e = env(LAUNCHES_OUT=launches_out, **PAINTER_ENV["cpu"])
        if wait:
            p = subprocess.run(argv, cwd=work, env=e, capture_output=True, text=True, timeout=20)
            return p.returncode, p.stderr.strip()
        return subprocess.Popen(argv, cwd=work, env=e, stdout=subprocess.DEVNULL, stderr=open(os.path.join(app, "app.err"), "a"))

    def launches():
        try:
            return [json.loads(l)["launch"] for l in open(launches_out) if '"launch"' in l]
        except OSError:
            return []

    wait_for(lambda: owner_pid() is None, 10, 0.05)
    # Not running: a kind it does not declare starts nothing.
    if os.path.exists(launches_out):
        os.remove(launches_out)
    code, said = run(note)
    # None of the app's code ran: its bundle writes `evaluated` as it is evaluated.
    evaluated = os.path.exists(launches_out) and '"evaluated"' in open(launches_out).read()
    check("launches.exec.refused-cold", code == 1 and "is a file, which this app does not open" in said and owner_pid() is None and not evaluated,
          {"status": code, "said": said[-300:], "owner_pid": owner_pid(), "evaluated": evaluated})
    p = run(wait=False)
    try:
        wait_for(lambda: owner_pid() == p.pid, 30, 0.05)
        wait_for(lambda: len(launches()) >= 1, 10, 0.01)
        check("launches.exec.none", launches() == [{"kind": "activate"}], {"launches": launches()})
        c1, s1 = run(a)
        c2, s2 = run(a, b_)
        wait_for(lambda: len(launches()) >= 3, 10, 0.01)
        check("launches.exec.one-and-two", c1 == 0 and c2 == 0 and launches()[1:] == [{"kind": "open", "paths": [a]}, {"kind": "open", "paths": [a, b_]}],
              {"one": [c1, s1[-200:]], "two": [c2, s2[-200:]], "launches": launches()[1:]})
        c3, s3 = run(a, note)
        time.sleep(0.3)
        check("launches.exec.refused-running", c3 == 1 and "is a file, which this app does not open" in s3 and len(launches()) == 3,
              {"status": c3, "said": s3[-300:], "launches": launches()[3:]})
    finally:
        p.terminate()
        try:
            p.wait(5)
        except subprocess.TimeoutExpired:
            p.kill()
    wait_for(lambda: owner_pid() is None, 10, 0.05)
    pause()
    # Not running, two folders: the start's first launch is the open of both, not an activate.
    os.remove(launches_out)
    q = run(a, b_, wait=False)
    try:
        wait_for(lambda: len(launches()) >= 1, 30, 0.01)
        time.sleep(0.3)
        check("launches.exec.two-cold", launches() == [{"kind": "open", "paths": [a, b_]}], {"launches": launches(), "alive": q.poll() is None})
    finally:
        q.terminate()
        try:
            q.wait(5)
        except subprocess.TimeoutExpired:
            q.kill()
    wait_for(lambda: owner_pid() is None, 10, 0.05)


def kept_release(work):
    s = Started(work, "kept-release", KEPT, args=["--windowless"])
    try:
        owned = wait_for(lambda: owner_pid() == s.p.pid, 30, 0.05)
        time.sleep(0.5)
        rounds, problems = [], []
        gaps = list(RELEASE_GAPS_S)
        tries = 0
        while gaps and tries < RELEASE_TRIES and s.alive():
            tries += 1
            shown = len(s.events("shown"))
            code, said = gdbus("Activate", "{}")
            if not wait_for(lambda: len(s.events("shown")) > shown, 10, 0.005) or not wait_for(lambda: window_rect(s.p.pid), 5, 0.01):
                problems.append(f"no window on Activate: {[code, said]}")
                break
            time.sleep(0.2)
            opened = s.events("shown")[-1]["release"]
            sway_close(s.p.pid)
            wait_for(lambda: window_rect(s.p.pid) is None, 5, 0.005)
            time.sleep(gaps[0])
            launches = len(s.events("launch"))
            code, said = gdbus("Activate", "{}")
            if not wait_for(lambda: len(s.events("launch")) > launches, 5, 0.005):
                problems.append(f"the Activate did not reach the app: {[code, said]}")
                break
            arrived = s.events("launch")[-1]
            r = arrived["release"]
            gap = arrived["at"] - r["armedAt"]
            kind = "before" if gap < RELEASE_AFTER_MS - RELEASE_SURE_MS else "after" if gap > RELEASE_AFTER_MS + RELEASE_SURE_MS else "between"
            ran, held = r["ran"] - opened["ran"], r["held"] - opened["held"]
            rounds.append({"gap_s": gaps[0], "armed_to_launch_ms": gap, "kind": kind, "ran": ran, "held": held, "collect_ms": r["ms"]})
            if kind == "before" and (ran, held) != (0, 1):
                problems.append(f"a launch {gap} ms after the release's arming: {ran} ran, {held} held")
            if kind == "after" and (ran, held) != (1, 0):
                problems.append(f"a launch {gap} ms after the release's arming: {ran} ran, {held} held")
            if kind != "between":
                gaps.pop(0)
            wait_for(lambda: window_rect(s.p.pid), 5, 0.01)
            time.sleep(0.2)
            sway_close(s.p.pid)
            wait_for(lambda: window_rect(s.p.pid) is None, 5, 0.005)
            time.sleep(0.3)
        notes = [e["release"] for e in s.events() if "release" in e]
        sighted = sorted({(n["gc"], n["contextGc"]) for n in notes})
        open_ran = [e["release"]["ran"] - prev["release"]["ran"] for prev, e in zip(s.events("launch"), s.events("shown")) if "release" in prev and "release" in e]
        check("launches.kept-release", bool(owned) and not problems and not gaps and sighted == [("undefined", "undefined")]
              and not any(open_ran), {"worst_collect_ms": max([r["collect_ms"] for r in rounds] or [0]), "rounds": rounds, "unjudged_gaps_s": gaps, "gc_seen": sighted, "ran_while_opening": open_ran,
                                      "problems": problems[:3], "stderr": s.stderr()[-400:] if problems else None})
    finally:
        s.stop()


def activated(work):
    """Started by the bus for a call to its name (the image's way, without systemd here): the
    bus holds the call until the app owns its name, and the app is given it."""
    d = os.path.join(work, "activated")
    os.makedirs(d, exist_ok=True)
    with open(os.path.join(d, "package.json"), "w") as f:
        json.dump({"name": "launches-activated", "private": True, "kit": {**KEPT, "size": DECLARED_SIZE}}, f)
    out = os.path.join(d, "launches.jsonl")
    script = os.path.join(d, "start.sh")
    with open(script, "w") as f:
        f.write("#!/bin/sh\n")
        for k in ("WAYLAND_DISPLAY", "XDG_RUNTIME_DIR", "DBUS_SESSION_BUS_ADDRESS", "PATH", "HOME"):
            f.write(f"export {k}='{os.environ.get(k, '')}'\n")
        f.write(f"export LAUNCHES_OUT='{out}' RUNE_CPU_FIRST=only\nunset KIT_NEW_INSTANCE\ncd '{d}'\n")
        f.write(f"exec '{NODE}' '{CLI}' start --bundle '{BUNDLE}' --windowless 2>'{d}/app.err'\n")
    os.chmod(script, 0o755)
    services = os.path.join(os.environ["XDG_RUNTIME_DIR"], "dbus-1", "services")
    os.makedirs(services, exist_ok=True)
    service = os.path.join(services, ID + ".service")
    with open(service, "w") as f:
        f.write(f"[D-BUS Service]\nName={ID}\nExec={script}\n")
    subprocess.run(["gdbus", "call", "--session", "--dest", "org.freedesktop.DBus", "--object-path", "/org/freedesktop/DBus",
                    "--method", "org.freedesktop.DBus.ReloadConfig"], capture_output=True, timeout=10)
    pid = None
    try:
        t = time.monotonic()
        code, said = gdbus("Activate", "{}")
        ms = round((time.monotonic() - t) * 1000)
        pid = owner_pid()
        window = wait_for(lambda: pid and window_rect(pid), 10, 0.02)
        launches = wait_for(lambda: [json.loads(l)["launch"] for l in open(out) if '"launch"' in l] if os.path.exists(out) else None, 5, 0.02)
        err = open(os.path.join(d, "app.err"), errors="replace").read()[-600:] if os.path.exists(os.path.join(d, "app.err")) else None
        check("launches.activated", code == 0 and bool(pid) and bool(window) and launches == [{"kind": "activate"}],
              {"call": [code, said[-200:]], "call_ms": ms, "owner_pid": pid, "window": window, "launches": launches, "stderr": None if window else err})
        size = [window["width"], window["height"]] if window else None
        check("launches.activated.declared-size", size == DECLARED_SIZE, {"window": size, "declared": DECLARED_SIZE})
    finally:
        os.remove(service)
        if pid:
            try:
                os.kill(pid, 15)
            except OSError:
                pass
            wait_for(lambda: owner_pid() is None, 5, 0.05)


def bus_connection():
    """A connection to the session bus, authenticated and named, for a call gdbus would not send
    (one of the wrong signature: gdbus parses its arguments by the method's introspection)."""
    return named_connection()[0]


def named_connection():
    """The same, with the unique name the bus gave it."""
    path = os.environ["DBUS_SESSION_BUS_ADDRESS"].split("unix:path=", 1)[1].split(",")[0]
    s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    s.connect(path)
    s.sendall(b"\0AUTH EXTERNAL " + str(os.getuid()).encode().hex().encode() + b"\r\n")
    s.recv(256)
    s.sendall(b"BEGIN\r\n")
    raw_call(s, 1, "org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus", "Hello")
    s.settimeout(2)
    return s, re.search(rb":[0-9]+[.][0-9]+", s.recv(4096)).group().decode()


def raw_method(dest, path, member, sig="", body=b""):
    """A call of the application interface, sent as given (gdbus would refuse a wrong signature or
    a method its introspection lacks): what came back, as bytes (an error's name in it)."""
    s = bus_connection()
    try:
        raw_call(s, 2, dest, path, "org.freedesktop.Application", member, sig, body)
        s.settimeout(0.5)
        said, end = b"", time.monotonic() + 30
        while time.monotonic() < end and b"Error." not in said and b"Launch." not in said:
            try:
                chunk = s.recv(4096)
            except socket.timeout:
                continue
            if not chunk:
                break
            said += chunk
        return said
    finally:
        s.close()


# How long a start by the bus whose calls were all refused stays after the first: QUIET_FOR
# (crates/backend-rune/src/bus.rs), 10 s, set shorter here through the checks' build's hook
# (KIT_QUIET_FOR_MS, the `test-hooks` feature; tests/ci/suite.sh builds the module with it).
QUIET_MS = 2000
# The same for the starts whose ends a burst of valid calls is sent across.
EDGE_QUIET_MS = 300
# Where those bursts start, after the refused call's answer.
EDGE_OFFSETS_MS = (280, 300, 320, 350)
# How long the ending of the held start waits between its gate and its name's release.
HOLD_MS = 1500
# The quiet time of the starts whose first launch is taken late, or whose quiet end a late call
# meets (T584).
TAKEN_QUIET_MS = 500
NO_HOOKS = "the native module was built without the checks' hooks (KIT_ADDON_FEATURES=test-hooks crates/node-host/build-addon.sh)"


def an_account(work, name):
    """An account's folder: `account/files` is its Files, with `Work` in it and `out`, a link out of
    it; beside it `outside`, with `back`, a link into Files; and `linked`, a link to `account`."""
    base = os.path.join(os.path.realpath(work), name)
    os.makedirs(os.path.join(base, "account", "files", "Work"))
    os.makedirs(os.path.join(base, "outside"))
    os.symlink(os.path.join(base, "outside"), os.path.join(base, "account", "files", "out"))
    os.symlink(os.path.join(base, "account", "files", "Work"), os.path.join(base, "outside", "back"))
    os.symlink(os.path.join(base, "account"), os.path.join(base, "linked"))
    return base


NOT_IN_HOME = "this app opens only what is in Files"


def within(work):
    """T630: an app that opens only what is in Files."""
    base = an_account(work, "within-paths")
    wait_for(lambda: owner_pid() is None, 10, 0.05)
    pause()
    home = {"HOME": f"{base}/linked"}
    s = Started(work, "within", {**KEPT, "opensWithin": "home"}, args=["--windowless"], extra=home)
    other = None
    # Each outside Files: by its text, or by where it leads.
    outside = [("folder", "outside"), ("not-there", "outside/none"), ("account", "account"), ("link-out", "linked/files/out"),
               ("link-in", "outside/back"), ("dotdot", "linked/files/../../outside")]

    def refusals(state):
        """Every path outside refused on the bus, in the same words, none of them given to the app."""
        before = len(s.launches())
        for label, path in outside:
            code, said = gdbus("Open", f"['file://{base}/{path}']", "{}")
            check(f"launches.within.{state}.{label}", code != 0 and "com.rougeos.Launch.NotInHome" in said and NOT_IN_HOME in said and base not in said,
                  {"status": code, "said": said[-200:]})
        # One path in Files and one outside: the whole open refused.
        code, said = gdbus("Open", f"['file://{base}/linked/files/Work', 'file://{base}/outside']", "{}")
        time.sleep(0.3)
        check(f"launches.within.{state}.one-of-two", code != 0 and "com.rougeos.Launch.NotInHome" in said and s.launches()[before:] == [],
              {"status": code, "said": said[-200:], "launches": s.launches()[before:]})

    try:
        owned = wait_for(lambda: owner_pid() == s.p.pid, 30, 0.05)
        refusals("windowless")
        check("launches.within.windowless.no-window", bool(owned) and s.alive() and window_rect(s.p.pid) is None and s.launches() == [],
              {"owned": bool(owned), "alive": s.alive(), "window": window_rect(s.p.pid), "launches": s.launches(), "stderr": None if owned else s.stderr()})
        pause()

        # Files and a folder in it, by the link the account is reached through and by where it leads.
        paths = [f"{base}/{p}" for p in ("linked/files", "linked/files/Work", "account/files/Work")]
        said = [gdbus("Open", f"['file://{p}']", "{}") for p in paths]
        s.wait_launches(3)
        window = wait_for(lambda: window_rect(s.p.pid), 10, 0.02)
        check("launches.within.opened", all(c == 0 for c, _ in said) and bool(window) and s.launches() == [{"kind": "open", "paths": [p]} for p in paths],
              {"calls": [[c, t[-160:]] for c, t in said], "window": window, "launches": s.launches()})
        code, text = gdbus("Open", f"['file://{base}/linked/files/none']", "{}")
        check("launches.within.in-home-not-there", code != 0 and "com.rougeos.Launch.Unreadable" in text, {"status": code, "said": text[-200:]})
        # Another window in front of the app's: it stays there.
        other = Started(work, "within-other", PLAIN, extra={"KIT_NEW_INSTANCE": "test"})
        wait_for(lambda: window_rect(other.p.pid), 20, 0.05)
        in_front = wait_for(lambda: focused_pid() == other.p.pid, 5, 0.05)
        pause()
        refusals("window")
        check("launches.within.window.stays-behind", s.alive() and window_rect(s.p.pid) is not None and bool(in_front) and focused_pid() == other.p.pid
              and len(s.launches()) == 3,
              {"alive": s.alive(), "window": window_rect(s.p.pid), "app": s.p.pid, "other": other.p.pid, "other_in_front_before": bool(in_front),
               "focused_after": focused_pid(), "launches": s.launches()[3:]})

        # From the command line: each refused in one line, nothing sent; a folder in Files handed over.
        for label, path in outside:
            code, text = s.again("--open", f"{base}/{path}", extra=home)
            check(f"launches.within.line.{label}", code == 1 and NOT_IN_HOME in text and base not in text and len(text.splitlines()) == 1,
                  {"status": code, "said": text[-300:]})
        time.sleep(0.3)
        check("launches.within.line.none-sent", len(s.launches()) == 3 and focused_pid() == other.p.pid, {"launches": s.launches()[3:], "focused": focused_pid(), "other": other.p.pid})
        pause()
        code, text = s.again("--open", f"{base}/linked/files/Work", extra=home)
        s.wait_launches(4)
        check("launches.within.line-opened", code == 0 and s.launches()[3:] == [{"kind": "open", "paths": [f"{base}/linked/files/Work"]}],
              {"status": code, "said": text[-300:], "launches": s.launches()[3:]})
        # The app's log says why, and no line of it names a path.
        lines = s.stderr_all().splitlines()
        check("launches.within.log", any("was refused" in l and NOT_IN_HOME in l for l in lines) and not any(base in l for l in lines),
              {"refusals": [l[-200:] for l in lines if NOT_IN_HOME in l][:3], "with_the_path": [l[-300:] for l in lines if base in l][:3]})
    finally:
        if other:
            other.stop()
        s.stop()


def from_bus(work):
    """Started by the bus with `--from-bus`, as the image's unit starts an app (T558, step 4): the
    call the bus holds is the app's first launch, and the start waits for it before any of the
    app's code runs. Once a call has come only its outcome decides. A refused one answers the
    error, shows nothing and evaluates no bundle, and the start stays QUIET_FOR (QUIET_MS here), serving its name:
    a call taken meanwhile is its first launch, and with none it ends, status 0 (a kept app goes on
    windowless instead, T584). The quiet time is counted from the first refused call. An accepted
    one opens; a start with no call (one of its unit by hand, or by the bus for a message that is no
    launch) opens nothing and waits the same way.

    The quiet end is read last, with a quiet time of QUIET_MS; then bursts of valid calls are sent
    across the end of starts whose quiet time is EDGE_QUIET_MS (T579's ending: no call is taken
    once the end is decided; one routed before the release is answered `Ending`)."""
    base = os.path.join(work, "from-bus-paths")
    os.makedirs(os.path.join(base, "folder"), exist_ok=True)
    os.makedirs(os.path.join(base, "other"), exist_ok=True)
    note = os.path.join(base, "note.txt")
    with open(note, "w") as f:
        f.write("a note\n")
    services = os.path.join(os.environ["XDG_RUNTIME_DIR"], "dbus-1", "services")
    os.makedirs(services, exist_ok=True)

    class App:
        """An app the bus starts: its folder, its start script (each start counted, each status
        written), its service file."""
        def __init__(self, app_id, name, quiet_ms=None, hold_ms=None, extra=None, is_kept=False, kit=None):
            self.id, self.path = app_id, "/" + app_id.replace(".", "/")
            self.dir = os.path.join(work, name)
            os.makedirs(self.dir, exist_ok=True)
            with open(os.path.join(self.dir, "package.json"), "w") as f:
                json.dump({"name": "launches-" + name, "private": True, "kit": {**(KEPT if is_kept else PLAIN), **(kit or {}), "id": app_id}}, f)
            self.out, self.err = os.path.join(self.dir, "launches.jsonl"), os.path.join(self.dir, "app.err")
            self.starts, self.status = os.path.join(self.dir, "starts"), os.path.join(self.dir, "status")
            self.script = os.path.join(self.dir, "start.sh")
            with open(self.script, "w") as f:
                f.write("#!/bin/sh\n")
                for k in ("WAYLAND_DISPLAY", "XDG_RUNTIME_DIR", "DBUS_SESSION_BUS_ADDRESS", "PATH", "HOME"):
                    f.write(f"export {k}='{os.environ.get(k, '')}'\n")
                f.write(f"export LAUNCHES_OUT='{self.out}' RUNE_CPU_FIRST=only KIT_TRACE_LAUNCH=1\nunset KIT_NEW_INSTANCE\ncd '{self.dir}'\n")
                if quiet_ms is not None:
                    f.write(f"export KIT_QUIET_FOR_MS={quiet_ms}\n")
                if hold_ms is not None:
                    f.write(f"export KIT_HOLD_BEFORE_RELEASE_MS={hold_ms}\n")
                for k, v in (extra or {}).items():
                    f.write(f"export {k}='{v}'\n")
                f.write(f"echo start >> '{self.starts}'\n")
                windowless = " --windowless" if is_kept else ""
                f.write(f"'{NODE}' '{CLI}' start --bundle '{BUNDLE}' --size 400x300{windowless} --from-bus 2>>'{self.err}'\n")
                f.write(f"echo $? >> '{self.status}'\n")
            os.chmod(self.script, 0o755)
            self.service = os.path.join(services, app_id + ".service")
            with open(self.service, "w") as f:
                f.write(f"[D-BUS Service]\nName={app_id}\nExec={self.script}\n")

        def call(self, member, *args):
            p = subprocess.run(["gdbus", "call", "--session", "--dest", self.id, "--object-path", self.path, "--method",
                                f"org.freedesktop.Application.{member}", *args], capture_output=True, text=True, timeout=40)
            return p.returncode, (p.stdout + p.stderr).strip()

        def call_later(self, member, *args):
            return subprocess.Popen(["gdbus", "call", "--session", "--dest", self.id, "--object-path", self.path, "--method",
                                     f"org.freedesktop.Application.{member}", *args], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)

        def owner(self):
            return owner_pid(self.id)

        def events(self):
            try:
                return [json.loads(l) for l in open(self.out) if l.strip()]
            except (OSError, ValueError):  # not written yet, or half a line
                return []

        def launches(self):
            return [e["launch"] for e in self.events() if e.get("event") == "launch"]

        def lines(self, f):
            try:
                return [l.strip() for l in open(f) if l.strip()]
            except OSError:
                return []

        def first_calls(self):
            try:
                return [json.loads(l) for l in open(self.err, errors="replace") if '"first-call"' in l]
            except (OSError, ValueError):  # not written yet, or half a line
                return []

        def stop(self):
            pid = self.owner()
            if pid:
                try:
                    os.kill(pid, 15)
                except OSError:
                    pass
            wait_for(lambda: self.owner() is None, 5, 0.05)

    quiet = App(ID + "Quiet", "from-bus-quiet", QUIET_MS)
    edge = App(ID + "Edge", "from-bus-edge", EDGE_QUIET_MS)
    held = App(ID + "Held", "from-bus-held", EDGE_QUIET_MS, HOLD_MS, {"KIT_TRACE_WINDOW": "1"})
    panics = App(ID + "Panics", "from-bus-panics", extra={"KIT_TEST_PANIC_IN_CALL": "1"})
    kept = App(ID + "Kept", "from-bus-kept", QUIET_MS, is_kept=True)
    # Its own, so that the checks of `quiet` below read only their own starts and statuses.
    unseen = App(ID + "Unseen", "from-bus-unseen", QUIET_MS)
    # Its first call an open whose path the checks' hook makes slow to read (KIT_TEST_SLOW_STAT_MS).
    slow_first = App(ID + "SlowFirst", "from-bus-slow-first", QUIET_MS, extra={"KIT_TEST_SLOW_STAT_MS": str(SLOW_STAT_MS)})
    # A launch taken while the start's first call, a slow open, is judged, its outcome noted only
    # once that open is refused (KIT_TEST_TAKEN_AFTER=refused; the quiet time the real one), or
    # only once the start's end is decided (=ended, a quiet time of TAKEN_QUIET_MS): T584.
    taken_refused = App(ID + "TakenRefused", "from-bus-taken-refused", extra={"KIT_TEST_SLOW_STAT_MS": str(SLOW_STAT_MS), "KIT_TEST_TAKEN_AFTER": "refused"})
    taken_ended = App(ID + "TakenEnded", "from-bus-taken-ended", TAKEN_QUIET_MS, extra={"KIT_TEST_SLOW_STAT_MS": str(SLOW_STAT_MS), "KIT_TEST_TAKEN_AFTER": "ended"})
    # Its serving thread ends as it begins (KIT_TEST_SERVING_ENDS).
    gone_early = App(ID + "GoneEarly", "from-bus-gone-early", QUIET_MS, extra={"KIT_TEST_SERVING_ENDS": "1"})
    # A call let in once its quiet time has run out (KIT_TEST_LATE_CALL).
    late = App(ID + "Late", "from-bus-late", TAKEN_QUIET_MS, extra={"KIT_TEST_LATE_CALL": "1"})
    late_kept = App(ID + "LateKept", "from-bus-late-kept", TAKEN_QUIET_MS, extra={"KIT_TEST_LATE_CALL": "1"}, is_kept=True)
    # Kept, its serving thread gone: within its first wait with no call, and by a panic in a call.
    kept_gone_early = App(ID + "KeptGoneEarly", "from-bus-kept-gone-early", QUIET_MS, extra={"KIT_TEST_SERVING_ENDS": "1"}, is_kept=True)
    kept_panics = App(ID + "KeptPanics", "from-bus-kept-panics", extra={"KIT_TEST_PANIC_IN_CALL": "1"}, is_kept=True)
    # An app that opens only what is in Files (T630).
    account = an_account(work, "from-bus-within-paths")
    in_home = App(ID + "InHome", "from-bus-in-home", extra={"HOME": f"{account}/linked"}, kit={"opensWithin": "home"})
    # The one app that may declare links, by its id (declaration.mjs, LINK_SCHEMES): T646.
    settings = App("com.rougeos.Settings", "from-bus-link", QUIET_MS, kit={"links": ["rouge-settings"], "opens": []})
    # The one app that shows other apps' dialogs, by its id (T935). A quiet time that no check waits for.
    files = App("com.rougeos.Files", "from-bus-dialog", 60_000, is_kept=True)
    app = App(ID, "from-bus")

    def reload_services():
        subprocess.run(["gdbus", "call", "--session", "--dest", "org.freedesktop.DBus", "--object-path", "/org/freedesktop/DBus",
                        "--method", "org.freedesktop.DBus.ReloadConfig"], capture_output=True, timeout=10)

    reload_services()

    try:
        # Refused calls, then a valid one, to a stopped app: one process serves them all (one
        # start, nothing evaluated), and the valid one is its one launch. A call of the wrong
        # signature and one of a method the interface lacks are refusals like the others.
        said = [app.call("Open", f"['file://{note}']", "{}")]
        pid = app.owner()
        said.append((None, raw_method(app.id, app.path, "Open", "i", struct.pack("<i", 1)).decode("latin-1")))
        said.append((None, raw_method(app.id, app.path, "Nope").decode("latin-1")))
        for _ in range(3):
            time.sleep(0.15)
            said.append(app.call("Open", f"['file://{base}/gone']", "{}"))
        before_valid = (app.events(), app.lines(app.starts), app.owner())
        time.sleep(0.15)
        code, ok = app.call("Open", f"['file://{base}/folder']", "{}")
        window = wait_for(lambda: pid and window_rect(pid), 10, 0.02)
        wait_for(lambda: app.launches(), 5, 0.02)
        time.sleep(0.5)
        fc = app.first_calls()[-1:]
        refused_ok = (said[0][0] != 0 and "KindNotOpened" in said[0][1] and "InvalidArgs" in said[1][1] and "UnknownMethod" in said[2][1]
                      and all(c != 0 and "Unreadable" in t for c, t in said[3:]))
        check("launches.from-bus.refused-then-taken", refused_ok and before_valid == ([], ["start"], pid) and code == 0 and bool(window)
              and app.launches() == [{"kind": "open", "paths": [f"{base}/folder"]}] and app.lines(app.starts) == ["start"] and app.owner() == pid
              and bool(fc) and fc[0].get("outcome") == "Taken" and fc[0].get("refused") == 6,
              {"refused": [[c, t[-160:]] for c, t in said], "before_valid": before_valid, "call": [code, ok[-200:]], "window": window,
               "launches": app.launches(), "starts": app.lines(app.starts), "owner": [pid, app.owner()], "first_call": fc})
        app.stop()

        # Links (T646): four that are refused and one to no page, which the app never hears of, then a good
        # one, to an app that is not running; the same to it running.
        first, second = "rouge-settings:apps.defaults?kind=application/pdf", "ROUGE-SETTINGS:apps.defaults"
        refused = [("BadLink", f"['{first} x']"), ("BadLink", f"['{first}', '{second}']"),
                   ("OpensNothing", "['https://example.com/']"), ("OpensNothing", f"['file://{base}/folder']")]
        seen = []
        for link in (first, second):
            for name, uris in refused:
                code, said = settings.call("Open", uris, "{}")
                seen.append((code != 0 and f"com.rougeos.Launch.{name}" in said) or [uris, code, said[-160:]])
            code, said = settings.call("Open", "['rouge-settings:accounts']", "{}")
            seen.append(code == 0 or ["no page", code, said[-160:]])
            known = len(settings.launches())
            code, said = settings.call("Open", f"['{link}']", "{}")
            wait_for(lambda: len(settings.launches()) > known, 10, 0.02)
            seen.append(code == 0 or [link, code, said[-160:]])
            pause()
        check("launches.from-bus.link", all(s is True for s in seen) and settings.launches() == [{"kind": "link", "uri": u} for u in (first, second)]
              and settings.lines(settings.starts) == ["start"],
              {"calls": seen, "launches": settings.launches(), "starts": settings.lines(settings.starts), "stderr": settings.lines(settings.err)[-5:]})
        settings.stop()

        # A link waits for no file: it is taken while an open is judged whose folder is slow to read, and
        # another open of files is still answered Busy. The same id again, now with folders it opens.
        judging = App("com.rougeos.Settings", "from-bus-link-judged", QUIET_MS, extra={"KIT_TEST_SLOW_STAT_MS": str(SLOW_STAT_MS)},
                      kit={"links": ["rouge-settings"], "opens": ["inode/directory"]})
        reload_services()
        slow_link = os.path.join(base, "kit-slow-link")
        os.makedirs(slow_link, exist_ok=True)
        pending = judging.call_later("Open", f"['file://{slow_link}']", "{}")
        is_deferred = wait_for(lambda: any('"what":"deferred"' in l for l in judging.lines(judging.err)), 20, 0.01)
        code, said = judging.call("Open", f"['{first}']", "{}")
        file_code, file_said = judging.call("Open", f"['file://{base}/folder']", "{}")
        is_pending = pending.poll() is None
        try:
            open_out, _ = pending.communicate(timeout=15)
        except subprocess.TimeoutExpired:
            pending.kill()
            open_out, _ = pending.communicate()
        wait_for(lambda: len(judging.launches()) >= 2, 5, 0.02)
        check("launches.from-bus.link-while-judged", bool(is_deferred) and is_pending and code == 0 and file_code != 0 and "com.rougeos.Launch.Busy" in file_said
              and pending.returncode == 0 and judging.launches() == [{"kind": "link", "uri": first}, {"kind": "open", "paths": [slow_link]}],
              {"deferred": bool(is_deferred), "pending": is_pending, "link": [code, said[-160:]], "file": [file_code, file_said[-160:]],
               "open": [pending.returncode, open_out.strip()[-160:]], "launches": judging.launches()})
        judging.stop()

        # A request for a dialog is no launch: a start whose first launch was refused goes on with it at once,
        # without a window. Stopped before its code serves requests, it gives this one back,
        # and says the same to the question.
        service = subprocess.Popen(["python3", os.path.join(KIT, "packages", "apps", "test", "standIn.py"), "service"],
                                   stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
        try:
            tell = lambda line: (service.stdin.write(json.dumps(line) + "\n"), service.stdin.flush())
            service.stdout.readline()
            tell({"owns": True})
            service.stdout.readline()
            code, said = files.call("Open", "['https://example.com/']", "{}")
            pid, before = files.owner(), files.events()
            tell({"n": 1, "member": "Alive", "args": "()"})
            went_on = wait_for(lambda: [e for e in files.events() if e.get("event") == "evaluated"], 20, 0.02)
            tell({"n": 2, "member": "Choose", "args": "('1', 'open', @a{sv} {})"})
            time.sleep(0.5)
            has_window, is_same = bool(window_rect(pid)), files.owner() == pid
            files.stop()
            answers = sorted((json.loads(service.stdout.readline()) for _ in range(2)), key=lambda a: a["n"])
        finally:
            service.kill()
        errors = [a.get("error", "").removeprefix("com.rougeos.FileDialogs1.Error.") for a in answers]
        check("launches.from-bus.dialog", code != 0 and before == [] and bool(went_on) and is_same and not has_window and files.launches() == []
              and errors == ["Ending", "Ending"] and files.lines(files.starts) == ["start"],
              {"refused": said[-160:], "before": before, "went_on": bool(went_on), "window": has_window, "answers": answers,
               "starts": files.lines(files.starts), "stderr": files.lines(files.err)[-5:]})

        # An app that opens only what is in Files, not running (T630): two opens outside it, the
        # second a while after the first, are refused with no window and none of the app's code run,
        # half a second after the second either; then one in Home is its one launch. The app's whole
        # history is read at the end: nothing in it is older than that call.
        refused = in_home.call("Open", f"['file://{account}/outside']", "{}")
        pid = in_home.owner()
        time.sleep(0.3)
        again = in_home.call("Open", f"['file://{account}/linked/files/out']", "{}")
        time.sleep(0.5)
        before_valid = (in_home.events(), window_rect(pid) if pid else None)
        sent_at = time.time() * 1000
        code, ok = in_home.call("Open", f"['file://{account}/linked/files']", "{}")
        window = wait_for(lambda: pid and window_rect(pid), 10, 0.02)
        wait_for(lambda: in_home.launches(), 5, 0.02)
        time.sleep(0.5)
        history = in_home.events()
        check("launches.from-bus.not-in-home", all(c != 0 and "com.rougeos.Launch.NotInHome" in t and account not in t for c, t in (refused, again))
              and bool(pid) and before_valid == ([], None) and code == 0 and bool(window) and in_home.owner() == pid
              and in_home.launches() == [{"kind": "open", "paths": [f"{account}/linked/files"]}]
              and [e["event"] for e in history].count("evaluated") == 1 and all(e["at"] >= sent_at for e in history) and in_home.lines(in_home.starts) == ["start"],
              {"refused": [[c, t[-200:]] for c, t in (refused, again)], "before_valid": before_valid, "call": [code, ok[-200:]], "window": window,
               "launches": in_home.launches(), "history": [[e["event"], round(e["at"] - sent_at)] for e in history], "starts": in_home.lines(in_home.starts),
               "owner": [pid, in_home.owner()]})
        in_home.stop()

        # Two calls at once to a stopped app, one refused and one valid: the valid one is
        # answered 0 and is the one launch, whichever the start judges first.
        known, starts = len(app.launches()), len(app.lines(app.starts))
        a = app.call_later("Open", f"['file://{note}']", "{}")
        b = app.call_later("Open", f"['file://{base}/other']", "{}")
        a_said, b_said = a.communicate(timeout=40)[0], b.communicate(timeout=40)[0]
        wait_for(lambda: len(app.launches()) > known, 10, 0.02)
        time.sleep(0.5)
        check("launches.from-bus.two-at-once", a.returncode != 0 and "KindNotOpened" in a_said and b.returncode == 0
              and app.launches()[known:] == [{"kind": "open", "paths": [f"{base}/other"]}] and len(app.lines(app.starts)) == starts + 1,
              {"refused": [a.returncode, a_said[-200:]], "valid": [b.returncode, b_said[-200:]], "launches": app.launches()[known:],
               "starts": len(app.lines(app.starts)) - starts, "first_call": app.first_calls()[-1:]})
        app.stop()

        # An accepted open: the call is the app's one launch, and no second comes after it (an
        # activate, as a start with no call would act).
        known = len(app.launches())
        code, said = app.call("Open", f"['file://{base}/folder']", "{}")
        pid = app.owner()
        window = wait_for(lambda: pid and window_rect(pid), 10, 0.02)
        wait_for(lambda: len(app.launches()) > known, 5, 0.02)
        time.sleep(0.5)
        got = app.launches()[known:]
        check("launches.from-bus.accepted", code == 0 and bool(window) and got == [{"kind": "open", "paths": [f"{base}/folder"]}],
              {"call": [code, said[-200:]], "window": window, "launches": got, "first_call": app.first_calls()[-1:]})
        app.stop()

        # No call: the unit started by hand, or by the bus for a message that is no launch. An app
        # that is not kept opens nothing (T584): no window and no launch past the first wait
        # (FIRST_CALL_WITHIN, 250 ms), none of the app's code run; a launch that comes late, within
        # the quiet time, is still its first.
        known, evaluated = len(app.launches()), len([e for e in app.events() if e.get("event") == "evaluated"])
        p = subprocess.Popen([app.script], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        pid = wait_for(app.owner, 10, 0.02)
        time.sleep(1.0)
        before_call = {"window": bool(pid and window_rect(pid)), "launches": app.launches()[known:],
                       "app": [e for e in app.events() if e.get("event") == "evaluated"][evaluated:]}
        code, said = app.call("Open", f"['file://{base}/folder']", "{}")
        window = wait_for(lambda: pid and window_rect(pid), 10, 0.02)
        wait_for(lambda: len(app.launches()) > known, 5, 0.02)
        time.sleep(0.3)
        got = app.launches()[known:]
        fc = app.first_calls()[-1:]
        check("launches.from-bus.no-call-opens-nothing", bool(pid) and before_call == {"window": False, "launches": [], "app": []},
              {"owner": pid, "before_the_call": before_call})
        check("launches.from-bus.no-call-then-taken", code == 0 and bool(window) and got == [{"kind": "open", "paths": [f"{base}/folder"]}]
              and app.owner() == pid and bool(fc) and fc[0].get("outcome") == "Taken",
              {"call": [code, said[-200:]], "window": window, "launches": got, "first_call": fc})
        app.stop()
        try:
            p.wait(5)
        except subprocess.TimeoutExpired:
            p.kill()

        # The same start with no call, waited out (QUIET_MS here), whatever started it: by hand,
        # and by the bus for each of the three messages that are no launch, which the bus library
        # answers without our handler. Each serves its name, runs none of the app's code, shows
        # nothing, and ends, status 0.
        no_launch = {
            "by-hand": lambda: subprocess.Popen([unseen.script], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL),
            "ping": lambda: subprocess.run(["gdbus", "call", "--session", "--dest", unseen.id, "--object-path", "/", "--method",
                                            "org.freedesktop.DBus.Peer.Ping"], capture_output=True, text=True, timeout=40),
            "introspect": lambda: subprocess.run(["gdbus", "introspect", "--session", "--dest", unseen.id, "--object-path", unseen.path],
                                                 capture_output=True, text=True, timeout=40),
            "properties": lambda: subprocess.run(["gdbus", "call", "--session", "--dest", unseen.id, "--object-path", unseen.path, "--method",
                                                  "org.freedesktop.DBus.Properties.GetAll", "org.freedesktop.Application"], capture_output=True, text=True, timeout=40),
        }
        for label, send in no_launch.items():
            starts, statuses, events = len(unseen.lines(unseen.starts)), len(unseen.lines(unseen.status)), len(unseen.events())
            t = time.monotonic()
            sent = send()
            pid = wait_for(unseen.owner, 10, 0.02)
            time.sleep(0.6)
            window = bool(pid and window_rect(pid))
            ended = wait_for(lambda: len(unseen.lines(unseen.status)) > statuses, QUIET_MS / 1000 + 10, 0.02)
            ms = round((time.monotonic() - t) * 1000)
            fc = unseen.first_calls()[-1:]
            check(f"launches.from-bus.no-launch.{label}", bool(pid) and not window and bool(ended) and unseen.lines(unseen.status)[statuses:] == ["0"]
                  and len(unseen.lines(unseen.starts)) == starts + 1 and unseen.events()[events:] == [] and QUIET_MS <= ms <= QUIET_MS + 2500
                  and bool(fc) and fc[0].get("outcome") == "NoCall" and fc[0].get("refused") == 0,
                  {"owner": pid, "window": window, "start_to_end_ms": ms, "status": unseen.lines(unseen.status)[statuses:], "app": unseen.events()[events:],
                   "first_call": fc, "sent": getattr(sent, "returncode", "by hand")})
            if label == "by-hand":
                try:
                    sent.wait(5)
                except subprocess.TimeoutExpired:
                    sent.kill()
            unseen.stop()

        # The quiet time is counted from the first refused call: a second, 1.2 s on, does not move
        # the end (T584: else one client could keep a start from ever ending).
        statuses = len(unseen.lines(unseen.status))
        code1, said1 = unseen.call("Open", f"['file://{note}']", "{}")
        t = time.monotonic()
        time.sleep(1.2)
        code2, said2 = unseen.call("Open", f"['file://{note}']", "{}")
        ended = wait_for(lambda: len(unseen.lines(unseen.status)) > statuses, QUIET_MS / 1000 + 10, 0.01)
        ms = round((time.monotonic() - t) * 1000)
        fc = unseen.first_calls()[-1:]
        check("launches.from-bus.quiet-from-first", code1 != 0 and code2 != 0 and "KindNotOpened" in said2 and bool(ended)
              and QUIET_MS - 200 <= ms <= QUIET_MS + 1000 and bool(fc) and fc[0].get("refused") == 2 and fc[0].get("outcome") == "Refused",
              {"calls": [[code1, said1[-120:]], [code2, said2[-120:]]], "first_to_end_ms": ms, "first_call": fc})
        unseen.stop()

        # A kept app's start whose call was refused: at the end of its quiet time it goes on as a
        # start with none, windowless, its code run (T584). A start of it with no window from a
        # terminal, which meets that start during its quiet time and is told all is well, is then
        # true.
        code, said = kept.call("Open", f"['file://{note}']", "{}")
        stub = kept.owner()
        time.sleep(0.5)
        second = subprocess.run([NODE, CLI, "start", "--bundle", BUNDLE, "--windowless"], cwd=kept.dir, env=env(LAUNCHES_OUT=kept.out),
                                capture_output=True, text=True, timeout=30)
        during = [e for e in kept.events() if e.get("event") == "evaluated"]
        went_on = wait_for(lambda: [e for e in kept.events() if e.get("event") == "evaluated"], QUIET_MS / 1000 + 10, 0.02)
        time.sleep(0.5)
        fc = kept.first_calls()[-1:]
        check("launches.from-bus.kept-stub-goes-on", code != 0 and "KindNotOpened" in said and second.returncode == 0 and during == [] and bool(went_on)
              and kept.owner() == stub and kept.lines(kept.status) == [] and not window_rect(stub) and kept.launches() == []
              and bool(fc) and fc[0].get("outcome") == "Kept",
              {"refused": [code, said[-120:]], "windowless_start": [second.returncode, second.stderr[-200:]], "evaluated_during_quiet": during,
               "went_on": bool(went_on), "owner": [stub, kept.owner()], "status": kept.lines(kept.status), "launches": kept.launches(), "first_call": fc})
        kept.stop()

        # A refused open, the app not running. The bus starts it for the call, which is answered;
        # the start stays, with none of the app's code run, QUIET_MS from the refusal, not less, and
        # then ends, status 0, having evaluated nothing.
        called_at = time.monotonic()
        code, said = quiet.call("Open", f"['file://{note}']", "{}")
        answered_at = time.monotonic()
        quiet_pid = quiet.owner()
        check("launches.from-bus.refused", code != 0 and "KindNotOpened" in said and quiet_pid is not None and quiet.events() == [] and quiet.lines(quiet.status) == [],
              {"call": [code, said[-200:]], "owner": quiet_pid, "app": quiet.events(), "status": quiet.lines(quiet.status)})
        time.sleep(QUIET_MS / 2000)
        alive_before = quiet.owner() == quiet_pid
        wait_for(lambda: quiet.owner() is None, QUIET_MS / 1000 + 35, 0.01)
        gone_at = time.monotonic()
        wait_for(lambda: quiet.lines(quiet.status), 5, 0.05)
        fc = quiet.first_calls()[-1:]
        hooked = bool(fc) and fc[0].get("quiet_ms") == QUIET_MS
        # The quiet time on the app's own clock, which is exact: its trace's `quiet_from_ms` is when
        # the quiet time began (the refusal noted) and `decided_ms` when the end was decided, both
        # from the same instant (the name owned); the end is decided once the quiet time has passed
        # from its beginning, so the difference is never less than it. Not more than
        # QUIET_END_ROOM_MS over: the start's waking from its timed wait, on a loaded runner.
        # (Until 2026-12-23 this line compared the check's clock from the answer's return with the
        # app's from the refusal: 2001 to 2012 ms in the branch's green runs, 1999 in run
        # 51248683862, always within the answer's way back of the edge.)
        quiet_ms = fc[0]["decided_ms"] - fc[0]["quiet_from_ms"] if hooked and fc[0].get("quiet_from_ms") is not None else None
        check("launches.from-bus.quiet-end", hooked and alive_before and quiet_ms is not None and QUIET_MS <= quiet_ms <= QUIET_MS + QUIET_END_ROOM_MS
              and quiet.lines(quiet.status) == ["0"] and quiet.lines(quiet.starts) == ["start"] and quiet.events() == []
              and fc[0].get("outcome") == "Refused" and fc[0].get("refused") == 1,
              {"alive_before": alive_before, "quiet_from_to_decided_ms": quiet_ms, "status": quiet.lines(quiet.status), "starts": quiet.lines(quiet.starts),
               "app": quiet.events(), "first_call": fc, "hooks": None if hooked else NO_HOOKS})
        # What a person waits, on the check's clock: from the call sent to the name let go. Not
        # less than QUIET_MS, exactly (the refusal is noted after the call is sent, and the name
        # goes after the quiet time from it). Not more than QUIET_WAIT_ROOM_MS over, from the
        # answer's return: the release asked of the bus as the end is decided (RELEASE_WITHIN, 50
        # ms, on a runner that may be loaded), this check's polling (10 ms), and room for a
        # loaded runner, as before.
        since_call, after_answer = round((gone_at - called_at) * 1000), round((gone_at - answered_at) * 1000)
        check("launches.from-bus.quiet-end-waited", hooked and QUIET_MS <= since_call and after_answer <= QUIET_MS + QUIET_WAIT_ROOM_MS,
              {"call_to_gone_ms": since_call, "answer_to_gone_ms": after_answer, "hooks": None if hooked else NO_HOOKS})

        # Valid opens sent across the end, each to a folder of its own, 3 ms apart from an offset
        # around the end: no call hangs; one answered 0 is delivered exactly once, to the start
        # if it came before the end was decided (the start is then the app) or to the process
        # the bus starts after it; one answered `Ending` (routed before the release, read after
        # the end was decided) is delivered nowhere; one answered `NoReply` (unread at the exit:
        # a limit, opens.md) at most once; every start that ends, ends with 0.
        rounds, problems = [], []
        for offset in EDGE_OFFSETS_MS:
            known = len(edge.launches())
            code, said = edge.call("Open", f"['file://{note}']", "{}")
            t0 = time.monotonic()
            # Nine, so that with the refused call they are the ten a caller may send one process
            # in a second (MAX_PER_SECOND), whichever process takes them all.
            folders = [os.path.join(base, f"edge-{offset}-{i}") for i in range(PER_SECOND - 1)]
            for f in folders:
                os.makedirs(f, exist_ok=True)
            time.sleep(max(0, t0 + offset / 1000 - time.monotonic()))
            calls = []
            for f in folders:
                calls.append(edge.call_later("Open", f"['file://{f}']", "{}"))
                time.sleep(0.003)
            answers = [(c.communicate(timeout=40)[0], c.returncode) for c in calls]
            delivered = lambda: [p for l in edge.launches()[known:] if l["kind"] == "open" for p in l["paths"]]
            taken = {f for f, (_, rc) in zip(folders, answers) if rc == 0}
            # Each answered 0 is waited for: on a loaded machine one was delivered 314 ms after its
            # answer. Then the same half second as ever for what must not come: a second delivery,
            # or one of an open answered otherwise.
            wait_for(lambda: taken <= set(delivered()), 10, 0.05)
            time.sleep(0.5)
            got = delivered()
            kinds = []
            for f, (text, rc) in zip(folders, answers):
                n = got.count(f)
                kind = "taken" if rc == 0 else "ending" if "Launch.Ending" in text else "noreply" if "NoReply" in text else "other"
                kinds.append(kind)
                if (kind == "taken" and n != 1) or (kind == "ending" and n != 0) or (kind == "noreply" and n > 1) or kind == "other":
                    problems.append({"offset": offset, "folder": os.path.basename(f), "answer": [rc, text[-160:]], "delivered": n})
            statuses = edge.lines(edge.status)
            if code == 0 or "KindNotOpened" not in said or any(x != "0" for x in statuses):
                problems.append({"offset": offset, "refused": [code, said[-160:]], "statuses": statuses})
            fc = edge.first_calls()
            rounds.append({"offset_ms": offset, "answers": {k: kinds.count(k) for k in sorted(set(kinds))}, "starts": len(edge.lines(edge.starts)),
                           "first_call": [{k: c.get(k) for k in ("outcome", "decided_ms", "quiet_ms")} for c in fc[-2:]]})
            edge.stop()
        hooked = all(c.get("quiet_ms") == EDGE_QUIET_MS for c in edge.first_calls())
        check("launches.from-bus.across-the-quiet-end", hooked and not problems, {"rounds": rounds, "problems": problems[:4], "hooks": None if hooked else NO_HOOKS})

        # The window itself, made to last (KIT_HOLD_BEFORE_RELEASE_MS, the checks' hook): the end
        # decided, the gate shut, the name still held. Our launcher's open sent into it is
        # answered `Ending`; the launcher sends it again once the name is free, and the next
        # process (here the launcher itself, as no unit is in between) is given it, once; the
        # ending start exits 0. And the manager's stop, sent here the instant the gate has shut
        # (the hold's trace line, written by the serving thread as the gate wakes it): the
        # signals were caught before the gate shut, so it is the ending under way.
        folder = os.path.join(base, "held")
        os.makedirs(folder, exist_ok=True)
        code, said = held.call("Open", f"['file://{note}']", "{}")
        stub = held.owner()
        hold = wait_for(lambda: [l for l in held.lines(held.err) if '"what":"hold"' in l], 10, 0.002)
        stopped = bool(hold) and bool(stub)
        if stopped:
            os.kill(stub, signal.SIGTERM)
        launcher_err = os.path.join(held.dir, "launcher.err")
        with open(launcher_err, "w") as err:
            launcher = subprocess.Popen([NODE, CLI, "start", "--bundle", BUNDLE, "--size", "400x300", "--open", folder], cwd=held.dir,
                                        env=env(LAUNCHES_OUT=held.out, KIT_TRACE_LAUNCH="1", **PAINTER_ENV["cpu"]), stdout=subprocess.DEVNULL, stderr=err)
        try:
            wait_for(lambda: held.launches(), 15, 0.02)
            wait_for(lambda: held.lines(held.status), 10, 0.02)
            time.sleep(0.5)
            retries = [json.loads(l) for l in held.lines(launcher_err) if '"what":"retry"' in l]
            fc = held.first_calls()
            hooked = bool(hold) and bool(fc) and fc[-1].get("quiet_ms") == EDGE_QUIET_MS
            check("launches.from-bus.ending-retried", hooked and code != 0 and "KindNotOpened" in said and held.lines(held.status) == ["0"]
                  and fc[-1].get("outcome") == "Refused" and any(r.get("after") == "com.rougeos.Launch.Ending" for r in retries)
                  and held.launches() == [{"kind": "open", "paths": [folder]}] and launcher.poll() is None and held.owner() == launcher.pid
                  and held.lines(held.starts) == ["start"],
                  {"refused": [code, said[-160:]], "hold": hold[:1], "first_status": held.lines(held.status), "first_call": fc[-1:], "launcher_retries": retries,
                   "launches": held.launches(), "next_process": {"alive": launcher.poll() is None, "owns_the_name": held.owner() == launcher.pid},
                   "bus_starts": held.lines(held.starts), "launcher_said": None if retries else held.lines(launcher_err)[-5:], "hooks": None if hooked else NO_HOOKS})
            in_closing = [l for l in held.lines(held.err) if "signal-in-closing" in l]
            check("launches.from-bus.stop-at-the-gate", stopped and held.lines(held.status) == ["0"] and len(in_closing) == 1,
                  {"signalled": stopped, "first_status": held.lines(held.status), "traced": in_closing})
        finally:
            if launcher.poll() is None:
                launcher.terminate()
                try:
                    launcher.wait(5)
                except subprocess.TimeoutExpired:
                    launcher.kill()

        # A first call that is an open judged off the serving thread (T584, step 3), then an
        # activate while it is judged: the activate is taken, and it is the start's first launch;
        # the open is taken when its path is read.
        slow_path = os.path.join(base, "kit-slow-first")
        os.makedirs(slow_path, exist_ok=True)
        pending = slow_first.call_later("Open", f"['file://{slow_path}']", "{}")
        owned = wait_for(lambda: slow_first.owner(), 20, 0.02)
        time.sleep(0.3)
        t = time.monotonic()
        code, said = slow_first.call("Activate", "{}")
        activate_ms = round((time.monotonic() - t) * 1000)
        try:
            open_out, _ = pending.communicate(timeout=15)
        except subprocess.TimeoutExpired:
            pending.kill()
            open_out, _ = pending.communicate()
        wait_for(lambda: len(slow_first.launches()) >= 2, 5, 0.02)
        fc = slow_first.first_calls()
        check("launches.from-bus.slow-first-open-then-activate", bool(owned) and code == 0 and activate_ms < 1000 and pending.returncode == 0
              and slow_first.launches() == [{"kind": "activate"}, {"kind": "open", "paths": [slow_path]}]
              and slow_first.lines(slow_first.starts) == ["start"] and bool(fc) and fc[-1].get("outcome") == "Taken",
              {"activate": [code, said[-120:]], "activate_ms": activate_ms, "open": [pending.returncode, open_out.strip()[-200:]],
               "launches": slow_first.launches(), "starts": slow_first.lines(slow_first.starts), "first_call": fc[-1:]})

        # A launch taken while the start's first call is judged off the serving thread is the
        # start's first launch, whatever the order (T584): its call's outcome noted after the
        # first call's refusal, and after the start's quiet time has run out. The open is of a path
        # that does not exist, made slow to read, so it is refused after SLOW_STAT_MS.
        for label, x in (("taken-after-a-refusal", taken_refused), ("taken-after-the-quiet-end", taken_ended)):
            gone_path = os.path.join(base, "kit-slow-missing")
            first = x.call_later("Open", f"['file://{gone_path}']", "{}")
            owned = wait_for(lambda: x.owner(), 20, 0.02)
            is_deferred = wait_for(lambda: any('"what":"deferred"' in l for l in x.lines(x.err)), 10, 0.01)
            code, said = x.call("Activate", "{}")
            try:
                open_out, _ = first.communicate(timeout=15)
            except subprocess.TimeoutExpired:
                first.kill()
                open_out, _ = first.communicate()
            got = wait_for(lambda: x.launches(), 10, 0.02)
            time.sleep(0.3)
            fc = x.first_calls()
            hooked = any('"taken-after-wait"' in l for l in x.lines(x.err))
            check(f"launches.from-bus.{label}", bool(owned) and bool(is_deferred) and hooked and first.returncode != 0 and "Unreadable" in open_out
                  and code == 0 and bool(got) and x.launches() == [{"kind": "activate"}] and x.lines(x.status) == [] and x.owner() == owned
                  and bool(fc) and fc[-1].get("outcome") == "Taken",
                  {"open": [first.returncode, open_out.strip()[-160:]], "activate": [code, said[-120:]], "launches": x.launches(),
                   "status": x.lines(x.status), "owner": [owned, x.owner()], "first_call": fc[-1:], "hooks": None if hooked else NO_HOOKS})

        # A start by the bus of an app that is not kept, whose serving thread is gone within its
        # first wait with no call: it opens nothing, and ends, status 0 (T584).
        p = subprocess.Popen([gone_early.script], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True)
        try:
            ended = wait_for(lambda: gone_early.lines(gone_early.status), 10, 0.02)
            time.sleep(0.3)
            fc = gone_early.first_calls()
            check("launches.from-bus.gone-early-opens-nothing", bool(ended) and gone_early.lines(gone_early.status) == ["0"] and gone_early.events() == []
                  and bool(fc) and fc[-1].get("outcome") == "NoCall",
                  {"status": gone_early.lines(gone_early.status), "app": gone_early.events()[:3], "first_call": fc[-1:],
                   "stderr": gone_early.lines(gone_early.err)[-4:]})
        finally:
            try:
                os.killpg(p.pid, signal.SIGKILL)
            except OSError:
                pass

        # A kept app's start by the bus whose serving thread is gone within its first wait, with no
        # call: it goes on windowless, as a start with none, and serves no name (T584, its review).
        p = subprocess.Popen([kept_gone_early.script], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True)
        try:
            decided = wait_for(lambda: kept_gone_early.first_calls(), 10, 0.02)
            time.sleep(1.0)
            fc = kept_gone_early.first_calls()
            check("launches.from-bus.kept-gone-early", bool(decided) and kept_gone_early.lines(kept_gone_early.status) == [] and p.poll() is None
                  and kept_gone_early.owner() is None and bool(fc) and fc[-1].get("outcome") == "Over",
                  {"status": kept_gone_early.lines(kept_gone_early.status), "running": p.poll() is None, "owner": kept_gone_early.owner(),
                   "first_call": fc[-1:], "stderr": kept_gone_early.lines(kept_gone_early.err)[-4:]})
        finally:
            try:
                os.killpg(p.pid, signal.SIGKILL)
            except OSError:
                pass

        # A kept app's start by the bus whose serving thread is gone after a call (a panic in it):
        # it ends as an app that is not kept does, status 0, none of the app's code run.
        code, said = kept_panics.call("Activate", "{}")
        ended = wait_for(lambda: kept_panics.lines(kept_panics.status), 10, 0.02)
        fc = kept_panics.first_calls()
        hooked = any("KIT_TEST_PANIC_IN_CALL" in l for l in kept_panics.lines(kept_panics.err))
        check("launches.from-bus.kept-gone-after-a-call", code != 0 and bool(ended) and kept_panics.lines(kept_panics.status) == ["0"]
              and kept_panics.events() == [] and bool(fc) and fc[-1].get("outcome") == "Refused" and hooked,
              {"call": [code, said[-160:]], "status": kept_panics.lines(kept_panics.status), "app": kept_panics.events()[:3],
               "first_call": fc[-1:], "hooks": None if hooked else NO_HOOKS})

        # A kept app's call that comes once the quiet time has run out (KIT_TEST_LATE_CALL holds the
        # start there until one comes): the start has gone on, decided under the same lock as the
        # time, and the call is an ordinary launch of the running app, not `Ending` (T584's review).
        code1, said1 = late_kept.call("Open", f"['file://{note}']", "{}")
        waiting = wait_for(lambda: any('"late-call-wait"' in l for l in late_kept.lines(late_kept.err)), TAKEN_QUIET_MS / 1000 + 10, 0.01)
        code2, said2 = late_kept.call("Activate", "{}")
        got = wait_for(lambda: late_kept.launches(), 10, 0.02)
        time.sleep(0.3)
        fc = late_kept.first_calls()
        check("launches.from-bus.late-call-kept", code1 != 0 and "KindNotOpened" in said1 and bool(waiting) and code2 == 0 and bool(got)
              and late_kept.launches() == [{"kind": "activate"}] and late_kept.lines(late_kept.status) == [] and bool(fc) and fc[-1].get("outcome") == "Kept",
              {"refused": [code1, said1[-120:]], "late": [code2, said2[-160:]], "launches": late_kept.launches(),
               "status": late_kept.lines(late_kept.status), "first_call": fc[-1:], "hooks": None if waiting else NO_HOOKS})

        # A call that comes once the quiet time has run out, before the start has decided its end
        # (KIT_TEST_LATE_CALL holds it there until one comes): answered `Ending`, not taken, and the
        # start ends as decided (T584: no call moves a start whose quiet time is over).
        code1, said1 = late.call("Open", f"['file://{note}']", "{}")
        waiting = wait_for(lambda: any('"late-call-wait"' in l for l in late.lines(late.err)), TAKEN_QUIET_MS / 1000 + 10, 0.01)
        code2, said2 = late.call("Activate", "{}")
        ended = wait_for(lambda: late.lines(late.status), 10, 0.02)
        fc = late.first_calls()
        check("launches.from-bus.late-call-ending", code1 != 0 and "KindNotOpened" in said1 and bool(waiting) and code2 != 0 and "com.rougeos.Launch.Ending" in said2
              and bool(ended) and late.lines(late.status) == ["0"] and late.launches() == [] and bool(fc) and fc[-1].get("outcome") == "Refused",
              {"refused": [code1, said1[-120:]], "late": [code2, said2[-160:]], "status": late.lines(late.status), "launches": late.launches(),
               "first_call": fc[-1:], "hooks": None if waiting else NO_HOOKS})

        # A panic in the handler (KIT_TEST_PANIC_IN_CALL, the checks' hook; the bus library catches
        # none): the serving thread unwinds, its guard marks it gone, and the start ends at once,
        # status 0, none of the app's code run, rather than waiting on a thread that is no more.
        t = time.monotonic()
        code, said = panics.call("Activate", "{}")
        ended = wait_for(lambda: panics.lines(panics.status), 10, 0.02)
        ms = round((time.monotonic() - t) * 1000)
        fc = panics.first_calls()
        check("launches.from-bus.panic-in-call", code != 0 and bool(ended) and panics.lines(panics.status) == ["0"] and ms < 3000
              and panics.events() == [] and bool(fc) and fc[-1].get("outcome") == "Refused"
              and any("KIT_TEST_PANIC_IN_CALL" in l for l in panics.lines(panics.err)),
              {"call": [code, said[-160:]], "status": panics.lines(panics.status), "call_to_end_ms": ms, "app": panics.events(),
               "first_call": fc[-1:], "stderr": None if fc else panics.lines(panics.err)[-5:]})
    finally:
        for x in (app, quiet, edge, held, panics, kept, unseen, slow_first, taken_refused, taken_ended, gone_early, late, late_kept,
                  kept_gone_early, kept_panics, in_home, settings):
            os.remove(x.service)
            x.stop()


def call_as(prep, member="Activate", sig="a{sv}", body=b"\0" * 8, wait=6.0, to=(ID, PATH, "org.freedesktop.Application")):
    """A call of the application interface (or of the name, path and interface `to`) from a child process that connects, says Hello, then
    runs `prep` (which changes what the child is: its root, its namespaces, whether it can be read)
    and makes the call: what the bus answered, and how long the answer took (ms), or why the child
    could not (`error`). The answer is whole: it holds the callers' names on the bus, which grow, so
    a cut one can lack the error's name. `shown` cuts it for printing."""
    r, w = os.pipe()
    pid = os.fork()
    if pid == 0:
        try:
            os.close(r)
            s = bus_connection()
            prep()
            t = time.monotonic()
            raw_call(s, 2, *to, member, sig, body)
            said, end = b"", time.monotonic() + wait
            s.settimeout(0.1)
            while time.monotonic() < end and b"Launch." not in said and b"Error." not in said and b"l\x02" not in said:
                try:
                    chunk = s.recv(4096)
                except socket.timeout:
                    continue
                if not chunk:
                    break
                said += chunk
            out = {"pid": os.getpid(), "said": said.decode("latin-1"), "taken": b"l\x02" in said, "ms": round((time.monotonic() - t) * 1000)}
        except BaseException as e:
            out = {"error": repr(e)}
        os.write(w, json.dumps(out).encode())
        os._exit(0)
    os.close(w)
    data = b""
    while True:
        chunk = os.read(r, 65536)
        if not chunk:
            break
        data += chunk
    os.close(r)
    os.waitpid(pid, 0)
    return json.loads(data or b'{"error": "the child said nothing"}')


def not_dumpable():
    import ctypes
    if ctypes.CDLL(None, use_errno=True).prctl(4, 0, 0, 0, 0) != 0:  # PR_SET_DUMPABLE
        raise OSError(ctypes.get_errno(), "prctl")


def in_chroot(folder):
    """A root of the caller's own, in our mount namespace: chrooted as it is (the checks' container
    runs as root, with the right to chroot), or else in a user namespace of its own."""
    def prep():
        try:
            os.chroot(folder)
        except PermissionError:
            os.unshare(os.CLONE_NEWUSER)
            os.chroot(folder)
        os.chdir("/")
    return prep


def own_mounts():
    """A mount namespace of the caller's own: as it is, or else in a user namespace of its own."""
    try:
        os.unshare(os.CLONE_NEWNS)
    except PermissionError:
        os.unshare(os.CLONE_NEWUSER | os.CLONE_NEWNS)


def take_name(name):
    """Gives this process a name (what `/proc/PID/comm` says), and reads it back."""
    import ctypes
    prctl = ctypes.CDLL(None, use_errno=True).prctl
    prctl.argtypes = [ctypes.c_int, ctypes.c_char_p, ctypes.c_ulong, ctypes.c_ulong, ctypes.c_ulong]
    if prctl(15, name.encode(), 0, 0, 0) != 0:  # PR_SET_NAME
        raise OSError(ctypes.get_errno(), "prctl")
    said = open("/proc/self/comm").read()
    if said != name + "\n":
        raise OSError(f"named {name!r}, but /proc/self/comm says {said!r}")


FOREIGN_COMM = "kit-foreign"


def as_foreign():
    """The checks' hook's caller (KIT_TEST_FOREIGN_COMM): named so that the app looks under its root
    as if it were not ours."""
    take_name(FOREIGN_COMM)


def what_this_machine_makes():
    """Whether a process here can chroot as it is, make a user namespace, or a mount namespace: each
    tried in a child of its own."""
    made = {"uid": os.getuid()}
    for label, act in (("chroot", lambda: os.chroot("/")), ("user-namespace", lambda: os.unshare(os.CLONE_NEWUSER)),
                       ("mount-namespace", lambda: os.unshare(os.CLONE_NEWNS))):
        pid = os.fork()
        if pid == 0:
            try:
                act()
                os._exit(0)
            except BaseException:
                os._exit(1)
        made[label] = os.waitpid(pid, 0)[1] == 0
    return made


def shown(call):
    """A call_as answer to print: the end of what the bus said."""
    return {**call, "said": call["said"][-240:]} if "said" in call else call


def refused_here(call):
    """Why a call_as child could not make its call here, when it is that the machine does not allow
    it (a container with no user namespaces and no right to make mount namespaces)."""
    return call.get("error", "") if "PermissionError" in call.get("error", "") else None


def traced(started, *what):
    """The app's trace lines of these kinds, in their order. One that is not whole is passed over here
    and told at the end (`launches.whole-lines`)."""
    out = []
    for line in started.stderr_all().splitlines():
        if line.startswith("{") and '"trace-launch"' in line:
            try:
                e = json.loads(line)
            except ValueError:
                continue
            if e.get("what") in what:
                out.append(e)
    return out


def as_bus_proxy():
    """A caller with the name of the proxy through which Flatpak lets a sandboxed app on the bus."""
    take_name("xdg-dbus-proxy")


def ask_for_name(s):
    """The app's name asked for on the connection `s`, whose Hello was its only call; not queued for."""
    name = ID.encode()
    body = struct.pack("<I", len(name)) + name + b"\0"
    body += b"\0" * (-len(body) % 4) + struct.pack("<I", 4)  # DO_NOT_QUEUE
    raw_call(s, 2, "org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus", "RequestName", "su", body)


def name_of_an_ended_process(is_reaped):
    """The app's name held on a connection whose process has ended, and is reaped or not: a moment
    that passes by itself when a process ends, held here for as long as the socket is. The socket,
    and what reaps the process."""
    here, there = socket.socketpair(socket.AF_UNIX, socket.SOCK_STREAM)
    pid = os.fork()
    if pid == 0:
        try:
            s, _ = named_connection()
            ask_for_name(s)
            wait_for(lambda: owner_pid() == os.getpid(), 5, 0.01)
            socket.send_fds(there, [b"x"], [s.fileno()])
        finally:
            os._exit(0)
    there.close()
    _, fds, _, _ = socket.recv_fds(here, 1, 1)
    here.close()
    # Ended, and left as it is.
    os.waitid(os.P_PID, pid, os.WEXITED | os.WNOWAIT)
    if is_reaped:
        os.waitpid(pid, 0)
    return socket.socket(fileno=fds[0]), (lambda: None) if is_reaped else (lambda: os.waitpid(pid, 0))


class Held:
    """The app's name held by a process that is not the app, until `end`, which gives what came to
    it, as bytes, or why it could not hold the name (`error`). `prep`, given the process's unique
    name, runs first."""

    def __init__(self, prep=lambda unique: None):
        self.said, there = os.pipe()
        stop, self.stop = os.pipe()
        self.pid = os.fork()
        if self.pid == 0:
            try:
                os.close(self.said)
                os.close(self.stop)
                s, unique = named_connection()
                prep(unique)
                ask_for_name(s)
                came = b""
                while not select.select([stop], [], [], 0)[0]:
                    if select.select([s, stop], [], [], 0.2)[0] and select.select([s], [], [], 0)[0]:
                        chunk = s.recv(4096)
                        if not chunk:
                            raise OSError("the bus ended the connection")
                        came += chunk
                out = {"came": came.decode("latin-1")}
            except BaseException as e:
                out = {"error": repr(e)}
            os.write(there, json.dumps(out).encode())
            os._exit(0)
        os.close(there)
        os.close(stop)

    def end(self):
        os.close(self.stop)
        data = b""
        while chunk := os.read(self.said, 65536):
            data += chunk
        os.close(self.said)
        os.waitpid(self.pid, 0)
        return json.loads(data or b'{"error": "the child said nothing"}')


def no_namespace(under):
    """Why `under` (unshare) makes no user namespace here: None when it does, else the reason and
    whether it is one this machine may have (a fault of the check's own is not)."""
    if shutil.which(under[0]) is None:
        return "this machine has no `unshare` program", True
    p = subprocess.run([*under, "true"], capture_output=True, text=True, env={**os.environ, "LC_ALL": "C"})
    said = p.stderr.strip()[-160:]
    if p.returncode == 0:
        return None
    if "unrecognized option" in said or "unknown option" in said:
        return f"this machine's `unshare` does not know an option of {' '.join(under[1:])}: {said}", True
    if "Operation not permitted" in said or "Permission denied" in said or "No space left" in said:
        return f"the kernel refuses a process here a user namespace: {said}", True
    return f"`unshare` failed with status {p.returncode}: {said}", False


def private_tmp(work, labels=("real", "hooked")):
    """An app of the image with a private /tmp (T657, T661): systemd gives it a user namespace that
    maps its user alone, from which no other process's root can be read. It still takes launches,
    tells a caller by its user, group and name, and refuses Flatpak's bus proxy; its second start
    tells the name's owner the same way. The first app is in such a namespace, where this machine
    makes one; the second is told so by the checks' hook, in the kernel's own form."""
    under = ("unshare", "--user", "--map-current-user")
    uid = os.getuid()
    for label, how, inside in (("real", under, {}), ("hooked", (), {"KIT_TEST_OWN_USERNS": f"{uid:>10} {uid:>10} {1:>10}\n"})):
        name = f"launches.private-tmp.{label}"
        if label not in labels:
            continue
        why = no_namespace(how) if how else None
        if why:
            reason, is_the_machines = why
            detail = {"machine": what_this_machine_makes()}
            if is_the_machines:
                beside(name, f"{reason} (the hooked one covers the rule, not a real namespace; no test of the image does, for no app of it has a private /tmp)", detail)
            else:
                check(name, False, {"why": reason, **detail})
            continue
        trace = {"KIT_TRACE_LAUNCH": "1"}
        s = Started(work, f"private-tmp-{label}", PLAIN, extra=trace, under=how, inside=inside)
        by_name = lambda said, pid: f'"what":"root","pid":{pid},"how":"name"' in said
        try:
            if not (wait_for(lambda: owner_pid() == s.p.pid, 30, 0.05) and s.wait_launches(1)):
                check(f"{name}.owns", False, {"stderr": s.stderr()})
                continue
            pause()
            code, said = gdbus("Activate", "{}")
            check(f"{name}.taken", code == 0 and s.wait_launches(2, 3) and [r["how"] for r in traced(s, "root")] == ["name"],
                  {"status": code, "said": said[-160:], "roots": traced(s, "root")})
            code, said = s.again(extra=trace)
            check(f"{name}.second-start", code == 0 and by_name(said, s.p.pid) and s.wait_launches(3, 3),
                  {"status": code, "said": said[-400:], "owner": s.p.pid, "launches": s.launches()})
            pause()
            taken, roots = len(s.launches()), len(traced(s, "root"))
            call = call_as(as_bus_proxy)
            time.sleep(0.3)
            told = [(r["pid"], r["how"]) for r in traced(s, "root")[roots:]]
            check(f"{name}.proxy-refused", "com.rougeos.Launch.Sandboxed" in call.get("said", "") and len(s.launches()) == taken
                  and told == [(call.get("pid"), "name")], {"told": told, "call": shown(call)})
        finally:
            s.stop()
        wait_for(lambda: owner_pid() is None, 10, 0.05)
        held = Held(lambda unique: as_bus_proxy())
        try:
            is_held = wait_for(lambda: owner_pid() == held.pid, 5, 0.05)
            code, said = s.again(extra=trace)
        finally:
            came = held.end()
        check(f"{name}.proxy-owner-refused", is_held and code != 0 and "held on the session bus by a sandboxed app" in said
              and by_name(said, held.pid) and "Activate" not in came.get("came", "Activate"),
              {"held": is_held, "status": code, "said": said[-400:], "owner": held.pid, "error": came.get("error"), "sent": "Activate" in came.get("came", "")})
        wait_for(lambda: owner_pid() is None, 10, 0.05)


BUS_FORM = "launch-1"
COPIES_ROUNDS = int(os.environ.get("COPIES_ROUNDS", "5"))


class Root:
    """What stands for `/` in the two paths a sandboxed app reads (KIT_TEST_ROOT): its
    `/.flatpak-info`, and the folder of its copies, laid out as Flatpak 1.18.6 lays it out."""

    def __init__(self, work, label, app=ID, is_sandbox=True, mode=0o700, is_there=True):
        self.dir = os.path.join(work, f"root-{label}")
        user = os.path.join(self.dir, "run", "user", str(os.getuid()))
        self.all = os.path.join(self.dir, "run", "flatpak", "app")
        self.app = os.path.join(self.all, ID)
        os.makedirs(user)
        os.makedirs(self.all)
        os.symlink("../../flatpak/app", os.path.join(user, "app"))
        if is_there:
            os.mkdir(self.app)
            os.chmod(self.app, mode)
        if is_sandbox:
            with open(os.path.join(self.dir, ".flatpak-info"), "w") as f:
                f.write(f"[Application]\nname={app}\nruntime=runtime/x\n\n[Instance]\ninstance-id=1\n")
        self.inside = {"KIT_TEST_ROOT": self.dir}
        self.files = os.path.join(self.app, BUS_FORM, bus_id())

    def listed(self):
        try:
            return sorted(os.listdir(self.files))
        except FileNotFoundError:
            return []

    def list(self, unique, folder=None):
        os.makedirs(folder or self.files, mode=0o700, exist_ok=True)
        open(os.path.join(folder or self.files, unique), "w").close()


def bus_id():
    p = subprocess.run(["gdbus", "call", "--session", "--dest", "org.freedesktop.DBus", "--object-path", "/org/freedesktop/DBus",
                        "--method", "org.freedesktop.DBus.GetId"], capture_output=True, text=True, timeout=10)
    return p.stdout.split("'")[1]


def messages(data):
    """The whole messages at the head of `data`, as the bus sends them, and what is left of it. Each:
    its kind (2 an answer, 3 an error), the serial it answers, and an error's name."""
    out = []
    while len(data) >= 16:
        order = {ord("l"): "<", ord("B"): ">"}[data[0]]
        body, _, fields = struct.unpack_from(order + "III", data, 4)
        end = 16 + fields
        whole = end + -end % 8 + body
        if len(data) < whole:
            break
        got, at = {}, 16
        while at < end:
            at += -at % 8
            code, kind = data[at], chr(data[at + 2])
            at += 4  # the field's code, and its signature of one letter
            if kind == "g":
                size, at = data[at], at + 1
            else:
                at += -at % 4
                size, at = struct.unpack_from(order + "I", data, at)[0], at + 4
            if kind == "u":
                got[code] = size
            else:
                got[code] = data[at:at + size].decode()
                at += size + 1
        out.append({"kind": data[1], "answers": got.get(5), "error": got.get(4)})
        data = data[whole:]
    return out, data


def answers(s, serials, wait=3.0):
    """What the bus answered to the calls of these serials on the connection `s`: each "taken", or the
    error's name. One with no answer in time is not there."""
    said, got, end = b"", {}, time.monotonic() + wait
    s.settimeout(0.1)
    while set(serials) - set(got) and time.monotonic() < end:
        try:
            chunk = s.recv(65536)
        except socket.timeout:
            continue
        if not chunk:
            break
        came, said = messages(said + chunk)
        got.update({m["answers"]: "taken" if m["kind"] == 2 else m["error"] for m in came if m["kind"] in (2, 3) and m["answers"] in serials})
    return got


def activate(s, serial):
    raw_call(s, serial, ID, PATH, "org.freedesktop.Application", "Activate", "a{sv}", b"\0" * 8)


def call_listed(prep):
    """An Activate from a connection of its own, once `prep` was given its unique name: "taken", or the
    name of the error it was answered with."""
    s, unique = named_connection()
    try:
        prep(unique)
        activate(s, 2)
        said = answers(s, [2]).get(2, "no answer")
        return {"unique": unique, "taken": said == "taken", "said": said}
    finally:
        s.close()


def burst(root, counts):
    """That many Activates from each of as many listed connections, all sent at once: how many were
    answered with what, and how long the sending took (ms)."""
    conns = [named_connection() for _ in counts]
    try:
        for _, unique in conns:
            root.list(unique)
        t = time.monotonic()
        for (s, _), n in zip(conns, counts):
            for serial in range(2, 2 + n):
                activate(s, serial)
        ms = round((time.monotonic() - t) * 1000)
        said = [a for (s, _), n in zip(conns, counts) for a in answers(s, range(2, 2 + n)).values()]
        return {"ms": ms, **{a: said.count(a) for a in sorted(set(said))}}
    finally:
        for s, _ in conns:
            s.close()


def copies(work):
    """An installed app that is started again (T661; docs/proposals/second-start.md): each start is a
    sandbox of its own, where the bus cannot say who another program is. A start lists itself in the
    folder Flatpak gives the copies of one app; the open app takes launches from listed callers only,
    and a second start hands over to a listed owner only.

    This machine lets no process make a sandbox, so the starts are told by the checks' hook which
    folder stands for `/`. What that cannot show is that no other app sees the folder: that was
    measured with Flatpak, and the image's test holds it."""
    trace = {"KIT_TRACE_LAUNCH": "1"}
    alone = "could not list itself for its other copies"

    def begin(label, root, extra=None):
        wait_for(lambda: owner_pid() is None, 10, 0.05)
        s = Started(work, f"copies-{label}", PLAIN, extra={**trace, **(extra or {})}, inside=root.inside)
        if not (wait_for(lambda: owner_pid() == s.p.pid, 30, 0.05) and s.wait_launches(1)):
            check(f"launches.copies.{label}.owns", False, {"stderr": s.stderr()})
        return s

    # A second start, and an open: forwarded, one process, and no question to the bus about anyone.
    root = Root(work, "again")
    s = begin("again", root)
    try:
        own = [unique_of(ID)]
        first = root.listed()
        code, said = s.again(extra=trace)
        folder = os.path.join(s.dir, "folder")
        os.makedirs(folder)
        code2, said2 = s.again("--open", folder, extra=trace)
        s.wait_launches(3, 3)
        reads = [q["read"] for q in traced(s, "question")]
        check("launches.copies.second-start", (code, code2) == (0, 0) and first == own and root.listed() == own
              and s.launches() == [{"kind": "activate"}, {"kind": "activate"}, {"kind": "open", "paths": [folder]}]
              and reads == ["Copy", "Copy"] and traced(s, "root") == [] and '"root"' not in said + said2,
              {"status": [code, code2], "said": [said[-300:], said2[-300:]], "listed_first": first, "listed_after": root.listed(), "owner": own,
               "launches": s.launches(), "reads": reads})

        # Who is not a copy. Each listed somewhere that is not this app's folder on this bus, or as
        # something that is not a file; then one listed as it should be.
        other = os.path.join(root.all, "com.rougeos.test.Other", BUS_FORM, bus_id())
        old_bus = os.path.join(root.app, BUS_FORM, "0" * 32)
        cases = {
            "not-listed": lambda u: None,
            "listed-for-another-app": lambda u: root.list(u, other),
            "listed-on-another-bus": lambda u: root.list(u, old_bus),
            "listed-by-a-link": lambda u: os.symlink(own[0], os.path.join(root.files, u)),
            "listed-by-a-folder": lambda u: os.mkdir(os.path.join(root.files, u)),
        }
        for label, prep in cases.items():
            taken = len(s.launches())
            call = call_listed(prep)
            time.sleep(0.2)
            check(f"launches.copies.{label}", call["said"] == "com.rougeos.Launch.NotACopy" and len(s.launches()) == taken, call)
        call = call_listed(root.list)
        check("launches.copies.listed", call["taken"], call)

        # A dozen clicks within a second are a dozen copies: none is over the rate of one caller.
        pause()
        t = time.monotonic()
        calls = [call_listed(root.list) for _ in range(PER_SECOND + 2)]
        ms = round((time.monotonic() - t) * 1000)
        check("launches.copies.many-clicks", ms < 1000 and all(c["taken"] for c in calls), {"ms": ms, "taken": [c["taken"] for c in calls]})

        # One copy over its own rate, and six within theirs that are together over the rate of all.
        for label, counts, taken in (("one-copys-rate", [PER_SECOND + 1], PER_SECOND), ("the-rate-of-all", [9, 9, 9, 8, 8, 8], PER_SECOND_ALL)):
            pause()
            before = len(s.launches())
            said = burst(root, counts)
            s.wait_launches(before + taken, 5)
            time.sleep(0.2)
            check(f"launches.copies.{label}", said.pop("ms") < 1000 and said == {"taken": taken, "com.rougeos.Launch.TooFast": 1} and len(s.launches()) == before + taken,
                  {"sent": counts, "answers": said, "launches": len(s.launches()) - before})

        # The owner hangs: said, and no second process nor window.
        pause()
        os.kill(s.p.pid, signal.SIGSTOP)
        code, said = s.again(extra=trace)
        os.kill(s.p.pid, signal.SIGCONT)
        check("launches.copies.owner-hangs", code == 1 and "did not answer" in said and owner_pid() == s.p.pid, {"status": code, "said": said[-300:]})
    finally:
        s.stop()
    check("launches.copies.owner-ends", wait_for(lambda: unlisted(root, own), 3, 0.05), {"listed": root.listed(), "owner": own})

    # The name held by a program that is not listed: it is sent nothing.
    held = Held()
    try:
        is_held = wait_for(lambda: owner_pid() == held.pid, 5, 0.05)
        t = time.monotonic()
        code, said = s.again(extra=trace)
        ms = round((time.monotonic() - t) * 1000)
    finally:
        came = held.end()
    check("launches.copies.owner-not-listed", is_held and code == 1 and "not a copy of this app" in said and "Activate" not in came.get("came", "Activate"),
          {"held": is_held, "status": code, "ms": ms, "said": said[-300:], "came": came})

    # The owner replaced between a second start's look and its call: whoever took the name is sent
    # nothing, for the call goes to the unique name that was looked up. With no launch but the click, and
    # with a file and a token.
    hold_ms, token = 2500, "a-token-of-the-checks"
    for label, has_file in (("owner-replaced", False), ("owner-replaced-with-a-file", True)):
        root = Root(work, label)
        s = begin(label, root)
        folder = os.path.join(s.dir, "a-folder-of-the-checks")
        os.makedirs(folder)
        held, p, is_held, held_ms, said = None, None, False, None, ""
        try:
            p = subprocess.Popen([NODE, CLI, "start", "--bundle", BUNDLE, "--size", "400x300", *(["--open", folder] if has_file else [])], cwd=s.dir,
                                 stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True,
                                 env=env(LAUNCHES_OUT=s.out, KIT_TEST_HOLD_BEFORE_SEND_MS=str(hold_ms), **({"XDG_ACTIVATION_TOKEN": token} if has_file else {}), **trace, **root.inside))
            came_to = wait_for(lambda: len(root.listed()) == 2, 20, 0.01)
            t = time.monotonic()
            time.sleep(0.5)
            s.p.kill()
            s.p.wait(5)
            held = Held()
            is_held = wait_for(lambda: owner_pid() == held.pid, 5, 0.02)
            held_ms = round((time.monotonic() - t) * 1000)
            said = p.communicate(timeout=20)[1]
        finally:
            came = held.end() if held else {}
            if p and p.poll() is None:
                p.kill()
            s.stop()
        # Nothing of a launch is in what came to it; "Activate" is also what a call would be named.
        sent = [w for w in ("Activate", "Open", token, os.path.basename(folder)) if w in came.get("came", w)]
        check(f"launches.copies.{label}", bool(came_to) and is_held and held_ms < hold_ms and '"hold-send"' in said and p.returncode == 1
              and "not a copy of this app" in said and sent == [] and len(s.launches()) == 1,
              {"held": is_held, "held_ms": held_ms, "status": p.returncode, "said": said[-400:], "sent": sent, "came": came, "launches": s.launches()})

    # Files that starts left: the next owner removes them once its window is on screen, however new they
    # are. A living copy's stays, however old it reads: that copy hangs before it sends its launch.
    root = Root(work, "left")
    s = begin("left", root)
    waiting = None
    try:
        left = unique_of(ID)
        s.p.kill()
        s.p.wait(5)
        is_left = root.listed() == [left]
        s = begin("left-next", root)
        now = unique_of(ID)
        done = wait_for(lambda: traced(s, "left-files"), 10, 0.05)
        after = root.listed()
        order = [e["what"] for e in traced(s, "first-commit", "left-files")]
        check("launches.copies.left-files", is_left and bool(done) and done[0].get("removed") == 1 and after == [now] and order == ["first-commit", "left-files"],
              {"left": left, "is_left": is_left, "removed": done, "listed": after, "owner": now, "order": order})

        # The living one: listed under the owner that is then killed, and still there after the next
        # owner's removal.
        waiting = Started(work, "copies-left-waiting", PLAIN, extra={**trace, "KIT_TEST_HOLD_BEFORE_SEND_MS": "6000"}, inside=root.inside)
        is_waiting = wait_for(lambda: traced(waiting, "hold-send"), 20, 0.02)
        living = [n for n in root.listed() if n != now]
        for n in living:
            os.utime(os.path.join(root.files, n), (time.time() - 24 * 3600,) * 2)
        s.p.kill()
        s.p.wait(5)
        s = begin("left-last", root)
        last = unique_of(ID)
        done = wait_for(lambda: traced(s, "left-files"), 10, 0.05)
        after = root.listed()
        waiting.p.wait(20)
        check("launches.copies.living-file", bool(is_waiting) and len(living) == 1 and bool(done) and done[0].get("removed") == 1 and after == sorted([last, *living])
              and waiting.p.returncode == 0 and s.wait_launches(2, 3) and root.listed() == [last],
              {"living": living, "removed": done, "listed": after, "owner": last, "status": waiting.p.returncode, "said": waiting.stderr()[-400:],
               "launches": s.launches(), "listed_at_the_end": root.listed()})
    finally:
        s.stop()
        if waiting:
            waiting.stop()

    # A second start answered `Ending` asks for the name again and becomes the app: its file stays, so
    # a third start is forwarded. The second holds its call, and the first, stopped just before it is
    # sent, holds its ending open. A round in which the call came at another moment judges nothing.
    hold_ms, rounds, judged = 600, [], None
    for n in range(4):
        root = Root(work, f"ending-{n}")
        s = begin(f"ending-{n}", root, {"KIT_HOLD_BEFORE_RELEASE_MS": "120", "LAUNCHES_SLOW_CLOSING": "1"})
        b = None
        try:
            b = Started(work, f"copies-ending-{n}-next", PLAIN, extra={**trace, "KIT_TEST_HOLD_BEFORE_SEND_MS": str(hold_ms)}, inside=root.inside)
            is_holding = wait_for(lambda: traced(b, "hold-send"), 20, 0.002)
            time.sleep(hold_ms / 1000 - 0.05)
            os.kill(s.p.pid, signal.SIGTERM)
            wait_for(lambda: owner_pid() == b.p.pid or not b.alive(), 5, 0.02)
            time.sleep(0.2)
            after = [r["after"] for r in traced(b, "retry")]
            rounds.append(after)
            if is_holding and after == ["com.rougeos.Launch.Ending"]:
                own = unique_of(ID)
                code, said = b.again(extra=trace)
                judged = {"is_owner": owner_pid() == b.p.pid, "listed": root.listed(), "owner": own, "third": [code, said[-300:]], "launches": b.wait_launches(2, 3)}
                break
        finally:
            s.stop()
            if b:
                b.stop()
    if judged:
        check("launches.copies.became-the-app", judged["is_owner"] and judged["listed"] == [judged["owner"]] and judged["third"][0] == 0 and bool(judged["launches"]), judged)
    else:
        check("launches.copies.became-the-app", False, {"why": "no round had its call answered Ending", "rounds": rounds})

    # Starts across the app's end, each with a folder of its own to open: each launch comes once, to the
    # old process or the new one, and one start after them is forwarded.
    root = Root(work, "across")
    a = begin("across", root, {"LAUNCHES_SLOW_CLOSING": "1"})
    starts, folders = [], [os.path.join(a.dir, f"folder-{i}") for i in range(6)]
    for folder in folders:
        os.makedirs(folder)
    try:
        for i, folder in enumerate(folders):
            if i == 2:
                os.kill(a.p.pid, signal.SIGTERM)
            starts.append(subprocess.Popen([NODE, CLI, "start", "--bundle", BUNDLE, "--size", "400x300", "--open", folder], cwd=a.dir, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True,
                                           env=env(LAUNCHES_OUT=a.out, **PAINTER_ENV["cpu"], **trace, **root.inside)))
            time.sleep(0.04)
        wait_for(lambda: not a.alive(), 5, 0.01)
        wait_for(lambda: sum(1 for p in starts if p.poll() is not None) >= len(starts) - 1, 20, 0.05)
        time.sleep(0.3)
        staying = [p for p in starts if p.poll() is None]
        owner, own = owner_pid(), unique_of(ID)
        code, said = a.again(extra=trace)
        ended = [p for p in starts if p.poll() is not None]
        said_by = "".join(p.stderr.read() for p in ended)
        a.wait_launches(len(folders) + 2, 3)
        came = sorted(p for l in a.launches() if l["kind"] == "open" for p in l["paths"])
        check("launches.copies.across-the-end", len(staying) == 1 and owner == staying[0].pid and all(p.returncode == 0 for p in ended)
              and root.listed() == [own] and code == 0 and came == folders and len(a.launches()) == len(folders) + 2,
              {"came": [os.path.basename(p) for p in came], "launches": len(a.launches()), "statuses": [p.returncode for p in ended], "staying": len(staying), "listed": root.listed(), "owner": own, "third": [code, said[-200:]],
               "retries": said_by.count('"retry"')})
    finally:
        a.stop()
        for p in starts:
            if p.poll() is None:
                p.terminate()
                try:
                    p.wait(5)
                except subprocess.TimeoutExpired:
                    p.kill()

    # Two starts at once, which make the folders at once too: one owns the name, the other hands over,
    # and only the owner is listed after.
    bad = []
    for n in range(COPIES_ROUNDS):
        root = Root(work, f"at-once-{n}")
        wait_for(lambda: owner_pid() is None, 10, 0.05)
        pair = [Started(work, f"copies-at-once-{n}", PLAIN, extra=trace, inside=root.inside) for _ in range(2)]
        try:
            wait_for(lambda: any(not x.alive() for x in pair), 30, 0.02)
            time.sleep(0.2)
            alive, gone = [x for x in pair if x.alive()], [x for x in pair if not x.alive()]
            if not (len(alive) == 1 and gone[0].p.returncode == 0 and owner_pid() == alive[0].p.pid and alive[0].wait_launches(2, 3)
                    and root.listed() == [unique_of(ID)]):
                bad.append({"round": n, "listed": root.listed(), "alive": len(alive), "status": [x.p.returncode for x in gone], "stderr": pair[0].stderr()[-400:]})
        finally:
            for x in pair:
                x.stop()
    check("launches.copies.at-once", not bad, {"rounds": COPIES_ROUNDS, "bad": bad[:2]})

    # A start that cannot list itself runs when the name is free, says why once with no path, and is
    # given nothing, not by a caller that is listed either. Nothing of the folder is made for it. A
    # second one ends with a line of its own.
    for label, opts, why in (("no-folder", {"is_there": False}, "could not be opened"), ("open-to-others", {"mode": 0o755}, "mode 755"),
                             ("another-app", {"app": "com.rougeos.test.Other"}, "its sandbox is com.rougeos.test.Other's")):
        root = Root(work, label, **opts)
        s = begin(label, root)
        try:
            code, said = s.again()
            is_made = os.path.exists(os.path.join(root.app, BUS_FORM))
            calls = [call_listed(lambda u: None)] + ([call_listed(root.list)] if opts.get("is_there", True) else [])
            lines = [l for l in s.stderr_all().splitlines() if alone in l]
            check(f"launches.copies.{label}", s.alive() and len(lines) == 1 and why in lines[0] and work not in lines[0] and "/run/" not in lines[0]
                  and code == 1 and "it hands nothing over, and ends" in said and all(c["said"] == "com.rougeos.Launch.UnknownCaller" for c in calls)
                  and len(s.launches()) == 1 and not is_made,
                  {"lines": lines, "second": [code, said[-300:]], "calls": calls, "launches": s.launches(), "is_made": is_made})
        finally:
            s.stop()

    # Outside a sandbox the folder counts for nothing: a caller that cannot be read is refused,
    # listed or not.
    root = Root(work, "outside", is_sandbox=False)
    s = begin("outside", root)
    try:
        # The caller's name is one of the next the bus gives: all of them are listed.
        c, latest = named_connection()
        c.close()
        front, n = latest.rsplit(".", 1)
        call = call_as(not_dumpable_and(lambda: [root.list(f"{front}.{int(n) + i}") for i in range(200)]))
        check("launches.copies.outside", "com.rougeos.Launch.UnknownCaller" in call.get("said", "") and len(s.launches()) == 1 and traced(s, "listed") == [], shown(call))
    finally:
        s.stop()

    # What the rule costs a start: the time its claim takes, with the rule and without it. No proxy
    # is between these starts and the bus.
    times = {True: [], False: []}
    lists = []
    for n in range(2 * 7):
        is_sandbox = n % 2 == 0
        root = Root(work, f"time-{n}", is_sandbox=is_sandbox)
        s = begin(f"time-{n}", root)
        times[is_sandbox] += [e["ms"] for e in traced(s, "claimed")]
        lists += [e["ms"] for e in traced(s, "listed")]
        s.stop()
    middle = lambda xs: sorted(xs)[len(xs) // 2] if xs else None
    figures = {"claim_ms_in_a_sandbox": middle(times[True]), "claim_ms_outside": middle(times[False]), "listing_ms": middle(lists),
               "worst_in_a_sandbox": max(times[True], default=None), "worst_outside": max(times[False], default=None)}
    check("launches.copies.claim-time", len(times[True]) == len(times[False]) == 7 and middle(times[True]) <= middle(times[False]) + 5, figures)


def unlisted(root, names):
    return not set(root.listed()) & set(names)


def not_dumpable_and(act):
    def prep():
        act()
        not_dumpable()
    return prep


def beside(name, why, detail):
    """A check that needs a user namespace or a root of the caller's own, which this process was
    refused. A run on GitHub decides these in a box of their own (tests/ci/launch-roots.sh, T2800):
    there a refusal is a failure, and the ordinary box only says where they are decided. Elsewhere
    they are not judged."""
    if ROOTS:
        check(name, False, {"why": why, **detail})
    elif os.environ.get("GITHUB_ACTIONS"):
        print(f"NOTE {name}: decided in this run's box of its own (tests/ci/launch-roots.sh); here {why}", flush=True)
    else:
        not_judged(name, f"{why}; a run on GitHub judges it, in a box of its own", detail)


def other_roots(s, work):
    """A caller in a root of its own (a chroot, in our mount namespace) and one in a mount
    namespace of its own, calling the running app `s`: their roots are looked under, and found
    not a sandbox's, or one that holds /.flatpak-info and refused."""
    pause()
    empty = os.path.join(work, "serving-root")
    os.makedirs(empty, exist_ok=True)
    sandbox = os.path.join(work, "serving-sandbox")
    os.makedirs(sandbox, exist_ok=True)
    open(os.path.join(sandbox, ".flatpak-info"), "w").close()
    for label, prep, want in (("chroot", in_chroot(empty), "taken"), ("chroot-sandbox", in_chroot(sandbox), "Sandboxed"), ("own-namespace", own_mounts, "taken")):
        before = len(traced(s, "root"))
        call = call_as(prep)
        roots = [r["how"] for r in traced(s, "root")[before:]]
        name = f"launches.serving.{label}"
        if refused_here(call):
            beside(name, "this machine lets no process make that root (kit_core's unit case covers the decision)",
                   {"call": shown(call), "machine": what_this_machine_makes()})
            continue
        got = call.get("taken") is True if want == "taken" else f"com.rougeos.Launch.{want}" in call.get("said", "")
        check(name, got and roots == ["looked"], {"call": shown(call), "roots": roots})
        pause()


def roots(work):
    """The checks that the ordinary box cannot make, alone (tests/ci/launch-roots.sh)."""
    private_tmp(work, ("real",))
    s = Started(work, "roots", PLAIN, extra={"KIT_TRACE_LAUNCH": "1"})
    try:
        if wait_for(lambda: owner_pid() == s.p.pid, 30, 0.05) and s.wait_launches(1):
            other_roots(s, work)
        else:
            check("launches.roots.owns", False, {"stderr": s.stderr()})
    finally:
        s.stop()


def serving(work):
    """Bounds on what one local caller can hold of the thread that serves launches (T584): a
    caller in our root is read from /proc alone, any other has its root looked under within
    ROOT_READ_WITHIN (200 ms), a look past it is left to the kernel and counted with the judging
    of opens, and one connection costs at most one question a second."""
    s = Started(work, "serving", PLAIN, extra={"KIT_TRACE_LAUNCH": "1"})
    try:
        if not (wait_for(lambda: owner_pid() == s.p.pid, 30, 0.05) and s.wait_launches(1)):
            check("launches.serving.owns", False, {"stderr": s.stderr()})
            return
        pause()
        before = len(traced(s, "root"))
        code, said = gdbus("Activate", "{}")
        roots = traced(s, "root")[before:]
        check("launches.serving.ours-from-proc", code == 0 and [r["how"] for r in roots] == ["ours"],
              {"status": code, "said": said[-160:], "roots": roots})

        # A caller that made itself not dumpable: its links under /proc cannot be read, refused as
        # before, in words.
        r = call_as(not_dumpable)
        check("launches.serving.not-dumpable", "com.rougeos.Launch.UnknownCaller" in r.get("said", "") and "could not be read" in r.get("said", ""), shown(r))

        # One connection that cannot be read, calling 300 times in 1.5 s: at most one question a
        # second for it, so another caller's launch is still taken meanwhile.
        pause()
        q0 = len([q for q in traced(s, "question") if q["read"] == "Unreadable"])
        rd, wr = os.pipe()
        pid = os.fork()
        if pid == 0:
            try:
                c = bus_connection()
                not_dumpable()
                c.settimeout(0.001)
                for i in range(300):
                    raw_call(c, 10 + i, ID, PATH, "org.freedesktop.Application", "Activate", "a{sv}", b"\0" * 8)
                    try:
                        c.recv(65536)
                    except (socket.timeout, BlockingIOError):
                        pass
                    time.sleep(0.005)
                time.sleep(0.3)
            finally:
                os.write(wr, b"x")
                os._exit(0)
        os.close(wr)
        time.sleep(0.5)
        launched = len(s.launches())
        during = gdbus("Activate", "{}")
        os.read(rd, 1)
        os.close(rd)
        os.waitpid(pid, 0)
        asked = len([q for q in traced(s, "question") if q["read"] == "Unreadable"]) - q0
        check("launches.serving.one-connection-flood", during[0] == 0 and s.wait_launches(launched + 1, 3) and 1 <= asked <= 3,
              {"during": during, "questions_for_the_flood": asked})

        other_roots(s, work)
    finally:
        s.stop()
    wait_for(lambda: owner_pid() is None, 10, 0.05)

    # A root that does not answer (the checks' hooks: KIT_TEST_FOREIGN_COMM makes a caller's root
    # looked under, KIT_TEST_SLOW_ROOT_MS makes each look wait 3 s first): each such caller is refused at 200 ms, the serving thread is free
    # meanwhile, at four stuck the next is refused at once, and so is an open's judging (one count
    # for both), until they come back.
    slow = Started(work, "serving-slow", PLAIN, extra={"KIT_TRACE_LAUNCH": "1", "KIT_TEST_SLOW_ROOT_MS": "3000", "KIT_TEST_FOREIGN_COMM": FOREIGN_COMM})
    try:
        if not (wait_for(lambda: owner_pid() == slow.p.pid, 30, 0.05) and slow.wait_launches(1)):
            check("launches.serving.slow-owns", False, {"stderr": slow.stderr()})
            return
        pause()
        # The callers are named for the hook (KIT_TEST_FOREIGN_COMM), so that this runs on any
        # machine: the look under their root is the real one, past the bound the hook adds.
        stalled = [call_as(as_foreign) for _ in range(4)]
        t = time.monotonic()
        code, said = gdbus("Activate", "{}")
        activate_ms = round((time.monotonic() - t) * 1000)
        ok = all("com.rougeos.Launch.Stalled" in c.get("said", "") and 150 <= c.get("ms", 0) <= 1000 for c in stalled)
        hooked = any(r["how"] == "past" for r in traced(slow, "root"))
        check("launches.serving.root-stalls", ok and code == 0 and activate_ms < 1000,
              {"stalled": [[c.get("ms"), c.get("said", c.get("error", ""))[-90:]] for c in stalled], "activate": [code, said[-120:]],
               "activate_ms": activate_ms, "hooks": None if hooked else NO_HOOKS})
        fifth = call_as(as_foreign)
        code, said = gdbus("Open", f"['file://{work}']", "{}")
        check("launches.serving.stuck-cap", "com.rougeos.Launch.Stalled" in fifth.get("said", "") and fifth.get("ms", 9999) < 100
              and code != 0 and "com.rougeos.Launch.Stalled" in said and "earlier reads" in said,
              {"fifth": shown(fifth), "open": [code, said[-200:]], "roots": [r["how"] for r in traced(slow, "root")]})
        time.sleep(3.5)
        before = len(slow.launches())
        code, said = gdbus("Open", f"['file://{work}']", "{}")
        check("launches.serving.stuck-come-back", code == 0 and slow.wait_launches(before + 1, 3), {"open": [code, said[-200:]]})
    finally:
        slow.stop()
    wait_for(lambda: owner_pid() is None, 10, 0.05)
    deferred(work)


def gdbus_later(member, *args):
    """A call on the app's interface, sent now and read later (`ended`): its status, what gdbus
    said, and how long it took."""
    t = time.monotonic()
    p = subprocess.Popen(["gdbus", "call", "--session", "--dest", ID, "--object-path", PATH, "--method",
                          f"org.freedesktop.Application.{member}", *args], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)

    def ended(timeout=15):
        try:
            out, _ = p.communicate(timeout=timeout)
        except subprocess.TimeoutExpired:
            p.kill()
            out, _ = p.communicate()
            return None, out.strip(), None
        return p.returncode, out.strip(), round((time.monotonic() - t) * 1000)
    return ended


# How long the checks' hook makes reading an open's path named kit-slow* (KIT_TEST_SLOW_STAT_MS).
SLOW_STAT_MS = 1500
# launches.from-bus.quiet-end: how far past the quiet time, on the app's clock, the end may be
# decided (the start's waking from its timed wait); and how far past it, from the
# refusal's answer back, a person may wait for the name to go (quiet-end-waited).
QUIET_END_ROOM_MS = 500
QUIET_WAIT_ROOM_MS = 1500
# The same for the open pending while the serving thread unwinds: long enough that a name held
# until its reply is sent is told from one let go at once.
PANIC_SLOW_MS = 5000


def deferred(work):
    """An open whose paths are slow to read is judged off the serving thread (T584, step 3): the
    thread is free for other calls meanwhile, one such open at a time (a second is answered Busy,
    and our launcher sends it again), closing answers it Ending at once, and its reply, dropped
    unsent by the thread that judges it, is answered Failed at once, not left to the caller's
    timeout."""
    folders = {}
    for name in ("kit-slow-a", "kit-slow-b", "kit-slow-c", "kit-slow-d", "kit-slow-e", "kit-slow-f"):
        folders[name] = os.path.join(work, "deferred-paths", name)
        os.makedirs(folders[name], exist_ok=True)
    uri = lambda name: f"['file://{folders[name]}']"
    hooks = {"KIT_TRACE_LAUNCH": "1", "KIT_TEST_SLOW_STAT_MS": str(SLOW_STAT_MS)}
    s = Started(work, "serving-defer", PLAIN, extra=hooks)
    try:
        if not (wait_for(lambda: owner_pid() == s.p.pid, 30, 0.05) and s.wait_launches(1)):
            check("launches.serving.defer-owns", False, {"stderr": s.stderr()})
            return
        pause()
        # A slow open, then an activate while it is judged: the activate is answered and taken at
        # once, the open when its paths are read.
        slow = gdbus_later("Open", uri("kit-slow-a"), "{}")
        time.sleep(0.2)
        t = time.monotonic()
        code, said = gdbus("Activate", "{}")
        activate_ms = round((time.monotonic() - t) * 1000)
        # The launch is written by the app's thread just after the answer: waited for, at most a
        # second, well before the open's path is read.
        s.wait_launches(2, 1)
        activated = s.launches()[1:]
        open_code, open_said, open_ms = slow()
        s.wait_launches(3, 3)
        hooked = len(traced(s, "deferred")) == 1
        check("launches.serving.slow-open-activate", code == 0 and activate_ms < 500 and activated == [{"kind": "activate"}]
              and open_code == 0 and open_ms is not None and SLOW_STAT_MS - 100 <= open_ms < SLOW_STAT_MS + 2000
              and s.launches()[1:] == [{"kind": "activate"}, {"kind": "open", "paths": [folders["kit-slow-a"]]}] and hooked,
              {"activate": [code, said[-120:]], "activate_ms": activate_ms, "open": [open_code, open_said[-200:]], "open_ms": open_ms,
               "launches": s.launches()[1:], "hooks": None if hooked else NO_HOOKS})

        # A second slow open while the first is judged: answered Busy at once, nothing taken; the
        # first is taken.
        pause()
        before = len(s.launches())
        first = gdbus_later("Open", uri("kit-slow-b"), "{}")
        time.sleep(0.2)
        t = time.monotonic()
        code, said = gdbus("Open", uri("kit-slow-c"), "{}")
        busy_ms = round((time.monotonic() - t) * 1000)
        first_code, first_said, _ = first()
        s.wait_launches(before + 1, 3)
        check("launches.serving.second-slow-open-busy", code != 0 and "com.rougeos.Launch.Busy" in said and busy_ms < 500
              and first_code == 0 and s.launches()[before:] == [{"kind": "open", "paths": [folders["kit-slow-b"]]}],
              {"second": [code, said[-200:]], "busy_ms": busy_ms, "first": [first_code, first_said[-160:]], "launches": s.launches()[before:]})
        # Nothing of that open was read: what was left unread of its body when it was answered
        # Busy holds its URIs (T584).
        busy = traced(s, "busy")
        busy_uri = f"file://{folders['kit-slow-c']}"
        check("launches.serving.busy-reads-nothing", bool(busy) and busy[0].get("unread", 0) >= len(busy_uri) + 8,
              {"busy": busy[:1], "uri_bytes": len(busy_uri)})

        # The same through our launcher: a second start whose open is answered Busy sends it again
        # until the first is done, and its own open is then taken. A Busy answer begins no judging,
        # so the retries add none: two are judged off the serving thread, the two opens'.
        pause()
        before = len(s.launches())
        deferred_before = len(traced(s, "deferred"))
        first = gdbus_later("Open", uri("kit-slow-d"), "{}")
        time.sleep(0.2)
        code, said = s.again("--open", folders["kit-slow-e"], extra={"KIT_TRACE_LAUNCH": "1"})
        first_code, first_said, _ = first()
        s.wait_launches(before + 2, 3)
        again = [l for l in said.splitlines() if '"what":"again"' in l]
        judged_off = len(traced(s, "deferred")) - deferred_before
        check("launches.serving.busy-sent-again", code == 0 and first_code == 0 and len(again) >= 1 and judged_off == 2
              and s.launches()[before:] == [{"kind": "open", "paths": [folders["kit-slow-d"]]}, {"kind": "open", "paths": [folders["kit-slow-e"]]}],
              {"start": [code, said[-300:]], "sent_again": len(again), "judged_off_the_thread": judged_off, "first": [first_code, first_said[-160:]], "launches": s.launches()[before:]})

        # An open's bounds are checked before a thread is begun for it (T584): a URI over its
        # length after a path that is slow to read is refused TooLong at once, judged off the
        # serving thread not at all.
        pause()
        deferred_before = len(traced(s, "deferred"))
        t = time.monotonic()
        code, said = gdbus("Open", f"['file://{folders['kit-slow-a']}', 'file:///{'a' * 12400}']", "{}")
        long_ms = round((time.monotonic() - t) * 1000)
        judged_off = len(traced(s, "deferred")) - deferred_before
        check("launches.serving.bounds-before-judging", code != 0 and "com.rougeos.Launch.TooLong" in said and long_ms < 1000 and judged_off == 0,
              {"open": [code, said[-160:]], "ms": long_ms, "judged_off_the_thread": judged_off})

        # A judging whose thread panics (a path named kit-panic, the checks' hook) is answered
        # Failed, as the bus's own, not Stalled: no disk was slow. The app goes on serving.
        pause()
        code, said = gdbus("Open", f"['file://{work}/kit-panic-here']", "{}")
        after = gdbus("Activate", "{}")
        check("launches.serving.judging-panics-failed", code != 0 and "org.freedesktop.DBus.Error.Failed" in said and "Stalled" not in said
              and after[0] == 0 and s.alive(), {"open": [code, said[-200:]], "activate_after": [after[0], after[1][-120:]], "alive": s.alive()})

        # A slow open being judged when the app quits: answered Ending at once (our launcher sends
        # it again to the next process), and not taken.
        pause()
        before = len(s.launches())
        pending = gdbus_later("Open", uri("kit-slow-f"), "{}")
        time.sleep(0.2)
        t = time.monotonic()
        quit_code, quit_said = gdbus("ActivateAction", "quit", "[]", "{}")
        code, said, _ = pending()
        ending_ms = round((time.monotonic() - t) * 1000)
        ended = wait_for(lambda: not s.alive(), 5, 0.02)
        check("launches.serving.deferred-at-closing", quit_code == 0 and code != 0 and "com.rougeos.Launch.Ending" in said
              and ending_ms < SLOW_STAT_MS - 300 and bool(ended) and not any(l.get("kind") == "open" for l in s.launches()[before:]),
              {"quit": [quit_code, quit_said[-120:]], "open": [code, said[-200:]], "quit_to_answer_ms": ending_ms, "ended": bool(ended),
               "launches": s.launches()[before:]})
    finally:
        s.stop()
    wait_for(lambda: owner_pid() is None, 10, 0.05)

    # The serving thread unwinds (a panic in an Activate, KIT_TEST_PANIC_IN_CALL=Activate) while an
    # open is deferred: the open is answered `Ending` and the connection closed at once, so the
    # name is let go then, not when the open's reply, which holds a clone of the connection, would
    # have been sent (T584's review); the app goes on without its name.
    p = Started(work, "serving-panic-deferred", PLAIN, extra={"KIT_TRACE_LAUNCH": "1", "KIT_TEST_SLOW_STAT_MS": str(PANIC_SLOW_MS),
                                                             "KIT_TEST_PANIC_IN_CALL": "Activate"})
    try:
        if not (wait_for(lambda: owner_pid() == p.p.pid, 30, 0.05) and p.wait_launches(1)):
            check("launches.serving.panic-while-deferred", False, {"stderr": p.stderr()})
        else:
            pause()
            before = len(p.launches())
            pending = gdbus_later("Open", uri("kit-slow-a"), "{}")
            is_deferred = wait_for(lambda: traced(p, "deferred"), 5, 0.01)
            t = time.monotonic()
            act = gdbus("Activate", "{}")
            code, said, _ = pending()
            open_ms = round((time.monotonic() - t) * 1000)
            let_go = wait_for(lambda: owner_pid() is None, PANIC_SLOW_MS / 1000 + 5, 0.01)
            name_ms = round((time.monotonic() - t) * 1000)
            hooked = "KIT_TEST_PANIC_IN_CALL" in p.stderr_all()
            check("launches.serving.panic-while-deferred", bool(is_deferred) and act[0] != 0 and code != 0 and "com.rougeos.Launch.Ending" in said
                  and open_ms < 1500 and bool(let_go) and name_ms < 1500 and p.alive() and p.launches()[before:] == [] and hooked,
                  {"activate": [act[0], act[1][-120:]], "open": [code, said[-200:]], "panic_to_open_answer_ms": open_ms,
                   "panic_to_name_let_go_ms": name_ms, "alive": p.alive(), "launches": p.launches()[before:],
                   "hooks": None if hooked else NO_HOOKS})
    finally:
        p.stop()
    wait_for(lambda: owner_pid() is None, 10, 0.05)

    # The thread that answers a deferred open ends before it answers, by a panic and by returning
    # early (KIT_TEST_DEFERRED_ENDS): its reply, dropped unsent, is answered Failed at once, and
    # the app goes on serving.
    for how in ("panic", "early"):
        e = Started(work, f"serving-ends-{how}", PLAIN, extra={**hooks, "KIT_TEST_DEFERRED_ENDS": how})
        try:
            if not (wait_for(lambda: owner_pid() == e.p.pid, 30, 0.05) and e.wait_launches(1)):
                check(f"launches.serving.deferred-{how}", False, {"stderr": e.stderr()})
                continue
            pause()
            t = time.monotonic()
            code, said = gdbus("Open", uri("kit-slow-a"), "{}")
            ms = round((time.monotonic() - t) * 1000)
            after = gdbus("Activate", "{}")
            e.wait_launches(2, 3)
            hooked = len(traced(e, "deferred")) == 1
            check(f"launches.serving.deferred-{how}", code != 0 and "org.freedesktop.DBus.Error.Failed" in said and ms < 1000
                  and after[0] == 0 and e.alive() and e.launches()[1:] == [{"kind": "activate"}] and hooked,
                  {"open": [code, said[-200:]], "open_ms": ms, "activate_after": [after[0], after[1][-120:]], "alive": e.alive(),
                   "launches": e.launches()[1:], "hooks": None if hooked else NO_HOOKS})
        finally:
            e.stop()
        wait_for(lambda: owner_pid() is None, 10, 0.05)


class Wire:
    """A connection to the session bus that reads whole messages: what `send` sent is known to have
    been read by the bus once a later call of the same connection is answered."""

    def __init__(self):
        self.s, self.serial, self.buf, self.got = bus_connection(), 1, b"", {}

    def send(self, dest, path, iface, member, sig="", body=b""):
        self.serial += 1
        raw_call(self.s, self.serial, dest, path, iface, member, sig, body)
        return self.serial

    def next(self, timeout):
        """The next message: its type, its serial, its header fields by their codes, its body."""
        end = time.monotonic() + timeout
        while True:
            if len(self.buf) >= 16:
                body, serial, fields = struct.unpack_from("<III", self.buf, 4)
                start = 16 + fields + (-fields % 8)
                if len(self.buf) >= start + body:
                    m, self.buf = self.buf[:start + body], self.buf[start + body:]
                    return m[1], serial, self.fields(m, 16 + fields), m[start:]
            self.s.settimeout(max(0.001, end - time.monotonic()))
            chunk = self.s.recv(65536)
            if not chunk:
                raise ConnectionError("the bus closed the connection")
            self.buf += chunk

    @staticmethod
    def fields(m, end):
        at, out = 16, {}
        while at < end:
            at += -at % 8
            code, n = m[at], m[at + 1]
            sig, at = m[at + 2:at + 2 + n].decode(), at + 3 + n
            if sig == "g":
                n = m[at]
                out[code], at = m[at + 1:at + 1 + n].decode(), at + 2 + n
                continue
            at += -at % 4
            (n,), at = struct.unpack_from("<I", m, at), at + 4
            if sig == "u":
                out[code] = n
            else:
                out[code], at = m[at:at + n].decode(), at + n + 1
        return out

    def reply(self, serial, timeout=5):
        """The answer to the call `serial`: ("return", body) or (the error's name, its text).
        None when none came in that time."""
        end = time.monotonic() + timeout
        while serial not in self.got:
            try:
                kind, _, fields, body = self.next(end - time.monotonic())
            except (socket.timeout, BlockingIOError):
                return None
            if kind == 2:
                self.got[fields[5]] = ("return", body)
            elif kind == 3:
                self.got[fields[5]] = (fields[4], strings(body)[0] if body else "")
        return self.got[serial]

    def settled(self):
        """Every call sent on this connection has been read by the bus, and what it had to say
        until now has been read here."""
        return self.reply(self.send("org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus", "GetId")) is not None

    def own(self, name):
        """Takes `name`, not queueing for it: whether it was given."""
        name = wire_text(name)
        n = self.send("org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus", "RequestName", "su",
                      name + b"\0" * (-len(name) % 4) + struct.pack("<I", 4))
        return self.reply(n) == ("return", struct.pack("<I", 1))

    def answer(self, dest, serial, sig, body, error=None):
        self.serial += 1
        f = b"\x05\x01u\0" + struct.pack("<I", serial) + b"\x06\x01s\0" + wire_text(dest)
        if error:
            f += b"\0" * (-len(f) % 8) + b"\x04\x01s\0" + wire_text(error)
        if sig:
            f += b"\0" * (-len(f) % 8) + b"\x08\x01g\0" + bytes([len(sig)]) + sig.encode() + b"\0"
        m = bytes([0x6c, 3 if error else 2, 1, 1]) + struct.pack("<III", len(body), self.serial, len(f)) + f
        self.s.sendall(m + b"\0" * (-len(m) % 8) + body)

    def close(self):
        try:
            # A thread that reads it is woken, or the connection would stay for as long as it reads.
            self.s.shutdown(socket.SHUT_RDWR)
        except OSError:
            pass
        self.s.close()


def strings(body):
    """The strings a body of nothing else holds."""
    at, out = 0, []
    while at < len(body):
        at += -at % 4
        n = struct.unpack_from("<I", body, at)[0]
        out.append(body[at + 4:at + 4 + n].decode())
        at += 5 + n
    return out


def wire_text(v):
    return struct.pack("<I", len(v.encode())) + v.encode() + b"\0"


def first_type(sig):
    """The complete type that a signature begins with."""
    if sig[0] == "a":
        return "a" + first_type(sig[1:])
    if sig[0] not in "({":
        return sig[0]
    depth = 0
    for i, c in enumerate(sig):
        depth += (c in "({") - (c in ")}")
        if depth == 0:
            return sig[:i + 1]


def marshal(b, sig, v):
    """`v`, of the one complete type `sig`, added to the body `b` (a bytearray) as D-Bus writes it.
    A variant is (its type, its value); a struct and a dictionary's entry are tuples."""
    pad = lambda n: b.extend(b"\0" * (-len(b) % n))
    c, inner = sig[0], sig[1:]
    pad({"y": 1, "v": 1, "t": 8, "(": 8, "{": 8}.get(c, 4))
    if c in "so":
        b.extend(wire_text(v))
    elif c == "y":
        b.append(v)
    elif c in "ub":
        b.extend(struct.pack("<I", v))
    elif c == "t":
        b.extend(struct.pack("<Q", v))
    elif c == "v":
        b.extend(bytes([len(v[0])]) + v[0].encode() + b"\0")
        marshal(b, v[0], v[1])
    elif c in "({":
        fields = inner[:-1]
        for x in v:
            marshal(b, first_type(fields), x)
            fields = fields[len(first_type(fields)):]
    else:
        at = len(b)
        b.extend(bytes(4))
        pad(8 if inner[0] in "t({" else 1)
        start = len(b)
        for x in v:
            marshal(b, inner, x)
        b[at:at + 4] = struct.pack("<I", len(b) - start)
    return b


class Manager:
    """A stand-in for the user manager on the session bus, which the container runs none of: it
    answers StartUnit (after `on_start`, given how many there have been), GetUnit (an error while
    `run` is None) and GetAll with no interface named: a unit's last run, `run` (its two states, and
    four times in microseconds of the machine's clock: PROPERTIES), among properties of the other
    types a unit has."""
    OTHERS = [("Id", ("s", "app.service")), ("Names", ("as", ["app.service"])), ("Job", ("(uo)", (0, "/"))), ("InvocationID", ("ay", [1, 2, 3])),
              ("CanStart", ("b", 1)), ("Conditions", ("a(sbbsu)", [])), ("Environment", ("as", [])),
              ("ExecStart", ("a(sasbttttuu)", [("/bin/false", ["/bin/false", "x"], 0, 1, 2, 3, 4, 5, 6)]))]
    PROPERTIES = ("ActiveState", "SubState", "InactiveExitTimestampMonotonic", "InactiveEnterTimestampMonotonic", "ActiveEnterTimestampMonotonic",
                  "ExecMainStartTimestampMonotonic")

    def __init__(self):
        import threading
        self.run, self.on_start, self.starts, self.asked = None, lambda n: None, 0, 0
        self.w = Wire()
        self.owns = self.w.own("org.freedesktop.systemd1")
        threading.Thread(target=self.serve, daemon=True).start()

    def serve(self):
        while True:
            try:
                kind, serial, fields, body = self.w.next(3600)
            except (OSError, ConnectionError):
                return
            if kind != 1:
                continue
            member = fields[3]
            if member == "StartUnit":
                self.starts += 1
                self.on_start(self.starts)
                self.w.answer(fields[7], serial, "o", wire_text("/org/freedesktop/systemd1/job/1"))
            elif member == "GetUnit" and self.run:
                self.asked += 1
                self.w.answer(fields[7], serial, "o", wire_text("/org/freedesktop/systemd1/unit/app"))
            elif member == "GetAll" and strings(body) == [""] and self.run:
                run = [(name, ("s" if isinstance(v, str) else "t", v)) for name, v in zip(self.PROPERTIES, self.run)]
                self.w.answer(fields[7], serial, "a{sv}", bytes(marshal(bytearray(), "a{sv}", self.OTHERS[:4] + run + self.OTHERS[4:])))
            else:
                self.w.answer(fields[7], serial, "s", wire_text("no such unit"), error="org.freedesktop.systemd1.NoSuchUnit")

    def close(self):
        self.w.close()


class StandIn:
    """What owns the app's name in the app's place, and answers each call `after` seconds later: as taken,
    or with the error `error`, its connection then closed, and the name gone with it."""

    def __init__(self, error=None, after=0):
        import threading
        self.error, self.after, self.calls, self.w = error, after, 0, Wire()
        self.owns = self.w.own(ID)
        threading.Thread(target=self.serve, daemon=True).start()

    def serve(self):
        while True:
            try:
                kind, serial, fields, _ = self.w.next(3600)
                if kind != 1:
                    continue
                self.calls += 1
                time.sleep(self.after)
                self.w.answer(fields[7], serial, "s" if self.error else "", wire_text("a stand-in") if self.error else b"", error=self.error)
            except (OSError, ConnectionError):
                return
            if self.error:
                self.w.close()
                return


def not_started(work):
    """A start that ended before it owned its name (T714)."""
    d = os.path.join(work, "not-started")
    units = os.path.join(d, "units")
    os.makedirs(units)
    open(os.path.join(units, f"app-{ID}.service"), "w").close()
    # What the bus starts for the name: a program that never takes it, as one the user manager
    # was asked for and that died is to the bus. The bus holds the calls meanwhile.
    pids = os.path.join(d, "pids")
    script = os.path.join(d, "start.sh")
    with open(script, "w") as f:
        f.write(f"#!/bin/sh\necho $$ >> '{pids}'\nexec sleep 60\n")
    os.chmod(script, 0o755)
    services = os.path.join(os.environ["XDG_RUNTIME_DIR"], "dbus-1", "services")
    os.makedirs(services, exist_ok=True)
    service = os.path.join(services, ID + ".service")
    with open(service, "w") as f:
        f.write(f"[D-BUS Service]\nName={ID}\nExec={script}\n")
    subprocess.run(["gdbus", "call", "--session", "--dest", "org.freedesktop.DBus", "--object-path", "/org/freedesktop/DBus",
                    "--method", "org.freedesktop.DBus.ReloadConfig"], capture_output=True, timeout=10)
    now = lambda: time.monotonic_ns() // 1000

    def failed_run():
        """A run that ended before it had its name, the one before it having had it, as its unit stops."""
        t = now()
        return ["deactivating", "stop-post", t - 300_000, t - 400_000, t - 5_000_000, t - 290_000]

    def helper(status="1", in_unit=True):
        """What the unit runs as it stops, given the program's status as the manager gives it."""
        t = time.monotonic()
        p = subprocess.run([NODE, CLI, "did-not-start", ID], capture_output=True, text=True, timeout=20,
                           env=env(KIT_TEST_IMAGE_UNITS=units, KIT_TRACE_LAUNCH="1", SERVICE_RESULT="success" if status == "0" else "exit-code",
                                   EXIT_CODE="exited", EXIT_STATUS=status, **({"KIT_TEST_OWN_UNIT": "1"} if in_unit else {})))
        return p.returncode, p.stderr.strip()[-300:], round((time.monotonic() - t) * 1000)

    def terminal(*args, kit=PLAIN, extra=None):
        folder = os.path.join(d, "terminal")
        os.makedirs(folder, exist_ok=True)
        with open(os.path.join(folder, "package.json"), "w") as f:
            json.dump({"name": "launches-not-started", "private": True, "kit": kit}, f)
        t = time.monotonic()
        p = subprocess.run([NODE, CLI, "start", "--bundle", BUNDLE, *args], cwd=folder, capture_output=True, text=True, timeout=30,
                           env=env(LAUNCHES_OUT=os.path.join(folder, "launches.jsonl"), KIT_TEST_IMAGE_UNITS=units, **(extra or {})))
        return p.returncode, p.stderr.strip()[-300:], round((time.monotonic() - t) * 1000)

    manager, held, app = Manager(), [], None
    try:
        # Two callers wait; the run that was made for them never had its name.
        for member in ("Activate", "Open"):
            w = Wire()
            held.append((w, w.send(ID, PATH, "org.freedesktop.Application", member)))
            w.settled()
        waiting = [w.got.get(n) for w, n in held]
        manager.run = failed_run()
        code, said, ms = helper()
        answers = [w.reply(n, 2) for w, n in held]
        check("launches.not-started.answered", manager.owns and waiting == [None, None] and code == 0
              and answers == [("com.rougeos.Launch.DidNotStart", ID)] * 2 and owner_pid() is None,
              {"stand_in": manager.owns, "before": waiting, "status": code, "said": said, "helper_ms": ms, "answers": answers, "owner_pid": owner_pid()})

        # One caller waits for the next start: what the unit runs leaves it to it, each time.
        w = Wire()
        n = w.send(ID, PATH, "org.freedesktop.Application", "Activate", "a{sv}", b"\0" * 8)
        w.settled()
        t = now()
        had_name = ["deactivating", "stop-post", t - 300_000, t - 400_000, t - 200_000, t - 290_000]
        left = {}
        for label, run, status, in_unit in (("ended-well", failed_run(), "0", True), ("had-its-name", had_name, "1", True),
                                              ("manager-silent", None, "1", True), ("not-the-unit", failed_run(), "1", False)):
            manager.run, asked = run, manager.asked
            code, said, ms = helper(status, in_unit)
            w.settled()
            left[label] = {"status": code, "said": said, "ms": ms, "asked": manager.asked - asked, "answer": w.got.get(n), "owner_pid": owner_pid()}
        app = Started(work, "not-started-next", PLAIN, args=("--from-bus",))
        answer = w.reply(n, 30)
        app.wait_launches(1)
        check("launches.not-started.left-to-the-next", all(x["answer"] is None and x["owner_pid"] is None for x in left.values())
              and [x["status"] for x in left.values()] == [0, 0, 1, 1] and [x["asked"] for x in left.values()] == [0, 1, 0, 0]
              and answer and answer[0] == "return" and app.launches() == [{"kind": "activate"}],
              {"left": left, "answer": answer, "launches": app.launches(), "stderr": None if answer else app.stderr()})

        # The app owns its name: nothing of it is taken.
        manager.run = failed_run()
        code, said, _ = helper()
        after = gdbus("Activate", "{}")
        app.wait_launches(2)
        check("launches.not-started.name-owned", code == 0 and owner_pid() == app.p.pid and after[0] == 0 and len(app.launches()) == 2,
              {"status": code, "said": said, "owner_pid": owner_pid(), "pid": app.p.pid, "activate_after": after, "launches": app.launches()})
        app.stop()
        wait_for(lambda: owner_pid() is None, 10, 0.05)

        # A start from a terminal, whose unit's run ends without the name; and one whose unit was
        # still ending when it was asked first, a run that had its name: it asks again.
        def runs(n):
            t = now()
            manager.run = ["failed", "failed", t - 20, now(), t - 5_000_000, t - 10]

        manager.starts, manager.on_start = 0, runs
        code, said, ms = terminal()
        check("launches.not-started.terminal", code == 1 and f"{ID} did not start" in said and manager.starts == 1 and ms < 5000,
              {"status": code, "said": said, "start_ms": ms, "unit_starts": manager.starts})

        def ends_first(n):
            t = now()
            if n == 1:
                manager.run = ["inactive", "dead", t - 300_000, now(), t - 200_000, t - 290_000]
            else:
                runs(n)

        manager.starts, manager.on_start = 0, ends_first
        code, said, ms = terminal()
        check("launches.not-started.terminal-after-an-end", code == 1 and f"{ID} did not start" in said and manager.starts == 2 and ms < 5000,
              {"status": code, "said": said, "start_ms": ms, "unit_starts": manager.starts})

        # One whose program could not even begin.
        def cannot_begin(n):
            t = now()
            manager.run = ["failed", "failed", t - 20, now(), t - 5_000_000, 0]

        manager.starts, manager.on_start = 0, cannot_begin
        code, said, ms = terminal()
        check("launches.not-started.terminal-cannot-begin", code == 1 and f"{ID} did not start" in said and manager.starts == 1 and ms < 5000,
              {"status": code, "said": said, "start_ms": ms, "unit_starts": manager.starts})

        # The app that comes is told to end while the launch sent to it waits, for longer than a name
        # is waited for: the launch goes to the next.
        came = []

        def ends_with_it(n):
            came.append(StandIn("com.rougeos.Launch.Ending", after=1.2) if n == 1 else StandIn())

        manager.run, manager.starts, manager.on_start = None, 0, ends_with_it
        unchecked = {"KIT_TEST_OWNER_UNCHECKED": "1"}
        code, said, ms = terminal(extra={**unchecked, "KIT_TEST_UNIT_WITHIN_MS": "1000"})
        check("launches.not-started.terminal-sent-again", code == 0 and manager.starts == 2 and [(s.owns, s.calls) for s in came] == [(True, 1)] * 2,
              {"status": code, "said": said, "start_ms": ms, "unit_starts": manager.starts, "came": [(s.owns, s.calls) for s in came]})
        for s in came:
            s.w.close()
        wait_for(lambda: owner_pid() is None, 10, 0.02)

        # A start with no launch of its own, the name held in the app's unit: the manager says whether by
        # the app. Not known, it is no success; held by what answers for a start that failed, neither.
        s = StandIn()
        manager.starts, manager.on_start = 0, lambda n: (s.w.close(), runs(n))
        found, t = {}, now()
        for label, run in (("not-known", None), ("runs", ["active", "running", t - 300_000, t - 400_000, t - 200_000, t - 290_000]), ("failed", failed_run())):
            manager.run = run
            found[label] = terminal("--windowless", kit=KEPT, extra=unchecked)
        check("launches.not-started.terminal-windowless", s.owns and s.calls == 0 and [f[0] for f in found.values()] == [1, 0, 1] and manager.starts == 1
              and "did not say whether" in found["not-known"][1] and f"{ID} did not start" in found["failed"][1], {**found, "unit_starts": manager.starts, "calls": s.calls})
        s.w.close()
        wait_for(lambda: owner_pid() is None, 10, 0.02)

        # A file opened in it from another app (`@rouge-kit/apps`), whether its unit's start fails or
        # it comes and says that its code did not load: a start that failed, told at once.
        share, path = os.path.join(d, "share"), os.path.join(d, "a.kit")
        for name, text in (("mime/globs2", "50:x-kit/test:*.kit\n"),
                           (f"applications/{ID}.desktop", f"[Desktop Entry]\nType=Application\nName=App\nDBusActivatable=true\nMimeType=x-kit/test;\n")):
            os.makedirs(os.path.dirname(os.path.join(share, name)), exist_ok=True)
            with open(os.path.join(share, name), "w") as f:
                f.write(text)
        open(path, "w").close()
        apps = "file://" + os.path.join(KIT, "packages", "apps", "src", "index.ts")
        code = f"""import {{ openFile }} from {json.dumps(apps)};
            const began = Date.now();
            const {{ kind }} = await openFile({json.dumps(path)});
            console.log(JSON.stringify([kind, Date.now() - began]));
            process.exit(0);"""

        def opened():
            p = subprocess.run([NODE, "--input-type=module", "-e", code], capture_output=True, text=True, timeout=60,
                               env=env(KIT_TEST_IMAGE_UNITS=units, KIT_TEST_IMAGE_SHARE=share, KIT_TEST_MIME_DIR=os.path.join(share, "mime"),
                                       KIT_TEST_OWN_FOLDER=os.path.join(d, "temporary"), **unchecked))
            return json.loads(p.stdout) if p.stdout else [p.stderr[-400:], 0]

        manager.run, manager.starts, manager.on_start = None, 0, runs
        by_unit, unit_starts = opened(), manager.starts
        s = StandIn("com.rougeos.Launch.DidNotStart")
        manager.run, manager.starts = None, 0
        by_app = opened()
        check("launches.not-started.opened-from-another", by_unit[0] == by_app[0] == "startFailed" and max(by_unit[1], by_app[1]) < 5000
              and unit_starts == 1 and manager.starts == 0 and s.owns and s.calls == 1,
              {"by_unit": by_unit, "unit_starts": unit_starts, "by_app": by_app, "calls": s.calls})
        s.w.close()
        wait_for(lambda: owner_pid() is None, 10, 0.02)

        # The name still held for a process that has ended: the start waits, and is the app.
        met = {}
        for label, is_reaped in (("reaped", True), ("not-reaped", False)):
            s, reap = name_of_an_ended_process(is_reaped)
            app = Started(work, f"not-started-{label}", PLAIN, extra={"KIT_TRACE_LAUNCH": "1"})
            asked = wait_for(lambda: traced(app, "owner") or not app.alive(), 30, 0.005)
            read = [o["read"] for o in traced(app, "owner")][:1]
            s.close()
            owned = wait_for(lambda: owner_pid() == app.p.pid, 10, 0.02)
            app.wait_launches(1)
            met[label] = {"asked": bool(asked), "read": read, "owned": bool(owned), "launches": app.launches(), "stderr": None if owned else app.stderr()}
            app.stop()
            reap()
            wait_for(lambda: owner_pid() is None, 10, 0.05)
        check("launches.not-started.name-of-an-ended-process",
              all(m["read"] == ["Ended"] and m["owned"] and m["launches"] == [{"kind": "activate"}] for m in met.values()), met)

        # No session bus: the unit's own start fails, and so does one that cannot tell whether it is
        # that, where another goes on.
        no_bus = {"DBUS_SESSION_BUS_ADDRESS": f"unix:path={d}/no-bus", "KIT_TEST_IMAGE_UNITS": units}
        failed = {}
        for how in ("1", "unknown"):
            app = Started(work, f"not-started-no-name-unit-{how}", PLAIN, args=("--from-bus",), extra={**no_bus, "KIT_TEST_OWN_UNIT": how})
            ended = wait_for(lambda: not app.alive(), 30, 0.02)
            failed[how] = {"ended": bool(ended), "status": app.p.poll(), "launches": app.launches(), "stderr": app.stderr()[-400:]}
            app.stop()
        app = Started(work, "not-started-no-name", PLAIN, extra=no_bus)
        app.wait_launches(1, 30)
        other = {"alive": app.alive(), "launches": app.launches(), "stderr": app.stderr()[-400:]}
        app.stop()
        check("launches.not-started.no-name", all(u["ended"] and u["status"] == 1 and u["launches"] == [] for u in failed.values())
              and "cannot start without it" in failed["1"]["stderr"] and "could not be read" in failed["unknown"]["stderr"]
              and other["alive"] and other["launches"] == [{"kind": "activate"}] and "owns no name there" in other["stderr"],
              {"unit": failed, "other": other})
    finally:
        os.remove(service)
        manager.close()
        for w, _ in held:
            w.close()
        if app:
            app.stop()
        try:
            for pid in open(pids).read().split():
                os.kill(int(pid), signal.SIGKILL)
        except (OSError, ValueError):
            pass


def loading(work):
    """The answer to a launch given while the app's code loads (T714). The app's loading waits for
    a file of the check, which says how it ends."""
    services = os.path.join(os.environ["XDG_RUNTIME_DIR"], "dbus-1", "services")
    os.makedirs(services, exist_ok=True)
    NAMES = {how: ID + "Load" + how.capitalize() for how in ("go", "throw", "throw_unwritable", "kill", "bound", "ended", "given", "given_throw", "in_hand", "unmade", "closed")}
    for how, name in NAMES.items():
        d = os.path.join(work, f"loading-{how}")
        os.makedirs(d)
        with open(os.path.join(d, "package.json"), "w") as f:
            json.dump({"name": "launches-loading", "private": True, "kit": {**PLAIN, "opens": ["inode/directory"], "id": name}}, f)
        with open(os.path.join(d, "start.sh"), "w") as f:
            f.write("#!/bin/sh\n")
            for k in ("WAYLAND_DISPLAY", "XDG_RUNTIME_DIR", "DBUS_SESSION_BUS_ADDRESS", "PATH", "HOME"):
                f.write(f"export {k}='{os.environ.get(k, '')}'\n")
            if how == "bound":
                f.write("export KIT_TEST_LOADED_WITHIN_MS=1500\n")
            if how in ("given", "given_throw"):
                f.write("export LAUNCHES_LOAD_AFTER_RENDER=1\n")
            if how == "in_hand":
                f.write("export KIT_TEST_ANSWERS_HELD=1\n")
            if how == "unmade":
                f.write("export KIT_TEST_SERVING_ENDS=unmade\n")
            if how == "closed":
                f.write("export KIT_TEST_SHOW_BEFORE_CONTENT=1\n")
            f.write(f"export LAUNCHES_OUT='{d}/launches.jsonl' LAUNCHES_LOAD_WHEN='{d}/when' RUNE_CPU_FIRST=only KIT_TRACE_LAUNCH=1 KIT_TRACE_WINDOW=1\n"
                    f"unset KIT_NEW_INSTANCE\ncd '{d}'\n'{NODE}' '{CLI}' start --bundle '{BUNDLE}' --size 400x300 --from-bus 2>>'{d}/app.err'\necho $? > '{d}/status'\n")
        os.chmod(os.path.join(d, "start.sh"), 0o755)
        with open(os.path.join(services, name + ".service"), "w") as f:
            f.write(f"[D-BUS Service]\nName={name}\nExec={d}/start.sh\n")
    subprocess.run(["gdbus", "call", "--session", "--dest", "org.freedesktop.DBus", "--object-path", "/org/freedesktop/DBus",
                    "--method", "org.freedesktop.DBus.ReloadConfig"], capture_output=True, timeout=10)

    def lines(path, what):
        try:
            return [l.strip() for l in open(path, errors="replace") if what in l]
        except OSError:
            return []

    for how, name in NAMES.items():
        d, w, second = os.path.join(work, f"loading-{how}"), Wire(), None
        try:
            send = lambda: w.send(name, "/" + name.replace(".", "/"), "org.freedesktop.Application", "Activate", "a{sv}", b"\0" * 8)
            held = lambda n: how in ("given", "given_throw") or wait_for(lambda: len(lines(f"{d}/app.err", '"item":"launch:activate"')) >= n, 30, 0.01)
            calls = [send()]
            if how == "unmade":
                # Both held by the bus as the start begins; it has no thread to serve them, and ends.
                calls.append(send())
                began = True
            else:
                began = bool(wait_for(lambda: lines(f"{d}/launches.jsonl", '"evaluated"'), 30, 0.01))
                calls.append(send())
                began = began and bool(held(2))
            if how in ("given", "given_throw"):
                began = began and bool(wait_for(lambda: len(lines(f"{d}/launches.jsonl", '"event":"launch"')) >= 2, 10, 0.01))
            elif how in ("throw", "ended"):
                second = subprocess.Popen([NODE, CLI, "start", "--bundle", BUNDLE], cwd=d, env=env(LAUNCHES_OUT=f"{d}/second.jsonl", **PAINTER_ENV["cpu"]),
                                          stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True)
                began = began and bool(held(3))
            w.settled()
            before = [w.got.get(n) for n in calls] if how != "unmade" else [None, None]
            t = time.monotonic()
            if how == "unmade":
                pass
            elif how == "closed":
                # Once its window is there: a kill that names no window does nothing.
                began = began and bool(wait_for(lambda: subprocess.run(["swaymsg", f"[pid={owner_pid(name)}] kill"], capture_output=True, timeout=5).returncode == 0, 10, 0.05))
            elif how in ("ended", "given", "in_hand"):
                os.kill(owner_pid(name), signal.SIGTERM)
            elif how != "bound":
                with open(f"{d}/when.new", "w") as f:
                    f.write({"given_throw": "throw", "throw_unwritable": "throw-unwritable"}.get(how, how))
                os.rename(f"{d}/when.new", f"{d}/when")
            answers = [w.reply(n, 15) for n in calls]
            ms = round((time.monotonic() - t) * 1000)
            said, next_launches = None, None
            if how == "ended":
                # The start from a terminal sends its launch again, and with the name free is the app.
                wait_for(lambda: lines(f"{d}/second.jsonl", '"event":"launch"'), 20, 0.02)
                next_launches = [json.loads(l)["launch"] for l in lines(f"{d}/second.jsonl", '"event":"launch"')]
                said = [second.poll(), owner_pid(name) == second.pid]
            elif second:
                _, err = second.communicate(timeout=20)
                said = [second.returncode, err.strip()[-200:]]
            if how == "bound":
                with open(f"{d}/when.new", "w") as f:
                    f.write("go")
                os.rename(f"{d}/when.new", f"{d}/when")
            if how in ("go", "bound"):
                wait_for(lambda: len(lines(f"{d}/launches.jsonl", '"event":"launch"')) >= 2, 10, 0.02)
            else:
                wait_for(lambda: os.path.exists(f"{d}/status"), 10, 0.02)
            launches = len(lines(f"{d}/launches.jsonl", '"event":"launch"'))
            status = lines(f"{d}/status", "")
            code = [json.loads(l) for l in lines(f"{d}/app.err", '"what":"code"')]
            want = {"go": "return", "bound": "return", "throw": "com.rougeos.Launch.DidNotStart", "kill": "org.freedesktop.DBus.Error.NoReply",
                    "ended": "com.rougeos.Launch.Ending", "given": "return", "closed": "return",
                    "given_throw": "com.rougeos.Launch.DidNotStart", "throw_unwritable": "com.rougeos.Launch.DidNotStart",
                    "unmade": "com.rougeos.Launch.DidNotStart", "in_hand": "com.rougeos.Launch.Ending"}[how]
            ok = began and before == [None, None] and all(a and a[0] == want for a in answers)
            if how in ("go", "bound"):
                ok = ok and launches == 2 and [(c["how"], c["answered"]) for c in code] == [({"go": "loaded", "bound": "bound"}[how], 2)]
            elif how == "throw":
                ok = ok and [a[1] for a in answers] == [name] * 2 and status == ["1"] and launches == 0 and said[0] == 1 and f"{name} did not start" in said[1]
            elif how == "ended":
                ok = ok and launches == 0 and next_launches == [{"kind": "activate"}] and said == [None, True] and [(c["how"], c["answered"]) for c in code] == [("taken-back", 3)]
            elif how == "given":
                ok = ok and launches == 2 and status == ["0"] and [(c["how"], c["answered"]) for c in code] == [("ended", 2)]
            elif how == "closed":
                ok = ok and launches == 0 and status == ["0"] and [(c["how"], c["answered"]) for c in code] == [("ended", 2)]
            elif how == "given_throw":
                ok = ok and [a[1] for a in answers] == [name] * 2 and status == ["1"] and launches == 2 and [(c["how"], c["answered"]) for c in code] == [("failed", 2)]
            elif how == "in_hand":
                ok = ok and launches == 0 and [(c["how"], c["answered"]) for c in code] == [("taken-back", 2)]
            elif how in ("throw_unwritable", "unmade"):
                ok = ok and [a[1] for a in answers] == [name] * 2 and status == ["1"] and launches == 0 and [c["how"] for c in code] == ([] if how != "unmade" else ["unserved"])
            check(f"launches.loading.{how.replace('_', '-')}" + (".unheld" if how == "closed" else ""), ok, {"began": began, "next": next_launches, "before": before, "answers": [a and [a[0], str(a[1])[-120:]] for a in answers], "answer_ms": ms,
                                                  "launches": launches, "status": status, "code": code, "terminal": said,
                                                  "stderr": None if ok else "".join(lines(f"{d}/app.err", ""))[-600:]})
        finally:
            w.close()
            os.remove(os.path.join(services, name + ".service"))
            pid = owner_pid(name)
            if pid:
                os.kill(pid, signal.SIGTERM)
                wait_for(lambda: owner_pid(name) is None, 5, 0.05)
            if second and second.poll() is None:
                second.kill()


# Run by `say_if_stuck`: after argv[1] seconds, on standard error, what each thread of the parent
# waits for, the list of processes, each pipe the parent holds with every process that holds an end
# of it (pid:descriptor, r or w), the processes it could not look into and the kernel. Then, for a
# pipe the parent reads from, the pipe's own word on whether anyone can still write to it, asked of
# a second reader: bytes that wait, or else end of file (nobody can) or "would block" (somebody
# holds a writing end that the list does not show). At the last a signal to the parent. A read may
# go on after one of these steps only because the step woke it (closing a second reader wakes the
# readers of a pipe with no writer), so what the parent's main thread waits for is said after each
# one; the stacks are written again at the signal (T1633).
SAY_WHERE = """
import fcntl, os, signal, struct, subprocess, sys, termios, time
time.sleep(float(sys.argv[1]))
os.dup2(2, 1)
parent = os.getppid()

def waits(after):
    time.sleep(0.5)
    try:
        now = open(f"/proc/{parent}/wchan").read()
    except OSError as e:
        now = e.strerror
    print(f"after {after}, the main thread waits in: {now}", flush=True)

waits("nothing")
for task in os.listdir(f"/proc/{parent}/task"):
    seen = []
    for what in ("wchan", "syscall"):
        try:
            seen.append(f"{what} {open(f'/proc/{parent}/task/{task}/{what}').read().strip()}")
        except OSError as e:
            seen.append(f"{what} {e.strerror}")
    print(f"thread {task}:", ", ".join(seen), flush=True)
subprocess.run(["ps", "-eo", "pid,ppid,stat,etimes,wchan:24,args"])
ends, unread = {}, []
for pid in filter(str.isdigit, os.listdir("/proc")):
    try:
        for fd in os.listdir(f"/proc/{pid}/fd"):
            to = os.readlink(f"/proc/{pid}/fd/{fd}")
            if to.startswith("pipe:"):
                flags = open(f"/proc/{pid}/fdinfo/{fd}").read().split("flags:")[1].split()[0]
                ends.setdefault(to, []).append((int(pid), int(fd), "w" if int(flags, 8) & 1 else "r"))
    except PermissionError:
        unread.append(pid)
    except OSError:  # it ended meanwhile
        pass
mine = []
for to, held in ends.items():
    if any(pid == parent for pid, _, _ in held):
        print(to, *(f"{pid}:{fd}{way}" for pid, fd, way in held), flush=True)
        mine += [(to, fd) for pid, fd, way in held if pid == parent and way == "r"]
print("not looked into:", " ".join(unread) or "none", flush=True)
print("kernel:", os.uname().release, flush=True)
waits("the lists")
for to, fd in mine:
    try:
        second = os.open(f"/proc/{parent}/fd/{fd}", os.O_RDONLY | os.O_NONBLOCK)
        waits(f"opening a second reader of {to} (descriptor {fd})")
        count = struct.unpack("i", fcntl.ioctl(second, termios.FIONREAD, bytes(4)))[0]
        if count:
            said = f"{count} bytes wait in it"
        else:
            try:
                os.read(second, 1)
                said = "end of file: nobody can write to it any more"
            except BlockingIOError:
                said = "would block: somebody holds a writing end"
        print(f"{to} read by {parent}:{fd}: {said}", flush=True)
        waits(f"asking it")
        os.close(second)
        waits(f"closing it")
    except OSError as e:
        print(f"{to} read by {parent}:{fd}: {e!r}", flush=True)
print("signal to the check", flush=True)
os.kill(parent, signal.SIGUSR1)
waits("the signal")
"""


def say_if_stuck():
    """Shortly before this script is stopped (240 s, parts/*-launches.sh), the log gets where each of its
    threads is, who holds the other ends of its pipes and what every process waits for. It was twice
    stopped after two minutes of silence, the second time in the start of a program, which waits until
    nobody holds the writing end of a pipe (T661). None needs this script to run on: the first is
    written by a thread of the interpreter's own, the rest by a process of its own, returned to be ended."""
    faulthandler.dump_traceback_later(STUCK_AFTER_S)
    faulthandler.register(signal.SIGUSR1)
    stuck = subprocess.Popen([sys.executable, "-c", SAY_WHERE, str(STUCK_AFTER_S)])
    # That process may read which call each thread is in, where Yama lets only a parent do so.
    ctypes.CDLL(None).prctl(0x59616D61, stuck.pid, 0, 0, 0)  # PR_SET_PTRACER
    return stuck


def main():
    if not os.path.exists(BUNDLE):
        print(f"FAIL launches.bundle {BUNDLE} is missing: behaviour.sh builds it")
        return 1
    stuck = say_if_stuck()
    try:
        return run_parts()
    finally:
        faulthandler.cancel_dump_traceback_later()
        stuck.kill()
        stuck.wait()


def run_parts():
    with tempfile.TemporaryDirectory(prefix="launches-") as work:
        parts = (plain, handoff, together, kept, kept_release, opens, odd_names, within, first_launches, exec_line, activated, from_bus, not_started, loading, private_tmp, copies, serving)
        only = [p for p in os.environ.get("LAUNCHES_PARTS", "").split(",") if p]
        if ROOTS:
            parts = (roots,)
        for part in parts:
            if only and part.__name__ not in only:
                continue
            try:
                part(work)
            except Exception as e:  # a part that cannot run is a failure, and the others still run
                check(f"launches.{part.__name__}.ran", False, repr(e))
        # No reply was sent or dropped while a lock of ours was held, in any app of the part (the
        # checks' build writes a line when one is: T584). And every trace line of every app is whole:
        # the app's JavaScript writes to the same log from another thread (T661).
        under, watched, broken, traces = [], 0, [], 0
        for root, _, files in os.walk(work):
            for name in files:
                try:
                    with open(os.path.join(root, name), errors="replace") as f:
                        for l in f:
                            under += [l.strip()] if '"reply-under-lock"' in l else []
                            watched += '"lock-watch"' in l
                            if '"event":"trace-launch"' in l:
                                traces += 1
                                try:
                                    json.loads(l)
                                except ValueError:
                                    broken.append(f"{name}: {l.strip()}")
                except OSError:
                    pass
        if not watched and ROOTS:
            pass  # No reply is deferred in these.
        elif not watched:
            not_judged("launches.no-reply-under-lock", "no app watched a reply: " + NO_HOOKS + ", or no part run deferred one", {})
        else:
            check("launches.no-reply-under-lock", not under, {"lines": under[:4], "apps_watched": watched})
        check("launches.whole-lines", not broken, {"lines": traces, "broken": len(broken), "first": broken[:3]})
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
