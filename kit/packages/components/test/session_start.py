"""The session's first windows against our compositor (T351): the desktop's painter and the
development strip started the way the session starts them (pieces from a folder, written by
`kit-react shell-piece`, the strip's as the image writes it, with `--reserves`), under systemd's readiness protocol
(NOTIFY_SOCKET, a socket of the check's), and an app window opened as soon as READY=1 comes, as
the session's first windows are. On each renderer (pixman, gles):

- READY=1 comes, and by then the strip's exclusive zone counts: the usable area that READY's log
  line names is the one the strip leaves once it is shown;
- the window opened at READY lies above the strip: its bottom at or above the strip's top.

The window asks for a frame taller than what the strip leaves (as the image's first two windows
did): placed against the whole screen it would reach behind the strip.

The compositor's binary as painter.py finds it (KIT_COMPOSITOR, or target/compositor/
rouge-compositor); without one the part prints UNJUDGED, except on main, where a missing one is a
FAIL.

Linux:

    python3 packages/components/test/session_start.py   # after behaviour.sh's builds

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, re, select, shutil, signal, socket, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
from behaviour import check, failures  # noqa: E402

CLI = os.path.join(KIT, "packages", "cli", "node", "cli.mjs")
COMPOSITOR = os.environ.get("KIT_COMPOSITOR") or os.path.join(KIT, "target", "compositor", "rouge-compositor")
WINDOW_BUNDLE = os.path.join(HERE, "app", "dist", "appWindow.mjs")
SIZE = (1280, 800)
# The window's content, asked with --size: its frame is taller than what the strip leaves.
WINDOW = (900, 760)
# The pieces, as the image declares them (os/elements/kit/play.bst): name, app folder, order,
# extra flags of `kit-react shell-piece`.
PIECES = [
    ("painter", "shell-painter", 5, []),
    ("dev-strip", "dev-strip", 90, ["--reserves"]),
]


def ask(path, req, timeout=10):
    s = socket.socket(socket.AF_UNIX)
    s.settimeout(timeout)
    s.connect(path)
    s.sendall((json.dumps(req) + "\n").encode())
    data = b""
    while not data.endswith(b"\n"):
        chunk = s.recv(65536)
        if not chunk:
            break
        data += chunk
    s.close()
    return json.loads(data)


def wait_for(pred, timeout=10.0, step=0.1):
    end = time.monotonic() + timeout
    while True:
        v = pred()
        if v or time.monotonic() > end:
            return v
        time.sleep(step)


def usable(line):
    """(x, y, w, h) from a log line that names the usable area, or None."""
    m = re.search(r"usable area (?:is now )?(-?\d+),(-?\d+) (\d+)x(\d+)", line)
    return tuple(int(v) for v in m.groups()) if m else None


def pieces(work):
    """The pieces' folder, written by kit-react shell-piece, and the launcher they name."""
    node = shutil.which("node") or "node"
    launcher = os.path.join(work, "bin", "kit-react")
    os.makedirs(os.path.dirname(launcher))
    addon = os.environ.get("KIT_ADDON", "")
    with open(launcher, "w") as f:
        # A piece from a folder gets PATH=/usr/bin and little else (the compositor's README): the
        # launcher names node and the native module itself, as /usr/bin/kit-react does on the image.
        f.write("#!/bin/sh\n" + (f"export KIT_ADDON={addon}\n" if addon else "") + f'exec {node} {CLI} "$@"\n')
    os.chmod(launcher, 0o755)
    folder = os.path.join(work, "shell.d")
    os.mkdir(folder)
    for name, app, order, extra in PIECES:
        out = os.path.join(folder, name + ".shell")
        r = subprocess.run([node, CLI, "shell-piece", "--name", name, "--installed", os.path.join(KIT, "apps", app),
                            "--launcher", launcher, "--order", str(order), "--out", out, *extra],
                           cwd=os.path.join(KIT, "apps", app), capture_output=True, text=True)
        if r.returncode != 0:
            raise RuntimeError(f"shell-piece {name}: {r.stderr.strip()}")
    return folder


def run(renderer, work):
    tag = f"session-start.{renderer}"
    rt = os.path.join(work, renderer)
    os.mkdir(rt, 0o700)
    folder = pieces(os.path.join(rt, "p"))
    bindir = os.path.join(rt, "bin")
    os.mkdir(bindir)
    with open(os.path.join(bindir, "systemctl"), "w") as f:
        f.write("#!/bin/sh\nexit 0\n")
    os.chmod(os.path.join(bindir, "systemctl"), 0o755)
    ns = os.path.join(rt, "notify")
    note = socket.socket(socket.AF_UNIX, socket.SOCK_DGRAM)
    note.bind(ns)
    name = "kit-session"
    env = dict(os.environ, XDG_RUNTIME_DIR=rt, NOTIFY_SOCKET=ns, PATH=bindir + ":" + os.environ.get("PATH", ""),
               ROUGE_COMPOSITOR_LOG="info")
    for k in ("WAYLAND_DISPLAY", "SWAYSOCK"):
        env.pop(k, None)
    log_path = os.path.join(rt, "compositor.log")
    log = open(log_path, "w")
    t0 = time.monotonic()
    comp = subprocess.Popen([COMPOSITOR, "--headless", "--size", f"{SIZE[0]}x{SIZE[1]}", "--scale", "1", "--renderer", renderer,
                             "--socket", name, "--control", "--shell-folders", folder],
                            cwd=KIT, env=env, stdout=log, stderr=subprocess.STDOUT)
    app = None
    app_err = open(os.path.join(rt, "app.err"), "w")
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
    finally:
        if app:
            app.send_signal(signal.SIGTERM)
            try:
                app.wait(10)
            except subprocess.TimeoutExpired:
                app.kill()
        app_err.close()
        comp.send_signal(signal.SIGTERM)
        try:
            comp.wait(10)
        except subprocess.TimeoutExpired:
            comp.kill()
        log.close()
        note.close()
        saved = os.path.join(KIT, "tests", "results", "session-start")
        os.makedirs(saved, exist_ok=True)
        shutil.copy(log_path, os.path.join(saved, f"compositor-{renderer}.log"))
        shutil.copy(os.path.join(rt, "app.err"), os.path.join(saved, f"app-{renderer}.err"))


def main():
    if not os.access(COMPOSITOR, os.X_OK):
        where = os.path.relpath(COMPOSITOR, KIT)
        # As painter.py: on main the workflow always builds it and leaves `required` beside it.
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("session-start.compositor", False, f"no compositor at {where}, and this run must have one (main)")
            return len(failures)
        print(f"UNJUDGED session-start: SKIPPED, no compositor at {where} (KIT_COMPOSITOR; the workflow's compositor job builds it on main and on runs that touch the painter, or with `ci painter`)")
        return 0
    work = tempfile.mkdtemp(prefix="kit-session-")
    try:
        for renderer in ("pixman", "gles"):
            run(renderer, work)
    finally:
        shutil.rmtree(work, ignore_errors=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
