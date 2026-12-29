#!/usr/bin/env python3
"""Each state the locked screen's program is told is answered as drawn while its background moves (T2556). The
renderer says no to "is the picture handed over?" while the program still waits for the compositor's word to draw
again, which with a moving picture is often; the program then never asked again, so the compositor showed its cover
and ended it (`surfacesHanded` asks again itself now). Keys are typed at uneven moments, each one a new state, and
each must be answered within a second, which is when the cover comes; the renderer must have said no at least once.
Looked at with the driver's own way of showing pictures and with one after the other (FIFO). The program, the
compositor and the stand-ins as for lock.py. Linux:

    python3 apps/lock/test/drawn.py
"""
import contextlib, os, random, shutil, subprocess, sys, tempfile, time

from lock import (APP, BUILT, BUNDLE, CLI, DESKTOP, H, KEYS, KIT, W, Accounts, pid_of_program)
from checks import check, failures
from compositor import COMPOSITOR, ask, wait_for
from pixels import png_rows, pixel

BACKSPACE = 14
STATES = 40
# The compositor shows its cover after this long (desktop/compositor/src/lock_program.rs).
IN_TIME = 1.0


# What the program's trace says (KIT_SHELL_TRACE) each time the renderer answers no.
NO = "a surface went before it gave its picture"


def run(work, mode):
    folder, credentials, keyboard = (os.path.join(work, mode, n) for n in ("shell.d", "credentials", "keyboard"))
    for made in (folder, credentials, keyboard):
        os.makedirs(made)
    root = os.path.join(work, mode)
    forced = "" if mode == "default" else f"RUNE_PRESENT_MODE={mode} "
    traced = "WAYLAND_DEBUG=client VK_LOADER_DEBUG=driver " if os.environ.get("DRAWN_TRACE") else ""
    with open(os.path.join(folder, "lock.shell"), "w") as f:
        f.write(f"command = /usr/bin/env KIT_TEST_SCENES=1 KIT_SHELL_TRACE=1 {forced}{traced}{shutil.which('node')} {CLI} start --app {APP} --bundle {BUNDLE}\nlock = yes\n")
    with open(os.path.join(root, "desktop.py"), "w") as f:
        f.write(DESKTOP)
    with open(os.path.join(folder, "desktop.shell"), "w") as f:
        f.write(f"command = {sys.executable} {root}/desktop.py\nfeed = yes\nends = yes\nkeys = system\n")
    Accounts(os.path.join(root, "accounts"))
    env = dict(os.environ, XDG_RUNTIME_DIR=root, ROUGE_COMPOSITOR_TEST_INPUT="1", CREDENTIALS_DIRECTORY=credentials,
               ROUGE_COMPOSITOR_TEST_CHECK=os.path.join(root, "accounts"), ROUGE_SHORTCUT_KEY_FOLDER=keyboard, KIT_LANG="en")
    env.setdefault("KIT_ADDON", os.path.join(KIT, "target", "addon", "kit_node_host.node"))
    env.pop("WAYLAND_DISPLAY", None)
    env.pop("NOTIFY_SOCKET", None)
    log_path, ctl = os.path.join(work, f"compositor-{mode}.log"), os.path.join(root, "lock.control")
    log = open(log_path, "w")
    comp = subprocess.Popen([COMPOSITOR, "--headless", "--size", f"{W}x{H}", "--scale", "1", "--renderer", "pixman", "--socket", "lock", "--control",
                             "--shell-folders", folder, "--wallpaper", "none", "--start", "locked"], cwd=KIT, env=env, stdout=log, stderr=subprocess.STDOUT)

    def told(**order):
        answer = ask(ctl, order)
        assert answer.get("ok"), f"{order}: {answer}"
        return answer

    program = lambda: told(cmd="lock_state")["program"]
    frames = lambda: told(cmd="frames")["frames"]["drawn"]
    answered = lambda: (lambda p: p["runs"] and p["told"] and p["drawn"] == p["told"] and p["shown"] == 1)(program())

    try:
        if not wait_for(lambda: os.path.exists(ctl), 15) or not wait_for(answered, 30):
            check(f"lock-drawn.{mode}.start", False, {"log": open(log_path, errors="replace").read()[-1500:]})
            return None
        time.sleep(2)
        pid = pid_of_program()
        names = []
        for thread in os.listdir(f"/proc/{pid}/task"):
            with contextlib.suppress(OSError), open(f"/proc/{pid}/task/{thread}/comm") as f:
                names.append(f.read().strip())
        print(f"FIGURE lock-drawn.{mode}.threads: {sorted(set(names))}", flush=True)
        # It moves (KIT_TEST_SCENES: a build with test-hooks): else nothing is being asked here.
        before, one = frames(), png_rows(told(cmd="picture")["png"])
        time.sleep(2)
        made, other = frames() - before, png_rows(told(cmd="picture")["png"])
        differs = sum(pixel(one, x, y) != pixel(other, x, y) for x in range(0, W, 16) for y in range(H // 2, H, 16))
        check(f"lock-drawn.{mode}.the-background-moves", made >= 10 and differs > 0, {"frames in 2 s": made, "points that changed": differs})

        uneven = random.Random(2556)
        took, unanswered, unchanged = [], [], 0
        for i in range(STATES):
            time.sleep(uneven.uniform(0.05, 0.5))
            n = program()["told"]
            start = time.monotonic()
            told(cmd="test_key", code=KEYS["a"] if i % 2 == 0 else BACKSPACE)
            if not wait_for(lambda: program()["told"] > n, IN_TIME, 0.005):
                unchanged += 1
                continue
            state = program()["told"]
            if wait_for(lambda: (program()["drawn"] or 0) >= state, IN_TIME - (time.monotonic() - start), 0.005):
                took.append(round((time.monotonic() - start) * 1000))
            else:
                unanswered.append(i)
        took.sort()
        saw = {"states": STATES, "not answered within 1 s": len(unanswered), "which": unanswered, "keys that told nothing": unchanged,
               "ms, middle and longest": [took[len(took) // 2], took[-1]] if took else None, "same program": pid_of_program() == pid}
        check(f"lock-drawn.{mode}.each-state-is-answered", not unanswered and not unchanged and pid_of_program() == pid, saw)
        return open(log_path, errors="replace").read().count(NO)
    finally:
        comp.terminate()
        with contextlib.suppress(subprocess.TimeoutExpired):
            comp.wait(10)
        comp.kill()
        log.close()
        if os.environ.get("DRAWN_TRACE"):
            said = open(log_path, errors="replace").read()
            counts = {w: said.count(w) for w in ("libvulkan_lvp", "wp_fifo_v1", ".set_barrier(", ".frame(new id", ".commit()", "wl_shm_pool", "zwp_linux_dmabuf_v1", "wp_linux_drm_syncobj")}
            print(f"FIGURE lock-drawn.{mode}.trace: {counts}", flush=True)


def main():
    if not os.path.exists(BUILT):
        check("lock-drawn.app", False, f"no bundle at {os.path.relpath(BUILT, KIT)} (behaviour.sh builds it)")
        return
    if not os.access(COMPOSITOR, os.X_OK):
        where = os.path.relpath(COMPOSITOR, KIT)
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("lock-drawn.compositor", False, f"no compositor at {where}, and this run must have one (arm64 in the workflow)")
        else:
            print(f"UNJUDGED lock-drawn: SKIPPED, no compositor at {where} (KIT_COMPOSITOR; the kit workflow builds it with every run of kit's jobs, T437)", flush=True)
        return
    work = tempfile.mkdtemp(prefix="kit-lock-drawn-", dir="/tmp")
    shutil.copy(BUILT, BUNDLE)
    try:
        noes = {mode: run(work, mode) for mode in os.environ.get("DRAWN_MODES", "default fifo").split()}
        # Else nothing has been asked here: a first answer that is a no is what this is about.
        check("lock-drawn.the-renderer-said-no", any(noes.values()), {"times, by mode": noes})
    finally:
        os.remove(BUNDLE)
        saved = os.path.join(KIT, "tests", "results", "lock-drawn")
        os.makedirs(saved, exist_ok=True)
        for name in os.listdir(work):
            if name.endswith(".log"):
                shutil.copy(os.path.join(work, name), saved)
        shutil.rmtree(work, ignore_errors=True)


if __name__ == "__main__":
    main()
    sys.exit(len(failures))
