"""Checks that exist to prove a patch we carry on the renderer, for the patches that no other
check of ours sees (kit/patches/rune/README.md, "What proves each patch"). Each one fails when
its patch is taken off the fork. Linux, in the headless session:

    python3 packages/components/test/patches.py     # after building test/app/dialogs.tsx

- `patches.present-confirmed` ("the CPU painter on Wayland reports a frame's presentation"): the
  inspect interface's `present`, which every picture of the test library waits on, answers once
  the compositor has reported the frame shown ("display", with the time), not when it was only
  handed over ("sent"). Without the patch the CPU painter's frame answers "sent" on the next turn
  of its loop, before the compositor has shown it.
- `patches.layer-only` ("Overlays: a layer surface or nothing"): the desktop's background
  (../desktop/apps/shell-background) started as an ordinary client of our compositor, which offers
  layer-shell to its own shell process only, exits 69 within 30 s, its last line kit's
  (`kit: no shell surface: `; the renderer may say why on a line of its own before it). Without the patch the renderer falls back to an ordinary window and the
  process stays up. Needs our compositor (KIT_COMPOSITOR or target/compositor/rouge-compositor,
  as painter.py); without one an UNJUDGED line, except on arm64 in the workflow, where a missing one is a FAIL.

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import os, shutil, subprocess, sys, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App, CLI, NODE  # noqa: E402
from checks import check, failures  # noqa: E402
from compositor import COMPOSITOR  # noqa: E402
import shape  # noqa: E402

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


def layer_only():
    if not os.access(COMPOSITOR, os.X_OK):
        where = os.path.relpath(COMPOSITOR, KIT)
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("patches.layer-only", False, f"no compositor at {where}, and this run must have one (arm64 in the workflow)")
        else:
            print(f"UNJUDGED patches.layer-only: SKIPPED, no compositor at {where} (KIT_COMPOSITOR; the "
                  "kit workflow builds it with every run of kit's jobs, T437)")
        return
    work = tempfile.mkdtemp(prefix="kit-patches-")
    comp, log, log_path, rt, _ = shape.start(1, work, "wl-patches")
    try:
        env = {k: v for k, v in os.environ.items() if k not in ("WAYLAND_SOCKET", "DISPLAY")}
        env.update(XDG_RUNTIME_DIR=rt, WAYLAND_DISPLAY="wl-patches")
        try:
            p = subprocess.run([NODE, CLI, "start"], cwd=os.path.join(KIT, "..", "desktop", "apps", "shell-background"), env=env,
                               capture_output=True, text=True, timeout=30)
            code, lines = p.returncode, [l for l in p.stderr.splitlines() if l.strip()]
        except subprocess.TimeoutExpired as e:
            code, lines = "still running after 30 s", [l for l in (e.stderr or b"").decode(errors="replace").splitlines() if l.strip()]
        ok = code == 69 and bool(lines) and lines[-1].startswith("kit: no shell surface: ")
        check("patches.layer-only", ok, {"exit": code, "stderr": lines[:4]})
    finally:
        shape.stop(comp, log, log_path, "patches-layer-only.log")
        shutil.rmtree(work, ignore_errors=True)


if __name__ == "__main__":
    present_confirmed()
    layer_only()
    sys.exit(len(failures))
