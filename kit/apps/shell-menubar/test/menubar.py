"""The menu bar (T430), started as it ships, from its own declaration (apps/shell-menubar), under the
headless session's compositor (sway), with an ordinary window beside it (the shell part's test
window, test/app/shell.tsx in the components' tests):

- it is shown along the top of the display, as wide as the display and 28 high, drawn black;
- it reserves its height: a tiled window starts 28 below the display's top;
- it never takes the keyboard: with the window's field focused, keys typed go to the field, and
  still do after a press on the bar;
- the focused app's name comes from the compositor's feed (a socket pair handed as the compositor
  hands it, ROUGE_SHELL_FEED): our app's id shows its name, another id shows itself, no focus
  shows nothing;
- the clock shows the time of the session's zone (TZ, a zone 5:30 east of UTC here), as Python
  writes the same minute ("Thu Jan 15  4:40 PM");
- the battery is there when the machine has one (a power supply of type Battery under
  /sys/class/power_supply) and absent when not.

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
from shell import colour_at, log_tail, near, output_size, shown_surface, sway, window, window_y_once_moved  # noqa: E402

BAR = os.path.join(KIT, "apps", "shell-menubar")
BUNDLE = os.environ.get("MENUBAR_BUNDLE") or os.path.join(BAR, "dist", "app.mjs")
HEIGHT = 28
ZONE = "Asia/Kolkata"


def texts(node):
    """Every label and text under `node`, in order."""
    out = []
    if isinstance(node, dict):
        for k in ("label", "text", "value"):
            if isinstance(node.get(k), str) and node[k]:
                out.append(node[k])
        for c in node.get("children", []):
            out += texts(c)
    return out


def text_of(a, id):
    n = find(a.tree(), id)
    return None if n is None else " ".join(texts(n))


def start_bar(feed):
    """The bar from its own folder, handed `feed` (one end of a socket pair) inheritable, as the
    compositor hands it, in a zone 5:30 east of UTC."""
    fcntl.fcntl(feed, fcntl.F_SETFD, 0)
    return App(bundle=BUNDLE, painter="shipped", n=11, cwd=BAR, pass_fds=(feed,),
               env={"ROUGE_SHELL_FEED": str(feed), "TZ": ZONE})


def send(ours, *messages):
    ours.sendall("".join(json.dumps(m) + "\n" for m in messages).encode())


def name_once(a, want, timeout=5):
    """The name the bar shows once it is `want` (None: no name), or as it is after `timeout`."""
    end = time.time() + timeout
    got = text_of(a, "menu-bar-app-name")
    while time.time() < end and got != want:
        time.sleep(0.05)
        got = text_of(a, "menu-bar-app-name")
    return got


def has_battery():
    root = "/sys/class/power_supply"
    try:
        names = os.listdir(root)
    except OSError:
        return False
    for n in names:
        try:
            kind = open(os.path.join(root, n, "type")).read().strip()
            present = open(os.path.join(root, n, "present")).read().strip() if os.path.exists(os.path.join(root, n, "present")) else "1"
        except OSError:
            continue
        if kind == "Battery" and present != "0":
            return True
    return False


def clock_texts():
    """The clock's text for this minute and the one before, as the bar writes it, in ZONE."""
    os.environ["TZ"] = ZONE
    time.tzset()
    out = []
    for t in (time.time(), time.time() - 60):
        lt = time.localtime(t)
        hour = lt.tm_hour % 12 or 12
        out.append("%s %s %d  %d:%02d %s" % (time.strftime("%a", lt), time.strftime("%b", lt), lt.tm_mday,
                                             hour, lt.tm_min, "AM" if lt.tm_hour < 12 else "PM"))
    return out, time.localtime().tm_gmtoff // 60


def main():
    w = window()
    ours, theirs = socket.socketpair()
    send(ours, {"feed": 1}, {"focus": {"app_id": "io.rouge.Tasks", "title": "Tasks"}})
    bar = start_bar(theirs.fileno())
    theirs.close()
    try:
        bar.wait_sockets(30)
        surf = shown_surface(bar)
        ow, oh = output_size()
        black = colour_at(ow // 2, HEIGHT // 2)
        check("menubar.shown", surf.get("label") == "menu-bar" and surf["bounds"][2:] == [ow, HEIGHT]
              and near(black, (0, 0, 0), 8) and find(bar.tree(), "menu-bar-system") is not None,
              {"surface": surf, "output": [ow, oh], "middle_of_the_bar": black})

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

        first = name_once(bar, "Tasks")
        send(ours, {"focus": {"app_id": "org.example.Other", "title": "Untitled"}})
        other = name_once(bar, "org.example.Other")
        send(ours, {"focus": None})
        none = name_once(bar, None)
        check("menubar.name-from-the-feed", first == "Tasks" and other == "org.example.Other" and none is None,
              {"io.rouge.Tasks": first, "org.example.Other": other, "no focus": none})

        shown = text_of(bar, "menu-bar-clock")
        want, offset = clock_texts()
        check("menubar.clock-in-the-session-zone", offset == 330 and shown in want,
              {"shown": shown, "wanted": want, "zone_offset_minutes": offset})

        battery = find(bar.tree(), "menu-bar-battery")
        machine = has_battery()
        check("menubar.battery-only-with-one", (battery is not None) == machine,
              {"machine_has_one": machine, "shown": battery})
    except Exception as e:
        check("menubar.run", False, {"error": str(e)[:800]})
    finally:
        sway("[pid=%d]" % w.p.pid, "floating", "enable")
        bar.stop()
        ours.close()
        if failures:
            log_tail(bar)
        w.stop()
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
