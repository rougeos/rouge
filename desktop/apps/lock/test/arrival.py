#!/usr/bin/env python3
"""The hand-over of a sign-in (T2765): the sign-in screen's compositor and the person's, each with the program that
draws the locked screen as it ships. The last picture of the first and the first of the second are one, to the
pixel but for a few (with the move held where it starts); no picture of the move that follows is empty; and the desktop is there at the end.

Both compositors draw with OpenGL, so the move is the one with the grown, blurred picture. Without a graphics card
the gold is its still picture in both. With one it is at the same moment in both by the
computer's clock (`sharedClock`), which this does not see. The services are stand-ins. Our compositor's binary as
for the locked screen's check (lock.py). Linux:

    python3 ../desktop/apps/lock/test/arrival.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import contextlib, json, os, shutil, signal, socket, sys, tempfile, threading, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", "..", "..", "kit"))
APP = os.path.join(KIT, "..", "desktop", "apps", "lock")
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from compositor import COMPOSITOR, ask, start, stop, wait_for  # noqa: E402
from pixels import pixel, png_rows  # noqa: E402

BUILT = os.path.join(APP, "dist", "app.mjs")
CLI = os.path.join(KIT, "packages", "cli", "node", "cli.mjs")
W, H = 800, 600
USER, PASSWORD = "annwyl", "zaymaxqw"
KEYS = dict(zip("qwertyuiopasdfghjklzxcvbnm", (*range(16, 26), *range(30, 39), *range(44, 51))))
ENTER = 28
COVER = (15, 15, 18)  # desktop/compositor/src/lock.rs, COLOR
# A shared runner is slow: how long something may take that is not timed here.
SOON = 30


class Service:
    """A socket of the account service's: `answer(say, line)` for each line that comes on a connection."""

    def __init__(self, path, answer):
        self.conns = []
        listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        listener.bind(path)
        listener.listen(16)

        def serve(s):
            say = lambda o: s.sendall((json.dumps(o) + "\n").encode())
            with contextlib.suppress(OSError, ValueError), s, s.makefile("rb") as told:
                answer(s, say, told)

        def accept():
            with contextlib.suppress(OSError):
                while True:
                    s, _ = listener.accept()
                    self.conns.append(s)
                    threading.Thread(target=serve, args=(s,), daemon=True).start()
        threading.Thread(target=accept, daemon=True).start()


def sign_ins():
    """The sign-in screen's: one person, and a sign-in that stays where the session is brought forward."""
    def answer(s, say, told):
        say({"answer": "ready"})
        asks = json.loads(told.readline())
        if asks["op"] == "list":
            say({"accounts": [{"user": USER, "name": None, "state": "inactive", "unsaved": False}], "last": USER})
        else:
            told.read(asks["length"])
            for step in ("checking", "starting", "showing"):
                say({"step": step})
        time.sleep(3600)
    return answer


class Between:
    """The person's: the words of a change between people (docs/proposals/between-people-line.md)."""

    def __init__(self):
        self.heard, self.to = [], None

    def __call__(self, s, say, told):
        say({"answer": "ready", "people": 1})
        for line in told:
            o = json.loads(line) if line.startswith(b"{") else {}
            self.heard.append(o.get("op"))
            if o.get("op") == "people":
                self.to = say


@contextlib.contextmanager
def standing_still(compositor):
    """What the compositor of this pid has started, the program of the locked screen among it, stopped meanwhile."""
    parents = {}
    for name in filter(str.isdigit, os.listdir("/proc")):
        with contextlib.suppress(OSError), open(f"/proc/{name}/stat") as f:
            parents[int(name)] = int(f.read().rsplit(")", 1)[1].split()[1])
    all_of = [compositor]
    for one in all_of:
        all_of += [pid for pid, parent in parents.items() if parent == one]
    assert all_of[1:], "the compositor runs no program"
    try:
        for pid in all_of[1:]:
            os.kill(pid, signal.SIGSTOP)
        yield
    finally:
        for pid in all_of[1:]:
            with contextlib.suppress(ProcessLookupError):
                os.kill(pid, signal.SIGCONT)


@contextlib.contextmanager
def screen(work, name, env, answer):
    folder = os.path.join(work, f"{name}.d")
    os.mkdir(folder, 0o700)
    home = os.path.join(work, f"{name}.home")
    os.mkdir(home, 0o700)
    with open(os.path.join(folder, "lock.shell"), "w") as f:
        f.write(f"command = /usr/bin/env DBUS_SYSTEM_BUS_ADDRESS=unix:path={work}/no-bus {shutil.which('node')} {CLI} start --app {APP} --bundle {BUILT}\nlock = yes\n")
    accounts = os.path.join(work, f"{name}.accounts")
    Service(accounts, answer)
    env = {"HOME": home, "KIT_LANG": "en", "ROUGE_COMPOSITOR_TEST_CHECK": accounts, **env}
    comp, log, log_path, ctl = start(1, work, name, "/bin/true", env, (W, H), "gles", ("--shell-folders", folder, "--start", "locked"))

    def told(**order):
        answer = ask(ctl, order, 30)
        assert answer.get("ok"), f"{order}: {answer}"
        return answer

    def drawn():
        p = told(cmd="lock_state")["program"]
        return p["runs"] and p["told"] and p["drawn"] == p["told"] and not told(cmd="frames")["due"]

    def picture(keep=None):
        png = told(cmd="picture")["png"]
        if keep:
            with open(os.path.join(work, f"{keep}.png"), "wb") as f:
                f.write(png)
        return png_rows(png)

    def settled(keep=None):
        """The picture once it stays for a second."""
        last, since, end = None, time.monotonic(), time.monotonic() + SOON
        while time.monotonic() < end:
            now = picture()
            if now != last:
                last, since = now, time.monotonic()
            elif drawn() and time.monotonic() - since > 1:
                break
            time.sleep(0.1)
        return picture(keep)

    try:
        assert wait_for(lambda: os.path.exists(ctl), 15) and wait_for(drawn, SOON), open(log_path, errors="replace").read()[-1500:]
        yield told, picture, settled, comp.pid
    finally:
        shutil.copy(log_path, os.path.join(work, f"{name}.log"))
        stop(comp, log, log_path, f"arrival-{name}.log")


def differing(a, b):
    """The share of the pixels, every second one each way, that are not alike."""
    at = [(x, y) for y in range(0, H, 2) for x in range(0, W, 2)]
    return sum(max(abs(p - q) for p, q in zip(pixel(a, x, y), pixel(b, x, y))) > 12 for x, y in at) / len(at)


def is_empty(rows):
    """Black, or the compositor's plain cover, all over."""
    at = [pixel(rows, x, y)[:3] for y in range(8, H, 37) for x in range(8, W, 41)]
    return all(max(p) < 6 for p in at) or all(max(abs(p - q) for p, q in zip(c, COVER)) < 4 for c in at)


def run(work):
    between = Between()
    began = time.monotonic()
    # Both at once, as on a computer, where the person's is behind.
    with screen(work, "person", {"USER": USER}, between) as (tell, look, rest, person), \
            screen(work, "greeter", {"XDG_SESSION_CLASS": "greeter", "USER": "greeter-of-the-check"}, sign_ins()) as (told, picture, settled, _):
        print(f"  both programs' first pictures {time.monotonic() - began:.2f} s after the first compositor's start", flush=True)
        assert wait_for(lambda: between.to, SOON), between.heard
        tell(cmd="test_lock", event="away")
        behind = rest("person-behind")
        before = settled("greeter-field")
        # (A minute that turns between the two screens would change the time on one of them.)
        if time.localtime().tm_sec > 40:
            time.sleep(61 - time.localtime().tm_sec)
        for c in PASSWORD:
            told(cmd="test_key", code=KEYS[c])
        told(cmd="test_key", code=ENTER)
        time.sleep(1)
        last = settled("greeter-last")
        check("arrival.sign-in-settles", differing(before, last) > 0.001, {"changed": differing(before, last)})

        program = lambda: tell(cmd="lock_state")["program"]
        was = program()["told"]
        since = time.monotonic()
        between.to({"say": "open", "change": 1})
        drawn = said = None
        while time.monotonic() - since < 3 and (drawn is None or said is None):
            p = program()
            if said is None and "will_open" in between.heard:
                said = round(time.monotonic() - since, 3)
            if drawn is None and p["told"] > was and p["drawn"] == p["told"]:
                drawn = round(time.monotonic() - since, 3)
            time.sleep(0.002)
        print(f"  after `open`: the picture to arrive with is drawn at {drawn} s, `will_open` at {said} s", flush=True)
        check("arrival.will-open", said is not None and said < 0.8, {"drawn": drawn, "will_open": said})
        # The move's first picture, with the move held where it starts and the program of the locked screen standing
        # still. A picture is of the frame drawn last when the compositor gets to the request, and on a busy runner
        # that was a later one of the move, or of the program's own movement in it.
        tell(cmd="test_lock_move", at=1.0)
        with standing_still(person):
            tell(cmd="test_lock", event="front")
            begins = look("first")
            stage = tell(cmd="lock_state")["lock"]["stage"]
        first = differing(last, begins)
        # (With a picture that was not there in time the desktop would be here, or the screen as it was locked.)
        check("arrival.the-move-begins-there", stage == "opening" and first < 0.006 and differing(last, behind) > first,
              {"the first picture, of the sign-in screen's last": first, "the plain locked screen, of it": differing(last, behind), "stage": stage})
        # Then it runs, from its start.
        frames, record, since = [(0.0, begins)], [], time.monotonic()
        tell(cmd="test_lock_move", at=None)
        while time.monotonic() - since < 2.5:
            at = time.monotonic() - since
            frames.append((round(at, 3), look(f"move-{int(at * 1000):04}")))
            # The first pictures' record: when each was asked for and was here, and how much of the lock there was.
            if len(record) < 5:
                got = time.monotonic() - since
                record.append({"asked": round(at, 3), "answered": round(got, 3), "lock": round(tell(cmd="lock_state")["lock"]["seen"], 4)})
        for one, (_, rows) in zip(record, frames[1:]):
            one["differs"] = differing(last, rows)
        print(f"  the move's first pictures as it runs: {json.dumps(record)}", flush=True)
        empty = [at for at, rows in frames if is_empty(rows)]
        check("arrival.no-empty-picture", not empty and len(frames) > 3, {"empty at": empty, "pictures": len(frames)})
        stage = tell(cmd="lock_state")["lock"]["stage"]
        check("arrival.the-desktop-at-the-end", stage == "open" and differing(last, frames[-1][1]) > 0.3, {"stage": stage, "of the sign-in screen": differing(last, frames[-1][1])})


def main():
    if not os.path.exists(BUILT):
        check("arrival.app", False, f"no bundle at {os.path.relpath(BUILT, KIT)} (behaviour.sh builds it)")
        return
    if not os.access(COMPOSITOR, os.X_OK):
        print(f"UNJUDGED arrival: SKIPPED, no compositor at {os.path.relpath(COMPOSITOR, KIT)} (KIT_COMPOSITOR)", flush=True)
        return
    work = tempfile.mkdtemp(prefix="kit-arrival-", dir="/tmp")
    try:
        run(work)
    finally:
        saved = os.path.join(KIT, "tests", "results", "arrival")
        os.makedirs(saved, exist_ok=True)
        for name in os.listdir(work):
            if name.endswith((".png", ".log")) and not name.startswith("move-"):
                shutil.copy(os.path.join(work, name), saved)
        # The first picture of the move from each quarter of its second, to look at.
        moves = sorted(n for n in os.listdir(work) if n.startswith("move-"))
        for at in (0, 250, 500, 750, 1000):
            for name in [n for n in moves if int(n[5:-4]) >= at][:1]:
                shutil.copy(os.path.join(work, name), os.path.join(saved, f"at-{at:04}.png"))
        # A red run keeps the first ones too, as they are named for their time.
        for name in moves[:5] if failures else []:
            shutil.copy(os.path.join(work, name), saved)
        shutil.rmtree(work, ignore_errors=True)


if __name__ == "__main__":
    main()
    print(f"{len(failures)} failures", flush=True)
    sys.exit(len(failures))
