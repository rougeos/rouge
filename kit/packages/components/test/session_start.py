"""The session's first windows against our compositor (T351): the desktop's painter and the
development strip started the way the session starts them (pieces from a folder, written by
`kit-react shell-piece`, the strip's as the image writes it, with `--reserves`), under systemd's readiness protocol
(NOTIFY_SOCKET, a socket of the check's), and an app window opened as soon as READY=1 comes, as
the session's first windows are. On each renderer (pixman, gles):

- READY=1 comes, and by then the strip's exclusive zone counts: the usable area that READY's log
  line names is the one the strip leaves once it is shown;
- the window opened at READY lies above the strip: its bottom at or above the strip's top;
- the strip's space is reserved at its first commit, before it has drawn anything (T390): that
  commit, which carries no buffer, already holds its exclusive zone, and the usable area shrank
  before the strip's first frame was presented (the strip says when, with KIT_SHELL_TRACE), and
  before its first commit with a buffer when the compositor logged one (it logs commits only
  until READY=1, which the strip's zone now lets out before the strip draws);
- then, once the person has pressed a key (before that a session's windows ask for nothing, T1523),
  another app opens a window by itself (T511): it stays under the first one, which keeps the
  keyboard and covers it whole, and the strip names its app as asking for attention: by the name
  of its desktop entry on pixman, by its id on gles, where it has none (T2065). The screen
  is kept as a picture (`session-start/asking-<renderer>.png`, with the job's logs in the
  workflow, else in tests/results). Once the first window is closed, the other has the
  keyboard and its first frame on the screen, and the strip names nobody.

And the desktop's program (../desktop/apps/shell) as the one piece, on pixman: READY=1 waits for the space of
every surface that its declaration names (`reservingSurfaces`), each known to the compositor by the
name in the piece's file (T780).

The window asks for a frame taller than what the strip leaves (as the image's first two windows
did): placed against the whole screen it would reach behind the strip.

The compositor's binary as painter.py finds it (KIT_COMPOSITOR, or target/compositor/
rouge-compositor); without one the part prints UNJUDGED, except on arm64 in the workflow, where a missing one is a
FAIL.

Linux:

    python3 packages/components/test/session_start.py   # after behaviour.sh's builds

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import datetime, json, os, re, select, shutil, signal, socket, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from kitapp import Inspect, InspectError, find, inspect_path  # noqa: E402
from lifetime import folder as app_folder  # noqa: E402
from compositor import ask, wait_for  # noqa: E402

CLI = os.path.join(KIT, "packages", "cli", "node", "cli.mjs")
COMPOSITOR = os.environ.get("KIT_COMPOSITOR") or os.path.join(KIT, "target", "compositor", "rouge-compositor")
LOGS = os.path.join(KIT, "..", "build", "ci-logs")
WINDOW_BUNDLE = os.path.join(HERE, "app", "dist", "appWindow.mjs")
SIZE = (1280, 800)
# The window's content, asked with --size: its frame is taller than what the strip leaves.
WINDOW = (900, 760)
UNASKED = {"id": "com.rougeos.test.Unasked"}
# Its name, on the renderer where it has a desktop entry.
UNASKED_NAME = {"pixman": "Never Asked"}
# The system helper, which reads the entries: as menubar.py finds it.
HELPER = next((h for h in (os.environ.get("KIT_SYSTEM_HELPER"), os.path.join(KIT, "target", "addon", "kit-system"),
                           os.path.join(KIT, "..", "desktop", "system", "target", "release", "kit-system")) if h and os.access(h, os.X_OK)), None)
KEY_A = 30  # as the input device numbers it
# The pieces, as the image declares them (os/elements/kit/play.bst): name, app folder, order,
# extra flags of `kit-react shell-piece`.
PIECES = [
    ("painter", "shell-painter", 5, []),
    ("dev-strip", "dev-strip", 90, ["--reserves"]),
]


def stamp(line):
    """The time at the head of a line of the compositor's log, in seconds, or None."""
    m = re.search(r"(\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d\.\d+)Z", line)
    if not m:
        return None
    return datetime.datetime.fromisoformat(m.group(1)[:26]).replace(tzinfo=datetime.timezone.utc).timestamp()


def usable(line):
    """(x, y, w, h) from a log line that names the usable area, or None."""
    m = re.search(r"usable area (?:is now )?(-?\d+),(-?\d+) (\d+)x(\d+)", line)
    return tuple(int(v) for v in m.groups()) if m else None


def pieces(work, strip, name, wanted=PIECES):
    """The pieces' folder, written by kit-react shell-piece, and the launcher they name. The strip
    serves its tree at `strip`, and has an image where the app that nobody asked for has that name."""
    image = os.path.join(work, "image")
    entries = os.path.join(image, "share", "applications")
    os.makedirs(entries)
    if name:
        with open(os.path.join(entries, UNASKED["id"] + ".desktop"), "w") as f:
            f.write(f"[Desktop Entry]\nType=Application\nName={name}\nExec=true\n")
    node = shutil.which("node") or "node"
    launcher = os.path.join(work, "bin", "kit-react")
    os.makedirs(os.path.dirname(launcher))
    addon = os.environ.get("KIT_ADDON", "")
    with open(launcher, "w") as f:
        # A piece from a folder gets PATH=/usr/bin and little else (the compositor's README): the
        # launcher names node and the native module itself, as /usr/bin/kit-react does on the image.
        # KIT_SHELL_TRACE: the strip says when its first frame was presented (T390).
        f.write(f"#!/bin/sh\nexport KIT_SHELL_TRACE=1 KIT_SYSTEM_IMAGE={image}\n" + (f"export KIT_ADDON={addon}\n" if addon else "")
                + (f"export KIT_SYSTEM_HELPER={HELPER}\n" if HELPER else "")
                + f'case "$*" in *dev-strip*) export KIT_INSPECT={strip};; esac\nexec {node} {CLI} "$@"\n')
    os.chmod(launcher, 0o755)
    folder = os.path.join(work, "shell.d")
    os.mkdir(folder)
    for name, app, order, extra in wanted:
        out = os.path.join(folder, name + ".shell")
        # The development strip is the framework's; the desktop's own programs are beside it.
        at = os.path.join(KIT, *(("apps",) if app == "dev-strip" else ("..", "desktop", "apps")), app)
        r = subprocess.run([node, CLI, "shell-piece", "--name", name, "--installed", at,
                            "--launcher", launcher, "--order", str(order), "--out", out, *extra],
                           cwd=at, capture_output=True, text=True)
        if r.returncode != 0:
            raise RuntimeError(f"shell-piece {name}: {r.stderr.strip()}")
    return folder


def path_with_systemctl(rt):
    """PATH with a `systemctl` that says yes: with none, the compositor ends before READY=1."""
    bindir = os.path.join(rt, "bin")
    os.mkdir(bindir)
    with open(os.path.join(bindir, "systemctl"), "w") as f:
        f.write("#!/bin/sh\nexit 0\n")
    os.chmod(os.path.join(bindir, "systemctl"), 0o755)
    return bindir + ":" + os.environ.get("PATH", "")


def run(renderer, work):
    tag = f"session-start.{renderer}"
    rt = os.path.join(work, renderer)
    os.mkdir(rt, 0o700)
    strip = inspect_path(os.path.join(rt, "strip"))
    folder = pieces(os.path.join(rt, "p"), strip, UNASKED_NAME.get(renderer))
    ns = os.path.join(rt, "notify")
    note = socket.socket(socket.AF_UNIX, socket.SOCK_DGRAM)
    note.bind(ns)
    name = "kit-session"
    env = dict(os.environ, XDG_RUNTIME_DIR=rt, NOTIFY_SOCKET=ns, PATH=path_with_systemctl(rt),
               XDG_STATE_HOME=os.path.join(rt, "state"), ROUGE_COMPOSITOR_LOG="info", ROUGE_COMPOSITOR_TEST_INPUT="1")
    for k in ("WAYLAND_DISPLAY", "SWAYSOCK"):
        env.pop(k, None)
    log_path = os.path.join(rt, "compositor.log")
    log = open(log_path, "w")
    t0 = time.monotonic()
    comp = subprocess.Popen([COMPOSITOR, "--headless", "--size", f"{SIZE[0]}x{SIZE[1]}", "--scale", "1", "--renderer", renderer,
                             "--socket", name, "--control", "--shell-folders", folder],
                            cwd=KIT, env=env, stdout=log, stderr=subprocess.STDOUT)
    app = other = None
    app_err, other_err = (open(os.path.join(rt, n), "w") for n in ("app.err", "other.err"))
    try:
        r, _, _ = select.select([note], [], [], 10)
        ready = round((time.monotonic() - t0) * 1000) if r and "READY=1" in note.recv(4096).decode(errors="replace").split("\n") else None
        if ready is not None:
            # The session's first windows: opened as soon as READY=1 is sent.
            aenv = dict(os.environ, WAYLAND_DISPLAY=name, XDG_RUNTIME_DIR=rt, RUNE_CPU_FIRST="only", SWAYSOCK="")
            aenv.pop("NOTIFY_SOCKET", None)
            aenv.pop("KIT_INSPECT", None)
            app = subprocess.Popen(["node", CLI, "start", "--bundle", WINDOW_BUNDLE, "--size", f"{WINDOW[0]}x{WINDOW[1]}"],
                                   cwd=os.path.dirname(WINDOW_BUNDLE), env=aenv, stdout=subprocess.DEVNULL, stderr=app_err)
        ctl = os.path.join(rt, name + ".control")

        def mapped():
            ws = [w for w in ask(ctl, {"cmd": "windows"}).get("windows", []) if w.get("mapped", True)]
            return ws[0] if ws else None

        w = wait_for(mapped, 30) if app else None
        text = lambda: open(log_path, errors="replace").read().splitlines()  # noqa: E731
        # The strip shown and its zone in: the usable area it leaves, from the compositor's log.
        settled = wait_for(lambda: [usable(l) for l in text() if "the usable area is now" in l], 10)
        after = settled[-1] if settled else None
        at_ready = next((usable(l) for l in text() if "READY=1 sent" in l), None)
        check(tag + ".ready", ready is not None and after is not None and at_ready == after,
              f"READY=1 at {ready} ms; the usable area its line names {at_ready}, the one the strip leaves {after}")
        bottom = w and w["y"] + w["height"]
        top_of_strip = after and after[1] + after[3]
        check(tag + ".first-window", w is not None and top_of_strip is not None and bottom <= top_of_strip,
              f"the window opened at READY: {w and (w['x'], w['y'], w['width'], w['height'])}, bottom {bottom}; the strip from {top_of_strip}")
        # The strip's space at its first commit, before its first frame (T390). Its first frame
        # comes after READY=1 now: waited for, bounded.
        wait_for(lambda: any("`dev-strip`" in l and "first frame presented after the show" in l for l in text()), 10)
        lines = text()
        commits = [l for l in lines if "shell process `dev-strip`: a layer surface committed" in l]
        first = next((l for l in commits if "(first true," in l), None)
        zone = re.search(r"exclusive zone Some\(Exclusive\((\d+)\)\)", first or "")
        check(tag + ".zone-at-first-commit", first is not None and "buffer false" in first and zone is not None and int(zone.group(1)) > 0
              and usable(first) == after,
              f"the strip's first commit: {first and first[first.find('a layer surface'):]}")
        shrank = next((stamp(l) for l in lines if "the usable area is now" in l and usable(l) == after), None)
        drawn = next((stamp(l) for l in commits if "buffer true" in l), None)  # None: after READY=1
        presented = next((stamp(l) for l in lines if "`dev-strip`" in l and "first frame presented after the show" in l), None)
        ms = lambda a, b: None if a is None or b is None else round((b - a) * 1000, 1)  # noqa: E731
        check(tag + ".zone-before-first-frame", shrank is not None and presented is not None and shrank <= presented and (drawn is None or shrank <= drawn),
              f"the usable area shrank {ms(shrank, presented)} ms before the strip's first frame was presented, and "
              f"{ms(shrank, drawn)} ms before its first commit with a buffer (None: not logged, after READY=1)")
        if not (zone and presented):
            # What the strip did, for the reader of a failure: its own lines in the compositor's log.
            said = [l for l in lines if "dev-strip" in l and "MESA" not in l]
            print(f"--- {tag}: the strip's {len(said)} line(s) in the compositor's log, the first 40:")
            for l in said[:40]:
                print("    " + l[:300])

        def named():
            try:
                return (find(Inspect(strip).tree(), "asking") or {}).get("label")
            except (OSError, InspectError) as e:
                return repr(e)

        def windows():
            return {x["id"]: x for x in ask(ctl, {"cmd": "windows"}).get("windows", []) if x.get("mapped", True)}

        if w:
            pressed = ask(ctl, {"cmd": "test_key", "code": KEY_A}).get("ok")
            before = wait_for(lambda: named() is None, 10) and windows()
            other = subprocess.Popen(["node", CLI, "start", "--bundle", WINDOW_BUNDLE, "--size", "300x200"],
                                     cwd=app_folder(rt, "unasked", UNASKED), env=aenv, stdout=subprocess.DEVNULL, stderr=other_err)
            says = f"Asking for attention: {UNASKED_NAME.get(renderer, UNASKED['id'])}"
            told = wait_for(lambda: named() == says, 30)
            seen = list(windows().values())
            time.sleep(0.3)
            with open(os.path.join(rt, "asking.png"), "wb") as f:
                f.write(ask(ctl, {"cmd": "picture"})["png"])
            drawn = lambda: '"event":"first-frame"' in open(other_err.name, errors="replace").read()  # noqa: E731
            inside = lambda x, y: x["x"] >= y["x"] and x["y"] >= y["y"] and x["x"] + x["width"] <= y["x"] + y["width"] and x["y"] + x["height"] <= y["y"] + y["height"]  # noqa: E731
            check(tag + ".unasked", pressed and before and told and len(seen) == 2 and inside(*seen) and not drawn()
                  and [(x["id"] == w["id"], x["focused"], x["attention"]) for x in seen] == [(False, False, True), (True, True, False)],
                  {"the strip": named(), "wanted": says, "system helper": bool(HELPER), "windows, the front one last": seen, "drawn": drawn(), "pressed": pressed, "before": before})
            app.terminate()
            app.wait(10)
            ended = wait_for(lambda: named() is None and drawn(), 10)
            left = [(x["app_id"], x["focused"], x["attention"]) for x in windows().values()]
            check(tag + ".uncovered", told and ended and left == [(UNASKED["id"], True, False)],
                  {"the strip": named(), "drawn": drawn(), "windows": left})
    finally:
        for a in (app, other):
            if a and a.poll() is None:
                a.terminate()
                try:
                    a.wait(10)
                except subprocess.TimeoutExpired:
                    a.kill()
        app_err.close()
        other_err.close()
        comp.send_signal(signal.SIGTERM)
        try:
            comp.wait(10)
        except subprocess.TimeoutExpired:
            comp.kill()
        log.close()
        note.close()
        saved = os.path.join(LOGS if os.path.isdir(LOGS) else os.path.join(KIT, "tests", "results"), "session-start")
        os.makedirs(saved, exist_ok=True)
        shutil.copy(log_path, os.path.join(saved, f"compositor-{renderer}.log"))
        for n in ("app", "other"):
            shutil.copy(os.path.join(rt, n + ".err"), os.path.join(saved, f"{n}-{renderer}.err"))
        if os.path.exists(os.path.join(rt, "asking.png")):
            shutil.copy(os.path.join(rt, "asking.png"), os.path.join(saved, f"asking-{renderer}.png"))


def desktop(work):
    rt = os.path.join(work, "desktop")
    os.mkdir(rt, 0o700)
    folder = pieces(os.path.join(rt, "p"), inspect_path(os.path.join(rt, "strip")), None, [("shell", "shell", 20, [])])
    zones = next((l.split("=")[1].split() for l in open(os.path.join(folder, "shell.shell")) if l.startswith("zones = ")), [])
    log_path = os.path.join(rt, "compositor.log")
    # Nobody reads what is said of the session: the log says when READY=1 was sent, and why.
    with socket.socket(socket.AF_UNIX, socket.SOCK_DGRAM) as note, open(log_path, "w") as log:
        note.bind(os.path.join(rt, "notify"))
        env = dict(os.environ, XDG_RUNTIME_DIR=rt, NOTIFY_SOCKET=os.path.join(rt, "notify"), PATH=path_with_systemctl(rt), XDG_STATE_HOME=os.path.join(rt, "state"), ROUGE_COMPOSITOR_LOG="info")
        env.pop("WAYLAND_DISPLAY", None)
        comp = subprocess.Popen([COMPOSITOR, "--headless", "--size", f"{SIZE[0]}x{SIZE[1]}", "--scale", "1", "--renderer", "pixman", "--socket", "kit-desktop", "--shell-folders", folder],
                                cwd=KIT, env=env, stdout=log, stderr=subprocess.STDOUT)
        try:
            text = lambda: open(log_path, errors="replace").read().splitlines()  # noqa: E731
            sent = wait_for(lambda: [l for l in text() if "READY=1 sent" in l], 10)
        finally:
            comp.terminate()
            try:
                comp.wait(10)
            except subprocess.TimeoutExpired:
                comp.kill()
    before = text()[:text().index(sent[0])] if sent else []
    held = [z for z in zones if any(re.search(r"exclusive zone Some\(Exclusive\([1-9]\d*\)\).*`" + re.escape(z) + "`", l) for l in before)]
    check("session-start.desktop", zones and held == zones and "every shell process is in" in sent[0],
          {"zones": zones, "held before READY=1": held, "READY=1": sent and sent[0][sent[0].find("READY"):], "not waited for": [l[l.find("not waited"):] for l in text() if "not waited for" in l],
           "the log's end": [] if sent else text()[-5:]})


def main():
    if not os.access(COMPOSITOR, os.X_OK):
        where = os.path.relpath(COMPOSITOR, KIT)
        # As painter.py: on arm64 the workflow always builds it and leaves `required` beside it.
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("session-start.compositor", False, f"no compositor at {where}, and this run must have one (arm64 in the workflow)")
            return len(failures)
        print(f"UNJUDGED session-start: SKIPPED, no compositor at {where} (KIT_COMPOSITOR; the kit workflow builds it with every run of kit's jobs, T437)")
        return 0
    work = tempfile.mkdtemp(prefix="kit-session-")
    try:
        for renderer in ("pixman", "gles"):
            run(renderer, work)
        desktop(work)
    finally:
        shutil.rmtree(work, ignore_errors=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
