"""The key that locks, over a window in full screen (T2315; several-people.md, "A copy of the locked
screen"): it locks where the password can be checked, and where it cannot it leads to the desktop, out
of any full screen. So no app's picture of a locked screen stands after it. With two layouts that have
the key in two places. (keyboard_lock_key has more of them, and a unit test in layout.rs has all.)"""
import os

SECONDS = (7, 0)


def step(hc, renderer, target, work):
    # (Nothing that it looks at is drawn by the renderer's own way.)
    if renderer == "gles":
        return
    rt = os.path.join(work, renderer + "-lock-key-out")
    os.mkdir(rt, 0o700)
    red = (255, 0, 0)
    # (In French the key at the American A types q.)
    for layout, key in (("us", hc.KEYS["q"]), ("fr", hc.KEYS["a"])):
        say = lambda ok, what: hc.check(bool(ok), f"{renderer}: {layout}: {what} (T2315)")
        with hc.lock_with(renderer, target, rt, "wayland-lock-key-out-" + layout, "right", {"XKB_DEFAULT_LAYOUT": layout}) as c:
            chord = lambda: hc.press(c.ctl, key, held=(hc.CONTROL, hc.SUPER))
            mode = lambda: hc.ask(c.ctl, {"cmd": "windows"})["windows"][0]["mode"]["mode"]
            # Whether the window has the whole screen: its color is at the top, over the bar, clear of the round corner.
            is_full = lambda: hc.close(hc.pixel(c.look(), 60, 2), red)
            fills = lambda want: bool(hc.wait_for(lambda: is_full() == want, 3, 0.03))
            refused = lambda: c.logged().count("the screen is not locked (the key)")

            def goes_full():
                # (Its next frame is as large as it was told.)
                c.win("fullscreen on")
                c.win("frame 500")

            goes_full()
            assert mode() == "fullscreen" and fills(True), f"it is not in full screen: {mode()}"
            chord()
            is_locked = hc.stage_is(c.ctl, "locked") and hc.wait_for(lambda: hc.lock_state(c.ctl)["shown"], 3)
            rows = c.look()
            say(is_locked and hc.padlock_seen(rows) and not is_full(), f"with the service it locks over a full screen, and the cover alone is seen: {c.stage()}, {hc.pixel(rows, 2, 2)}")
            hc.told_to(c.ctl, {"cmd": "unlock"})
            say(hc.stage_is(c.ctl, "open") and mode() == "fullscreen" and fills(True), f"and it has the screen again as the lock opens: {c.stage()}, {mode()}")

            c.accounts.stop()
            assert hc.wait_for(lambda: not c.can_lock(), 5), "the service is gone, and it can be locked still"
            chord()
            say(mode() == "normal" and fills(False) and c.stage() == "open" and refused() == 1,
                f"without it the same key leads to the desktop, out of the full screen, and the log says why nothing is locked: {mode()}, {c.stage()}, {refused()}")
            goes_full()
            say(mode() == "normal" and not is_full(), f"and the app cannot go back into it by itself: {mode()}")
