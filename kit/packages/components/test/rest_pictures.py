#!/usr/bin/env python3
"""A window that has rested shows all that it showed (T2749).

After two seconds without a frame the renderer gives back what it holds that the screen does not use.
It gave back every picture that was on the screen too, when the last frame before had been drawn from
what was already there (a hover's): the next such frame left the pictures out, until something was built
anew.

Under our compositor, headless with its test input, test/app/restPictures.tsx shows pictures, an icon,
text, a blur and a shadow. The pointer goes over a button, the window rests, the pointer goes over the
other, and the compositor's picture of the screen is read: each of them as before. With the window's
own renderer drawing on the GPU (a software one here) and as it ships, on the CPU first.

    python3 packages/components/test/rest_pictures.py       # after building test/app/restPictures.tsx

Without the compositor's binary an UNJUDGED line, as the other checks under it (pinch.py)."""
import os, signal, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from kitapp import App, find  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
from pixels import png_rows  # noqa: E402
import flick  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "restPictures.mjs")
OUTPUT, WINDOW = (560, 420), "480x360"
PARTS = ("large", "small", "icon", "words", "blur", "shadow")
# Longer than the renderer's two seconds.
REST_S = 3.5


def run(painter, work):
    name = f"rest-{painter}"
    rt = os.path.join(work, name)
    os.mkdir(rt, 0o700)
    env = dict(os.environ, XDG_RUNTIME_DIR=rt, ROUGE_COMPOSITOR_TEST_INPUT="1")
    env.pop("WAYLAND_DISPLAY", None)
    env.pop("NOTIFY_SOCKET", None)
    log_path = os.path.join(rt, "compositor.log")
    app = None
    with open(log_path, "w") as log:
        comp = subprocess.Popen(
            [COMPOSITOR, "--headless", "--size", "x".join(map(str, OUTPUT)), "--renderer", "pixman", "--socket", name,
             "--control", "--no-shell-folders", "--wallpaper", "none"],
            cwd=KIT, env=env, stdout=log, stderr=subprocess.STDOUT)
        try:
            ctl = os.path.join(rt, name + ".control")
            if not wait_for(lambda: os.path.exists(ctl), 15):
                raise RuntimeError("the compositor did not start: " + open(log_path, errors="replace").read()[-2000:])
            app = App(bundle=BUNDLE, size=WINDOW, n=0, painter=painter, cwd=KIT,
                      env={"XDG_RUNTIME_DIR": rt, "WAYLAND_DISPLAY": name})
            app.wait_first_frame(60)
            app.wait_sockets()
            window = wait_for(lambda: flick.the_window(ctl), 10)
            app.inspect.idle(20)
            tree = app.tree()
            box = lambda id: find(tree, id)["bounds"]

            def point(id):
                x, y, w, h = box(id)
                reply = ask(ctl, {"cmd": "test_motion", "x": window["x"] + x + w / 2, "y": window["y"] + y + h / 2})
                if not reply.get("ok"):
                    raise RuntimeError(f"test_motion: {reply}")
                time.sleep(0.7)

            def screen(id):
                rows = png_rows(ask(ctl, {"cmd": "picture"})["png"])
                x, y, w, h = [round(v) for v in box(id)]
                x, y = x + window["x"], y + window["y"]
                return [bytes(rows[line][x * 4:(x + w) * 4]) for line in range(round(y), round(y) + h)]

            start = screen("two")
            point("one")
            before = {id: screen(id) for id in PARTS}
            time.sleep(REST_S)
            point("two")
            # Else the frame that could leave something out was never drawn, and nothing is judged.
            check(f"rest-pictures.{painter}.the-hover-is-drawn", screen("two") != start, "the second button did not change")
            for id in PARTS:
                after = screen(id)
                differ = sum(a[i:i + 3] != b[i:i + 3] for a, b in zip(before[id], after) for i in range(0, len(a), 4))
                colors = len({a[i:i + 3] for a in before[id] for i in range(0, len(a), 4)})
                check(f"rest-pictures.{painter}.{id}", differ == 0 and colors > 1, f"{differ} pixels differ; {colors} colors before")
        finally:
            if app:
                app.stop()
            comp.send_signal(signal.SIGTERM)
            try:
                comp.wait(10)
            except subprocess.TimeoutExpired:
                comp.kill()


def main():
    if not os.path.exists(COMPOSITOR):
        print("UNJUDGED rest-pictures: no compositor binary (desktop/compositor)", flush=True)
        return
    with tempfile.TemporaryDirectory() as work:
        for painter in ("gpu", "shipped"):
            run(painter, work)


if __name__ == "__main__":
    main()
    sys.exit(1 if failures else 0)
