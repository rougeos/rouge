#!/usr/bin/env python3
"""Trial (T1796): the key for shortcuts turned while a window, a popup and a layer surface run."""
import os, subprocess, signal, sys, tempfile

KIT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
HERE = os.path.join(KIT, "packages", "components", "test")
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
from kitapp import App, CLI, Inspect, NODE, PAINTER_ENV, find, inspect_path  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "keySwitch.mjs")
CTRL, LOGO, A, B, C, Q, X, Y, BACKSPACE, END, J = 29, 125, 30, 48, 46, 16, 45, 21, 14, 107, 36


def main():
    work = tempfile.mkdtemp(prefix="ks-", dir="/tmp")
    os.chmod(work, 0o700)
    keys_file = os.path.join(work, "keys")
    open(keys_file, "w").write("command")
    bar = Inspect(inspect_path(os.path.join(work, "bar.sock")))
    env = dict(os.environ, **PAINTER_ENV["cpu"], XDG_RUNTIME_DIR=work, ROUGE_COMPOSITOR_TEST_INPUT="1", KIT_SHELL="1",
               KIT_OVERLAY_SURFACES="1", KIT_OVERLAY_TRACE="1", KIT_INSPECT=bar.path, XDG_CURRENT_DESKTOP="Rouge",
               TRIAL_KEYS_FILE=keys_file, DO_NOT_TRACK="1")
    for k in ("WAYLAND_DISPLAY", "NOTIFY_SOCKET"):
        env.pop(k, None)
    log_path = os.path.join(work, "compositor.log")
    ctl = os.path.join(work, "key-switch.control")
    window = None
    with open(log_path, "w") as log:
        comp = subprocess.Popen([COMPOSITOR, "--headless", "--size", "1200x800", "--scale", "1", "--renderer", "pixman", "--socket",
                                 "key-switch", "--control", "--no-shell-folders", "--shell", f"{NODE} {CLI} start --bundle {BUNDLE}"],
                                cwd=KIT, env=env, stdout=log, stderr=subprocess.STDOUT)
    try:
        def surface(id):
            try:
                return find(bar.tree(), id)
            except OSError:
                return None
        wait_for(lambda: os.path.exists(ctl) and surface("s"), 60)
        window = App(bundle=BUNDLE, size="600x400", n=0, painter="cpu", cwd=KIT,
                     env={"XDG_RUNTIME_DIR": work, "WAYLAND_DISPLAY": "key-switch", "TRIAL_KEYS_MODE": "window",
                          "KIT_OVERLAY_SURFACES": "1", "KIT_OVERLAY_TRACE": "1", "XDG_CURRENT_DESKTOP": "Rouge",
                          "TRIAL_KEYS_FILE": keys_file})
        window.wait_first_frame(30)
        window.wait_sockets()

        def reply(**request):
            got = ask(ctl, request)
            if not got.get("ok"):
                raise RuntimeError(f"the compositor refused {request}: {got}")
            return got

        def settle():
            window.inspect.idle(5)
            bar.idle(5)

        def key(code, held=None):
            if held:
                reply(cmd="test_key", code=held, state="press")
            reply(cmd="test_key", code=code)
            if held:
                reply(cmd="test_key", code=held, state="release")
            settle()

        def node(where):
            return surface(where) if where == "s" else find(window.tree(), where)

        def value(where):
            return (node(where) or {}).get("value") or ""

        def click(where):
            x, y, w, h = node(where)["bounds"]
            if where != "s":
                win = next(w_ for w_ in reply(cmd="windows")["windows"] if w_["mapped"])
                x, y = x + win["x"], y + win["y"]
            reply(cmd="test_click", x=int(x + w / 2), y=int(y + h / 2))
            settle()

        def turn(to):
            open(keys_file, "w").write(to)
            said = lambda n: str((n or {}).get("label"))
            wait_for(lambda: said(find(window.tree(), "out-keys")) == f"out-keys={to}" and said(surface("out-keys")) == f"out-keys={to}", 5)
            settle()

        def reset(where, mode):
            """The field holds "bc", the caret at its end."""
            key(A, LOGO if mode == "command" else CTRL)
            key(BACKSPACE)
            key(B)
            key(C)

        def probe(where, mode, step):
            name = f"switch.{where}.{step}.{mode}"
            reset(where, mode)
            check(f"{name}.input-arrives", value(where) == "bc", value(where))
            key(A, CTRL)
            key(X)
            want = "xbc" if mode == "command" else "x"
            check(f"{name}.control-a", value(where) == want, value(where))
            reset(where, mode)
            key(A, LOGO)
            key(Y)
            want = "y" if mode == "command" else "bcy"
            check(f"{name}.logo-a", value(where) == want, value(where))

        def round_(where):
            click(where)
            probe(where, "command", "start")
            turn("control")
            probe(where, "control", "turned")
            turn("command")
            probe(where, "command", "back")

        round_("w")
        round_("s")
        click("open")
        wait_for(lambda: node("p"), 5)
        check("switch.popup.in-a-surface-of-its-own", "kit: overlay-step" in open(window.err_path, errors="replace").read(), "trace")
        def popup(mode, step, want):
            """Control-J then Logo-J: what they have arrived as, in all."""
            key(J, CTRL)
            key(J, LOGO)
            got = str((node("p-seen") or {}).get("label"))
            check(f"switch.popup.{step}.{mode}", got == f"p-seen={want}", got)

        popup("command", "start", "CM")
        turn("control")
        popup("control", "turned", "CMM")
        turn("command")
        popup("command", "back", "CMMCM")
        check("switch.popup.still-open", node("p") is not None, "")
        reply(cmd="test_key", code=1)
        settle()

        # A modifier held while the key is turned.
        click("w")
        turn("control")
        reset("w", "control")
        reply(cmd="test_key", code=CTRL, state="press")
        turn("command")
        key(A)
        reply(cmd="test_key", code=CTRL, state="release")
        key(X)
        check("switch.held.control-across-to-command", value("w") == "xbc", value("w"))
        reset("w", "command")
        reply(cmd="test_key", code=LOGO, state="press")
        turn("control")
        reply(cmd="test_key", code=LOGO, state="release")
        key(Q)
        check("switch.held.logo-across-to-control.types-after", value("w") == "bcq", value("w"))
        key(A, CTRL)
        key(X)
        check("switch.held.logo-across-to-control.control-is-command", value("w") == "x", value("w"))
    except Exception as error:
        check("switch.ran-to-its-end", False, f"{type(error).__name__}: {error}"[:600])
        print("--- compositor.log\n" + open(log_path, errors="replace").read()[-2500:], flush=True)
        if window:
            print("--- the window's app said:\n" + "\n".join(l for l in open(window.err_path, errors="replace").read().splitlines() if l.strip())[-3000:], flush=True)
    finally:
        if window:
            window.stop()
        comp.send_signal(signal.SIGTERM)
        comp.wait(10)
    if failures:
        print(open(log_path, errors="replace").read()[-3000:])
    print(f"{'PASS' if not failures else 'FAIL'}: {len(failures)} failed", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
