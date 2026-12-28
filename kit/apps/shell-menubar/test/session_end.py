"""A one-off walk through the ends in the real bar (T2200): the desktop's program under our
compositor, a stand-in for the leave service, and a window of a program that is asked to close and
does not. The service's path is fixed and under /run, so the bar it walks through is one built with
`leaveService.ts` naming LEAVE_SOCKET's path instead."""
import json, os, signal, socket, subprocess, sys, tempfile, threading, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, os.path.join(KIT, "packages", "components", "test"))
from kitapp import CLI, NODE, RUN, Inspect, InspectError, find, inspect_path  # noqa: E402
from checks import check, failures  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402

PROGRAM = os.path.join(KIT, "apps", "shell")
PROBE = os.path.join(os.path.dirname(COMPOSITOR), "examples", "probe-client")
ENTER, KEY_R, CTRL, ESC = 28, 19, 29, 1
said = []
mode = {"restart": "begun"}


def serve(listener):
    def one(c):
        buffer = b""
        while True:
            data = c.recv(4096)
            if not data:
                said.append("closed")
                return
            buffer += data
            while b"\0" in buffer:
                line, buffer = buffer.split(b"\0", 1)
                method = json.loads(line)["method"].rsplit(".", 1)[1]
                said.append(method)
                if method == "Prepare":
                    reply = {"parameters": {"state": "ready"}}
                elif mode["restart"] == "begun":
                    reply = {"parameters": {"state": "begun"}, "continues": True}
                else:
                    reply = {"error": "com.rougeos.Leave.Held", "parameters": {"lines": [{"who": "Updates", "why": "The firmware is being updated"}]}}
                c.sendall(json.dumps(reply).encode() + b"\0")

    while True:
        c, _ = listener.accept()
        threading.Thread(target=one, args=(c,), daemon=True).start()


def texts(node, out):
    for key in ("label", "value", "text"):
        if isinstance(node.get(key), str) and node[key]:
            out.append(node[key])
    for child in node.get("children", []):
        texts(child, out)
    return out


def button(node, label):
    if node.get("label") == label and node.get("role") == "button" and node.get("bounds"):
        return node
    return next((found for found in (button(c, label) for c in node.get("children", [])) if found), None)


def main():
    work = tempfile.mkdtemp(prefix="session-end-")
    rt, home, folder = (os.path.join(work, d) for d in ("run", "home", "shell.d"))
    for d in (rt, home, folder):
        os.mkdir(d, 0o700)
    at = os.environ["LEAVE_SOCKET"]
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(at)
    listener.listen(8)
    threading.Thread(target=serve, args=(listener,), daemon=True).start()
    inspect = inspect_path(os.path.join(RUN, "inspect-session-end.sock"))
    addon = os.environ.get("KIT_ADDON") or os.path.join(KIT, "target", "addon", "kit_node_host.node")
    with open(os.path.join(folder, "shell.shell"), "w") as f:
        f.write(f"command = /usr/bin/env KIT_INSPECT={inspect} KIT_ADDON={addon} {NODE} {CLI} start --app {PROGRAM} --bundle {PROGRAM}/dist/app.mjs\n"
                "order = 20\nreserves = yes\nfeed = yes\nends = yes\nmenu = com.rougeos.Shell.menu-bar\n")
    env = dict(os.environ, XDG_RUNTIME_DIR=rt, HOME=home, ROUGE_COMPOSITOR_TEST_INPUT="1")
    env.pop("WAYLAND_DISPLAY", None)
    env.pop("NOTIFY_SOCKET", None)
    log_path = os.path.join(rt, "compositor.log")
    comp = subprocess.Popen([COMPOSITOR, "--headless", "--size", "1200x800", "--scale", "1", "--renderer", "pixman",
                             "--socket", "ends", "--control", "--shell-folders", folder, "--wallpaper", "none"],
                            cwd=KIT, env=env, stdout=open(log_path, "w"), stderr=subprocess.STDOUT)
    ctl = os.path.join(rt, "ends.control")
    probe = None
    try:
        if not wait_for(lambda: os.path.exists(ctl), 15):
            raise RuntimeError("compositor did not start")
        bar = Inspect(inspect)

        def tree():
            try:
                return bar.tree()
            except (InspectError, OSError):
                return {}

        if not wait_for(lambda: find(tree(), "menu-bar-system"), 40):
            raise RuntimeError("the menu bar did not come")
        probe = subprocess.Popen([PROBE], env=dict(env, WAYLAND_DISPLAY="ends"), stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, bufsize=1)

        def tell(line):
            probe.stdin.write(line + "\n")
            probe.stdin.flush()
            return probe.stdout.readline().strip()

        tell("toplevel 300 200 3355aa")
        time.sleep(0.5)

        def key(code, state=None):
            ask(ctl, dict({"cmd": "test_key", "code": code}, **({"state": state} if state else {})))

        def choose_restart():
            key(CTRL, "press")
            key(ESC)
            key(CTRL, "release")
            if not wait_for(lambda: find(tree(), "menu-bar-system-menu"), 5):
                raise RuntimeError("the menu did not open")
            time.sleep(0.5)
            key(KEY_R)
            key(ENTER)

        def click(label):
            found = wait_for(lambda: button(tree(), label), 5)
            if not found:
                return False
            x, y, w, h = found["bounds"]
            for state in ("press", "release"):
                ask(ctl, {"cmd": "test_button", "x": x + w / 2, "y": y + h / 2, "state": state})
            return True

        def closes():
            return int(tell("pings").split()[3])

        def shows(part):
            return bool(wait_for(lambda: any(part in t for t in texts(tree(), [])), 6))

        def seen():
            return {"service": list(said), "closes": closes(), "texts": texts(tree(), [])[:40], "log": open(log_path, errors="replace").read()[-900:]}

        choose_restart()
        waiting = shows("Restart is waiting for")
        check("session-end.asks-to-close", waiting and closes() == 1 and said == ["Prepare"], seen())
        cancelled = click("Cancel")
        time.sleep(1)
        check("session-end.cancel", cancelled and "closed" in said and "Restart" not in said and not ask(ctl, {"cmd": "test_places"})["restore"]["ends"], seen())
        said.clear()
        choose_restart()
        shows("Restart is waiting for")
        anyway = click("Restart Anyway")
        covered = shows("Restarting")
        check("session-end.anyway-restarts", anyway and covered and said == ["Prepare", "Restart"] and closes() == 2, seen())
    except Exception as e:
        check("session-end.run", False, {"error": str(e)[:600], "service": said, "log": open(log_path, errors="replace").read()[-1500:]})
    finally:
        if probe:
            probe.kill()
        comp.send_signal(signal.SIGTERM)
        try:
            comp.wait(10)
        except subprocess.TimeoutExpired:
            comp.kill()
        os.unlink(at)
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
