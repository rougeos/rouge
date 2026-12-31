"""What a piece of the shell holds and hands on (T431, layer 1 of its security reading): a kit
piece started the way our compositor starts it, with its display connection (WAYLAND_SOCKET, a
connection to the session's compositor) and the compositor's feed (ROUGE_SHELL_FEED, one end of a
socket pair) handed as inheritable descriptors named in its environment. Twice: as a piece that
reads the feed (`readsShellFeed` in its declaration) and as one that does not.

- a child the piece starts with the environment it gives any child, as the app starts (before
  the renderer has connected) and once its surface is shown, holds neither descriptor and has
  neither variable;
- the piece holds its display connection close-on-exec, and the feed too when it reads it;
- the piece that reads the feed gets its number from the framework and reads the lines written
  to the other end; the piece that does not gets no number, and no longer holds the feed;
- the piece that draws the locked screen (`drawsLock`) holds its line (ROUGE_SHELL_LOCK) close-on-exec,
  and its children have neither that nor its variable; a piece that does not declare it gets none;
- the piece that draws personal setup (`drawsPersonalSetup`; T2964) holds its line (ROUGE_SHELL_SETUP) the
  same way;
- a piece that draws nothing (the painter's kind, test/app/painterProbe.tsx): its children, as
  its script starts and after it asked to serve as the painter, have neither variable nor
  descriptor; it connects from the descriptor the launcher kept, and holds it no more after;
- a feed's number that is not a socket is left alone (said, not read, not closed);
- a native module that cannot mark descriptors close-on-exec ends the start with one line.

The piece is test/app/feedProbe.tsx; its declaration is written by this check in a folder of its
own. Linux, in the headless session:

    python3 packages/components/test/shell_feed.py     # after building test/app/feedProbe.tsx

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import fcntl, json, os, socket, subprocess, sys, tempfile, threading, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "feedProbe.mjs")
PAINTER_BUNDLE = os.path.join(HERE, "app", "dist", "painterProbe.mjs")
CLI = os.path.join(KIT, "packages", "cli", "node", "cli.mjs")
FOCUS = {"app_id": "com.rougeos.FeedProbeFocus", "title": "A title"}
CLOEXEC = 0o2000000


def target(pid, fd):
    try:
        return os.readlink(f"/proc/{pid}/fd/{fd}")
    except OSError:
        return None


def is_cloexec(pid, fd):
    try:
        line = [l for l in open(f"/proc/{pid}/fdinfo/{fd}").read().splitlines() if l.startswith("flags:")][0]
        return bool(int(line.split()[1], 8) & CLOEXEC)
    except (OSError, IndexError):
        return None


def start(tag, kit, bundle, last, feed_end=None, extra_env=None, line="ROUGE_SHELL_FEED"):
    """Starts `bundle` as a piece declared by `kit`, handed a display connection and a feed (or
    `feed_end`, a descriptor to hand as the feed instead; or the locked screen's line, by the
    variable `line`), both inheritable, as the compositor hands them; waits for the probe's line `last` (or the process's end). Returns what it saw."""
    folder = tempfile.mkdtemp(prefix=f"shell-feed-{tag}-")
    with open(os.path.join(folder, "package.json"), "w") as f:
        json.dump({"name": "feed-probe", "private": True, "type": "module", "kit": kit}, f)
    display = socket.socket(socket.AF_UNIX)
    display.connect(os.path.join(os.environ["XDG_RUNTIME_DIR"], os.environ["WAYLAND_DISPLAY"]))
    ours, theirs = socket.socketpair()
    feed = feed_end if feed_end is not None else theirs.fileno()
    for fd in (display.fileno(), feed):
        fcntl.fcntl(fd, fcntl.F_SETFD, 0)  # inheritable, as the compositor hands them
    handed = {"display": target("self", display.fileno()), "feed": target("self", feed)}
    env = dict(os.environ, WAYLAND_SOCKET=str(display.fileno()), **{line: str(feed)}, **(extra_env or {}))
    for k in ("WAYLAND_DISPLAY", "KIT_SHELL", "KIT_INSPECT"):
        env.pop(k, None)
    ours.sendall((json.dumps({"feed": 1}) + "\n" + json.dumps({"focus": FOCUS}) + "\n").encode())
    p = subprocess.Popen(["node", CLI, "start", "--bundle", bundle], cwd=folder, env=env,
                         pass_fds=(display.fileno(), feed), stdout=subprocess.DEVNULL,
                         stderr=subprocess.PIPE, text=True)
    numbers = {"display": display.fileno(), "feed": feed}
    display.close()
    theirs.close()
    lines = []
    reader = threading.Thread(target=lambda: lines.extend(iter(p.stderr.readline, "")), daemon=True)
    reader.start()
    end = time.time() + 60
    while time.time() < end and not any(l.startswith(last) for l in list(lines)) and p.poll() is None:
        time.sleep(0.1)
    flags = {k: is_cloexec(p.pid, n) for k, n in numbers.items()}
    now = {k: target(p.pid, n) for k, n in numbers.items()}
    p.terminate()
    try:
        p.wait(timeout=10)
    except subprocess.TimeoutExpired:
        p.kill()
    reader.join(timeout=5)
    ours.close()
    return {"lines": lines, "probe": [l.rstrip("\n") for l in lines if l.startswith("feed-probe ")], "flags": flags,
            "now": now, "handed": handed, "exit": p.returncode}


def child_checks(tag, seen, whens):
    handed = seen["handed"]
    for when in whens:
        said = [l.split(": ", 1)[1] for l in seen["probe"] if l.startswith(f"feed-probe {when}: ")]
        fds = [l for l in said if l.startswith("fd ")]
        held = [l for l in fds if any(t and l.endswith(" " + t) for t in handed.values())]
        check(f"shell-feed.{tag}.child-{when}-holds-no-descriptor", fds != [] and held == [], {"handed": handed, "child": fds})
        variables = [l for l in said if l.startswith("env ")]
        check(f"shell-feed.{tag}.child-{when}-has-no-variable",
              variables == [f"env {k}=unset" for k in ("WAYLAND_SOCKET", "ROUGE_SHELL_FEED", "ROUGE_SHELL_LOCK", "ROUGE_SHELL_SETUP")], variables)


def run(tag, reads_feed):
    kit = {"id": "com.rougeos.FeedProbe", "name": "Feed probe", "hasWindow": False}
    if reads_feed:
        kit["readsShellFeed"] = True
    seen = start(tag, kit, BUNDLE, "feed-probe shown: end")
    if not any(l.startswith("feed-probe shown: end") for l in seen["probe"]):
        check(f"shell-feed.{tag}.started", False, {"exit": seen["exit"], "log": "".join(seen["lines"])[-1500:]})
        return
    child_checks(tag, seen, ("start", "shown"))
    flags, handed = seen["flags"], seen["handed"]
    if reads_feed:
        check(f"shell-feed.{tag}.piece-holds-them-close-on-exec", flags == {"display": True, "feed": True}, flags)
    else:
        # Closed by the launcher: the number may be reused, but never for the feed handed.
        check(f"shell-feed.{tag}.piece-holds-the-display-close-on-exec", flags["display"] is True, flags)
        check(f"shell-feed.{tag}.piece-closed-the-feed", seen["now"]["feed"] != handed["feed"], {"handed": handed["feed"], "now": seen["now"]["feed"]})
    got = [l.split(": ", 1)[1] for l in seen["probe"] if l.startswith("feed-probe feed: ")]
    if reads_feed:
        want = json.dumps({"focus": FOCUS})
        check(f"shell-feed.{tag}.app-reads-the-feed", any(l.startswith("line ") and json.loads(l[5:]) == {"focus": FOCUS} for l in got),
              {"want": want, "got": got})
    else:
        check(f"shell-feed.{tag}.app-gets-no-feed", got == ["number none"], got)


def run_lock(tag, draws_lock):
    """The locked screen's line, to the piece that declares it and to one that does not."""
    kit = {"id": "com.rougeos.FeedProbe", "name": "Feed probe", "hasWindow": False, **({"drawsLock": True} if draws_lock else {})}
    seen = start(tag, kit, BUNDLE, "feed-probe shown: end", line="ROUGE_SHELL_LOCK")
    child_checks(tag, seen, ("start", "shown"))
    got = [l.split(": ", 1)[1] for l in seen["probe"] if l.startswith("feed-probe lock: ")]
    if draws_lock:
        check(f"shell-feed.{tag}.piece-holds-its-line-close-on-exec", len(got) == 1 and got[0].endswith(", close-on-exec true"), got)
    else:
        # (The number may be another's by now.)
        check(f"shell-feed.{tag}.piece-gets-no-line", got == [] and seen["now"]["feed"] != seen["handed"]["feed"], {"got": got, "handed": seen["handed"]["feed"], "now": seen["now"]["feed"]})


def run_setup():
    """Personal setup's line, to the piece that declares it."""
    tag = "setup"
    kit = {"id": "com.rougeos.FeedProbe", "name": "Feed probe", "hasWindow": False, "drawsPersonalSetup": True}
    seen = start(tag, kit, BUNDLE, "feed-probe shown: end", line="ROUGE_SHELL_SETUP")
    child_checks(tag, seen, ("start", "shown"))
    got = [l.split(": ", 1)[1] for l in seen["probe"] if l.startswith("feed-probe setup: ")]
    check(f"shell-feed.{tag}.piece-holds-its-line-close-on-exec", len(got) == 1 and got[0].endswith(", close-on-exec true"), got)


def run_painter():
    """A piece that draws nothing (the painter's kind): its script runs in the main thread and the
    renderer never connects, so the launcher removes the display's variable and keeps its number
    for the painter's own connection."""
    tag = "no-surface"
    kit = {"id": "com.rougeos.FeedProbePainter", "name": "Feed probe", "hasWindow": False, "hasSurfaces": False}
    seen = start(tag, kit, PAINTER_BUNDLE, "feed-probe served: end")
    if not any(l.startswith("feed-probe served: end") for l in seen["probe"]):
        check(f"shell-feed.{tag}.started", False, {"exit": seen["exit"], "log": "".join(seen["lines"])[-1500:]})
        return
    child_checks(tag, seen, ("start", "served"))
    display = seen["handed"]["display"]
    parent = lambda when: [l.split(": ", 1)[1] for l in seen["probe"] if l.startswith(f"feed-probe {when}: parent fd ")]
    served = [l.split(": ", 1)[1] for l in seen["probe"] if l.startswith("feed-probe serve: ")]
    # Under sway the painter is refused at the painter's interface, after its connection was
    # made from the descriptor the launcher kept, and closed when refused.
    check(f"shell-feed.{tag}.painter-connected-from-the-kept-descriptor",
          len(served) == 1 and "no painter's interface" in served[0], served)
    check(f"shell-feed.{tag}.piece-held-the-display-until-it-asked", any(l.endswith(" " + display) for l in parent("start")), {"handed": display, "parent": parent("start")})
    check(f"shell-feed.{tag}.piece-holds-no-display-after", not any(l.endswith(" " + display) for l in parent("served")), {"handed": display, "parent": parent("served")})


def run_not_a_socket():
    """A feed's number that names something other than a socket is left alone, not closed: closing
    a number that is not ours could close the runtime's own."""
    tag = "not-a-socket"
    r, w = os.pipe()
    kit = {"id": "com.rougeos.FeedProbe", "name": "Feed probe", "hasWindow": False, "readsShellFeed": True}
    seen = start(tag, kit, BUNDLE, "feed-probe shown: end", feed_end=r)
    os.close(r)
    os.close(w)
    said = [l for l in seen["lines"] if "ROUGE_SHELL_FEED=" in l and "not a socket: left alone" in l]
    got = [l.split(": ", 1)[1] for l in seen["probe"] if l.startswith("feed-probe feed: ")]
    check(f"shell-feed.{tag}.said-and-not-read", said != [] and got == ["number none"], {"said": said, "got": got})
    check(f"shell-feed.{tag}.left-open", seen["now"]["feed"] == seen["handed"]["feed"], {"handed": seen["handed"]["feed"], "now": seen["now"]["feed"]})


def run_stale_module():
    """A native module that cannot mark the descriptors close-on-exec ends the start with one line
    naming it, never a TypeError and never a start that goes on unprotected."""
    tag = "stale-module"
    stale = os.path.join(tempfile.mkdtemp(prefix="shell-feed-stale-"), "stale.cjs")
    with open(stale, "w") as f:
        f.write("module.exports = { exitNow(status) { process.exit(status); } };\n")
    kit = {"id": "com.rougeos.FeedProbe", "name": "Feed probe", "hasWindow": False}
    seen = start(tag, kit, BUNDLE, "kit-react start:", extra_env={"KIT_ADDON": stale})
    text = "".join(seen["lines"])
    check(f"shell-feed.{tag}.ends-with-its-line",
          seen["exit"] == 1 and stale in text and "closeOnExec" in text and "TypeError" not in text and seen["probe"] == [],
          {"exit": seen["exit"], "log": text[-600:]})


run("reads", True)
run("unread", False)
run_lock("lock", True)
run_lock("no-lock", False)
run_setup()
run_painter()
run_not_a_socket()
run_stale_module()
sys.exit(len(failures))
