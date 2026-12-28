#!/usr/bin/env python3
"""Pasting into a piece of the shell (T2429), under our compositor, which hands what is copied to the
program with the keyboard. test/app/pasteSurfaces.tsx is a program with a surface and a window of its
own; beside it an app in a window (test/app/shell.tsx). On our desktop with the logo key, on another
with Control:

- the surface's field takes what the app copied, and what was copied in itself;
- the app's window and the program's own window paste as before;
- an app that offers a copy and never sends it (stopped) holds nothing up: the surface goes on
  drawing what is typed, and nothing arrives late.

Linux, in the shard's session:

    python3 packages/components/test/paste_surfaces.py
"""
import os, signal, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
from kitapp import App, CLI, Inspect, NODE, PAINTER_ENV, find, inspect_path  # noqa: E402

PROGRAM = os.path.join(HERE, "app", "dist", "pasteSurfaces.mjs")
APP = os.path.join(HERE, "app", "dist", "shell.mjs")
# The kernel's numbers of the keys.
CTRL, LOGO, A, B, C, D, V, BACKSPACE, RIGHT = 29, 125, 30, 48, 46, 32, 47, 14, 106


def run(desktop, held):
    name = "command" if held == LOGO else "control"
    place = tempfile.mkdtemp(prefix="paste-")
    bar = Inspect(inspect_path(os.path.join(place, "bar.sock")))
    env = dict(os.environ, **PAINTER_ENV["cpu"], XDG_RUNTIME_DIR=place, ROUGE_COMPOSITOR_TEST_INPUT="1", XDG_CURRENT_DESKTOP=desktop, DO_NOT_TRACK="1")
    for k in ("WAYLAND_DISPLAY", "NOTIFY_SOCKET", "XKB_DEFAULT_LAYOUT", "KIT_OVERLAY_SURFACES"):
        env.pop(k, None)
    control = os.path.join(place, "paste.control")
    log_path = os.path.join(place, "compositor.log")
    app = compositor = None

    def ok(**request):
        reply = ask(control, request)
        if not reply.get("ok"):
            raise RuntimeError(f"the compositor refused {request}: {reply.get('error')}")
        return reply

    def key(code, with_=None):
        if with_:
            ok(cmd="test_key", code=with_, state="press")
        ok(cmd="test_key", code=code)
        if with_:
            ok(cmd="test_key", code=with_, state="release")
        time.sleep(0.15)

    def windows():
        return [w for w in ok(cmd="windows")["windows"] if w["mapped"]]

    def in_program(id):
        try:
            return find(bar.tree(), id)
        except OSError:
            return None

    def in_app(id):
        return find(app.tree(), id)

    def click(node, window=None):
        x, y, wide, high = node["bounds"]
        at = next((w for w in windows() if w["id"] == window), {"x": 0, "y": 0})
        ok(cmd="test_click", x=int(at["x"] + x + wide / 2), y=int(at["y"] + y + high / 2))
        time.sleep(0.4)

    def says(look, want):
        wait_for(lambda: look() == want, 4)
        return look()

    layer = lambda: (in_program("layer") or {}).get("value") or ""
    own = lambda: (in_program("own") or {}).get("value") or ""
    theirs = lambda: (in_app("sh-field") or {}).get("value") or ""
    try:
        with open(log_path, "w") as log:
            compositor = subprocess.Popen(
                [COMPOSITOR, "--headless", "--size", "900x800", "--scale", "1", "--renderer", "pixman", "--socket", "paste", "--control",
                 "--no-shell-folders", "--wallpaper", "none", "--shell", f"{NODE} {CLI} start --bundle {PROGRAM}"],
                cwd=KIT, env=dict(env, KIT_SHELL="1", KIT_INSPECT=bar.path), stdout=log, stderr=subprocess.STDOUT)
        wait_for(lambda: os.path.exists(control), 15)
        ours = {"XDG_RUNTIME_DIR": place, "WAYLAND_DISPLAY": "paste", "XDG_CURRENT_DESKTOP": desktop}
        ready = wait_for(lambda: in_program("layer") and in_program("own") and len(windows()) == 1, 40)
        if not ready:
            def ids(node, out):
                out.append(node.get("id") or node.get("role"))
                for child in node.get("children") or []:
                    ids(child, out)
                return out
            said = {"windows": windows()}
            for what, asked in (("tree", {}), ("bar", {"surface": "paste-bar"})):
                try:
                    said[what] = ids(bar.call("tree", **asked), [])
                except Exception as error:  # noqa: BLE001
                    said[what] = str(error)
            raise RuntimeError(f"the program is not up: {said}")
        its_window = windows()[0]["id"]
        app = App(bundle=APP, size="400x300", painter="cpu", n=0, cwd=os.path.dirname(APP), env={"SHELL_TEST_MODE": "window", **ours})
        app.wait_first_frame(30)
        app.wait_sockets()
        their_window = wait_for(lambda: next((w["id"] for w in windows() if w["id"] != its_window), None), 10)

        click(in_app("sh-field"), their_window)
        key(B)
        key(C)
        got = says(theirs, "bc")
        check(f"paste.{name}.input-arrives", got == "bc", got)
        key(A, held)
        key(C, held)
        click(in_program("layer"))
        key(V, held)
        got = says(layer, "bc")
        check(f"paste.{name}.surface.what-an-app-copied", got == "bc", got)
        key(D)
        key(A, held)
        key(C, held)
        key(BACKSPACE)
        emptied = says(layer, "")
        key(V, held)
        got = says(layer, "bcd")
        check(f"paste.{name}.surface.what-was-copied-in-it", emptied == "" and got == "bcd", {"emptied": emptied, "then": got})

        click(in_app("sh-field"), their_window)
        key(RIGHT)
        key(V, held)
        got = says(theirs, "bcbcd")
        check(f"paste.{name}.the-apps-window", got == "bcbcd", got)
        click(in_program("own"), its_window)
        key(V, held)
        got = says(own, "bcd")
        check(f"paste.{name}.the-programs-own-window", got == "bcd", got)

        click(in_app("sh-field"), their_window)
        key(A, held)
        key(C, held)
        os.kill(app.p.pid, signal.SIGSTOP)
        try:
            click(in_program("layer"))
            key(A, held)
            key(BACKSPACE)
            key(V, held)
            key(B)
            got = says(layer, "b")
            check(f"paste.{name}.never-sent.the-surface-goes-on", got == "b", got)
            # Longer than the read lasts (1.5 s), so what comes late would be seen below.
            time.sleep(2.5)
        finally:
            os.kill(app.p.pid, signal.SIGCONT)
        time.sleep(1)
        got = layer()
        check(f"paste.{name}.never-sent.nothing-arrives-late", got == "b", got)
        key(V, held)
        got = says(layer, "bbcbcd")
        check(f"paste.{name}.never-sent.the-next-paste-works", got == "bbcbcd", got)
    except Exception as error:  # noqa: BLE001: a step that got stuck is a failure of its own
        check(f"paste.{name}.ran-to-its-end", False, f"{type(error).__name__}: {error}")
    finally:
        if failures:
            if os.path.exists(log_path):
                print("--- %s\n%s" % (log_path, open(log_path, errors="replace").read()[-3000:]), flush=True)
        if app:
            app.stop()
        if compositor:
            compositor.send_signal(signal.SIGTERM)
            compositor.wait(10)


def main():
    if not os.access(COMPOSITOR, os.X_OK):
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("paste.compositor", False, "no compositor, and this run must have one (arm64 in the workflow)")
        else:
            print("UNJUDGED paste: SKIPPED, no compositor (KIT_COMPOSITOR)", flush=True)
        return len(failures)
    run("GNOME", CTRL)
    run("Rouge", LOGO)
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
