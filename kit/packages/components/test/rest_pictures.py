#!/usr/bin/env python3
"""A window that has rested shows all that it showed (T2749).

After two seconds without a frame the renderer gives back what it holds that the screen does not use.
It gave back every picture that was on the screen too, when the last frame before had been drawn from
the instances of the one before it (a hover that changes nothing, in a window that has something that
scrolls): the next such frame left the pictures out, until something was built anew.

Under our compositor, headless with its test input, test/app/restPictures.tsx shows pictures, an icon,
text, a blur and a shadow in a column that scrolls. The pointer moves over bare room, the window rests,
the pointer moves again, and the compositor's picture of the screen is read: each as before. Then the
window rests once more and scrolls to a picture that was below the view, rests while it shows it and
scrolls on, and is hovered after another rest: the picture is there each time. With the window's
own renderer drawing on the GPU (a software one here) and as it ships, on the CPU first.

    python3 packages/components/test/rest_pictures.py       # after building test/app/restPictures.tsx

Without the compositor's binary an UNJUDGED line, as the other checks under it (pinch.py)."""
import json, os, signal, subprocess, sys, tempfile, time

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
# Two places in the window where there is nothing.
BARE = ((420, 110), (440, 230))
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
            record = os.path.join(rt, "record.jsonl")
            app = App(bundle=BUNDLE, size=WINDOW, n=0, painter=painter, cwd=KIT,
                      env={"XDG_RUNTIME_DIR": rt, "WAYLAND_DISPLAY": name, "KIT_SCROLL_RECORD": record})
            app.wait_first_frame(60)
            app.wait_sockets()
            window = wait_for(lambda: flick.the_window(ctl), 10)
            app.inspect.idle(20)
            box = lambda id: find(app.tree(), id)["bounds"]

            def send(cmd, **more):
                reply = ask(ctl, dict({"cmd": cmd}, **more))
                if not reply.get("ok"):
                    raise RuntimeError(f"{cmd} {more}: {reply}")

            def point(x, y):
                send("test_motion", x=window["x"] + x, y=window["y"] + y)
                time.sleep(0.7)

            def frames():
                """How many frames the window has encoded."""
                with open(record, "rb") as f:
                    return sum(b'"k":"enc"' in line for line in f)

            def screen(bounds):
                rows = png_rows(ask(ctl, {"cmd": "picture"})["png"])
                x, y, w, h = [round(v) for v in bounds]
                x, y = x + window["x"], y + window["y"]
                return [bytes(rows[line][x * 4:(x + w) * 4]) for line in range(y, y + h)]

            colors = lambda shown: len({row[i:i + 3] for row in shown for i in range(0, len(row), 4)})
            boxes = {id: box(id) for id in PARTS}
            point(*BARE[0])
            before = {id: screen(boxes[id]) for id in PARTS}
            time.sleep(REST_S)
            drawn = frames()
            point(*BARE[1])
            # Else the frame that could leave something out was never drawn, and nothing is judged.
            check(f"rest-pictures.{painter}.a-frame-is-drawn", frames() > drawn, f"{drawn} frames, then {frames()}")
            for id in PARTS:
                differ = sum(a[i:i + 3] != b[i:i + 3] for a, b in zip(before[id], screen(boxes[id])) for i in range(0, len(a), 4))
                check(f"rest-pictures.{painter}.{id}", differ == 0 and colors(before[id]) > 1,
                      f"{differ} pixels differ; {colors(before[id])} colors before")
            def scroll(dy, steps=8):
                for _ in range(steps):
                    send("test_scroll", source="finger", dx=0.0, dy=dy / steps, time_us=int(time.monotonic() * 1e6))
                    time.sleep(0.02)
                # Rested before the lift: no glide follows.
                time.sleep(0.15)
                send("test_scroll", source="finger", dx=0.0, dy=0.0, time_us=int(time.monotonic() * 1e6))
                time.sleep(1.0)

            def in_view():
                """The colors of what is in view of the picture that was below."""
                x, y, w, h = box("below")
                top, end = max(y, 0), min(y + h, int(WINDOW.split("x")[1]))
                return colors(screen([x, top, w, end - top]))

            time.sleep(REST_S)
            top = box("below")[1]
            scroll(200.0)
            check(f"rest-pictures.{painter}.scrolled", box("below")[1] < top - 100, f"from {top} to {box('below')[1]}")
            check(f"rest-pictures.{painter}.below-the-view", in_view() > 1, f"{in_view()} colors")
            # A further scroll, and the window rests while it shows what that scroll drew.
            scroll(16.0)
            time.sleep(REST_S)
            drawn = frames()
            scroll(16.0)
            check(f"rest-pictures.{painter}.scrolled-after-a-rest", frames() > drawn and in_view() > 1,
                  f"{drawn} frames, then {frames()}; {in_view()} colors")
            time.sleep(REST_S)
            point(*BARE[0])
            time.sleep(REST_S)
            point(*BARE[1])
            check(f"rest-pictures.{painter}.hovered-after-a-scroll", in_view() > 1, f"{in_view()} colors")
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
