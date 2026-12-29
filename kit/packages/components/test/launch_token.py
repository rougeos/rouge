"""A press in a bar on an app that is already open (T511; docs/app-structure.md, "Launches";
desktop/compositor/docs/activation.md). Under our compositor, headless with its test input: a bar
of the shell (test/app/shell.tsx, SHELL_TEST_MODE=launcher) that never takes the keyboard, an app
of an id of its own (test/app/lifetime.tsx), and another app's window opened over it, which the
person clicks. The bar's buttons start the app a second time, as a dock does; that start hands its
launch to the running app and ends.

- `launch-token.bare`: the start without what the press gives (`launchEnvironment`): the launch
  reaches the app, the other window keeps the keyboard and stays in front, and the app's window
  asks for attention.
- `launch-token.open`: with it, the app's window comes to the front with the keyboard, and asks
  for attention no more. ROUNDS times, the person clicking the other window between.
- `launch-token.late`: with it, but the person clicks the other window while the start is on its
  way (held LATE_S): as `bare`.
- `launch-token.command`: a button in the other window starts the app a second time with nothing
  passed on, as a terminal does with a command typed in it: the command asks the compositor for a
  token itself, and the app's window comes to the front with the keyboard. The app has the token the
  command asked for.
- `launch-token.gio`, `.gio-first`, `.gio-link`: `gio launch` of the entry `kit-react
  service-files` writes, in a shell of its own as a terminal has one (T1315): gio ends at once, and
  the window comes to the front with the keyboard. Of an app that runs; of one that does not, which
  its unit starts (launches.py's stand-in for the user manager); and with a link to Settings.
- `launch-token.command-late`: the same, but the person clicks the other window while the command is
  on its way (held LATE_S): as `bare`. COMMANDS times, since the command and its connection end as
  the app uses what it was handed.
- `launch-token.held`: the press comes while an app started by itself has not rendered yet (held
  HELD_MS), so its launch waits for the app's thread: once that connects, the compositor is handed
  a good token for the app's window.
- `launch-token.first`: the press starts an app that does not run: the compositor is handed a good
  token for its first window, which has the keyboard.
- `launch-token.app`: the bar starts the app by its id instead, as the dock does (`startApp`,
  @rouge-kit/apps): the app runs, and its window comes to the front with the keyboard.
- `launch-token.app-first`: the same of an app that does not run and has a command line only: it is
  started, and its first window has the keyboard. Both lines have the time from the press to that.
- `launch-token.app-opening`: the compositor was told which app each of the two is, at the press, and has it as
  opening (its `src/apps.rs`). Also the one that runs: it is in no unit of its own here, so the compositor
  does not know that the window is that app's.
- `launch-token.start-only`: the token the app itself was started with is not in the environment
  its code sees, so nothing it starts is handed one; in its own thread and on the interface thread
  (KIT_THREAD=interface).

The same from an ordinary window (test/app/starter.tsx, T1191), whose starts are detached, so that
only a token brings an app forward:

- `launch-token.window-open`, `.window-late`, `.window-held`, `.window-first`: as `open`, `late`,
  `held` and `first`, with a button of the other window that passes on `launchEnvironment`.
- `launch-token.window-app`, `.window-app-first`, `.window-app-opening`: as `app`, `app-first` and
  `app-opening`, with `startApp` from a button.
- `launch-token.window-key`: the same start on Return in a field; `.window-menu`: on a pick in a
  menu opened by a secondary press.
- `launch-token.window-file`: `openFile` of a file whose app does not run and is found from the
  file's kind: its window comes to the front, and it was shown as opening by its name.
- `launch-token.window-closes`: a button that starts the app and closes its own window, the other
  one of the two staying; `.window-last`: a button that starts it and, with the answer, ends the
  other app, its only window with it. (An app that ends in the same turn as it asks starts nothing:
  the request has not left it yet.)

- `launch-token.window-kept`: the press is taken and the app started with it later (`takePress`): as
  `app`, with nothing pressed between. `.window-kept-key`, `.window-kept-window`: a key typed, or a
  press in another window of the other app, between: as `bare`. `.window-kept-line`: the same of the
  app with a command line, after a key: its first window does not get the keyboard.
- `launch-token.log`: the compositor's log and the apps' hold no line with a token in it (a
  variable's name, or the text a second start was given). And each start was given the same text
  under both names.

The compositor's binary as for the painter's check (painter.py): KIT_COMPOSITOR, or
target/compositor/rouge-compositor; without one an UNJUDGED line, except on arm64 in the workflow,
where a missing one is a FAIL. Each check prints PASS or FAIL with what it saw; the exit status is
the number of failures."""
import json, os, shlex, shutil, signal, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from kitapp import App, CLI, NODE, PAINTER_ENV, find  # noqa: E402
from lifetime import BUNDLE, Early, bus_owner, folder  # noqa: E402
from launches import Manager  # noqa: E402
from pixels import near, pixel, png_rows  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402

SHELL = os.path.join(HERE, "app", "dist", "shell.mjs")
STARTER = os.path.join(HERE, "app", "dist", "starter.mjs")
# Settings by its id, which alone takes links.
SETTINGS = {"id": "com.rougeos.Settings", "links": ["rouge-settings"]}
APP, HELD, FIRST, HERE_TOO, LINE, HELD_TOO, FIRST_TOO = (
    {"id": f"com.rougeos.test.Launch{n}"} for n in ("Token", "Held", "First", "Interface", "Line", "HeldToo", "FirstToo"))
# One that nothing has started when `gio launch` is run of its entry.
COLD = {"id": "com.rougeos.test.LaunchGio"}
# The keys, as the input device numbers them, and the secondary button.
RETURN, KEY_A, BTN_RIGHT = 28, 30, 0x111
NAME = "kit-launch-token"
# The names a token is given under (kit_core::launch, T1296), and the line of a shell that says it: one
# text for both, or that they differ.
TOKEN_NAMES = NEW, OLD = "XDG_ACTIVATION_TOKEN", "DESKTOP_STARTUP_ID"
DIFFERENT = "(not the same)"
SAYS_TOKEN = f"""if [ "${NEW}" = "${OLD}" ]; then echo "${NEW}"; else echo "${NEW}${OLD}{DIFFERENT}"; fi"""
# The buttons' centres in the bar, 40 high: 80 wide, from 16, from 112 and from 208. Its colour.
OPEN, BARE, NAMED = (56, 20), (152, 20), (248, 20)
BAR = (0xC0, 0x20, 0x40)
ROUNDS = 3
COMMANDS = 5
# How long the late start waits before it runs: past the click that follows the press.
LATE_S = 1.0
# How long nothing must have moved after a launch has reached the app.
STILL_S = 0.5
# How long the held app's first render waits: past the press, its start and the bus's call.
HELD_MS = 3000


def main():
    if not os.access(COMPOSITOR, os.X_OK):
        where = os.path.relpath(COMPOSITOR, KIT)
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("launch-token.compositor", False, f"no compositor at {where}, and this run must have one (arm64 in the workflow)")
            return len(failures)
        print(f"UNJUDGED launch-token: SKIPPED, no compositor at {where} (KIT_COMPOSITOR)")
        return 0
    work = tempfile.mkdtemp(prefix="kit-launch-token-", dir="/tmp")
    rt = os.path.join(work, "run")
    os.mkdir(rt, 0o700)
    ours = {"XDG_RUNTIME_DIR": rt, "WAYLAND_DISPLAY": NAME}
    of_the_first = dict.fromkeys(TOKEN_NAMES, "of-the-first-start")
    given = os.path.join(work, "given")
    # The second start, as a dock makes it: a script, so that it can be held and can note what it
    # was given (read by this check alone).
    script = os.path.join(work, "start.sh")
    by_gio = os.path.join(work, "by-gio")
    with open(script, "w") as f:
        # With the file `by-gio`, what it says is run instead, from a shell that leads a session, as
        # a terminal's does.
        f.write(f"""#!/bin/sh
if mv {shlex.quote(by_gio)} {shlex.quote(by_gio + '.sh')} 2>/dev/null; then exec setsid -w sh {shlex.quote(by_gio + '.sh')}; fi
{SAYS_TOKEN} >> {shlex.quote(given)}
sleep "$(cat {shlex.quote(work)}/late 2>/dev/null || echo 0)"
cd "$(cat {shlex.quote(work)}/where 2>/dev/null || pwd)" || exit 1
exec {shlex.quote(NODE)} {shlex.quote(CLI)} start --bundle {shlex.quote(BUNDLE)} --size 400x300
""")
    os.chmod(script, 0o755)
    passed = {k: v for k, v in dict(os.environ, **PAINTER_ENV["cpu"], **ours).items() if k not in ("KIT_NEW_INSTANCE", "NOTIFY_SOCKET")}
    start = {"file": script, "args": [], "cwd": os.path.join(work, "app"), "env": passed}
    # Two installed apps, by their entries: the one that runs, reached on the bus, and one with a line.
    named_app = os.path.join(work, "named-app")
    named_file = os.path.join(work, "named-file")
    given_line = os.path.join(work, "given-line")
    line = os.path.join(work, "line.sh")
    with open(line, "w") as f:
        sets = "".join(f"export {k}={shlex.quote(v)}\n" for k, v in {**PAINTER_ENV["cpu"], **ours}.items())
        f.write(f"#!/bin/sh\n{sets}cd {shlex.quote(folder(work, 'line', LINE))} || exit 1\n"
                f"{SAYS_TOKEN} >> {shlex.quote(given_line)}\n"
                f"exec {shlex.quote(NODE)} {shlex.quote(CLI)} start --bundle {shlex.quote(BUNDLE)} --size 400x300\n")
    os.chmod(line, 0o755)
    entries = os.path.join(work, "data", "applications")
    os.makedirs(entries)
    for kit, way in ((APP, "DBusActivatable=true"), (LINE, f"Exec={line} %f\nMimeType=text/plain;")):
        with open(os.path.join(entries, kit["id"] + ".desktop"), "w") as f:
            f.write(f"[Desktop Entry]\nType=Application\nName={kit['id']}\n{way}\n")
    # The file the window opens, and that its kind is LINE's. Not under /tmp: a file of a temporary
    # folder is given to no app.
    saved = os.path.join(KIT, "tests", "results", "launch-token")
    os.makedirs(saved, exist_ok=True)
    text_file = os.path.join(saved, "a.txt")
    with open(text_file, "w") as f:
        f.write("a\n")
    with open(named_file, "w") as f:
        f.write(text_file)
    config = os.path.join(work, "config")
    os.mkdir(config)
    with open(os.path.join(config, "mimeapps.list"), "w") as f:
        f.write(f"[Default Applications]\ntext/plain={LINE['id']}.desktop\n")
    # What the other window needs to start apps of its own.
    starting = {"SHELL_TEST_START": json.dumps(start), "SHELL_TEST_APP": named_app, "SHELL_TEST_FILE": named_file,
                "SHELL_TEST_GO": os.path.join(work, "go"), "XDG_DATA_HOME": os.path.join(work, "data"), "XDG_CONFIG_HOME": config, "KIT_TEST_USER_MANAGER": "0"}
    env = dict(os.environ, **PAINTER_ENV["cpu"], XDG_RUNTIME_DIR=rt, ROUGE_COMPOSITOR_TEST_INPUT="1", ROUGE_COMPOSITOR_LOG="trace",
               KIT_SHELL="1", SHELL_TEST_MODE="launcher", SHELL_TEST_START=json.dumps(start), SHELL_TEST_APP=named_app,
               XDG_DATA_HOME=os.path.join(work, "data"), KIT_TEST_USER_MANAGER="0")
    for k in ("WAYLAND_DISPLAY", "NOTIFY_SOCKET"):
        env.pop(k, None)
    log_path = os.path.join(rt, "compositor.log")
    ctl = os.path.join(rt, NAME + ".control")
    app = other = held = here = first = by_line = None
    with open(log_path, "w") as log:
        comp = subprocess.Popen([COMPOSITOR, "--headless", "--size", "1200x800", "--scale", "1", "--renderer", "pixman", "--socket", NAME,
                                 "--control", "--no-shell-folders", "--shell", f"{NODE} {CLI} start --bundle {SHELL}"],
                                cwd=KIT, env=env, stdout=log, stderr=subprocess.STDOUT)
    try:
        if not wait_for(lambda: os.path.exists(ctl), 15):
            check("launch-token.start", False, {"log": open(log_path, errors="replace").read()[-1500:]})
            return len(failures)

        def windows():
            return [w for w in ask(ctl, {"cmd": "windows"}).get("windows", []) if w.get("mapped")]

        def click(x, y):
            ask(ctl, {"cmd": "test_click", "x": x, "y": y})

        # The app first, then the other window over it, larger: a corner of it is always in reach.
        app = Early(work, "app", APP, {**ours, "LIFETIME_HOLD_MS": "0", **of_the_first}, by_bus=False)
        mine = wait_for(lambda: next((w for w in windows() if w.get("app_id") == APP["id"]), None), 30)
        other = App(bundle=STARTER, size="600x500", n=0, painter="cpu", cwd=KIT, env={**ours, **starting})
        other.wait_first_frame(30)
        theirs = wait_for(lambda: next((w for w in windows() if w.get("app_id") != APP["id"]), None), 30)
        launched = wait_for(lambda: len(app.events("launch")) == 1, 10)
        # The bar on the screen: its space alone is kept before it is drawn (T390).
        bar = wait_for(lambda: near(pixel(png_rows(ask(ctl, {"cmd": "picture"})["png"]), 600, 20), BAR), 30)
        if not (mine and theirs and launched and bar):
            check("launch-token.ready", False, {"mine": mine, "theirs": theirs, "launched": launched, "bar": bar,
                                                "log": open(log_path, errors="replace").read()[-1200:]})
            return len(failures)

        def state():
            """Who has the keyboard and who is in front (the last of the list), by name; and
            whether the app's window asks for attention."""
            names = {mine["id"]: "app", theirs["id"]: "other"}
            ws = windows()
            return {"keyboard": [names.get(w["id"]) for w in ws if w["focused"]], "front": names.get(ws[-1]["id"]) if ws else None,
                    "attention": next((w["attention"] for w in ws if w["id"] == mine["id"]), None)}

        def person_in_other():
            w = next(w for w in windows() if w["id"] == theirs["id"])
            click(w["x"] + w["width"] - 30, w["y"] + w["height"] - 30)
            return wait_for(lambda: state()["keyboard"] == ["other"] and state()["front"] == "other", 5, 0.02)

        def named():
            """How many times the compositor was handed a good token."""
            return open(log_path, errors="replace").read().count("a good token for ")

        def held_for(seconds):
            with open(os.path.join(work, "late"), "w") as f:
                f.write(str(seconds))

        def launch(at, then=None):
            """Presses the button at `at`; the state once the launch has reached the app and
            nothing more has moved for STILL_S."""
            before = len(app.events("launch"))
            click(*at)
            if then:
                then()
            arrived = wait_for(lambda: len(app.events("launch")) > before, 30, 0.02)
            # The app asks to come forward right after it was told, on a busy machine a little later: every launch
            # here ends with its window in front, or asking for attention.
            wait_for(lambda: (lambda s: s["front"] == "app" or s["attention"])(state()), 5, 0.02)
            time.sleep(STILL_S)
            return bool(arrived), state()

        rendered = app.events("render")
        here = Early(work, "here", HERE_TOO, {**ours, "LIFETIME_HOLD_MS": "0", "KIT_THREAD": "interface", **of_the_first}, by_bus=False)
        wait_for(lambda: here.events("render"), 30)
        rendered += here.events("render")
        here.stop()
        check("launch-token.start-only", [e.get("hasStartToken") for e in rendered] == [False, False], rendered)

        kept = {"keyboard": ["other"], "front": "other", "attention": True}
        came = {"keyboard": ["app"], "front": "app", "attention": False}

        ready = person_in_other()
        arrived, s = launch(BARE)
        check("launch-token.bare", ready and arrived and s == kept, {"arrived": arrived, "state": s, "wanted": kept})

        rounds = []
        for _ in range(ROUNDS):
            ready = person_in_other()
            arrived, s = launch(OPEN)
            rounds.append({"ready": bool(ready), "arrived": arrived, **s})
        check("launch-token.open", all(r == {"ready": True, "arrived": True, **came} for r in rounds), {"rounds": rounds, "wanted": came})

        ready = person_in_other()
        held_for(LATE_S)
        arrived, s = launch(OPEN, person_in_other)
        check("launch-token.late", ready and arrived and s == kept, {"arrived": arrived, "state": s, "wanted": kept})

        def in_other(node):
            """The centre, on the screen, of an element of the other window."""
            x, y, w, h = find(other.tree(), node)["bounds"]
            at = next(w for w in windows() if w["id"] == theirs["id"])
            return round(at["x"] + x + w / 2), round(at["y"] + y + h / 2)

        def command():
            """The button in the other window, which starts the app with nothing passed on."""
            return in_other("sh-press")

        def starts():
            return len(open(given).read().splitlines())

        def person_goes_on():
            """Once the command has started: a press before that is in the app that starts it, and
            stands for the command as well as the first. And two of the kernel's steps of 10 ms
            later: a start and a press within the same one count as the press first."""
            wait_for(lambda: starts() > begun, 10, 0.01)
            time.sleep(0.02)
            return person_in_other()

        late = []
        for _ in range(COMMANDS):
            ready = person_in_other()
            begun = starts()
            arrived, s = launch(command(), person_goes_on)
            late.append({"ready": bool(ready), "arrived": arrived, **s})
            # The bar brings the app forward, so its mark is gone for the next.
            held_for(0)
            launch(OPEN)
            held_for(LATE_S)
        check("launch-token.command-late", all(r == {"ready": True, "arrived": True, **kept} for r in late), {"rounds": late, "wanted": kept})

        held_for(0)
        ready = person_in_other()
        before = named()
        arrived, s = launch(command())
        check("launch-token.command", ready and arrived and s == came and named() == before + 1,
              {"arrived": arrived, "state": s, "wanted": came, "good_tokens": [before, named()]})

        units = os.path.join(work, "units")
        os.makedirs(units)

        def installed(into, kit):
            """The entry of the app in `into`, as the image has it: its Exec and its unit from
            service-files. The unit's file is where the start looks for one."""
            sets = f"export KIT_TEST_IMAGE_UNITS={shlex.quote(units)} KIT_TEST_OWNER_UNCHECKED=1\nunset KIT_NEW_INSTANCE\n"
            launcher, unit_script, made = (os.path.join(into, n) for n in ("kit-react", "unit.sh", "made"))
            with open(launcher, "w") as f:
                f.write(f"#!/bin/sh\n{sets}exec {shlex.quote(NODE)} {shlex.quote(CLI)} \"$@\" 2>>{shlex.quote(into)}/start.err\n")
            os.chmod(launcher, 0o755)
            subprocess.run([NODE, CLI, "service-files", "--installed", into, "--bundle", BUNDLE, "--launcher", launcher, "--out", made], cwd=into, check=True, capture_output=True)
            unit = f"app-{kit['id']}.service"
            with open(os.path.join(made, "systemd", "user", unit)) as f:
                exec_start = next(l for l in f.read().splitlines() if l.startswith("ExecStart=")).split("=", 1)[1]
            app_env = {**PAINTER_ENV["cpu"], **ours, "LIFETIME_OUT": f"{into}/events.jsonl", "LIFETIME_SOCK": f"{into}/unit.sock",
                       "LIFETIME_KEY": f"{into}/unit.key", "LIFETIME_HOLD_MS": "0", "KIT_TEST_OWN_UNIT": "1"}
            with open(unit_script, "w") as f:
                f.write("#!/bin/sh\n" + "".join(f"export {k}={shlex.quote(v)}\n" for k, v in app_env.items()) + sets
                        + f"cd {shlex.quote(into)} || exit 1\nexec {exec_start}\n")
            os.chmod(unit_script, 0o755)
            open(os.path.join(units, unit), "w").close()
            return os.path.join(made, "applications", kit["id"] + ".desktop"), unit_script

        def by_gio_launch(*args):
            """Has the button in the other window run `gio launch` with `args`, and ends."""
            with open(by_gio, "w") as f:
                # The shell stays a moment, as a terminal's stays.
                f.write(f"gio launch {shlex.join(args)}\nsleep 5\n")
            return command()

        entry, unit_script = installed(app.dir, APP)
        ready = person_in_other()
        before = named()
        arrived, s = launch(by_gio_launch(entry))
        check("launch-token.gio", ready and arrived and s == came and named() == before + 1,
              {"arrived": arrived, "state": s, "wanted": came, "good_tokens": [before, named()]})

        def launch_in(directory):
            with open(os.path.join(work, "where"), "w") as f:
                f.write(directory)
            click(*OPEN)

        def window_of(app_id):
            return next((w for w in windows() if w.get("app_id") == app_id), None)

        def start_named(kit):
            """Presses the button that starts an app by its id: when, and how to read what became of it."""
            with open(named_app, "w") as f:
                f.write(kit["id"])
            before = len(started())
            click(*NAMED)
            return time.monotonic(), lambda: started()[before:]

        def started(path=log_path):
            lines = open(path, errors="replace").read().splitlines()
            return [json.loads(l.split("shell-started: ", 1)[1])["kind"] for l in lines if "shell-started: " in l]

        def ms(since):
            return round((time.monotonic() - since) * 1000)

        ready = person_in_other()
        at, answer = start_named(APP)
        in_front = wait_for(lambda: state() == came, 10, 0.005)
        took = ms(at)
        said = wait_for(answer, 10, 0.02)
        time.sleep(STILL_S)
        check("launch-token.app", ready and in_front and said == ["activated"] and state() == came,
              {"answer": said, "ms_to_front": took, "state": state(), "wanted": came})

        ready, before = person_in_other(), named()
        at, answer = start_named(LINE)
        s = wait_for(lambda: window_of(LINE["id"]), 30, 0.005)
        took = ms(at)
        said = wait_for(answer, 10, 0.02)
        time.sleep(STILL_S)
        s = window_of(LINE["id"])
        by_line = bus_owner(LINE["id"])
        check("launch-token.app-first", ready and said == ["started"] and s and s["focused"] and windows()[-1]["id"] == s["id"] and named() == before + 1,
              {"answer": said, "ms_to_window": took, "good_tokens": [before, named()], "window": s})
        opening = [open(log_path, errors="replace").read().count(f"{kit['id']}: opening, a token names it") for kit in (APP, LINE)]
        check("launch-token.app-opening", opening == [1, 1], {"told_of": opening})
        if by_line:
            os.kill(by_line, signal.SIGTERM)
            wait_for(lambda: not window_of(LINE["id"]), 10)
            by_line = None

        person_in_other()
        held = Early(work, "held", HELD, {**ours, "LIFETIME_HOLD_MS": str(HELD_MS)}, by_bus=False)
        owns = wait_for(lambda: bus_owner(HELD["id"]), 10, 0.02)
        before = named()
        launch_in(held.dir)
        arrived = wait_for(lambda: len(held.events("launch")) == 2, 15, 0.02)
        came_with = wait_for(lambda: named() > before, 3, 0.02)
        # The window's trace says that the second launch waited for the app's thread.
        waited = open(held.err_path, errors="replace").read().count('"what":"held"')
        s = window_of(HELD["id"])
        check("launch-token.held", owns and arrived and waited == 2 and came_with and s and s["focused"],
              {"owns": owns, "arrived": arrived, "good_tokens": [before, named()], "window": s, "held": waited})
        held.stop()

        person_in_other()
        before = named()
        launch_in(folder(work, "first", FIRST))
        s = wait_for(lambda: window_of(FIRST["id"]), 30, 0.02)
        first = bus_owner(FIRST["id"])
        check("launch-token.first", s and s["focused"] and named() == before + 1, {"good_tokens": [before, named()], "window": s})

        # The same from the other window.
        first_pid, first = first, None
        if first_pid:
            os.kill(first_pid, signal.SIGTERM)
            wait_for(lambda: not window_of(FIRST["id"]), 10)
        held_for(0)
        with open(os.path.join(work, "where"), "w") as f:
            f.write(start["cwd"])

        rounds = []
        for _ in range(ROUNDS):
            ready = person_in_other()
            arrived, s = launch(in_other("sw-open"))
            rounds.append({"ready": bool(ready), "arrived": arrived, **s})
        check("launch-token.window-open", all(r == {"ready": True, "arrived": True, **came} for r in rounds), {"rounds": rounds, "wanted": came})

        ready = person_in_other()
        begun = starts()
        held_for(LATE_S)
        arrived, s = launch(in_other("sw-open"), person_goes_on)
        # It was given a token, and the press after it made that one count for nothing.
        had = bool(open(given).read().splitlines()[-1])
        check("launch-token.window-late", ready and arrived and s == kept and had, {"arrived": arrived, "state": s, "wanted": kept, "had_token": had})
        held_for(0)

        def by_name(kit, press):
            """Has `press` start the app `kit` by its id from the other window: when, and how to read
            what became of it."""
            with open(named_app, "w") as f:
                f.write(kit["id"])
            before = len(started(other.err_path))
            at = time.monotonic()
            press()
            return at, lambda: started(other.err_path)[before:]

        def press_on(node):
            return lambda: click(*in_other(node))

        def comes_forward(name, press):
            """The app that runs, started by `press` in the other window: it comes to the front."""
            ready = person_in_other()
            at, answer = by_name(APP, press)
            in_front = wait_for(lambda: state() == came, 10, 0.005)
            took = ms(at)
            said = wait_for(answer, 10, 0.02)
            time.sleep(STILL_S)
            check(name, ready and in_front and said == ["activated"] and state() == came,
                  {"answer": said, "ms_to_front": took, "state": state(), "wanted": came})

        comes_forward("launch-token.window-app", press_on("sw-app"))

        def return_in_field():
            click(*in_other("sh-field"))
            ask(ctl, {"cmd": "test_key", "code": RETURN})

        comes_forward("launch-token.window-key", return_in_field)

        def pick_in_menu():
            x, y = in_other("sw-area")
            for way in ("press", "release"):
                ask(ctl, {"cmd": "test_button", "x": x, "y": y, "state": way, "button": BTN_RIGHT})
            wait_for(lambda: find(other.tree(), "sw-area-menu-app"), 5, 0.02)
            at = in_other("sw-area-menu-app")
            ask(ctl, {"cmd": "test_motion", "x": at[0], "y": at[1]})
            click(*at)

        comes_forward("launch-token.window-menu", pick_in_menu)

        def openings():
            return open(log_path, errors="replace").read().count(f"{LINE['id']}: opening, a token names it")

        def starts_line(name, press, answered):
            """The app with a command line, started by `press` in the other window: its first window
            comes to the front with the keyboard, and it was shown as opening."""
            nonlocal by_line
            ready, before, told = person_in_other(), named(), openings()
            at, answer = by_name(LINE, press)
            s = wait_for(lambda: window_of(LINE["id"]), 30, 0.005)
            took = ms(at)
            said = wait_for(answer, 10, 0.02)
            time.sleep(STILL_S)
            s = window_of(LINE["id"])
            by_line = bus_owner(LINE["id"])
            had = bool(os.path.exists(given_line) and open(given_line).read().splitlines()[-1])
            seen = {"had_token": had, "answer": said, "ms_to_window": took, "good_tokens": [before, named()], "opening": openings() - told, "window": s}
            good = bool(had and ready and said == [answered] and s and s["focused"] and windows()[-1]["id"] == s["id"] and named() == before + 1)
            check(name, good, seen)
            if by_line:
                os.kill(by_line, signal.SIGTERM)
                wait_for(lambda: not window_of(LINE["id"]), 10)
                by_line = None
            return openings() - told

        opening = starts_line("launch-token.window-app-first", press_on("sw-app"), "started")
        check("launch-token.window-app-opening", opening == 1, {"told_of": opening})
        opening = starts_line("launch-token.window-file", press_on("sw-file"), "delivered")
        check("launch-token.window-file-opening", opening == 1, {"told_of": opening})

        def start_and_close():
            click(*in_other("sw-more"))
            other_id = next(w for w in windows() if w["id"] == theirs["id"])["app_id"]
            more = wait_for(lambda: next((w for w in windows() if w.get("app_id") == other_id and w["id"] != theirs["id"]), None), 10, 0.02)
            # Its one button is at the top left, inside the page's padding (test/app/starter.tsx).
            click(more["x"] + 116, more["y"] + 32)

        comes_forward("launch-token.window-closes", start_and_close)
        left = [w for w in windows() if w.get("app_id") != APP["id"]]
        check("launch-token.window-closed", len(left) == 1, left)

        person_in_other()
        held = Early(work, "held-too", HELD_TOO, {**ours, "LIFETIME_HOLD_MS": str(HELD_MS)}, by_bus=False)
        owns = wait_for(lambda: bus_owner(HELD_TOO["id"]), 10, 0.02)
        before = named()
        with open(os.path.join(work, "where"), "w") as f:
            f.write(held.dir)
        click(*in_other("sw-open"))
        arrived = wait_for(lambda: len(held.events("launch")) == 2, 15, 0.02)
        came_with = wait_for(lambda: named() > before, 3, 0.02)
        waited = open(held.err_path, errors="replace").read().count('"what":"held"')
        s = window_of(HELD_TOO["id"])
        check("launch-token.window-held", owns and arrived and waited == 2 and came_with and s and s["focused"],
              {"owns": owns, "arrived": arrived, "good_tokens": [before, named()], "window": s, "held": waited})
        held.stop()

        person_in_other()
        before = named()
        with open(os.path.join(work, "where"), "w") as f:
            f.write(folder(work, "first-too", FIRST_TOO))
        click(*in_other("sw-open"))
        s = wait_for(lambda: window_of(FIRST_TOO["id"]), 30, 0.02)
        first = bus_owner(FIRST_TOO["id"])
        check("launch-token.window-first", s and s["focused"] and named() == before + 1, {"good_tokens": [before, named()], "window": s})

        def taken():
            return open(other.err_path, errors="replace").read().count("shell-took")

        def opened_later(kit, meanwhile):
            """Takes the press with sw-later, does `meanwhile`, then lets the app `kit` be started
            with that press: whether all went so far, and what became of the start."""
            ready = person_in_other()
            before = taken()
            at, answer = by_name(kit, press_on("sw-later"))
            ready = ready and wait_for(lambda: taken() > before, 10, 0.02)
            meanwhile()
            open(os.path.join(work, "go"), "w").close()
            said = wait_for(answer, 30, 0.02)
            time.sleep(STILL_S)
            return bool(ready), said

        def type_a_key():
            click(*in_other("sh-field"))
            ask(ctl, {"cmd": "test_key", "code": KEY_A})

        def key_alone():
            ask(ctl, {"cmd": "test_key", "code": KEY_A})

        ready, said = opened_later(APP, lambda: None)
        check("launch-token.window-kept", ready and said == ["activated"] and state() == came, {"answer": said, "state": state(), "wanted": came})

        # A key alone: nothing else was pressed.
        ready, said = opened_later(APP, key_alone)
        check("launch-token.window-kept-key", ready and said == ["activated"] and state() == kept, {"answer": said, "state": state(), "wanted": kept})

        def press_in_second_window():
            click(*in_other("sw-more"))
            other_id = next(w for w in windows() if w["id"] == theirs["id"])["app_id"]
            more = wait_for(lambda: next((w for w in windows() if w.get("app_id") == other_id and w["id"] != theirs["id"]), None), 10, 0.02)
            # Beside its button.
            click(more["x"] + 260, more["y"] + 90)

        def seconds():
            return [w for w in windows() if w["id"] not in (mine["id"], theirs["id"]) and w.get("app_id") != APP["id"]]

        known = {w["id"] for w in seconds()}
        ready, said = opened_later(APP, press_in_second_window)
        marked = state()
        check("launch-token.window-kept-window", ready and said == ["activated"] and "app" not in marked["keyboard"] and marked["front"] != "app" and marked["attention"],
              {"answer": said, "state": marked})
        for w in seconds():
            if w["id"] not in known:
                ask(ctl, {"cmd": "close", "id": w["id"]})
        wait_for(lambda: {w["id"] for w in seconds()} <= known, 10, 0.02)

        ready, said = opened_later(LINE, type_a_key)
        s = wait_for(lambda: window_of(LINE["id"]), 30, 0.02)
        time.sleep(STILL_S)
        s = window_of(LINE["id"])
        by_line = bus_owner(LINE["id"])
        check("launch-token.window-kept-line", ready and said == ["started"] and s and not s["focused"] and windows()[-1]["id"] != s["id"],
              {"answer": said, "window": s})
        if by_line:
            os.kill(by_line, signal.SIGTERM)
            wait_for(lambda: not window_of(LINE["id"]), 10)
            by_line = None

        # The entry's Exec, to an app that does not run: the start goes through the unit, which no
        # program the press started runs, so the window comes forward by the token it hands on.
        manager = Manager()
        units_run = []
        try:
            manager.on_start = lambda n: units_run.append(subprocess.Popen([unit_script], stdout=subprocess.DEVNULL))
            cold_entry, unit_script = installed(folder(work, "gio", COLD), COLD)
            ready, before = person_in_other(), named()
            click(*by_gio_launch(cold_entry))
            w = wait_for(lambda: window_of(COLD["id"]), 30, 0.02)
            time.sleep(STILL_S)
            w, pid = window_of(COLD["id"]), bus_owner(COLD["id"])
            check("launch-token.gio-first", ready and manager.owns and w and w["focused"] and windows()[-1]["id"] == w["id"] and named() == before + 1
                  and [u.pid for u in units_run] == [pid], {"window": w, "good_tokens": [before, named()], "owner": pid, "units": [u.pid for u in units_run]})
            for u in units_run:
                u.terminate()
            wait_for(lambda: not window_of(COLD["id"]), 10)
            manager.on_start = lambda n: None

            # A link, to Settings as it runs behind the other window.
            linked = Early(work, "settings", SETTINGS, {**ours, "LIFETIME_HOLD_MS": "0"}, by_bus=False)
            try:
                mine_too = wait_for(lambda: window_of(SETTINGS["id"]), 30, 0.02)
                settings_entry, _ = installed(linked.dir, SETTINGS)
                ready, before = person_in_other(), len(linked.events("launch"))
                click(*by_gio_launch(settings_entry, "rouge-settings:apps.defaults"))
                arrived = wait_for(lambda: len(linked.events("launch")) > before, 30, 0.02)
                time.sleep(STILL_S)
                w = window_of(SETTINGS["id"])
                got = [e.get("launch") for e in linked.events("launch")[before:]]
                check("launch-token.gio-link", ready and mine_too and arrived and w and w["focused"] and windows()[-1]["id"] == w["id"]
                      and got == [{"kind": "link", "uri": "rouge-settings:apps.defaults"}], {"got": got, "window": w})
            finally:
                linked.stop()
        finally:
            manager.close()
            for u in units_run:
                u.terminate()

        # Last of the window's cases: the other app ends with it. Its window going would bring the one
        # under it forward by itself, so the token is looked for too.
        ready = person_in_other()
        with open(named_app, "w") as f:
            f.write(APP["id"])
        before, heard = named(), len(app.events("launch"))
        click(*in_other("sw-leaves"))
        gone = wait_for(lambda: all(w["id"] != theirs["id"] for w in windows()), 10, 0.02)
        arrived = wait_for(lambda: len(app.events("launch")) > heard, 10, 0.02)
        time.sleep(STILL_S)
        seen = {"gone": gone, "arrived": arrived, "good_tokens": [before, named()], "state": state(), "wanted": came}
        check("launch-token.window-last", ready and gone and arrived and named() == before + 1 and state() == came, seen)

        # What each start was given, in turn: a command is given none, and asks for its own.
        wanted = [False] + [True] * (ROUNDS + 1) + [False, True] * COMMANDS + [False, True, True] + [True] * (ROUNDS + 3)
        tokens = [t for t in open(given).read().split("\n")[:-1]]
        # And what the app with a command line was started with: by the bar, then twice by the window.
        by_command_line = open(given_line).read().split("\n")[:-1]
        logs = {"compositor": log_path, "app": app.err_path, "other": other.err_path}
        held = [n for n, p in logs.items() if any(t in open(p, errors="replace").read() for t in tokens + by_command_line + [f"{name}=" for name in TOKEN_NAMES] if t)]
        differ = [t for t in tokens + by_command_line if DIFFERENT in t]
        check("launch-token.log", [bool(t) for t in tokens] == wanted and len({*filter(None, tokens)}) == sum(wanted)
              and [bool(t) for t in by_command_line] == [True] * 4 and not held and not differ,
              {"given": [len(t) for t in tokens], "by_command_line": [len(t) for t in by_command_line], "logs_with_one": held, "names_that_differ": len(differ)})
    finally:
        for pid in (first, by_line):
            if pid:
                os.kill(pid, signal.SIGTERM)
        for a in (here, held, other, app):
            if a:
                a.stop()
        comp.send_signal(signal.SIGTERM)
        try:
            comp.wait(10)
        except subprocess.TimeoutExpired:
            comp.kill()
        shutil.copy(log_path, os.path.join(saved, "compositor.log"))
        shutil.rmtree(work, ignore_errors=True)
    print(f"{len(failures)} failures", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
