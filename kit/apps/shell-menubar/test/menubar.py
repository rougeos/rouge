"""The menu bar (T430), started as it ships, from its own declaration (apps/shell-menubar), under the
headless session's compositor (sway), with an ordinary window beside it (the shell part's test
window, test/app/shell.tsx in the components' tests):

- it is shown along the top of the display, as wide as the display and 28 high, drawn black,
  with the system menu's mark at its start (read from the display's pixels: the one check that
  the bar is drawn at all), and the mark is labelled "System menu"; its surface is 126 high, for
  what grows out of the bar's middle (T555);
- it reserves the bar's height only: a tiled window starts 28 below the display's top;
- only the bar takes the pointer: a press on the window's button, under the surface's clear part
  below the bar, reaches the window (T555);
- Caps Lock, from the feed: the first state is where the bar starts, and shows nothing; a change
  grows the overlay's pill under the bar's middle, drawn black within 6 s and saying "Caps Lock
  on", then "Caps Lock off" in place; it goes 2 s after the last change, and the window shows there
  again (T555). On time, black within 1.5 s, is its own line, the change sent once the bar says
  the blur is compiled ahead (T577);
- it never takes the keyboard: with the window's field focused, keys typed go to the field, and
  still do after a press on the bar;
- the focused app's name follows the compositor's feed (a socket pair handed as the compositor
  hands it, ROUGE_SHELL_FEED): "Tasks" for our app's id, "org.example.Other" for another id,
  shown as itself, and no name with no focus;
- the clock follows the session's zone (TZ): the clock of a bar in a zone 5:30 east of UTC and
  of a bar in UTC, read in the same minute, say that minute in each zone, in the bar's words
  ("Thu Jan 15  4:40 PM");
- the battery is the machine's: with a fake power-supply folder (`--power-supply`) holding a
  battery at 57% on battery power, it reads "Battery 57%"; with one holding only the mains and a
  mouse's own battery (scope Device), there is none.

The words are read from the inspect interface's tree, which holds a shell surface's content
(docs/backend.md, "The inspect interface").

The bar's bundle is apps/shell-menubar/dist/app.mjs, or MENUBAR_BUNDLE (a build of the bar with
another keyboard mode, to show that the keyboard's check fails when it should). Linux, in the
headless session:

    python3 apps/shell-menubar/test/menubar.py     # after building the bar and test/app/shell.tsx

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import fcntl, json, os, shutil, socket, sys, tempfile, threading, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
COMPONENTS_TEST = os.path.join(KIT, "packages", "components", "test")
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, COMPONENTS_TEST)
from kitapp import App, centre, find, pointer  # noqa: E402
from behaviour import check, failures, typed  # noqa: E402
from shell import colour_at, log_tail, near, output_size, pixels, shown_surface, sway, window, window_y_once_moved  # noqa: E402

BAR = os.path.join(KIT, "apps", "shell-menubar")
BUNDLE = os.environ.get("MENUBAR_BUNDLE") or os.path.join(BAR, "dist", "app.mjs")
HEIGHT = 28
# The surface: the bar and, under it, the room for what grows out of its middle (src/overlay.ts).
SURFACE = HEIGHT + 8 + 90
# The overlay's pill at rest: 8 under the bar, 232 by 44, centred.
PILL_Y, PILL_W, PILL_H = HEIGHT + 8, 232, 44
ZONE, ZONE_OFFSET = "Asia/Kolkata", 330  # minutes east of UTC, with no summer time

# The clock's words, as src/clock.tsx writes them in English.
WEEKDAYS = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]
MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"]

# The mark's place: after the band's 8 pt, the mark's box (8, 16, 8).
MARK_END = 40


def ink(x0, x1, y=0):
    """The columns from x0 to x1 (excluded) of the bar whose top is at `y` that hold a light pixel
    (the bar's ink, on its black)."""
    w, h, px = pixels((x0, y, x1 - x0, HEIGHT))
    cols = []
    for x in range(w):
        if any(sum(px[(r * w + x) * 3:(r * w + x) * 3 + 3]) > 3 * 96 for r in range(2, h - 2)):
            cols.append(x0 + x)
    return cols


def span(cols):
    return 0 if not cols else cols[-1] - cols[0] + 1


def power_supply(root, supplies):
    """A folder laid out as /sys/class/power_supply, one subfolder a supply, one file an attribute."""
    for name, attributes in supplies.items():
        os.makedirs(os.path.join(root, name))
        for key, value in attributes.items():
            with open(os.path.join(root, name, key), "w") as f:
                f.write(value + "\n")
    return root


def start_bar(feed, zone, n, power):
    """The bar from its own folder, in `zone`, reading its battery from `power`, handed `feed` (one
    end of a socket pair, or None) inheritable, as the compositor hands it."""
    env = {"TZ": zone}
    if feed is not None:
        fcntl.fcntl(feed, fcntl.F_SETFD, 0)
        env["ROUGE_SHELL_FEED"] = str(feed)
    return App(bundle=BUNDLE, painter="shipped", n=n, cwd=BAR, pass_fds=(feed,) if feed is not None else (), env=env,
               args=("--power-supply", power))


def send(ours, *messages):
    ours.sendall("".join(json.dumps(m) + "\n" for m in messages).encode())


def label(app, id):
    """The label of the bar's node `id` (a text's words, an image's label), or None with no such node."""
    node = find(app.tree(), id)
    return None if node is None else node.get("label")


def label_once(app, id, want, timeout=5):
    """The label of node `id` once it is `want` (None: once there is no such node), or as it is
    after `timeout`."""
    end = time.time() + timeout
    got = label(app, id)
    while time.time() < end and got != want:
        time.sleep(0.1)
        got = label(app, id)
    return got


def clock_words(now, offset):
    """What the clock says at `now` (seconds since the epoch) in a zone `offset` minutes east of UTC."""
    t = time.gmtime(now // 60 * 60 + offset * 60)
    hour = t.tm_hour % 12 or 12
    return "%s %s %d  %d:%02d %s" % (WEEKDAYS[t.tm_wday], MONTHS[t.tm_mon - 1], t.tm_mday, hour, t.tm_min,
                                     "AM" if t.tm_hour < 12 else "PM")


def main():
    w = window()
    power = tempfile.mkdtemp(prefix="menubar-power-")
    on_battery = power_supply(os.path.join(power, "on-battery"), {
        "AC": {"type": "Mains", "online": "0"},
        "BAT0": {"type": "Battery", "scope": "System", "present": "1", "capacity": "57", "status": "Discharging"},
    })
    no_battery = power_supply(os.path.join(power, "no-battery"), {
        "AC": {"type": "Mains", "online": "1"},
        "hid-mouse-battery": {"type": "Battery", "scope": "Device", "present": "1", "capacity": "30", "status": "Discharging"},
    })
    ours, theirs = socket.socketpair()
    send(ours, {"feed": 1}, {"focus": {"app_id": "io.rouge.Tasks", "title": "Tasks"}})
    bar = start_bar(theirs.fileno(), ZONE, 11, on_battery)
    theirs.close()
    utc = None
    try:
        bar.wait_sockets(30)
        surf = shown_surface(bar)
        ow, oh = output_size()
        black = colour_at(ow // 2, HEIGHT // 2)
        mark = ink(8, MARK_END)
        mark_label = label(bar, "menu-bar-system")
        check("menubar.shown", surf.get("label") == "menu-bar" and surf["bounds"][2:] == [ow, SURFACE]
              and near(black, (0, 0, 0), 8) and 8 <= span(mark) <= 20 and mark_label == "System menu",
              {"surface": surf, "output": [ow, oh], "middle_of_the_bar": black, "mark_columns": [mark[:1], mark[-1:]],
               "mark_label": mark_label})

        sway("[pid=%d]" % w.p.pid, "floating", "disable")
        r = window_y_once_moved(w, HEIGHT)
        check("menubar.reserves-its-height", r["y"] == HEIGHT, {"window": r})

        # The keyboard: the window's field focused, keys typed; then a press on the bar's middle
        # (its spacer) and more keys. Every key must reach the field.
        sway("[pid=%d]" % w.p.pid, "focus")
        w.action("sh-field", "focus")
        time.sleep(0.3)
        typed("abc")
        pointer("move", ow // 2, HEIGHT // 2)
        pointer("click")
        time.sleep(0.3)
        typed("xyz")
        time.sleep(0.3)
        field = find(w.tree(), "sh-field").get("value") or ""
        check("menubar.never-takes-the-keyboard", "abc" in field and "xyz" in field, {"field": field})

        first = label_once(bar, "menu-bar-app-name", "Tasks")
        send(ours, {"focus": {"app_id": "org.example.Other", "title": "Untitled"}})
        other = label_once(bar, "menu-bar-app-name", "org.example.Other")
        send(ours, {"focus": None})
        none = label_once(bar, "menu-bar-app-name", None)
        check("menubar.name-follows-the-feed", first == "Tasks" and other == "org.example.Other" and none is None,
              {"io.rouge.Tasks": first, "org.example.Other": other, "no focus": none})

        battery = label(bar, "menu-bar-battery")
        check("menubar.battery", battery == "Battery 57%", {"battery": battery})

        # Only the bar takes the pointer: the window's button is under the surface's clear part.
        n = lambda text: int((text or "pressed -1").split()[-1])
        x0, y0 = centre(w, "sh-press")
        before = label(w, "sh-press")
        pointer("move", int(x0), int(y0) + 1)
        pointer("move", int(x0), int(y0))
        time.sleep(0.3)
        pointer("click")
        time.sleep(0.5)
        after = label(w, "sh-press")
        check("menubar.passes-presses-under-the-bar", HEIGHT < y0 < SURFACE and n(after) == n(before) + 1,
              {"at": [x0, y0], "before": before, "after": after})

        # Caps Lock. A point inside the pill at rest, past its words: its black, or the window's.
        px, py = ow // 2 + PILL_W // 2 - 20, PILL_Y + PILL_H // 2
        send(ours, {"capsLock": False})
        time.sleep(0.8)
        at_start = label(bar, "bar-overlay-change")
        # Two lines. menubar.caps-lock-pill: the pill is drawn (black at its point within 6 s of the
        # change, its words in the tree, gone once the key is off). menubar.caps-lock-pill.on-time:
        # black within 1.5 s, timed from the feed line, the screen read on its own while a thread
        # reads the words (a read of the tree can take 0.6 s; T555, remote job
        # 20261222-202958-4243: 0.21 to 0.77 s, twenty fresh bars at 2 and 4 CPUs).
        # The graphics driver compiles the blur's pipeline at its first use, about 0.7 s of one core
        # on the remote machine and more on a hosted runner, whose shader cache is empty at every
        # run (T577, remote jobs 20261222-211649-d81e and 20261222-212418-63e2). The cache's key
        # follows the set of CPUs a process may use, so a machine whose cache was filled under
        # another set misses it too. The renderer compiles it ahead, in the background once the bar
        # rests: the change is sent once the bar says it has (`warmed:blur`, docs/backend.md).
        warm_from, warmed = time.time(), False
        while time.time() - warm_from < 10 and not warmed:
            node = find(bar.tree(), "menu-bar") or {}
            warmed = "warmed:blur" in (node.get("states") or [])
            if not warmed:
                time.sleep(0.1)
        warm_s = round(time.time() - warm_from, 2)
        sent = time.time()
        words = {}

        def watch_words():
            while time.time() - sent < 3 and "at" not in words:
                if label(bar, "bar-overlay-change") == "Caps Lock on":
                    words["at"] = round(time.time() - sent, 2)
                else:
                    time.sleep(0.05)
        reader = threading.Thread(target=watch_words, daemon=True)
        reader.start()
        send(ours, {"capsLock": True})
        out, black_at = None, None
        while time.time() - sent < 6:
            out = colour_at(px, py)
            if near(out, (0, 0, 0), 8):
                black_at = round(time.time() - sent, 2)
                break
            time.sleep(0.05)
        reader.join(4)
        on_time = black_at is not None and black_at <= 1.5
        # When late or never: what the bar says it drew, and whether it still draws.
        late = None
        if not on_time:
            late = {}
            for what, call in (("frames", lambda: bar.inspect.frames()),
                               ("drawn", lambda: bar.inspect.drawn("bar-overlay", surface="menu-bar")),
                               ("frames_later", lambda: (time.sleep(0.5), bar.inspect.frames())[1])):
                try:
                    late[what] = call()
                except Exception as e:
                    late[what] = "error: %s" % str(e)[:120]
        send(ours, {"capsLock": False})
        off = label_once(bar, "bar-overlay-change", "Caps Lock off", 3)
        gone = label_once(bar, "bar-overlay-change", None, 5)
        time.sleep(0.6)
        after = colour_at(px, py)
        seen = {"at_start": at_start, "warmed": warmed, "warm_wait_s": warm_s, "black_at_s": black_at, "pill": out, "words_at_s": words.get("at"), "at": [px, py],
                "off": off, "then": gone, "there_after": after, "late": late}
        check("menubar.caps-lock-pill",
              at_start is None and black_at is not None and words.get("at") is not None and off == "Caps Lock off"
              and gone is None and not near(after, (0, 0, 0), 40), seen)
        check("menubar.caps-lock-pill.on-time", warmed and on_time,
              {"warmed": warmed, "warm_wait_s": warm_s, "black_at_s": black_at, "within_s": 1.5})

        # A second bar in UTC, which the compositor puts under the first; both clocks read in the
        # same minute, away from a minute's turn. The words are compared space for space as words:
        # how the tree gives the two spaces before the time is not what is checked.
        utc = start_bar(None, "UTC", 12, no_battery)
        utc.wait_sockets(30)
        shown_surface(utc)
        time.sleep(1.0)
        while not 3 <= time.time() % 60 <= 50:
            time.sleep(0.5)
        now = time.time()
        said = {"ours": label(bar, "menu-bar-clock"), "utc": label(utc, "menu-bar-clock")}
        want = {"ours": clock_words(now, ZONE_OFFSET), "utc": clock_words(now, 0)}
        words = lambda text: None if text is None else text.split()
        check("menubar.clock-follows-the-zone", all(words(said[k]) == words(want[k]) for k in want),
              {"said": said, "want": want})

        no_battery_label = label(utc, "menu-bar-battery")
        check("menubar.no-battery", no_battery_label is None and find(utc.tree(), "menu-bar-clock") is not None,
              {"battery": no_battery_label})
    except Exception as e:
        check("menubar.run", False, {"error": str(e)[:800]})
    finally:
        sway("[pid=%d]" % w.p.pid, "floating", "enable")
        bar.stop()
        if utc is not None:
            utc.stop()
        ours.close()
        if failures:
            log_tail(bar)
        w.stop()
        shutil.rmtree(power, ignore_errors=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
