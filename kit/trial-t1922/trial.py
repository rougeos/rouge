#!/usr/bin/env python3
"""A trial, never lands (T1922, step A). Runs the rounds named, or all, and says what was seen.
Ends with `END: n points, m not as expected`, or with BROKEN when the trial itself fell over."""
import json, os, re, shutil, statistics, subprocess, sys, time, traceback

sys.path.insert(0, os.path.dirname(os.path.realpath(__file__)))
from world import ALT, CLIENT_PANEL, CONTROL, FORMATTED, PASSWORD, PREEDIT, SHIFT, SURROUNDING, ROOT, Broken, GLib, World

FILES = os.environ["TRIAL_FILES"]
OFF = ["classicui", "virtualkeyboard", "notificationitem", "notifications", "cloudpinyin", "clipboard", "quickphrase",
       "unicode", "imselector", "xcb", "xim", "ibusfrontend", "fcitx4frontend", "wayland", "waylandim", "spell", "luaaddonloader", "imeapi"]
QUIET = "[Behavior]\nShowInputMethodInformation=False\n"
ALL = ["keyboard-us", "hangul", "pinyin", "chewing"]
points = bad = 0


def point(ok, what, seen=""):
    global points, bad
    points += 1
    bad += not ok
    print(f"{'as expected' if ok else 'NOT AS EXPECTED'}: {what}" + (f"  [{seen}]" if seen != "" else ""), flush=True)


def head(text):
    print(f"\n######## {text}", flush=True)


def keep(world):
    """The whole line, as it went, in a file; and the same on the page, one row a message."""
    with open(f"{FILES}/line-{world.name}.txt", "w") as f:
        for at, member, value in world.line:
            f.write(f"{at:9.1f} {member} {json.dumps(value, ensure_ascii=False)}\n")


def tell(world, since, title):
    print(f"-- {title}")
    last = None
    for _at, member, value in world.line[since:]:
        row = f"   {member} {json.dumps(value, ensure_ascii=False)}"
        if row != last:
            print(row[:420])
        last = row


def everything(world):
    """The same presses for each round of what the program can show by itself."""
    world.open_field()
    seen = {}
    for name, act in [
        ("Control-Space to another method", lambda: world.press(" ", CONTROL)),
        ("pinyin for the first time", lambda: world.controller("SetCurrentIM", GLib.Variant("(s)", ("pinyin",)))),
        ("Control-Shift-F, Traditional", lambda: world.press("F", CONTROL | SHIFT)),
        ("Control-period, punctuation", lambda: world.press(".", CONTROL)),
        ("Control-Alt-P, unfinished text elsewhere", lambda: world.press("P", CONTROL | ALT)),
        ("Control-Alt-Shift-C, cloud words", lambda: world.press("C", CONTROL | ALT | SHIFT)),
        ("a letter for Korean", lambda: (world.controller("SetCurrentIM", GLib.Variant("(s)", ("hangul",))), world.press("g"))),
        ("the plain keyboard's completion, Control-Alt-H", lambda: (world.controller("SetCurrentIM", GLib.Variant("(s)", ("keyboard-us",))), world.press("H", CONTROL | ALT))),
        ("Control-semicolon, copied texts", lambda: world.press(";", CONTROL)),
        ("Escape", lambda: world.press("Escape")),
        ("Control-Alt-Shift-U, characters by name", lambda: world.press("U", CONTROL | ALT | SHIFT)),
        ("Escape again", lambda: world.press("Escape")),
    ]:
        notes, line = len(world.notes), len(world.line)
        act()
        world.pump(0.4)
        said = [f"{n[3]}: {n[4]}" for n in world.notes[notes:]]
        shown = [v for _, m, v in world.line[line:] if m in ("UpdateAux", "UpdatePreeditText") and v[0]]
        rows = [v[1] for _, m, v in world.line[line:] if m == "SetLookupTable" and v[1]]
        seen[name] = (said, shown, rows)
        print(f"   {name}: notices {said or 'none'}; help lines {shown or 'none'}; rows {rows[-1][:4] if rows else 'none'}")
    return seen


def own_interface():
    head("1. As a distribution ships it, with nobody there to draw for it")
    world = World("shipped", ALL, panel=False)
    try:
        everything(world)
        world.pump(1)
        point(world.controller("CurrentUI")[0] == "classicui", "it uses its own interface", world.controller("CurrentUI")[0])
        point(len(world.tray) > 0, "it puts an item in the tray", len(world.tray))
        point(len(world.notes) >= 4, "it sends notifications", len(world.notes))
        first = [n for n in world.notes if len(n[5]) == 4]
        point(bool(first), "it asks a question at pinyin's first use", first[0][3] if first else "")
        for (kind, where, interface, member), n in sorted(world.sent().items()):
            print(f"   sent {n:4} {kind} to {where}: {interface}.{member}")
    finally:
        world.stop()

    head("2. As shipped, with our stand-in there to draw")
    world = World("shipped-panel", ALL)
    try:
        everything(world)
        point(world.controller("CurrentUI")[0] == "kimpanel", "it hands its interface over", world.controller("CurrentUI")[0])
        point(len(world.notes) >= 4, "it still sends notifications by itself", len(world.notes))
        print(f"   tray items: {len(world.tray)}")
        for (kind, where, interface, member), n in sorted(world.sent().items()):
            print(f"   sent {n:4} {kind} to {where}: {interface}.{member}")
        keep(world)
    finally:
        world.stop()

    head("3. The parts we would not ship turned off, our stand-in there to draw")
    world = World("ours", ALL, OFF, {"config": QUIET})
    try:
        seen = everything(world)
        point(world.controller("CurrentUI")[0] == "kimpanel", "it hands its interface over", world.controller("CurrentUI")[0])
        point(len(world.notes) == 0, "no notification", len(world.notes))
        point(len(world.tray) == 0, "no tray item", len(world.tray))
        point(seen["Control-Space to another method"][1] == [], "no words of its own at a switch", seen["Control-Space to another method"][1])
        point(seen["Control-semicolon, copied texts"][2] == [], "no list of copied texts")
        sent = world.sent()
        for (kind, where, interface, member), n in sorted(sent.items()):
            print(f"   sent {n:4} {kind} to {where}: {interface}.{member}")
        known = {("org.kde.impanel2", "org.kde.impanel"), ("org.freedesktop.DBus", "org.freedesktop.DBus"), ("org.freedesktop.DBus.Introspectable", "org.kde.impanel"),
                 ("org.kde.kimpanel.inputmethod", "everyone")}
        other = sorted({(i, w, m) for (_k, w, i, m) in sent if (i, w) not in known and w != "the client"})
        point(other == [], "it speaks to nobody but the bus, the panel and the field", other)
        print("   add-ons loaded:", sorted(re.findall(r"Loaded addon (\S+)", open(f"{world.dir}/engine.log").read())))
        open(f"{FILES}/engine-ours.log", "w").write(open(f"{world.dir}/engine.log").read())
        print("   its own log:")
        for row in open(f"{world.dir}/engine.log"):
            print("     |", re.sub(r"^\S+ \S+ ", "", row.rstrip())[:200])
        keep(world)
    finally:
        world.stop()


def korean():
    head("4. Korean, everything over the line")
    world = World("korean", ["keyboard-us", "hangul"], OFF, {"config": QUIET + "DefaultPageSize=9\n"})
    try:
        world.open_field()
        world.press(" ", CONTROL)
        at = len(world.line)
        taken = world.type("gksrmf")
        point(world.text == "한" and world.preedit[0] == "글", "gksrmf gives 한 finished and 글 unfinished", (world.text, world.preedit))
        point(all(t[0] for t in taken), "the engine takes each key")
        took = world.press(" ")[0]
        point(world.text == "한글 " and not took, "a space finishes 글 and goes on to the app", (world.text, took))
        order = [(m, v) for _, m, v in world.marks[-3:]]
        print("   the client is told, last:", order)
        tell(world, at, "over the line for 한글 and a space")
        point(not any(m == "ShowLookupTable" and v == (True,) for _, m, v in world.line), "no word list for plain Korean")
        world.type("gks")
        at = len(world.line)
        world.press("F9")
        tell(world, at, "over the line for the Hanja key after 한")
        rows, labels, pos = world.table[1], world.table[0], world.table[5]
        point(len(rows) == 9 and pos == 0, "nine Hanja, the first marked", (labels, rows, pos, "more:", world.table[4]))
        world.press("Tab")
        point(world.table[5] == 1, "Tab moves the mark", world.table[5])
        world.panel("LookupTablePageDown")
        point(world.table[1] != rows, "the panel turns the page", world.table[1])
        want, world.text = world.table[1][2], ""
        world.panel("SelectCandidate", GLib.Variant("(i)", (2,)))
        point(world.text == want.split(" ")[0] and want != "", "a press on the third row gives that word", (want, world.text))
        point(world.table[1] == [], "and the list goes", world.table[1])
        keep(world)
    finally:
        world.stop()


def pinyin():
    head("5. Simplified pinyin, everything over the line")
    config = {"config": QUIET, "conf/pinyin.conf": "PageSize=9\n[PrevCandidate]\n0=Up\n1=Shift+Tab\n[NextCandidate]\n0=Down\n1=Tab\n[PrevPage]\n0=minus\n1=Page_Up\n[NextPage]\n0=equal\n1=Page_Down\n"}
    world = World("pinyin", ["keyboard-us", "pinyin"], OFF, config)
    try:
        world.open_field()
        at = len(world.line)
        world.press(" ", CONTROL)
        tell(world, at, "over the line at Control-Space")
        at = len(world.line)
        world.type("nihao")
        point(world.table[1][0] == "你好", "nihao offers 你好 first", world.table[1])
        point(world.preedit[0] != "", "the app gets the unfinished text", world.preedit)
        tell(world, at, "over the line for nihao")
        labels, rows, attrs, back, more, pos, layout = world.table
        print("   labels", labels, "| attributes", attrs, "| back", back, "| more", more, "| marked", pos, "| layout", layout)
        world.press("Down")
        point(world.table[5] == 1 and world.table[1] == rows, "an arrow moves the mark within the page", world.table[5])
        for _ in range(len(rows) - 1):
            world.press("Down")
        point(world.table[1] != rows, "past the last row comes the next page", (world.table[5], world.table[1][:3]))
        world.panel("LookupTablePageUp")
        point(world.table[1] == rows, "the panel turns back")
        world.panel("SelectCandidate", GLib.Variant("(i)", (0,)))
        point(world.text == "你好", "a press on the first row gives it", world.text)
        world.text = ""
        world.type("zhongguo")
        want = world.table[1][1]
        world.press("2")
        print(f"   the key 2 chose {want!r}; the app has {world.text!r}, unfinished {world.preedit[0]!r}")
        point(want.startswith(world.text) or world.text.startswith(want) or world.preedit[0].startswith(want), "the number of a row chooses it")
        world.press("Escape")
        world.press("Escape")
        world.text = ""
        world.press("F", CONTROL | SHIFT)
        at = len(world.line)
        world.type("zhongguo")
        point(world.table[1][0] == "中國", "with Traditional on, the same keys offer 中國", world.table[1][:4])
        world.press(" ")
        point(world.text == "中國", "and give it", world.text)
        at = len(world.line)
        for row in ("/Fcitx/im", "/Fcitx/chttrans", "/Fcitx/punctuation"):
            world.panel("TriggerProperty", GLib.Variant("(s)", (row,)))
        tell(world, at, "over the line when the menu's rows are pressed")
        world.type("shi")
        at = len(world.line)
        world.press("`")
        tell(world, at, "over the line for the filter by strokes")
        world.press("Escape")
        world.press("Escape")
        world.type("ma")
        at = len(world.line)
        world.press("7", CONTROL)
        tell(world, at, "over the line for forgetting a word")
        kinds = {}
        for _, m, _v in world.line:
            kinds[m] = kinds.get(m, 0) + 1
        print("   kinds of message in the round:", kinds)
        keep(world)
    finally:
        world.stop()

    head("6. The same with a password field, and with a field of its own drawing")
    world = World("password", ["keyboard-us", "pinyin"], OFF, config)
    try:
        world.open_field(PREEDIT | FORMATTED | PASSWORD)
        world.press(" ", CONTROL)
        tables = world.table_count
        took = [t[0] for t in world.type("nihao")]
        shown = [v for _, m, v in world.line if m == "SetLookupTable" and v[1]]
        point(world.text == "nihao" and not any(took) and not shown, "a field marked as a password gets the letters, and no list", (world.text, world.table_count - tables))
    finally:
        world.stop()
    world = World("client-panel", ["keyboard-us", "pinyin"], OFF, config)
    try:
        world.open_field(PREEDIT | FORMATTED | CLIENT_PANEL)
        world.press(" ", CONTROL)
        world.type("nihao")
        drawn = [v for _, m, v in world.marks if m == "UpdateClientSideUI"]
        shown = [v for _, m, v in world.line if m == "SetLookupTable" and v[1]]
        point(bool(drawn) and not shown, "an app that asks to draw the list itself gets it, and our panel does not", (len(drawn), len(shown)))
        print("   what such an app gets:", json.dumps(drawn[-1] if drawn else None, ensure_ascii=False)[:400])
    finally:
        world.stop()


def zhuyin():
    head("7. Zhuyin, everything over the line")
    world = World("zhuyin", ["keyboard-us", "chewing"], OFF, {"config": QUIET, "conf/chewing.conf": "CandidateLayout=Vertical\nPageSize=9\n"})
    try:
        world.open_field()
        world.press(" ", CONTROL)
        at = len(world.line)
        world.type("su3cl3")
        point(world.preedit[0] == "你好", "su3cl3 gives 你好, unfinished", world.preedit)
        tell(world, at, "over the line for su3cl3")
        at = len(world.line)
        world.press("Down")
        tell(world, at, "over the line for the arrow down")
        point(world.table is not None and len(world.table[1]) > 1, "the arrow down opens the list", world.table[1] if world.table else "")
        labels, rows, attrs, back, more, pos, layout = world.table
        print("   labels", labels, "| back", back, "| more", more, "| marked", pos, "| layout", layout)
        world.press("Down")
        point(world.table[5] == 1, "an arrow moves the mark", world.table[5])
        world.panel("LookupTablePageDown")
        print("   after the panel turned the page:", world.table[1])
        want = world.table[1][0]
        world.panel("SelectCandidate", GLib.Variant("(i)", (0,)))
        point(want in world.preedit[0], "a press on a row puts that word in the unfinished text", (want, world.preedit))
        world.press("Escape")
        world.press("Escape")
        world.text = ""
        world.type("5j/ eji6")
        world.press("Return")
        point(world.text == "中國", "5j/ eji6 and Return give 中國", world.text)
        at = len(world.line)
        world.type("su3cl3")
        world.press("2", CONTROL)
        tell(world, at, "over the line when it learns a word (Control-2)")
        aux = [v for _, m, v in world.line[at:] if m == "SetLookupTable" and v[1] and v[0] == [""]]
        print("   its own words under the text:", aux)
        world.press("Escape")
        keep(world)
    finally:
        world.stop()


def figures():
    head("8. How long, and how much memory (a hosted runner's; not a person's computer)")
    print("   processor:", next((r.split(":")[1].strip() for r in open("/proc/cpuinfo") if r.startswith(("model name", "CPU part"))), "?"), "| processors:", os.cpu_count())
    words = {"hangul": ["dkssudgktpdy", "gksrmf", "rkatkgkqslek", "tkfkd"] * 5,
             "pinyin": ["nihao", "zhongguo", "xiexie", "women", "jintian", "tianqi", "henhao", "gongzuo", "xuexi", "pengyou", "beijing", "shanghai", "yiqi", "chifan", "dianhua"] * 2,
             "chewing": ["su3cl3", "5j/ eji6", "ji3g4", "ru/ 2k7"] * 5}

    def ms(values):
        v = sorted(values)
        return f"median {statistics.median(v):.2f} ms, 95 of 100 under {v[int(len(v) * 0.95)]:.2f}, slowest {v[-1]:.2f}, of {len(v)}" if v else "none"
    for method in ["keyboard-us", "hangul", "pinyin", "chewing"]:
        world = World(f"figures-{method}", ["keyboard-us"] + ([method] if method != "keyboard-us" else []), OFF, {"config": QUIET})
        try:
            world.open_field()
            empty = world.memory()
            base = []
            for _ in range(200):
                t = time.monotonic()
                world.controller("State")
                base.append((time.monotonic() - t) * 1000)
            print(f"\n   {method}: ready {world.ready_ms:.0f} ms after its start; an empty question and answer: {ms(base)}")
            if method == "keyboard-us":
                world.type("hello")
                print("     memory:", {k: round(v, 1) for k, v in world.memory().items()}, "MB")
                continue
            t = time.monotonic()
            world.press(" ", CONTROL)
            print(f"     the switch, the engine loaded for it: {(time.monotonic() - t) * 1000:.0f} ms (30 of them the trial's own wait)")
            print("     memory: before", {k: round(v, 1) for k, v in empty.items()}, "after the switch", {k: round(v, 1) for k, v in world.memory().items()}, "MB")
            first = world.press(words[method][0][0])
            print(f"     the first key: answer {first[1]:.2f} ms, list {first[2] and round(first[2], 2)} ms")
            world.press("Escape")
            answers, lists, commits = [], [], []
            for word in words[method]:
                for k in word:
                    _, a, l = world.press(k)
                    answers.append(a)
                    if l is not None and world.table[1]:
                        lists.append(l)
                t = time.monotonic()
                world.commit_at = None
                world.press(" " if method != "chewing" else "Return")
                if world.commit_at:
                    commits.append((world.commit_at - t) * 1000)
            print("     key to the answer:", ms(answers))
            print("     key to the new word list:", ms(lists))
            print("     the last key to the finished text:", ms(commits))
            if method == "pinyin":
                long = [world.press(k) for k in "jintiantianqihenhaowomenyiqiquchifanba"]
                print("     38 letters with no pause, key to the list:", ms([l for _, _, l in long if l is not None]))
                print("       offered:", world.table[1][0])
                world.press("Escape")
            print("     memory after the typing:", {k: round(v, 1) for k, v in world.memory().items()}, "MB")
            print("     the finished text begins:", world.text[:60])
            point(len(commits) == len(words[method]), "every word was finished", f"{len(commits)} of {len(words[method])}")
        finally:
            world.stop()


def wayland():
    """The way in the product would have: the compositor's own protocols, and no other front end."""
    head("9. A real app under a real compositor, the keys taken and given back over its own protocols")
    base = f"{os.environ['TRIAL_WORK']}/sway"
    shutil.rmtree(base, ignore_errors=True)
    os.makedirs(f"{base}/run", mode=0o700)
    with open(f"{base}/conf", "w") as f:
        f.write("output HEADLESS-1 resolution 1280x800 scale 1 bg #3b4252 solid_color\ndefault_border none\nxwayland disable\n")
    env = {k: v for k, v in os.environ.items() if k in ("PATH", "LANG", "HOME")}
    env.update(XDG_RUNTIME_DIR=f"{base}/run", WLR_BACKENDS="headless", WLR_LIBINPUT_NO_DEVICES="1", WLR_RENDERER="pixman", LANG="C.UTF-8")
    others = []

    def begin(args, log, **more):
        p = subprocess.Popen(args, env={**env, **more}, stdin=subprocess.DEVNULL, stdout=open(f"{base}/{log}", "w"), stderr=subprocess.STDOUT)
        others.append(p)
        return p
    front = [a for a in OFF if a not in ("wayland", "waylandim")] + ["dbusfrontend"]
    try:
        begin(["sway", "-c", f"{base}/conf"], "sway.log")
        for _ in range(100):
            found = [n for n in os.listdir(f"{base}/run") if re.fullmatch(r"wayland-\d+", n)]
            if found:
                break
            time.sleep(0.1)
        else:
            raise Broken("sway made no socket: " + open(f"{base}/sway.log").read()[-600:])
        display = f"{base}/run/{found[0]}"
        begin(["wtype", "-s", "2000000"], "held.log", WAYLAND_DISPLAY=display)
        time.sleep(0.5)

        def round_of(name, methods, off, panel, keys, stay=0.5):
            world = World(name, methods, off, {"config": QUIET}, panel=panel, env={"WAYLAND_DISPLAY": display, "WAYLAND_DEBUG": "client", "GTK_IM_MODULE": "fcitx"})
            out = f"{base}/{name}.typed"
            app = begin([f"{ROOT}/usr/bin/foot", "--", "sh", "-c", f"stty raw -echo; echo ready >&2; exec cat >{out}"], f"{name}.foot", WAYLAND_DISPLAY=display, LD_LIBRARY_PATH=f"{ROOT}/usr/lib64")
            try:
                for _ in range(100):
                    if os.path.exists(out):
                        break
                    world.pump(0.1)
                else:
                    raise Broken("foot never started: " + open(f"{base}/{name}.foot").read()[-600:])
                world.pump(1.5)
                typing = begin(["wtype"] + keys + ["-s", "1500"], f"{name}.wtype", WAYLAND_DISPLAY=display)
                world.pump_until(lambda: typing.poll() is not None, 60, "end of the typing")
                world.pump(stay)
                log = open(f"{world.dir}/engine.log", errors="replace").read()
                count = lambda word: len(re.findall(word, log))
                result = {"text": open(out, encoding="utf-8", errors="replace").read(), "surfaces": count(r"-> wl_compositor\S*\.create_surface"),
                          "popups": count(r"get_input_popup_surface"), "activated": count(r"zwp_input_method_v2\S*\.activate\("), "grabs": count(r"grab_keyboard"),
                          "given back": count(r"-> zwp_virtual_keyboard_v1\S*\.key\("), "commits": count(r"-> zwp_input_method_v2\S*\.commit_string\("), "notices": len(world.notes)}
                print(f"   {name}: {result}; sway says of it: {[r[-160:] for r in open(f'{base}/sway.log').read().splitlines()[-2:]]}")
                rows = [v[1] for _, m, v in world.line if m == "SetLookupTable" and v[1]]
                rect = [(m, v) for _, m, v in world.line if m.startswith(("SetSpot", "SetRelative", "UpdateSpot"))]
                print(f"      interface in use: {world.controller('CurrentUI')[0] or 'none'}; lists sent to the panel {len(rows)}; places sent {rect[-2:]}; notices {[n[4][:90] for n in world.notes]}; tray {len(world.tray)}")
                print(f"      loaded: {sorted(re.findall(r'Loaded addon (\S+)', log))}; memory {({k: round(v, 1) for k, v in world.memory().items()})} MB")
                print(f"      it asked the compositor for: {sorted(set(re.findall(r'-> wl_registry\S*[.]bind[(]\d+, .(\w+)', log)))}")
                keep(world)
                return result, rows
            finally:
                world.stop()
                app.terminate()
                app.wait()
        switch = ["-s", "300", "-M", "ctrl", "-k", "space", "-m", "ctrl", "-s", "700"]
        plain, _ = round_of("w-plain", ["keyboard-us"], front, True, ["-s", "300", "-d", "40", "hello there"])
        point(plain["text"] == "hello there" and plain["grabs"] > 0, "letters pass through it unchanged", plain["text"])
        ko, _ = round_of("w-korean", ["keyboard-us", "hangul"], front, True, switch + ["-d", "40", "gksrmf dkssud "])
        point(ko["text"] == "한글 안녕 ", "Korean in an app, each space after its word", ko["text"])
        zh, rows = round_of("w-pinyin", ["keyboard-us", "pinyin"], front, True, switch + ["-d", "40", "nihao", "-s", "300", "1", "-s", "200", "xiexie", "-s", "300", " "])
        point(zh["text"] == "你好谢谢", "Chinese in an app", zh["text"])
        point(bool(rows), "its lists come to the panel", len(rows))
        for r, name in ((ko, "Korean"), (zh, "Chinese")):
            point(r["surfaces"] == 0 and r["popups"] == 0, f"{name}: it makes no surface of its own", (r["surfaces"], r["popups"]))
        nobody, _ = round_of("w-nobody", ["keyboard-us", "pinyin"], front, False, switch + ["-d", "40", "nihao", "-s", "300", " "], 11)
        point(nobody["text"] == "你好" and nobody["surfaces"] == 0, "with no panel there it still types and draws nothing", (nobody["text"], nobody["surfaces"]))
        point(nobody["notices"] == 0, "and gives no advice about the desktop ten seconds in", nobody["notices"])
        own, _ = round_of("w-own", ["keyboard-us", "pinyin"], [a for a in front if a not in ("classicui", "notifications")], False, switch + ["-d", "40", "nihao", "-s", "300", " "], 11)
        point(own["surfaces"] > 0 and own["text"] == "你好", "the same count with its own interface on is not nought", (own["surfaces"], own["popups"]))
        point(own["notices"] > 0, "and with its notifications on the advice comes", own["notices"])
    finally:
        for p in reversed(others):
            if p.poll() is None:
                p.terminate()
                p.wait()


ROUNDS = {f.__name__: f for f in (own_interface, korean, pinyin, zhuyin, figures, wayland)}
broken = 0
for name in sys.argv[1:] or ROUNDS:
    try:
        ROUNDS[name]()
    except Exception as e:
        broken += 1
        print(f"BROKEN {name}: {e}")
        traceback.print_exc()
        if os.environ.get("TRIAL_STOP") == "1":
            break
print(f"\nEND: {points} points, {bad} not as expected, {broken} rounds broken")
sys.exit(9 if broken else 1 if bad else 0)
