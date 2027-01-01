#!/usr/bin/env python3
"""A web view whose engine is a program of its own (docs/web-view.md), with the stand-in engine
(crates/web/src/bin/kit-web-stand-in.rs) in test/app/webView.tsx. The stand-in's title is its pid and the
number of steps it took, and its page is black.

- `loads`, `draws`, `input`, `tab`: a page is shown, hears the pointer and the keys, and hands the
  keyboard on;
- `killed`: the page says that it stopped, nothing else in the window changed, Tab reaches Reload, and
  Reload brings the page back in a new engine;
- `silent`: an engine that is held is said to not answer after 5 s, the app goes on meanwhile, and the
  notice goes when the engine does;
- `flood`: a page that changes its cursor and its title 20,000 times does not hold the app up;
- `two`: two views have one engine, both say when it is gone, and each comes back by its own Reload;
- `closed`: a view is closed at once, also while its engine does not answer;
- `list`: a page that ends with its list open, by itself or with its engine, takes the list along;
- `writes`: what an input method of the session composes is in the page's field, and is gone
  when it is given up;
- `clipboard`: what the person copies or cuts in a page is on the clipboard and what is pasted is in the page, by
  keys and from the Edit menu; a password's field gives nothing, and neither does a page that nobody asked;
- `gone`: no engine is left when the app quits or is killed;
- `folder`: two apps have two folders, each in the app's own data; an app without folders has one for
  this run, which goes with it, whatever the app writes into its variables later;
- `profiles`: the engine is told the view's profile, the default one when it has none, and a view that is
  given another refuses;
- `none`: without an engine a page has stopped, and the app is there.

With pages that are objects (test/app/webPages.tsx):

- `page.move`: a page goes from one view to another and is the same: its engine, its steps, its input;
- `page.second`: of two views the newer shows the page, and gives it back;
- `page.hidden`: a page that no view shows is told so and draws nothing, and draws again when shown;
- `page.history`: an address, back and forward, and what the app is told of them;
- `page.new`: a page that a page opens is refused unless the app takes it;
- `page.closed`: a closed page is told once, is drawn nowhere and takes its engine's page along.

    python3 packages/web/test/web_view.py   # Linux, after building test/app/webView.tsx

Exit status: the number of failures."""
import json, os, re, shutil, signal, stat, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from driving import click, key, typed, wait_for  # noqa: E402
from kitapp import App, centre, find, pointer, screenshot, send_input  # noqa: E402
from png import read  # noqa: E402
from reading import focused, out, walk  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "webView.mjs")
PAGES = os.path.join(HERE, "app", "dist", "webPages.mjs")
ENGINE = os.environ.get("KIT_WEB_ENGINE") or os.path.join(KIT, "target", "release", "kit-web-stand-in")
OUT = tempfile.mkdtemp(prefix="web-view-", dir=os.path.join(KIT, "tests", "run") if os.path.isdir(os.path.join(KIT, "tests", "run")) else None)
STOPPED = "This page stopped."
SILENT = "This page is not answering."


def start(n=0, cwd=None, **env):
    # The painter as shipped: the checks' own, on the processor alone, draws no surface, and the window ends.
    a = App(bundle=BUNDLE, size="760x520", n=n, painter="shipped", cwd=cwd, env=dict({"KIT_WEB_ENGINE": ENGINE, "KIT_WEB_DATA": None}, **env))
    a.wait_first_frame()
    a.wait_sockets()
    return a


def within(seconds, pred):
    """`pred()` once it holds, and how long that took; its last value when the time is over."""
    begun = time.time()
    while not (v := pred()) and time.time() - begun < seconds:
        time.sleep(0.02)
    return v, round(time.time() - begun, 2)


def title(a, name="title"):
    """The engine's pid and its steps, or None while there are none."""
    said = (out(a, name) or "").split(" ")
    return (int(said[0]), int(said[1])) if len(said) == 2 and all(w.isdigit() for w in said) else None


def loaded(a, name="title", but=None):
    """The title of a page that is there, of another engine than `but`."""
    is_new = lambda: (t := title(a, name)) and t[0] != but and t
    return within(10, is_new)[0]


def notice(a, id="page"):
    n = find(a.tree(), f"{id}-notice")
    return " ".join(x["label"] for x in walk(n) if x.get("label") in (STOPPED, SILENT)) if n else None


def is_there(pid):
    try:
        with open(f"/proc/{pid}/stat") as f:
            return f.read().rsplit(")", 1)[1].split()[0] != "Z"
    except (FileNotFoundError, ProcessLookupError):
        return False


def is_gone_within(pid, seconds=5):
    return within(seconds, lambda: not is_there(pid))


def own(a):
    """What the app has beside the page."""
    return out(a, "count"), out(a, "field")


def counts(a):
    """How long the app takes to do what a press asks, in seconds."""
    before = int(out(a, "count"))
    a.inspect.act("count")
    is_done, took = within(10, lambda: int(out(a, "count")) == before + 1)
    return took if is_done else None


def middle(a, id="page"):
    a.inspect.idle(5)
    path = os.path.join(OUT, "window.png")
    screenshot(a, path)
    x, y, w, h = find(a.tree(), id)["bounds"]
    return tuple(read(path)[2][round(y + h / 2)][round(x + w / 2)][:3])


def is_page(color):
    # Black, with the steps as its blue.
    return color[0] == color[1] == 0 and color[2] < 32


def is_list(color):
    return tuple(color) == (0, 0, 200)


def shows(a):
    pid = loaded(a)
    check("web.loads", bool(pid) and pid[1] == 0 and (out(a, "address"), out(a, "loading")) == ("stand-in:", "no") and notice(a) is None,
          (pid, out(a, "address"), out(a, "loading"), notice(a)))
    # The picture comes after the title that the page told while it loaded.
    drawn = wait_for(lambda: is_page(middle(a)))
    check("web.draws", drawn, middle(a))
    click(a, "page")
    pressed = wait_for(lambda: (t := title(a)) and t[1] == 1)
    typed("x")
    check("web.input", pressed and wait_for(lambda: title(a)[1] == 2) and focused(a) == ["page"], (title(a), focused(a)))
    key("Tab")
    check("web.tab", wait_for(lambda: focused(a) == ["after"]), focused(a))


def journal_lines(a):
    """What the app wrote of its web engine to where its journal is."""
    with open(a.err_path, errors="replace") as f:
        return [line.strip() for line in f if line.startswith("kit: ") and "web" in line]


def journal(a, pattern):
    return sum(bool(re.fullmatch(pattern, line)) for line in journal_lines(a))


def killed(a):
    click(a, "field")
    typed("abc")
    counts(a)
    click(a, "page")
    pid = title(a)[0]
    before = own(a), out(a, "address"), out(a, "title")
    os.kill(pid, signal.SIGKILL)
    said = within(5, lambda: notice(a) == STOPPED)
    after = own(a), out(a, "address"), out(a, "title")
    check("web.killed.says-so", said[0], (notice(a), said[1]))
    check("web.killed.nothing-else-changed", before == after and before[0] == ("1", "abc") and counts(a) is not None, (before, after))
    key("Tab")
    reached = focused(a)
    check("web.killed.tab-reaches-reload", reached == ["page-notice-reload"], reached)
    key("space")
    new = loaded(a, but=pid)
    check("web.killed.reload", bool(new) and wait_for(lambda: notice(a) is None) and is_page(middle(a)), (pid, new, notice(a)))
    # A new page counts from the start.
    click(a, "page")
    check("web.killed.input-again", new and wait_for(lambda: (t := title(a)) and t[1] == new[1] + 1), title(a))
    # The engine's program went by itself: the app's journal says how.
    said = within(5, lambda: journal(a, r"kit: the web engine ended by itself: signal 9, after [0-9.]+ s"))[0]
    check("web.killed.journal", said == 1, (said, journal_lines(a)))


def silent(a):
    pid = title(a)[0]
    os.kill(pid, signal.SIGSTOP)
    try:
        click(a, "page")
        begun = time.time()
        times = [counts(a) for _ in range(5)]
        check("web.silent.the-app-goes-on", all(t is not None and t < 1 for t in times), times)
        said = within(10, lambda: notice(a) == SILENT)
        took = round(time.time() - begun, 2)
        check("web.silent.says-so", said[0] and 4 < took < 8, (notice(a), took))
        times = [counts(a) for _ in range(5)]
        check("web.silent.the-app-still-goes-on", all(t is not None and t < 1 for t in times), times)
    finally:
        os.kill(pid, signal.SIGCONT)
    back = within(5, lambda: notice(a) is None)
    check("web.silent.comes-back-by-itself", back[0] and title(a)[0] == pid, (back, title(a), pid))


def flood(a):
    calm = [counts(a) for _ in range(10)]
    a.inspect.act("flood")
    times, ended = [], False
    begun = time.time()
    # Ten presses at least: the page may have said all of it before the second.
    while (len(times) < 10 or not ended) and time.time() - begun < 30:
        times.append(counts(a))
        ended = (out(a, "title") or "").endswith(" 19999")
    ok = ended and None not in times and max(times) < 1
    check("web.flood", ok, {"calm": max(calm), "flood": times[:20], "slowest": max(99 if t is None else t for t in times), "ended": ended, "s": round(time.time() - begun, 2)})


def two(a):
    a.inspect.act("other")
    second = loaded(a, "other")
    first = title(a)
    check("web.two.one-engine", bool(second) and second[0] == first[0], (first, second))
    os.kill(first[0], signal.SIGKILL)
    both = within(5, lambda: notice(a) == notice(a, "second") == STOPPED)
    check("web.two.both-say-so", both[0], (notice(a), notice(a, "second")))
    a.inspect.act("page-notice-reload")
    new = loaded(a, but=first[0])
    check("web.two.each-by-its-own", bool(new) and wait_for(lambda: notice(a) is None) and notice(a, "second") == STOPPED, (new, notice(a), notice(a, "second")))
    a.inspect.act("second-notice-reload")
    again = loaded(a, "other", but=first[0])
    check("web.two.in-one-again", bool(again) and again[0] == new[0], (new, again))


def closed(a):
    pid = title(a)[0]
    os.kill(pid, signal.SIGSTOP)
    try:
        a.inspect.act("other")
        is_away, took = within(5, lambda: find(a.tree(), "second") is None)
        check("web.closed.at-once", is_away and took < 1 and find(a.tree(), "page") is not None, took)
    finally:
        os.kill(pid, signal.SIGCONT)


def lists():
    a = start(5, WEB_START="stand-in:lists,crashes")
    for how in ("crashed", "killed"):
        pid = loaded(a)[0]
        click(a, "page")
        check(f"web.list.{how}.is-shown", wait_for(lambda: is_list(middle(a))), middle(a))
        os.kill(pid, signal.SIGKILL) if how == "killed" else key("x")
        stopped = within(5, lambda: notice(a) == STOPPED)
        a.inspect.act("page-notice-reload")
        new = loaded(a, but=pid) if how == "killed" else within(10, lambda: notice(a) is None and out(a, "loading") == "no")[0]
        check(f"web.list.{how}", stopped[0] and bool(new) and wait_for(lambda: notice(a) is None) and is_page(middle(a)), (stopped, new, notice(a), middle(a)))
    # One line for the page's process that a key ended, and nothing of its address.
    said = within(5, lambda: journal(a, r"kit: a web page's process ended: crashed, code 11"))[0]
    check("web.list.journal", said == 1 and not any("stand-in:" in line for line in journal_lines(a)), (said, journal_lines(a)))
    a.stop()


def writes():
    """What an input method of the session makes, in a page that says it has a field."""
    a = start(6, WEB_START="stand-in:writes")
    # What is written in the page, and what is being composed there.
    text = lambda: (out(a, "title") or "").partition(" [")[2].rstrip("]")
    is_text = lambda wanted: within(5, lambda: text() == wanted)[0]
    ready = is_text("|")
    # The input method first, so that the compositor activates it as the page takes text.
    send_input("ime-start\n")
    time.sleep(0.3)
    try:
        # The upper half is a field, the lower one a password's.
        x, y = centre(a, "page")
        pointer("move", int(x), int(y - find(a.tree(), "page")["bounds"][3] / 4))
        pointer("click")
        time.sleep(0.5)
        send_input("preedit n\u00e9\n")
        composed = is_text("|n\u00e9")
        send_input("ime n\u00e9!\n")
        check("web.writes.composed", ready and composed and is_text("n\u00e9!|"), (ready, composed, text()))
        send_input("preedit e\n")
        composed = is_text("n\u00e9!|e")
        send_input("preedit \n")
        check("web.writes.given-up", composed and is_text("n\u00e9!|"), (composed, text()))
        typed("x")
        check("web.writes.a-key-is-a-key", is_text("n\u00e9!x|"), text())
    finally:
        send_input("ime-stop\n")
        time.sleep(0.3)
        a.stop()


def clipboard():
    """Copy, cut and paste between a page and the app's field, by keys and from the Edit menu. The stand-in's page
    copies what is written in it, and answers for a password's field too: the app is to refuse that."""
    a = start(7, WEB_START="stand-in:writes", WEB_MENU="1")
    text = lambda: (out(a, "title") or "").partition(" [")[2].partition("|")[0]
    is_text = lambda wanted: within(5, lambda: text() == wanted)[0]

    def press(half="upper"):
        # The upper half is a field, the lower one a password's.
        x, y = centre(a, "page")
        h = find(a.tree(), "page")["bounds"][3]
        pointer("move", int(x), int(y - h / 4 if half == "upper" else y + h / 4))
        pointer("click")
        time.sleep(0.6)

    def in_field(words):
        click(a, "field")
        key("ctrl+a")
        typed(words)
        key("ctrl+a")

    def on_clipboard(wanted):
        """What the app's own field pastes."""
        time.sleep(0.5)
        in_field("other")
        key("ctrl+v")
        within(3, lambda: out(a, "field") == wanted)
        return out(a, "field")

    def hold(words):
        in_field(words)
        key("ctrl+c")

    def menu(edit):
        click(a, "bar-edit")
        within(3, lambda: find(a.tree(), "bar-edit-menu"))
        row = find(a.tree(), f"bar-edit-menu-edit.{edit}")
        is_on = row is not None and "disabled" not in (row.get("states") or [])
        click(a, f"bar-edit-menu-edit.{edit}")
        within(3, lambda: find(a.tree(), "bar-edit-menu") is None)
        time.sleep(0.5)
        return is_on

    try:
        within(10, lambda: "[" in (out(a, "title") or ""))
        hold("before")
        press()
        typed("abc")
        is_text("abc")
        key("ctrl+c")
        got = on_clipboard("abc")
        check("web.clipboard.copy", got == "abc" and text() == "abc", (got, text()))
        hold("before")
        press()
        key("ctrl+x")
        cut = is_text("")
        got = on_clipboard("abc")
        check("web.clipboard.cut", cut and got == "abc", (cut, got))
        hold("from the app")
        press()
        key("ctrl+v")
        check("web.clipboard.paste", is_text("from the app"), text())
        hold("sentinel")
        press("lower")
        key("ctrl+c")
        key("ctrl+x")
        got = on_clipboard("sentinel")
        check("web.clipboard.password", got == "sentinel" and text() == "from the app", (got, text()))
        hold("before")
        press()
        is_on = menu("copy")
        got = on_clipboard("from the app")
        check("web.clipboard.menu-copy", is_on and got == "from the app", (is_on, got))
        hold("+menu")
        press()
        is_on = menu("paste")
        check("web.clipboard.menu-paste", is_on and is_text("from the app+menu"), (is_on, text()))
        hold("sentinel")
        click(a, "unasked")
        within(10, lambda: "[" not in (out(a, "title") or "["))
        got = on_clipboard("sentinel")
        check("web.clipboard.unasked", got == "sentinel", got)
    finally:
        a.stop()


def gone(a, how):
    pid = loaded(a)[0]
    begun = time.time()
    if how == "quits":
        a.inspect.act("quit")
        is_away = within(5, lambda: a.p.poll() is not None)
    else:
        os.kill(pid, signal.SIGSTOP) if how == "quits-while-silent" else None
        a.p.kill() if how == "killed" else a.inspect.act("quit")
        is_away = within(5, lambda: a.p.poll() is not None)
        os.kill(pid, signal.SIGCONT) if how == "quits-while-silent" and is_there(pid) else None
    check(f"web.gone.{how}.the-app", is_away[0], is_away)
    left = is_gone_within(pid)
    check(f"web.gone.{how}", left[0], (left, round(time.time() - begun, 2)))
    a.stop()


def folder():
    root = os.path.join(OUT, "apps")

    def its(id, n):
        """The folder of an app's engine, as the engine says it; the app is left running."""
        # Its JavaScript on the thread where the variables that it writes are the program's own; a worker has a copy.
        own, env = None, {"KIT_THREAD": "interface"}
        if id:
            own = os.path.join(root, id)
            env = {"XDG_DATA_HOME": os.path.join(own, "data"), "XDG_CACHE_HOME": os.path.join(own, "cache")}
            for path in env.values():
                os.makedirs(path)
            # Which app it is, is said by the package that it is started in.
            with open(os.path.join(own, "package.json"), "w") as f:
                json.dump({"kit": {"id": id}}, f)
        a = start(n, own, WEB_START="stand-in:folder", **env)
        within(10, lambda: "/" in (out(a, "title") or ""))
        pid, _, path = (out(a, "title") or "0 ").partition(" ")
        return a, int(pid), path

    mode = lambda path: stat.S_IMODE(os.stat(path).st_mode) if os.path.isdir(path) else None
    apps = [its("org.example.Notes", 1), its("org.example.Photos", 2), its(None, 3)]
    paths = [path for _, _, path in apps]
    want = [os.path.join(root, id, "data", "web") for id in ("org.example.Notes", "org.example.Photos")]
    check("web.folder.two-apps-two-folders", paths[:2] == want and [mode(p) for p in paths] == [0o700] * 3, (paths, [mode(p) for p in paths]))
    check("web.folder.none-of-its-own", paths[2] not in want and os.path.basename(paths[2]).startswith("kit-web-"), paths[2])
    # The next engine of the last one, after it wrote another place into its variables.
    a, pid, first = apps[2]
    a.inspect.act("variable")
    os.kill(pid, signal.SIGKILL)
    within(5, lambda: notice(a) == STOPPED)
    a.inspect.act("page-notice-reload")
    is_new = lambda: (t := (out(a, "title") or "").partition(" "))[0].isdigit() and int(t[0]) != pid and "/" in t[2] and t
    again = within(10, is_new)[0] or ("0", "", "")
    apps[2], paths[2] = (a, int(again[0]), again[2]), again[2]
    check("web.folder.is-where-it-was-at-first", os.path.basename(again[2]).startswith("kit-web-") and again[2] != first, (first, again[2]))
    for a, _, _ in apps:
        a.stop()
    ended = [is_gone_within(pid)[0] for _, pid, _ in apps]
    there = [os.path.isdir(p) for p in paths]
    check("web.folder.one-of-this-run-goes-with-it", all(ended) and there == [True, True, False], (ended, there))


def profiles():
    said = []
    for named in (None, "work", "private"):
        a = start(5 + len(said), WEB_START="stand-in:profile", **({} if named is None else {"WEB_PROFILE": named}))
        # While the page loads its title is the stand-in's ordinary one, which counts its steps ("0").
        within(10, lambda: (out(a, "title") or "").partition(" ")[2] not in ("", "0"))
        said.append((out(a, "title") or " ").partition(" ")[2])
        if named is None:
            a.inspect.act("move")
            fixed = within(10, lambda: "cannot be changed" in (out(a, "refused") or ""))
            check("web.profiles.fixed", fixed[0], out(a, "refused"))
        a.stop()
    check("web.profiles", said[:2] == ["default", "work"] and re.fullmatch(r":\d+", said[2]) is not None, said)


def none():
    a = start(4, KIT_WEB_ENGINE=os.path.join(OUT, "no-engine"))
    said = within(10, lambda: notice(a) == STOPPED)
    check("web.none", said[0] and counts(a) is not None, (notice(a), said[1]))
    a.stop()


def said_by_page(a):
    """The stand-in's pid, steps and whether it was last told that it is shown."""
    words = (out(a, "title") or "").split(" ")
    return (int(words[0]), int(words[1]), words[2]) if len(words) == 3 and words[0].isdigit() else None


def place(a, id):
    """The color in the middle of a place, whether or not a page is there."""
    return middle(a, id)


def pages():
    a = App(bundle=PAGES, size="760x780", n=7, painter="shipped", env={"KIT_WEB_ENGINE": ENGINE, "KIT_WEB_DATA": None, "WEB_START": None, "WEB_NEXT": None})
    a.wait_first_frame()
    a.wait_sockets()
    first = within(10, lambda: said_by_page(a))[0]
    click(a, "in-left")
    typed("x")
    stepped = wait_for(lambda: (t := said_by_page(a)) and t[1] == 2 and t)
    blue = lambda id: (c := place(a, id))[0] == c[1] == 0 and c[2] == 2
    check("web.page.move.before", bool(stepped) and blue("left") and not blue("right"), (stepped, place(a, "left"), place(a, "right")))
    a.inspect.act("move")
    moved = wait_for(lambda: blue("right"))
    there = said_by_page(a)
    check("web.page.move.same-page", moved and there == stepped and not blue("left"), (moved, stepped, there, place(a, "left"), place(a, "right")))
    click(a, "in-right")
    again = wait_for(lambda: (t := said_by_page(a)) and t[1] == 3 and t)
    check("web.page.move.input", bool(again) and again[0] == first[0], (again, first))
    a.inspect.act("second")
    took = wait_for(lambda: (c := place(a, "other"))[2] == 3 and c[0] == 0)
    check("web.page.second.takes-it", took and place(a, "right")[2] != 3, (place(a, "other"), place(a, "right")))
    a.inspect.act("second")
    check("web.page.second.gives-it-back", wait_for(lambda: place(a, "right") == (0, 0, 3)), place(a, "right"))

    a.inspect.act("away")
    hidden = wait_for(lambda: (t := said_by_page(a)) and t[2] == "hidden" and t)
    check("web.page.hidden.told", bool(hidden) and hidden[:2] == again[:2] and not blue("left") and place(a, "right")[2] != 3, (hidden, out(a, "title")))
    a.inspect.act("away")
    shown = wait_for(lambda: (t := said_by_page(a)) and t[2] == "shown" and t)
    check("web.page.hidden.draws-again", bool(shown) and shown[:2] == again[:2] and wait_for(lambda: place(a, "left") == (0, 0, 3)), (shown, place(a, "left")))

    history = lambda: (out(a, "address"), out(a, "history"))
    start = history()
    a.inspect.act("go")
    went = wait_for(lambda: history() == ("stand-in:shown,next", "back -") and history())
    check("web.page.history.go", start == ("stand-in:shown", "- -") and bool(went) and out(a, "pending") == "-", (start, history(), out(a, "pending")))
    a.inspect.act("back")
    back = wait_for(lambda: history() == ("stand-in:shown", "- forward"))
    check("web.page.history.back", back, history())
    a.inspect.act("forward")
    check("web.page.history.forward", wait_for(lambda: history() == ("stand-in:shown,next", "back -")), history())

    # An address that is not loaded: the page says which, for as long as it shows the engine's page about it.
    failed = lambda: (out(a, "address"), out(a, "error-at"), out(a, "pending"))
    at_next = ("stand-in:shown,next", "stand-in:refuses", "-")
    a.inspect.act("refused")
    told = wait_for(lambda: failed() == at_next)
    time.sleep(2.0)
    check("web.page.error.stays", told and failed() == at_next, failed())
    a.inspect.act("move")
    a.inspect.act("away")
    a.inspect.act("away")
    a.inspect.idle(5)
    check("web.page.error.in-another-view", failed() == at_next, failed())
    a.inspect.act("stop")
    a.inspect.idle(5)
    check("web.page.error.stop", failed() == at_next, failed())
    a.inspect.act("back")
    gone = wait_for(lambda: failed() == ("stand-in:shown,next", "-", "-") and history() == ("stand-in:shown,next", "back forward"))
    check("web.page.error.back", gone, (failed(), history()))
    a.inspect.act("back")
    wait_for(lambda: history() == ("stand-in:shown", "- forward"))
    a.inspect.act("forward")
    wait_for(lambda: history()[0] == "stand-in:shown,next")

    # The stand-in's page opens another at a press.
    a.inspect.act("opens")
    wait_for(lambda: history() == ("stand-in:shown,opens", "back -"))
    click(a, "in-left")
    refused = wait_for(lambda: out(a, "offers") == "1")
    time.sleep(0.5)
    check("web.page.new.refused", refused and place(a, "opened") != (0, 0, 0) and find(a.tree(), "in-opened") is None and history()[0] == "stand-in:shown,opens", (out(a, "offers"), place(a, "opened"), history()))
    a.inspect.act("taking")
    click(a, "in-left")
    taken = wait_for(lambda: out(a, "offers") == "2" and find(a.tree(), "in-opened") is not None)
    check("web.page.new.taken", taken and wait_for(lambda: place(a, "opened") == (0, 0, 0)), (out(a, "offers"), place(a, "opened")))

    # A page that a component opens with `useWebPage` is the component's own.
    a.inspect.act("own")
    own = wait_for(lambda: out(a, "own") == "stand-in:own" and find(a.tree(), "in-own") is not None)
    check("web.page.use.opens", own, out(a, "own"))
    a.inspect.act("own-next")
    check("web.page.use.follows", wait_for(lambda: out(a, "own") == "stand-in:own,next"), out(a, "own"))
    a.inspect.act("own")
    check("web.page.use.closed-with-it", wait_for(lambda: out(a, "own-closings") == "1"), out(a, "own-closings"))

    pid = said_by_page(a)[0]
    a.inspect.act("close")
    closed = wait_for(lambda: out(a, "life") == "closed")
    a.inspect.idle(5)
    check("web.page.closed.said-once", closed and out(a, "closings") == "1" and find(a.tree(), "in-left") is None, (out(a, "life"), out(a, "closings")))
    # The engine ends a while after its last page.
    gone_after = is_gone_within(pid, 15)
    check("web.page.closed.the-engine-lets-go", gone_after[0], gone_after)
    a.stop()


def main():
    if not os.access(ENGINE, os.X_OK):
        check("web.engine", False, f"no stand-in engine at {ENGINE}: cargo build --release -p kit-web --bin kit-web-stand-in")
        return
    a = start()
    shows(a)
    killed(a)
    silent(a)
    two(a)
    closed(a)
    lists()
    writes()
    clipboard()
    flood(a)
    gone(a, "quits")
    for how in ("killed", "quits-while-silent"):
        gone(start(), how)
    folder()
    profiles()
    none()
    pages()
    shutil.rmtree(OUT)


main()
print(f"web view: {len(failures)} failed", flush=True)
sys.exit(len(failures))
