"""The menu bar (T430), started as it ships, from its own declaration (apps/shell-menubar), under the
headless session's compositor (sway), with an ordinary window beside it (the shell part's test
window, test/app/shell.tsx in the components' tests):

- it is shown along the top of the display, as wide as the display and 28 high, drawn black,
  with the system menu's mark at its start;
- it reserves its height: a tiled window starts 28 below the display's top;
- it never takes the keyboard: with the window's field focused, keys typed go to the field, and
  still do after a press on the bar;
- the focused app's name follows the compositor's feed (a socket pair handed as the compositor
  hands it, ROUGE_SHELL_FEED): ink at the name's place as wide as a short name for our app's id
  ("Tasks"), much wider for another id shown as itself ("org.example.Other"), none with no focus;
- the clock follows the session's zone (TZ): the clock's ink of a bar in a zone 5:30 east of UTC
  and of a bar in UTC, read in the same second, differ.

What a shell app's surfaces hold is not in the inspect interface's tree (it lists the surfaces
only: crates/backend-rune/src/shell.rs, inspect_tree), so these read the display's pixels, not
the texts. What these do not check: the name's words (only that its ink is as wide as the font
makes "Tasks" and "org.example.Other", and gone with no focus), the clock's words (only that they
follow the zone), and the battery (the machines that run this have none, and its absence cannot be
told from pixels without knowing where the clock's ink starts). T543 gives the inspect tree a
shell surface's content; these pixel checks are then replaced by checks of the texts and the
battery's label.

The bar's bundle is apps/shell-menubar/dist/app.mjs, or MENUBAR_BUNDLE (a build of the bar with
another keyboard mode, to show that the keyboard's check fails when it should). Linux, in the
headless session:

    python3 apps/shell-menubar/test/menubar.py     # after building the bar and test/app/shell.tsx

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import fcntl, json, os, socket, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
COMPONENTS_TEST = os.path.join(KIT, "packages", "components", "test")
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, COMPONENTS_TEST)
from kitapp import App, find, pointer  # noqa: E402
from behaviour import check, failures, typed  # noqa: E402
from shell import colour_at, log_tail, near, output_size, pixels, shown_surface, sway, window, window_y_once_moved  # noqa: E402

BAR = os.path.join(KIT, "apps", "shell-menubar")
BUNDLE = os.environ.get("MENUBAR_BUNDLE") or os.path.join(BAR, "dist", "app.mjs")
HEIGHT = 28
ZONE = "Asia/Kolkata"

# The name's ink, in pixels at the session's scale of 1, from the font's own measure: the bar's
# name is Inter at 13 (text-xs) and 600 (font-semibold), and the sum of the words' advances at
# that weight (hmtx with its HVAR deltas, kit/fonts/files/InterVariable.ttf) is 37.9 for "Tasks"
# and 118.8 for "org.example.Other". The ink is narrower than the advances by the first glyph's
# left bearing and the last one's right bearing (under a pixel each), the pairs' kerning ("Ta"
# the most, about half a pixel) and the antialiased edge columns that `ink` does not count
# (one each side): 8 below the advances covers those with room; 2 above covers hinting's
# rounding. Weight 400 instead of 600 gives 36.6 and 114.6: these bounds tell the name's size
# and the word shown, not its weight.
TASKS_INK = (30, 40)
OTHER_INK = (111, 121)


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


def start_bar(feed, zone, n):
    """The bar from its own folder, in `zone`, handed `feed` (one end of a socket pair, or None)
    inheritable, as the compositor hands it."""
    env = {"TZ": zone}
    if feed is not None:
        fcntl.fcntl(feed, fcntl.F_SETFD, 0)
        env["ROUGE_SHELL_FEED"] = str(feed)
    return App(bundle=BUNDLE, painter="shipped", n=n, cwd=BAR, pass_fds=(feed,) if feed is not None else (), env=env)


def send(ours, *messages):
    ours.sendall("".join(json.dumps(m) + "\n" for m in messages).encode())


# The name's place: after the band's 8 pt, the mark's box (8, 16, 8), to the bar's middle.
NAME_X = 40


def name_span_once(ow, ok, timeout=5):
    """The width of the ink at the name's place once `ok(width)`, or as it is after `timeout`."""
    end = time.time() + timeout
    got = span(ink(NAME_X, ow // 2))
    while time.time() < end and not ok(got):
        time.sleep(0.1)
        got = span(ink(NAME_X, ow // 2))
    return got


def main():
    w = window()
    ours, theirs = socket.socketpair()
    send(ours, {"feed": 1}, {"focus": {"app_id": "io.rouge.Tasks", "title": "Tasks"}})
    bar = start_bar(theirs.fileno(), ZONE, 11)
    theirs.close()
    utc = None
    try:
        bar.wait_sockets(30)
        surf = shown_surface(bar)
        ow, oh = output_size()
        black = colour_at(ow // 2, HEIGHT // 2)
        mark = ink(8, NAME_X)
        check("menubar.shown", surf.get("label") == "menu-bar" and surf["bounds"][2:] == [ow, HEIGHT]
              and near(black, (0, 0, 0), 8) and 8 <= span(mark) <= 20,
              {"surface": surf, "output": [ow, oh], "middle_of_the_bar": black, "mark_columns": [mark[:1], mark[-1:]]})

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

        first = name_span_once(ow, lambda x: TASKS_INK[0] <= x <= TASKS_INK[1])
        send(ours, {"focus": {"app_id": "org.example.Other", "title": "Untitled"}})
        other = name_span_once(ow, lambda x: OTHER_INK[0] <= x <= OTHER_INK[1])
        send(ours, {"focus": None})
        none = name_span_once(ow, lambda x: x == 0)
        check("menubar.name-follows-the-feed",
              TASKS_INK[0] <= first <= TASKS_INK[1] and OTHER_INK[0] <= other <= OTHER_INK[1] and none == 0,
              {"io.rouge.Tasks": first, "org.example.Other": other, "no focus": none})

        # A second bar in UTC, which the compositor puts under the first; both clocks read in the
        # same second, away from a minute's turn.
        utc = start_bar(None, "UTC", 12)
        utc.wait_sockets(30)
        shown_surface(utc)
        time.sleep(1.0)
        while not 3 <= time.time() % 60 <= 50:
            time.sleep(0.5)
        clock_x = ow - 200
        ours_ink, utc_ink = pixels((clock_x, 4, 192, 20)), pixels((clock_x, HEIGHT + 4, 192, 20))
        lit = lambda p: sum(1 for i in range(0, len(p[2]), 3) if sum(p[2][i:i + 3]) > 3 * 96)
        check("menubar.clock-follows-the-zone", lit(ours_ink) > 50 and lit(utc_ink) > 50 and ours_ink[2] != utc_ink[2],
              {"lit_pixels": [lit(ours_ink), lit(utc_ink)], "same": ours_ink[2] == utc_ink[2]})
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
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
