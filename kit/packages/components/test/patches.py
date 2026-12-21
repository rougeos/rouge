"""Checks that exist to prove a patch we carry on the renderer, for the patches that no other
check of ours sees (kit/patches/rune/README.md, "What proves each patch"). Each one fails when
its patch is taken off the fork. Linux, in the headless session:

    python3 packages/components/test/patches.py     # after building test/app/dialogs.tsx

- `patches.present-confirmed` ("the CPU painter on Wayland reports a frame's presentation"): the
  inspect interface's `present`, which every picture of the test library waits on, answers once
  the compositor has reported the frame shown ("display", with the time), not when it was only
  handed over ("sent"). Without the patch the CPU painter's frame answers "sent" on the next turn
  of its loop, before the compositor has shown it.

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App  # noqa: E402
from behaviour import check, failures  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "dialogs.mjs")


def present_confirmed():
    a = App(bundle=BUNDLE, size="800x600")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        answers = [a.inspect.present() for _ in range(3)]
        ok = all(r.get("shown") == "display" and isinstance(r.get("shownAt"), (int, float)) for r in answers)
        check("patches.present-confirmed", ok, answers)
    finally:
        a.stop()


if __name__ == "__main__":
    present_confirmed()
    sys.exit(len(failures))
