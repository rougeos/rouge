"""A piece of the shell that writes its core is not killed, which would cut it short, and is not waited
for (dumping.rs, T2615). The check says what the status of a piece is that stands still (the hook): no
runner can hold a program in its core."""
SECONDS = (21, 21)  # pixman and gles on a hosted runner, as the check prints them

import os
import signal
import socket
import sys
import time

# A piece as ours: it feeds a helper through a pipe, and has started a program that is not fed. It takes
# no SIGTERM, as one in its core does not. Then it is the probe.
PIECE = """import os, signal, subprocess, sys
fed = subprocess.Popen(["/usr/bin/sleep", "300"], stdin=subprocess.PIPE)
alone = subprocess.Popen(["/usr/bin/sleep", "300"], stdin=subprocess.DEVNULL)
with open(os.path.join(sys.argv[1], str(os.getpid())), "w") as f:
    f.write(f"{fed.pid} {alone.pid}")
signal.signal(signal.SIGTERM, signal.SIG_IGN)
os.execv(sys.argv[2], sys.argv[2:])
"""


def alive(pid):
    try:
        with open(f"/proc/{pid}/stat", "rb") as f:
            return f.read().rpartition(b")")[2].split()[0] not in (b"Z", b"X")
    except OSError:
        return False


def step(hc, renderer, target, work):
    rt = os.path.join(work, f"{renderer}-core-left")
    os.mkdir(rt, 0o700)
    say = lambda ok, what: hc.check(ok, f"{renderer}: {what} (T2615)")
    status, helpers = os.path.join(rt, "status"), os.path.join(rt, "helpers")
    os.mkdir(status)
    os.mkdir(helpers)
    piece = os.path.join(rt, "piece.py")
    with open(piece, "w") as f:
        f.write(PIECE)
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    env = {"ROUGE_COMPOSITOR_TEST_STATUS": status, "ROUGE_COMPOSITOR_TEST_DUMP_MS": "8000"}
    pieces = []

    def writes_its_core(pid):
        """It stands still, as all its threads do then, and its status says why."""
        with open(os.path.join(status, str(pid)), "w") as f:
            f.write("Name:\tprobe\nCoreDumping:\t1\n")
        os.kill(pid, signal.SIGSTOP)

    def fed_and_alone(pid):
        with open(os.path.join(helpers, str(pid))) as f:
            both = [int(p) for p in f.read().split()]
        pieces.extend([pid, *both])
        return both

    try:
        draws = os.path.join(rt, "wayland-core.draws")
        lock_piece = f"command = {sys.executable} -I {piece} {helpers} {probe} --connect {draws}\nlock = yes\n"
        with hc.lock_draws(renderer, target, rt, "wayland-core", "vexqjypzwkbm", env=env, pieces={"draws": lock_piece}) as (c, born):
            def covered():
                rows = c.look()
                return hc.beside_cover(rows) is None and hc.padlock_seen(rows)

            d = born()
            hc.wait_for(lambda: d.told().get("stage") == "open", 5)
            d.up()
            hc.told_to(c.ctl, {"cmd": "test_motion", "x": hc.SIZE[0] - 1, "y": hc.SIZE[1] - 1})
            hc.press(c.ctl, hc.KEYS["q"], held=(hc.CONTROL, hc.SUPER))
            hc.wait_for(lambda: d.answers().get("stage") == "locked", 5)
            fed, alone = fed_and_alone(d.pid)

            writes_its_core(d.pid)
            c.type("ve")
            t0 = time.monotonic()
            ok = bool(hc.wait_for(covered, 3, 0.03))
            took = time.monotonic() - t0
            say(ok and 0.8 <= took <= 2, f"the program that draws the locked screen writes its core: the cover after {took:.2f} s, as for any that stands still")
            try:
                d2 = born(12)
            except OSError as e:
                say(False, f"the next one starts: {e!r}")
                return
            born_at = time.monotonic()
            say(born_at - t0 <= 8 and alive(d.pid) and "writes its core" in c.logged(),
                f"the next one starts after {born_at - t0:.1f} s, and the one in its core is not killed: alive {alive(d.pid)}")
            say(bool(hc.wait_for(lambda: not alive(fed), 2)) and alive(alone),
                f"what it fed is ended, so that its names are free; what runs by itself is not: fed {alive(fed)}, alone {alive(alone)}")
            d2.up()
            hc.wait_for(lambda: d2.answers().get("typed") == 2, 3)
            blue = lambda: hc.close(hc.pixel(c.look(), 40, 300), (32, 64, 160))
            say(bool(hc.wait_for(blue, 3)) and alive(d.pid) and c.stage() == "locked",
                f"the next one draws the locked screen beside it: {d2.told()}")
            gone = bool(hc.wait_for(lambda: not alive(d.pid), 12, 0.05))
            after = time.monotonic() - born_at
            say(gone and 6 <= after <= 11 and "still writes its core" in c.logged(), f"it is killed once its time is over (8 s here): after {after:.1f} s")

            # One that only stands still is killed as before.
            d2.answers()
            fed, _ = fed_and_alone(d2.pid)
            os.kill(d2.pid, signal.SIGSTOP)
            c.type("x")
            try:
                d3 = born(12)
            except OSError as e:
                say(False, f"the next one starts: {e!r}")
                return
            say(bool(hc.wait_for(lambda: not alive(d2.pid), 1)) and alive(fed), f"one that stands still and writes no core is killed, and what it fed is left to end by itself: {alive(d2.pid)}, {alive(fed)}")

            # And as we leave.
            fed_and_alone(d3.pid)
            writes_its_core(d3.pid)
            t0 = time.monotonic()
            c.comp.send_signal(signal.SIGTERM)
            try:
                c.comp.wait(10)
            except Exception:
                pass
            took = time.monotonic() - t0
            say(c.comp.poll() == -signal.SIGTERM or c.comp.poll() == 0, f"the compositor ends: {c.comp.poll()}")
            say(took < 1.4 and alive(d3.pid) and f"{d3.pid} writes its core: left to it" in c.logged(),
                f"leaving, it neither waits for one that writes its core nor kills it: {took:.2f} s, alive {alive(d3.pid)}")

        # A bar's program, ended for having no panel: its bar goes, and its space is held.
        folder, sock = os.path.join(rt, "shell.d"), os.path.join(rt, "desk.sock")
        os.mkdir(folder)
        with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as listener:
            listener.bind(sock)
            listener.listen(4)
            with open(os.path.join(folder, "desk.shell"), "w") as f:
                f.write(f"command = {sys.executable} -I {piece} {helpers} {probe} --connect {sock}\nfeed = yes\nlauncher = org.rouge.Shell.launcher\n")
            comp, ctl, _, log = hc.start(renderer, target, rt, "wayland-core-bar",
                                         {**env, "ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_LAUNCHER_MS": "600"}, ("--shell-folders", folder))
            try:
                desk = hc.ShellProbe(listener)
                pid = int(desk("pid").split()[1])
                fed_and_alone(pid)
                desk("layer bar top 0 28 222222 anchor=tlr exclusive=28 keyboard=none")
                bar = lambda: hc.pixel(hc.png_rgba(hc.ask(ctl, {"cmd": "picture"})["png"])[2], 400, 10)
                say(bool(hc.wait_for(lambda: hc.close(bar(), (0x22, 0x22, 0x22)), 3)), f"the bar is up: {bar()}")
                writes_its_core(pid)
                for state, code in (("press", 125), (None, 57), ("release", 125)):
                    hc.ask(ctl, dict({"cmd": "test_key", "code": code}, **({"state": state} if state else {})))
                try:
                    again = hc.ShellProbe(listener)
                except OSError as e:
                    say(False, f"the next one starts: {e!r}")
                    return
                pieces.extend([pid])
                fed_and_alone(int(again("pid").split()[1]))
                said = lambda: open(os.path.join(rt, "wayland-core-bar.log"), errors="replace").read()
                say(bool(hc.wait_for(lambda: hc.close(bar(), hc.BG), 3)) and alive(pid) and "holding the space of the shell's `bar`" in said(),
                    f"its bar is gone while it writes its core, and the space of it is held: {bar()}, alive {alive(pid)}")
                again.close()
            finally:
                if comp.poll() is None:
                    hc.stop(comp, log)
                log.close()
    finally:
        for p in pieces:
            try:
                os.kill(p, signal.SIGKILL)
            except OSError:
                pass
