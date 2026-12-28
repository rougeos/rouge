"""An app that is left with neither a window nor an icon in the bar is asked to go (T486), in the desktop's
one program under our compositor, with the stand-ins of the icons' check
(apps/shell-menubar/test/appIcons.py).

- `left.asked-to-go`: ten seconds after its last window the service manager is told to stop it, and not
  before; it goes, and nothing more is told of it;
- `left.killed-if-it-stays`: one that ignores that is killed 30 s later, and a window that it opened
  meanwhile does not call that back;
- `left.not-one-with-an-icon`, `left.not-one-that-never-had-a-window` and `left.not-one-outside-a-sandbox`:
  the others, which ran meanwhile, are never told, and run on.

    python3 apps/shell/test/left.py     # after building apps/shell

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import os, sys, time

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "shell-menubar", "test"))
from appIcons import CHAT, COMPOSITOR, FAKES, KIT, SYNC, Bar, check, failures, wait_for, walk  # noqa: E402

OUTSIDE, AWAY = "org.example.Outside", "org.example.Away"
META, KEY_M = 125, 50


def minimize(b):
    """Command-M; whether the window in front has gone to the dock."""
    b.d.key(META, "press")
    b.d.key(KEY_M)
    b.d.key(META, "release")
    return bool(wait_for(lambda: is_minimized(b), 5, 0.05))


def is_minimized(b):
    return any(node.get("description") == "Minimized window" for node in walk(b.d.tree()))


def left():
    # (Installed, so that their windows count as their own.)
    b = Bar(OUTSIDE, AWAY)
    try:
        wait_for(lambda: (b.d.node("menu-bar-clock") or {}).get("label") == "Controls and Notifications", 40, 0.05)
        chat, sync, outside, away = b.app(CHAT), b.app(SYNC), b.app(OUTSIDE, sandboxed=False), b.app(AWAY)
        b.icon(sync)
        is_shown = b.shows("Sync") and bool(wait_for(lambda: all(map(b.runs, (CHAT, SYNC, OUTSIDE, AWAY))), 8, 0.05))
        is_away = b.window(AWAY)[1] and minimize(b)
        opened = [b.window(id) for id in (CHAT, SYNC, OUTSIDE)]
        quiet = b.app(SYNC.replace("Sync", "Quiet"))
        # (The icons are whole ten seconds after the program began: past that the time counts from the window's end.)
        early = b.serve(12)
        for window, _ in opened:
            window.close()
            b.windows.remove(window)
        gone = time.monotonic()
        words = b.serve(20, lambda: chat.p.poll() is not None)
        took = time.monotonic() - gone
        check("left.asked-to-go", is_shown and all(heard for _, heard in opened) and early == [] and words == [("Stop", chat.start)] and 9.5 < took < 13,
              {"told_before": early, "told": words, "seconds": round(took, 1)})

        # (Each start is known before its window opens: the first one's end, then the second.)
        is_over = bool(wait_for(lambda: not b.runs(CHAT), 8, 0.05))
        stubborn = b.app(CHAT)
        stubborn.ignores_stop = True
        is_known = is_over and bool(wait_for(lambda: b.runs(CHAT), 8, 0.05))
        window, is_heard = b.window(CHAT)
        window.close()
        b.windows.remove(window)
        asked = b.serve(20, lambda: b.words[-1:] and b.words[-1]["start"] == stubborn.start)
        since = time.monotonic()
        b.window(CHAT)
        killed = b.serve(40, lambda: stubborn.p.poll() is not None)
        took = time.monotonic() - since
        check("left.killed-if-it-stays", is_known and is_heard and asked == [("Stop", stubborn.start)] and killed == [("Kill", stubborn.start)] and 28 < took < 33,
              {"is_known": is_known, "is_heard": is_heard, "told": asked + killed, "seconds": round(took, 1)})
        for name, app in (("one-with-an-icon", sync), ("one-that-never-had-a-window", quiet), ("one-outside-a-sandbox", outside)):
            check(f"left.not-{name}", app.p.poll() is None and all(word["start"] != app.start for word in b.words), {"told": b.words})
        check("left.not-one-whose-window-is-minimized", is_away and is_minimized(b) and all(word["start"] != away.start for word in b.words),
              {"was_minimized": is_away, "is": is_minimized(b), "told": b.words})
    finally:
        b.stop()


def main():
    if not os.access(COMPOSITOR, os.X_OK):
        required = os.path.exists(os.path.join(KIT, "target", "compositor", "required"))
        print(f"{'FAIL' if required else 'UNJUDGED'} left: no compositor at {COMPOSITOR}", flush=True)
        return int(required)
    if FAKES is None:
        check("left.stand-ins", False, "no kit-system-fake-status-app in target/addon or system/target/release")
        return len(failures)
    left()
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
