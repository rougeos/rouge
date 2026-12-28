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
from appIcons import CHAT, COMPOSITOR, FAKES, KIT, SYNC, Bar, check, failures, wait_for  # noqa: E402

OUTSIDE = "org.example.Outside"


def left():
    # (Installed, so that its window counts as its own.)
    b = Bar(OUTSIDE)
    try:
        wait_for(lambda: (b.d.node("menu-bar-clock") or {}).get("label") == "Controls and Notifications", 40, 0.05)
        chat, sync, outside = b.app(CHAT), b.app(SYNC), b.app(OUTSIDE, sandboxed=False)
        b.icon(sync)
        is_shown = b.shows("Sync")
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

        stubborn = b.app(CHAT)
        stubborn.ignores_stop = True
        window, _ = b.window(CHAT)
        window.close()
        b.windows.remove(window)
        asked = b.serve(20, lambda: b.words[-1:] and b.words[-1]["start"] == stubborn.start)
        since = time.monotonic()
        b.window(CHAT)
        killed = b.serve(40, lambda: stubborn.p.poll() is not None)
        took = time.monotonic() - since
        check("left.killed-if-it-stays", asked == [("Stop", stubborn.start)] and killed == [("Kill", stubborn.start)] and 28 < took < 33,
              {"told": asked + killed, "seconds": round(took, 1)})
        for name, app in (("one-with-an-icon", sync), ("one-that-never-had-a-window", quiet), ("one-outside-a-sandbox", outside)):
            check(f"left.not-{name}", app.p.poll() is None and all(word["start"] != app.start for word in b.words), {"told": b.words})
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
