#!/usr/bin/env python3
"""What is typed in a popover's field is on the screen (T2465), read from our compositor's picture:
the tree a screen reader reads was right while the picture showed an empty field.
test/app/popupTyping.tsx is a bar with a button that opens a popover with a field.

Linux, in the shard's session:

    python3 packages/components/test/popup_typing.py
"""
import os, signal, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
from kitapp import CLI, Inspect, NODE, PAINTER_ENV, find, inspect_path  # noqa: E402
from pixels import pixel, png_rows  # noqa: E402

PROGRAM = os.path.join(HERE, "app", "dist", "popupTyping.mjs")
# The kernel's numbers of the keys.
CTRL, A, M, BACKSPACE = 29, 30, 50, 14
# How much of the field, from its left, is read: what is typed here is within it, and the pointer,
# which the press left in the field's middle, is not.
READ = 90


def run():
    place = tempfile.mkdtemp(prefix="typing-")
    bar = Inspect(inspect_path(os.path.join(place, "bar.sock")))
    env = dict(os.environ, **PAINTER_ENV["cpu"], XDG_RUNTIME_DIR=place, ROUGE_COMPOSITOR_TEST_INPUT="1", XDG_CURRENT_DESKTOP="GNOME", DO_NOT_TRACK="1")
    for k in ("WAYLAND_DISPLAY", "NOTIFY_SOCKET", "XKB_DEFAULT_LAYOUT", "KIT_OVERLAY_SURFACES"):
        env.pop(k, None)
    control = os.path.join(place, "typing.control")
    log_path = os.path.join(place, "compositor.log")
    compositor = None

    def ok(**request):
        reply = ask(control, request)
        if not reply.get("ok"):
            raise RuntimeError(f"the compositor refused {request}: {reply.get('error')}")
        return reply

    def node(id):
        try:
            return find(bar.tree(), id)
        except OSError:
            return None

    def click(found):
        x, y, wide, high = found["bounds"]
        ok(cmd="test_click", x=int(x + wide / 2), y=int(y + high / 2))

    def drawn():
        """Of the field's left part: how many pixels are dark (letters; the caret is not), and how
        many are the field's own background (fewer where a selection is painted)."""
        x, y, wide, high = (int(v) for v in node("popped")["bounds"])
        rows = png_rows(ok(cmd="picture")["png"], y + high)
        background = pixel(rows, x + wide - 6, y + high // 2)
        read = [pixel(rows, i, j) for j in range(y + 3, y + high - 3) for i in range(x, x + READ)]
        return sum(max(p) < 128 for p in read), sum(p == background for p in read)

    def seen(is_so):
        """The picture once it is as asked, or the last one."""
        last = [drawn()]

        def look():
            last[0] = drawn()
            return is_so(last[0])

        wait_for(look, 4)
        return last[0]

    try:
        with open(log_path, "w") as log:
            compositor = subprocess.Popen(
                [COMPOSITOR, "--headless", "--size", "900x400", "--scale", "1", "--renderer", "pixman", "--socket", "typing", "--control",
                 "--no-shell-folders", "--wallpaper", "none", "--shell", f"{NODE} {CLI} start --bundle {PROGRAM}"],
                cwd=KIT, env=dict(env, KIT_SHELL="1", KIT_INSPECT=bar.path), stdout=log, stderr=subprocess.STDOUT)
        wait_for(lambda: os.path.exists(control), 15)
        if not wait_for(lambda: node("open"), 40):
            raise RuntimeError("the bar is not up")
        click(node("open"))
        if not wait_for(lambda: node("popped"), 10):
            raise RuntimeError("the popover did not open")
        click(node("popped"))
        if not wait_for(lambda: "focused" in ((node("popped") or {}).get("states") or []), 5):
            raise RuntimeError("the popover's field did not take the keyboard")
        # The popover may still be fading in, its letters and its background not yet what they will be.
        wait_for(lambda: (was := drawn()) and time.sleep(0.15) is None and drawn() == was, 4)
        empty = seen(lambda now: now[0] == 0)
        check("popup-typing.empty", empty[0] == 0, empty)
        before = empty
        for count in (1, 2, 3):
            ok(cmd="test_key", code=M)
            now = seen(lambda now: now[0] > before[0])
            check(f"popup-typing.letter-{count}-is-drawn", now[0] > before[0], {"before": before, "now": now, "tree": node("popped").get("value")})
            before = now
        ok(cmd="test_key", code=BACKSPACE)
        now = seen(lambda now: now[0] < before[0])
        check("popup-typing.erasing-is-drawn", now[0] < before[0], {"before": before, "now": now, "tree": node("popped").get("value")})
        before = now
        # The caret and the selection alone, the text as it was.
        ok(cmd="test_key", code=CTRL, state="press")
        ok(cmd="test_key", code=A)
        ok(cmd="test_key", code=CTRL, state="release")
        now = seen(lambda now: now[1] < before[1] - 100)
        check("popup-typing.a-selection-is-drawn", now[1] < before[1] - 100, {"before": before, "now": now})
    except Exception as error:  # noqa: BLE001: a step that got stuck is a failure of its own
        check("popup-typing.ran-to-its-end", False, f"{type(error).__name__}: {error}")
    finally:
        if failures and os.path.exists(log_path):
            print("--- %s\n%s" % (log_path, open(log_path, errors="replace").read()[-3000:]), flush=True)
        if compositor:
            compositor.send_signal(signal.SIGTERM)
            compositor.wait(10)


def main():
    if not os.access(COMPOSITOR, os.X_OK):
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("popup-typing.compositor", False, "no compositor, and this run must have one (arm64 in the workflow)")
        else:
            print("UNJUDGED popup-typing: SKIPPED, no compositor (KIT_COMPOSITOR)", flush=True)
        return len(failures)
    run()
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
