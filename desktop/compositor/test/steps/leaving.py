"""While the compositor leaves it answers the programs that are there, and does nothing else (T3004).

A piece that ignores SIGTERM keeps it leaving for its whole grace. Meanwhile, open and locked: a program
that is there is answered; a key that is held is let go; what is typed reaches no window; a new program
is refused at once; a window that maps is never shown; and no picture that can be had shows a window while
the screen is locked."""
import os
import signal
import socket
import struct
import time

SECONDS = (4, 4)  # pixman and gles on a hosted runner: two compositors, each held for its whole grace

# The window that is there, and the one that maps while the compositor leaves.
OLD, NEW = (0x33, 0xAA, 0x55), (0xC0, 0x30, 0x90)
HELD, TYPED = 30, 31  # evdev codes


def step(hc, renderer, target, work):
    for how in ("open", "locked"):
        leaves(hc, renderer, target, work, how)


def leaves(hc, renderer, target, work, how):
    rt = os.path.join(work, f"{renderer}-leaving-{how}")
    os.mkdir(rt, 0o700)
    say = lambda ok, what: hc.check(ok, f"{renderer}: leaving, {how}: {what} (T3004)")
    name = f"wayland-leaving-{how}"
    # Told to end, it does not: the compositor waits for it until it kills it.
    # (The compositor puts `exec` before a command of `--shell`.)
    args = ("--no-shell-folders", "--shell", "/bin/sh -c 'trap \"\" TERM; exec sleep 20'")
    if how == "locked":
        comp, ctl, cenv, log = hc.lock_start(renderer, target, rt, name, extra_args=args)
    else:
        comp, ctl, cenv, log = hc.start(renderer, target, rt, name, {"ROUGE_COMPOSITOR_TEST_INPUT": "1"}, args)
    there, other = hc.Probe(target, cenv), hc.Probe(target, cenv)

    def count(probe):
        """The keys it was sent, down and up."""
        words = probe("keys", 0.5).split()
        return (int(words[1]), int(words[5])) if words[:1] == ["keys"] else None

    def asked(request):
        """The control socket's answer, or None: it is not served."""
        try:
            return hc.ask(ctl, request, timeout=0.15)
        except (OSError, ValueError):
            return None

    def shown(picture):
        pixels = hc.png_rgba(picture["png"])[2]
        return [c for c in (OLD, NEW) if any(bytes((*c, 255)) in bytes(row) for row in pixels[::4])]

    try:
        there("toplevel 300 200 33aa55")
        other("sync")
        time.sleep(0.3)
        before = shown(hc.ask(ctl, {"cmd": "picture"}))
        hc.ask(ctl, {"cmd": "test_key", "code": HELD, "state": "press"})
        keys = count(there)
        say(before == ([OLD] if how == "open" else []) and keys == ((1, 0) if how == "open" else (0, 0)),
            f"before, the window is {'seen and has the key that is held' if how == 'open' else 'not seen and has no key'}: {before}, {keys} (set-up)")

        told = time.monotonic()
        comp.send_signal(signal.SIGTERM)
        left = hc.wait_for(lambda: "stopping" in open(log.name, errors="replace").read(), 1, 0.005)
        answered = there("sync", 0.5)
        say(left and answered == "synced", f"a program that is there is answered: {answered}")

        kfocus = there("kfocus", 0.3)
        let_go = count(there)
        say(kfocus == "kfocus none", f"it no longer has the keyboard, so a key that was held repeats nowhere: {kfocus}")

        asked({"cmd": "test_key", "code": TYPED})
        asked({"cmd": "test_key", "code": HELD, "state": "release"})
        after = count(there)
        say(let_go is not None and after == let_go and after[0] == keys[0], f"what is typed reaches no window: {keys}, then {let_go}, then {after}")

        with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as s:
            s.settimeout(0.15)
            try:
                s.connect(os.path.join(rt, name))
                # wl_display.sync: object 1, request 0, twelve bytes, the new callback 2.
                s.sendall(struct.pack("=III", 1, 12 << 16, 2))
                got = f"{len(s.recv(64))} bytes in answer"
            except TimeoutError:
                got = "left waiting"
            except OSError:
                got = "refused"
        say(got == "refused", f"a new program is refused at once: {got}")

        mapped = other("toplevel 300 200 c03090", 0.3)
        # Again and again, to most of the grace: a picture there is to have, and what a key does.
        seen, typed = set(), count(there)
        while time.monotonic() - told < 1.1:
            asked({"cmd": "test_key", "code": TYPED})
            picture = asked({"cmd": "picture"})
            if picture and picture.get("ok"):
                seen.update(shown(picture))
            time.sleep(0.05)
        last = count(there)
        say(NEW not in seen, f"a window that maps is not shown: {mapped}, seen {sorted(seen)}")
        if how == "locked":
            say(not seen, f"no window is ever seen: {sorted(seen)}")
        say(typed is not None and last == typed and last[0] == keys[0], f"nor does what is typed later reach one: {typed}, then {last}")
        say(comp.poll() is None, f"all that while it was still leaving (set-up): {comp.poll()}, {time.monotonic() - told:.2f} s")
        rc = comp.wait(10)
        took = time.monotonic() - told
        say(rc == 0 and took >= 1.4, f"it ends with 0 when the slow piece is killed: {rc} after {took:.2f} s")
    finally:
        there.close()
        other.close()
        hc.stop(comp, log)
