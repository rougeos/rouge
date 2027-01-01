"""Our compositor (desktop/compositor), headless, for a check that needs it: where its binary is, a
start with one shell process, its control socket (`ask`), a wait by the clock, and the resident size
of a process of its. The binary: KIT_COMPOSITOR, or target/compositor/rouge-compositor
(packages/components/test/painter.py says what a check does without one)."""
import json, os, shutil, signal, socket, subprocess, time

KIT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))

SIZE = (480, 240)  # points; the compositor's --size is in pixels

COMPOSITOR = os.environ.get("KIT_COMPOSITOR") or os.path.join(KIT, "target", "compositor", "rouge-compositor")

# The desktop's own painter, and its bundle as `kit-react build` writes it.
PAINTER = os.path.join(KIT, "..", "desktop", "apps", "shell-painter")
PAINTER_BUNDLE = os.path.join(PAINTER, "dist", "app.mjs")


def ask(path, req, timeout=10):
    """One request to the control socket; a picture's PNG comes back as the answer's "png"."""
    with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as s:
        s.settimeout(timeout)
        s.connect(path)
        s.sendall((json.dumps(req) + "\n").encode())
        # In pieces: a byte at a time, a long answer outlasts the compositor's deadline for
        # reading it, and is cut.
        buf = bytearray()
        while b"\n" not in buf:
            chunk = s.recv(65536)
            if not chunk:
                break
            buf += chunk
        line, _, data = bytes(buf).partition(b"\n")
        answer = json.loads(line)
        if answer.get("ok") and "bytes" in answer:
            # A picture follows the answer's line, and its first bytes may have come with it.
            while len(data) < answer["bytes"]:
                chunk = s.recv(answer["bytes"] - len(data))
                if not chunk:
                    break
                data += chunk
            answer["png"] = data
        return answer


def wait_for(pred, timeout=10.0, step=0.1):
    end = time.monotonic() + timeout
    while time.monotonic() < end:
        v = pred()
        if v:
            return v
        time.sleep(step)
    return None


def start(scale, work, name, shell, extra_env=None, size=SIZE, renderer="pixman", more=()):
    """The compositor, headless at `scale` with a screen of `size` points, with `shell` as its one
    shell process. `more`: further arguments of the compositor's."""
    rt = os.path.join(work, name)
    os.mkdir(rt, 0o700)
    env = dict(os.environ, XDG_RUNTIME_DIR=rt, ROUGE_COMPOSITOR_TEST_INPUT="1", **(extra_env or {}))
    env.setdefault("KIT_ADDON", os.path.join(KIT, "target", "addon", "kit_node_host.node"))
    env.pop("WAYLAND_DISPLAY", None)
    env.pop("NOTIFY_SOCKET", None)
    log_path = os.path.join(rt, "compositor.log")
    log = open(log_path, "w")
    comp = subprocess.Popen(
        [COMPOSITOR, "--headless", "--size", f"{round(size[0] * scale)}x{round(size[1] * scale)}", "--scale", str(scale), "--renderer", renderer,
         "--socket", name, "--control", "--no-shell-folders", "--wallpaper", "none", "--shell", shell, *more],
        cwd=KIT, env=env, stdout=log, stderr=subprocess.STDOUT)
    return comp, log, log_path, os.path.join(rt, name + ".control")


def stop(comp, log, log_path, saved_as):
    comp.send_signal(signal.SIGTERM)
    try:
        comp.wait(10)
    except subprocess.TimeoutExpired:
        comp.kill()
    log.close()
    saved = os.path.join(KIT, "tests", "results", "painter")
    os.makedirs(saved, exist_ok=True)
    shutil.copy(log_path, os.path.join(saved, saved_as))


def rss_of(pid):
    """A process's resident size in kB, or None."""
    try:
        status = open(f"/proc/{pid}/status").read()
        return int(next(l.split()[1] for l in status.splitlines() if l.startswith("VmRSS:")))
    except (OSError, StopIteration, TypeError, ValueError):
        return None
