"""How the person types, in the bar (T1922; src/typingStatus.tsx), with the desktop's program as it ships
under our compositor, and an ordinary window with a field in front (the shell part's test window). What
makes Korean of the keys is a stand-in (desktop/compositor/test/engine-stand-in.py): a letter is shown
as a capital until a space finishes it.

- `typing-item.none`: nothing for a person with one way to type;
- `typing-item.layout`: with Korean in their file, the letters of the account's layout;
- `typing-item.switched`: Control-Space changes them, and what is typed goes to the method;
- `typing-item.menu`: the menu lists both with a check on the one that is on; a press on the other
  turns it on, and the window has the keyboard again;
- `typing-item.felt`: a letter is on the screen as soon with the method on as without it, also straight
  after a Return, where it waits until the app has read that;
- `typing-item.words`: with pinyin on, a letter brings the list of words (../desktop/apps/shell-words) under the
  caret, nine of them with the first one marked, and more letters change it without its ever going;
- `typing-item.word`: the arrow marks the next one, a press on the third writes it, the list goes, and the
  window has the keyboard still;
- `typing-item.blurred-behind`: the window behind the list is seen blurred, and with the compositor's blur off
  the list is opaque;
- `typing-item.private`: no log has a word of it;
- `typing-item.heard`: a screen reader is told that the words are showing while the list is seen (T2524);
- `typing-item.layouts`: layouts stand in the same menu (T2485), the switch goes to them, and two of one
  code have their number behind it;
- `typing-item.gone`: nothing again once their file has it no more;
- `typing-item.language`: in German, a layout has its name in German (T2481; one with no translation:
  packages/system/test/keyboardLayouts.test.mjs).

KIT_COMPOSITOR, or target/compositor/rouge-compositor; without one the part prints UNJUDGED.

    python3 ../desktop/apps/shell-menubar/test/typing_item.py   # after building the desktop's program and test/app/shell.tsx

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import contextlib, json, os, re, shutil, signal, statistics, subprocess, sys, tempfile, time
from types import SimpleNamespace

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", "..", "..", "kit"))
COMPONENTS_TEST = os.path.join(KIT, "packages", "components", "test")
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, COMPONENTS_TEST)
for app in ("shell-launcher", "shell-switcher"):
    sys.path.insert(0, os.path.join(KIT, "..", "desktop", "apps", app, "test"))
from kitapp import CLI, NODE, RUN, App, Inspect, InspectError, find, inspect_path  # noqa: E402
from atspi import Client  # noqa: E402
from checks import check, failures  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
from painter import pixel, png_rows  # noqa: E402
from launcher import SHOWING, assistive, blur_behind  # noqa: E402
from switcher import Window  # noqa: E402

PROGRAM = os.path.join(KIT, "..", "desktop", "apps", "shell")
WINDOW = os.path.join(COMPONENTS_TEST, "app", "dist", "shell.mjs")
STAND_IN = os.path.join(KIT, "..", "desktop", "compositor", "test", "engine-stand-in.py")
SCREEN = (1000, 700)
CTRL, SPACE, KEY_A, BACKSPACE, ENTER, DOWN, ESCAPE, KEY_W = 29, 57, 30, 14, 28, 108, 1, 17
ITEM = "menu-bar-typing"
ROUNDS = 12
# How much later a letter may be there with the method on: less than two frames of 60 a second.
LATER_MS = 30
GERMAN = os.path.join(HERE, "app", "germanLayouts.cjs")


@contextlib.contextmanager
def desktop(name, more={}):
    """The desktop's program under our compositor, until the block ends: the folder of its sockets, the
    compositor's control, the bar, and what the checks ask of its item. `more`: variables of the program."""
    work = tempfile.mkdtemp(prefix=name + "-")
    rt, home, folder, config, beside = (os.path.join(work, d) for d in ("run", "home", "shell.d", "config", "stand-in"))
    for d in (rt, home, folder, config, beside):
        os.mkdir(d, 0o700)
    program = shutil.copy(STAND_IN, os.path.join(beside, "bwrap"))
    os.chmod(program, 0o700)
    with open(os.path.join(beside, "how"), "w") as f:
        json.dump({"start": "at once", "keys": "answers"}, f)  # nothing is wrong with it
    inspect = inspect_path(os.path.join(RUN, f"inspect-{name}-bar.sock"))
    addon = os.environ.get("KIT_ADDON") or os.path.join(KIT, "target", "addon", "kit_node_host.node")
    helper = os.environ.get("KIT_SYSTEM_HELPER") or os.path.join(KIT, "target", "addon", "kit-system")
    given = {"KIT_INSPECT": inspect, "KIT_ADDON": addon, "KIT_SYSTEM_HELPER": helper, **more}
    with open(os.path.join(folder, "shell.shell"), "w") as f:
        # (A piece's program gets few variables of the compositor's: menu_key.py.)
        f.write(f"command = /usr/bin/env {' '.join(f'{k}={v}' for k, v in given.items())} {NODE} {CLI} start --app {PROGRAM} --bundle {PROGRAM}/dist/app.mjs\n"
                "order = 20\nreserves = yes\nfeed = yes\narea = com.rougeos.Shell.column\nwords = com.rougeos.Shell.words\n")
    env = dict(os.environ, XDG_RUNTIME_DIR=rt, HOME=home, ROUGE_COMPOSITOR_TEST_INPUT="1", ROUGE_COMPOSITOR_TEST_ENGINE=program, ROUGE_SHORTCUT_KEY_FOLDER=config)
    env.pop("WAYLAND_DISPLAY", None)
    env.pop("NOTIFY_SOCKET", None)
    log_path = os.path.join(rt, "compositor.log")
    log = open(log_path, "w")
    comp = subprocess.Popen([COMPOSITOR, "--headless", "--size", f"{SCREEN[0]}x{SCREEN[1]}", "--scale", "1", "--renderer", "pixman",
                             "--socket", name, "--control", "--shell-folders", folder, "--wallpaper", "none"],
                            cwd=KIT, env=env, stdout=log, stderr=subprocess.STDOUT)
    ctl = os.path.join(rt, name + ".control")
    try:
        if not wait_for(lambda: os.path.exists(ctl), 15):
            raise RuntimeError("compositor did not start")
        bar = Inspect(inspect)

        def in_bar(id):
            try:
                return find(bar.tree(), id)
            except (InspectError, OSError):
                return None

        def label():
            return (in_bar(ITEM) or {}).get("label")

        def becomes(want):
            wait_for(lambda: label() == want, 5, 0.02)
            return label()

        def file_says(methods):
            path = os.path.join(config, "keyboard.json")
            with open(path + ".new", "w") as f:
                json.dump({"methods": methods}, f)
            os.replace(path + ".new", path)

        if not wait_for(lambda: in_bar("menu-bar-clock"), 40):
            raise RuntimeError("the menu bar did not come")
        yield rt, ctl, bar, in_bar, label, becomes, file_says
    except Exception as e:
        raise RuntimeError(f"{str(e)[:600]}; the compositor's log: {open(log_path, errors='replace').read()[-1500:]}") from e
    finally:
        comp.send_signal(signal.SIGTERM)
        try:
            comp.wait(10)
        except subprocess.TimeoutExpired:
            comp.kill()
        log.close()
        saved = os.path.join(KIT, "tests", "results", name)
        os.makedirs(saved, exist_ok=True)
        shutil.copy(log_path, os.path.join(saved, "compositor.log"))
        shutil.rmtree(work, ignore_errors=True)


def item(name):
    with desktop(name) as (rt, ctl, bar, in_bar, label, becomes, file_says), contextlib.ExitStack() as ending:
        def key(code, state=None):
            ask(ctl, dict({"cmd": "test_key", "code": code}, **({"state": state} if state else {})))

        def control_space():
            key(CTRL, "press")
            key(SPACE)
            key(CTRL, "release")

        time.sleep(0.5)
        check("typing-item.none", label() is None, {"label": label()})
        file_says([{"typing": "korean"}])
        check("typing-item.layout", becomes("Keyboard, English (US)") == "Keyboard, English (US)", {"label": label()})

        # (Its toolkit is offered text input from now on, so it starts after the list.)
        token = ask(ctl, {"cmd": "test_token"})["token"]
        window = App(bundle=WINDOW, size="700x400", painter="cpu", cwd=KIT,
                     env={"XDG_RUNTIME_DIR": rt, "WAYLAND_DISPLAY": name, "XDG_ACTIVATION_TOKEN": token})
        ending.callback(window.stop)
        window.wait_first_frame(30)
        window.wait_sockets()
        def has_keyboard():
            return any(w.get("focused") for w in ask(ctl, {"cmd": "windows"}).get("windows", []) if w.get("mapped"))

        if not wait_for(has_keyboard, 10):
            raise RuntimeError("the window did not come to the front")
        window.action("sh-field", "focus")
        time.sleep(0.3)

        def typed():
            return find(window.tree(), "sh-field").get("value") or ""

        def types(want):
            """A letter and a space, and the field's text once it is that."""
            key(KEY_A)
            key(SPACE)
            wait_for(lambda: typed() == want, 5, 0.02)
            return typed()

        plain = types("a ")
        control_space()
        after = becomes("Keyboard, Korean")
        wait_for(lambda: ask(ctl, {"cmd": "test_typing"})["is_ready"], 5)
        made = types("a A ")
        check("typing-item.switched", (plain, after, made) == ("a ", "Keyboard, Korean", "a A "), {"before": plain, "label": after, "after": made})

        def click(node):
            """A press in the middle of a node of the bar's, which is at the screen's corner."""
            x, y, w, h = node["bounds"]
            ask(ctl, {"cmd": "test_click", "x": x + w / 2, "y": y + h / 2})

        def rows_of_menu():
            """The menu's rows, with those that have the check."""
            menu, found = in_bar(ITEM + "-menu"), []

            def walk(node):
                if (node.get("role") or "").startswith("menuitem"):
                    found.append((node.get("label"), "checked" in (node.get("states") or [])))
                for child in node.get("children", []):
                    walk(child)

            walk(menu or {})
            return found

        click(in_bar(ITEM))
        wait_for(lambda: len(rows_of_menu()) == 2, 5)
        listed = rows_of_menu()
        row = in_bar(ITEM + "-menu-0")
        if row:
            click(row)
        after = becomes("Keyboard, English (US)")
        back = wait_for(lambda: not rows_of_menu() and has_keyboard(), 5)
        plain = types("a A a ")
        check("typing-item.menu", listed == [("English (US)", False), ("Korean", True)] and after == "Keyboard, English (US)" and bool(back) and plain == "a A a ",
              {"rows": listed, "label": after, "the window has the keyboard": bool(back), "field": plain})

        def picture():
            return ask(ctl, {"cmd": "picture"})["png"]

        def saved_picture(what):
            folder = os.path.join(KIT, "tests", "results", "typing-item")
            os.makedirs(folder, exist_ok=True)
            with open(os.path.join(folder, what + ".png"), "wb") as f:
                f.write(picture())

        def times(is_after_return):
            """From a letter's key to a picture of the screen that is another, in ms: the median of some.
            (A Return changes nothing in this field.)"""
            took = []
            # (The first is left out: until a letter is typed the caret blinks, which is another picture too.)
            for _ in range(ROUNDS + 1):
                time.sleep(0.1)
                before = picture()
                if is_after_return:
                    key(ENTER)
                since = time.monotonic()
                key(KEY_A)
                if not wait_for(lambda: picture() != before, 2, 0):
                    return None
                took.append((time.monotonic() - since) * 1000)
                time.sleep(0.05)
                key(BACKSPACE)
            return round(statistics.median(took[1:]), 1)

        without = [times(False), times(True)]
        control_space()
        becomes("Keyboard, Korean")
        time.sleep(0.3)
        asked = ask(ctl, {"cmd": "test_typing"})["asked"]
        with_it = [times(False), times(True)]
        asked = ask(ctl, {"cmd": "test_typing"})["asked"] - asked
        check("typing-item.felt", None not in without + with_it and asked >= 2 * ROUNDS and all(there < plain + LATER_MS for there, plain in zip(with_it, without)),
              {"ms without, and after a Return": without, "ms with it": with_it, "asked": asked})

        file_says([{"typing": "pinyin"}])
        if becomes("Keyboard, English (US)") == "Keyboard, English (US)":
            control_space()
        becomes("Keyboard, Pinyin")
        wait_for(lambda: ask(ctl, {"cmd": "test_typing"})["is_ready"], 5)
        listed = lambda: ask(ctl, {"cmd": "word_list"})["word_list"]

        def words():
            """The words of the list as the program has them, with those that are marked."""
            return [(row.get("label"), "selected" in (row.get("states") or [])) for row in (in_bar(f"word-list-{n}") for n in range(1, 10)) if row]

        def is_drawn():
            r = listed()
            return r["shown"] and r["drawn"] == r["number"]

        def letter():
            """Milliseconds from a letter to the list that is of it."""
            number, since = listed()["number"], time.monotonic()
            key(KEY_A)
            wait_for(lambda: listed()["number"] > number and is_drawn(), 5, 0.002)
            took = round((time.monotonic() - since) * 1000)
            time.sleep(0.1)
            return took

        old = typed()
        took = [letter()]  # (The program makes its surface with the first list.)
        key(ESCAPE)
        wait_for(lambda: not listed()["shown"], 5)
        took += [letter() for _ in range(3)]
        first, at = words(), listed()
        check("typing-item.words", first == [(f"AAA{n}", n == 1) for n in range(1, 10)] and at["shows"] == 2 and is_drawn(),
              {"ms from a letter to its list, first the program's first": took, "list": at, "words": first})
        key(DOWN)
        wait_for(lambda: is_drawn() and (words() + [(None, False)] * 2)[1][1], 5)
        marked = [word for word, is_marked in words() if is_marked]
        row, plate = in_bar("word-list-3"), in_bar("word-list")
        # (A node's bounds are its surface's, and `at` is where the list itself stands.)
        (x, y), (px, py) = listed()["at"], plate["bounds"][:2] if plate else (0, 0)
        saved_picture("list")
        if row:
            click(dict(row, bounds=[x + row["bounds"][0] - px, y + row["bounds"][1] - py, *row["bounds"][2:]]))
        wait_for(lambda: typed() == old + "AAA3", 5)
        # (The list goes from the screen first; its program hears of it and drops the words a moment later.)
        gone = bool(wait_for(lambda: not listed()["shown"] and not words(), 5))
        field, has = typed(), has_keyboard()
        check("typing-item.word", marked == ["AAA2"] and field == old + "AAA3" and gone and has,
              {"marked": marked, "field": field, "before": old, "the list": listed(), "it went": gone, "the window has the keyboard": has})
        key(KEY_W)
        wait_for(lambda: is_drawn() and len(words()) == 2, 5)
        rows, plate, at = words(), in_bar("word-list"), listed()["at"]
        wide = plate["bounds"][2] if plate else 0
        saved_picture("long")
        check("typing-item.long", [len(word) for word, _ in rows] == [256, 3] and rows[1][0] == "W W" and 400 < wide and at[0] + wide <= SCREEN[0],
              {"the list's width": wide, "at": at, "the second word": rows[1:]})
        key(ESCAPE)

        # Over blocks of color, in a test client that does not say where its caret is: the list is at its bottom.
        # (Text input is offered to what has loaded a toolkit.)
        library = os.path.join(rt, "libgdk-3.so.0")
        with open(library, "wb") as f:
            f.write(b"x" * 4096)
        here = SimpleNamespace(ours={"XDG_RUNTIME_DIR": rt, "WAYLAND_DISPLAY": name, "PROBE_MAPS": library}, ctl=ctl, app=bar,
                               picture=lambda: png_rows(picture()))
        # (Blocks of 80: one ends in the window's middle, and so behind the list's.)
        blocks = Window(here, "blocks", (800, 600), "02000000")
        ending.callback(blocks.close)
        wait_for(lambda: any(w["focused"] and w["app_id"] == "blocks" for w in ask(ctl, {"cmd": "windows"})["windows"]), 10)
        for line in ("t new 1", "t 0 enable commit picture"):
            blocks.say(line)
        if label() != "Keyboard, Pinyin":
            control_space()
            becomes("Keyboard, Pinyin")
        time.sleep(0.3)
        bare = here.picture()
        letter()
        plate, at = (in_bar("word-list") or {"bounds": [0, 0, 80, 40]})["bounds"], listed()["at"]
        row = [pixel(bare, round(at[0]) + x, round(at[1]) + 2) for x in range(12, int(plate[2]) - 12)]
        has_edge = max(abs(p - q) for a, b in zip(row, row[1:]) for p, q in zip(a, b)) > 40
        is_blurred, how = blur_behind(here, "words", [*plate, 12], at, 2)
        check("typing-item.blurred-behind", is_drawn() and has_edge and is_blurred, {"a block ends behind it": has_edge, "list": listed(), **how})
        saved_picture("blurred")
        key(ESCAPE)
        told = open(os.path.join(rt, "compositor.log"), errors="replace").read()
        check("typing-item.private", "AAA" not in told and "WWW" not in told, {"bytes": len(told)})

        assistive(True)
        try:
            reader = Client(int(re.findall(r"started \(pid (\d+)", told)[-1]))
            letter()
            names = [word for word, _ in words()]
            showing = lambda: [n["name"] for n in reader.walk() if n["name"] in names and SHOWING in n["states"]]
            seen = wait_for(showing, 5)
            key(ESCAPE)
            gone = wait_for(lambda: not showing(), 5)
            check("typing-item.heard", len(names) == 9 and seen == names and bool(gone), {"words": names, "told_to_be_showing": seen, "none_after": bool(gone)})
        finally:
            assistive(False)

        def shows(want):
            """The item's name once it is that, and the letters in it, which are not in its name."""
            letters = lambda: "".join(text.get("label") or "" for text in (in_bar(ITEM) or {}).get("children", []))
            name = becomes(want)
            wait_for(letters, 5, 0.02)
            return name, letters()

        file_says([{"layout": "us", "variant": "dvorak"}, {"layout": "fr"}])
        seen = [shows("Keyboard, English (US)")]
        control_space()
        seen.append(shows("Keyboard, English (Dvorak)"))
        click(in_bar(ITEM))
        wait_for(lambda: len(rows_of_menu()) == 3, 5)
        listed, row = rows_of_menu(), in_bar(ITEM + "-menu-2")
        saved_picture("layouts")
        if row:
            click(row)
        seen.append(shows("Keyboard, French"))
        check("typing-item.layouts", seen == [("Keyboard, English (US)", "US₁"), ("Keyboard, English (Dvorak)", "US₂"), ("Keyboard, French", "FR")]
              and listed == [("English (US)", False), ("English (Dvorak)", True), ("French", False)], {"seen": seen, "rows": listed})

        file_says([])
        wait_for(lambda: label() is None, 5)
        check("typing-item.gone", label() is None, {"label": label()})


def in_german(name):
    with desktop(name, {"KIT_LANG": "de", "NODE_OPTIONS": f"--require={GERMAN}"}) as (_, _, _, _, _, becomes, file_says):
        file_says([{"typing": "korean"}])
        label = becomes("Tastatur, Englisch (USA)")
        check("typing-item.language", label == "Tastatur, Englisch (USA)", {"label": label})


def main():
    if not os.access(COMPOSITOR, os.X_OK):
        print(f"UNJUDGED typing-item: no compositor at {COMPOSITOR}")
        sys.exit(0)
    for part, name in ((item, "typing-item"), (in_german, "typing-item-language")):
        try:
            part(name)
        except Exception as e:
            check(f"{name}.run", False, {"error": str(e)})
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
