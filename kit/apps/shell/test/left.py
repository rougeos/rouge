"""An app that is left with neither a window nor an icon in the bar (T486), in the desktop's one program
under our compositor, with the stand-ins of the icons' check (apps/shell-menubar/test/appIcons.py). For
now the program only says in its log which it would end (src/watchLeftApps.ts), and so nothing is ended.

- `left.said`: an app whose window has gone is named, by its id and its start;
- `left.seen-again`: how long it was without, once it has a window again;
- `left.after-ten-seconds`: it is named again ten seconds after that one has gone, and not before;
- `left.not-one-with-an-icon`, `left.not-one-that-never-had-a-window` and `left.not-one-outside-a-sandbox`:
  the others, which ran meanwhile, are never named;
- `left.nothing-is-ended`: the service manager was told nothing, and all of them run.

    python3 apps/shell/test/left.py     # after building apps/shell

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import os, re, sys, time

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
        # The program's lines, each without its time.
        said = lambda: re.findall(r"\[left\] (\S+) \(start (\w+)\) (.*)", b.d.text())
        of = lambda app, words: [line for line in said() if line[1] == app.start and words in line[2]]
        wait_for(lambda: (b.d.node("menu-bar-clock") or {}).get("label") == "Controls and Notifications", 40, 0.05)
        chat, sync, outside, away = b.app(CHAT), b.app(SYNC), b.app(OUTSIDE, sandboxed=False), b.app(AWAY)
        b.icon(sync)
        is_shown = b.shows("Sync") and bool(wait_for(lambda: all(map(b.runs, (CHAT, SYNC, OUTSIDE, AWAY))), 8, 0.05))
        is_away = b.window(AWAY)[1] and minimize(b)
        opened = [b.window(id) for id in (CHAT, SYNC, OUTSIDE)]
        heard = [is_heard for _, is_heard in opened]
        quiet = b.app(SYNC.replace("Sync", "Quiet"))
        for window, _ in opened:
            window.close()
            b.windows.remove(window)
        # (The icons are whole ten seconds after the program began, and the ten seconds may count from there.)
        first = wait_for(lambda: of(chat, "it would be ended now"), 30, 0.05)
        check("left.said", is_shown and all(heard) and first == [(CHAT, chat.start, "has neither a window nor an icon: it would be ended now")],
              {"heard_of_each_window": heard, "said": said()})

        window, _ = b.window(CHAT)
        again = wait_for(lambda: of(chat, "is seen again after"), 5, 0.05) or [("", "", "")]
        took = re.search(r"after ([\d.]+) s", again[0][2])
        check("left.seen-again", len(again) == 1 and took is not None and 10 <= float(took[1]) < 40, {"said": said()})

        window.close()
        b.windows.remove(window)
        gone = time.monotonic()
        twice = wait_for(lambda: len(of(chat, "it would be ended now")) == 2, 16, 0.05)
        took = time.monotonic() - gone
        check("left.after-ten-seconds", bool(twice) and 9.5 < took < 13, {"seconds": round(took, 1), "said": said()})
        for name, app in (("one-with-an-icon", sync), ("one-that-never-had-a-window", quiet), ("one-outside-a-sandbox", outside)):
            check(f"left.not-{name}", of(app, "") == [], {"said": said()})
        check("left.not-one-whose-window-is-minimized", is_away and is_minimized(b) and of(away, "") == [], {"was_minimized": is_away, "is": is_minimized(b), "said": said()})
        words = b.serve(1)
        check("left.nothing-is-ended", words == [] and all(app.p.poll() is None for app in b.apps), {"told": words})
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
