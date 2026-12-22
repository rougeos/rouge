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
  to the other end; the piece that does not gets no number, and no longer holds the feed.

The piece is test/app/feedProbe.tsx; its declaration is written by this check in a folder of its
own. Linux, in the headless session:

    python3 packages/components/test/shell_feed.py     # after building test/app/feedProbe.tsx

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import fcntl, json, os, socket, subprocess, sys, tempfile, threading, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
from behaviour import check, failures  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "feedProbe.mjs")
CLI = os.path.join(KIT, "packages", "cli", "node", "cli.mjs")
FOCUS = {"app_id": "io.rouge.FeedProbeFocus", "title": "A title"}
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


def run(tag, reads_feed):
    folder = tempfile.mkdtemp(prefix=f"shell-feed-{tag}-")
    kit = {"id": "io.rouge.FeedProbe", "name": "Feed probe", "hasWindow": False}
    if reads_feed:
        kit["readsShellFeed"] = True
    with open(os.path.join(folder, "package.json"), "w") as f:
        json.dump({"name": "feed-probe", "private": True, "type": "module", "kit": kit}, f)

    display = socket.socket(socket.AF_UNIX)
    display.connect(os.path.join(os.environ["XDG_RUNTIME_DIR"], os.environ["WAYLAND_DISPLAY"]))
    ours, theirs = socket.socketpair()
    for s in (display, theirs):
        fcntl.fcntl(s.fileno(), fcntl.F_SETFD, 0)  # inheritable, as the compositor hands them
    handed = {"display": target("self", display.fileno()), "feed": target("self", theirs.fileno())}
    env = dict(os.environ, WAYLAND_SOCKET=str(display.fileno()), ROUGE_SHELL_FEED=str(theirs.fileno()))
    for k in ("WAYLAND_DISPLAY", "KIT_SHELL", "KIT_INSPECT"):
        env.pop(k, None)
    ours.sendall((json.dumps({"feed": 1}) + "\n" + json.dumps({"focus": FOCUS}) + "\n").encode())
    p = subprocess.Popen(["node", CLI, "start", "--bundle", BUNDLE], cwd=folder, env=env,
                         pass_fds=(display.fileno(), theirs.fileno()), stdout=subprocess.DEVNULL,
                         stderr=subprocess.PIPE, text=True)
    numbers = {"display": display.fileno(), "feed": theirs.fileno()}
    display.close()
    theirs.close()
    lines = []
    reader = threading.Thread(target=lambda: lines.extend(iter(p.stderr.readline, "")), daemon=True)
    reader.start()
    end = time.time() + 60
    while time.time() < end and not any(l.startswith("feed-probe shown: end") for l in list(lines)) and p.poll() is None:
        time.sleep(0.1)
    flags = {k: is_cloexec(p.pid, n) for k, n in numbers.items()}
    feed_now = target(p.pid, numbers["feed"])
    p.terminate()
    try:
        p.wait(timeout=10)
    except subprocess.TimeoutExpired:
        p.kill()
    reader.join(timeout=5)
    ours.close()
    probe = [l.rstrip("\n") for l in lines if l.startswith("feed-probe ")]
    if not any(l.startswith("feed-probe shown: end") for l in probe):
        check(f"shell-feed.{tag}.started", False, {"exit": p.returncode, "log": "".join(lines)[-1500:]})
        return

    for when in ("start", "shown"):
        said = [l.split(": ", 1)[1] for l in probe if l.startswith(f"feed-probe {when}: ")]
        fds = [l for l in said if l.startswith("fd ")]
        held = [l for l in fds if any(t and l.endswith(" " + t) for t in handed.values())]
        check(f"shell-feed.{tag}.child-{when}-holds-no-descriptor", fds != [] and held == [], {"handed": handed, "child": fds})
        variables = [l for l in said if l.startswith("env ")]
        check(f"shell-feed.{tag}.child-{when}-has-no-variable",
              variables == ["env WAYLAND_SOCKET=unset", "env ROUGE_SHELL_FEED=unset"], variables)
    if reads_feed:
        check(f"shell-feed.{tag}.piece-holds-them-close-on-exec", flags == {"display": True, "feed": True}, flags)
    else:
        # Closed by the launcher: the number may be reused, but never for the feed handed.
        check(f"shell-feed.{tag}.piece-holds-the-display-close-on-exec", flags["display"] is True, flags)
        check(f"shell-feed.{tag}.piece-closed-the-feed", feed_now != handed["feed"], {"handed": handed["feed"], "now": feed_now})
    got = [l.split(": ", 1)[1] for l in probe if l.startswith("feed-probe feed: ")]
    if reads_feed:
        want = json.dumps({"focus": FOCUS})
        check(f"shell-feed.{tag}.app-reads-the-feed", any(l.startswith("line ") and json.loads(l[5:]) == {"focus": FOCUS} for l in got),
              {"want": want, "got": got})
    else:
        check(f"shell-feed.{tag}.app-gets-no-feed", got == ["number none"], got)


run("reads", True)
run("unread", False)
sys.exit(len(failures))
