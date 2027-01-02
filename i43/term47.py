"""Terminal: T3156 (closing by steps), T3158 (keys between panes and tabs), T3162 (shares kept), T3163 (double press)."""
import os
import re
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from l47 import *  # noqa: E402,F401,F403

d = D  # noqa: F821
p = boot(d)


def screens():
    p.ui()
    return sorted(((str(n[0])[16:], n[3]) for n in nodes(p, TERM) if re.fullmatch(r"terminal-screen-[0-9a-f]+", str(n[0])) and n[3]), key=lambda s: (s[1][0], s[1][1]))


def sizes():
    return [(round(b[0]), round(b[1]), round(b[2]), round(b[3])) for _, b in screens()]


def tabs():
    p.ui()
    return [(n[0], n[2], n[4]) for n in nodes(p, TERM) if n[1] == "tab"]


def who(tag=""):
    """The pane that has the keyboard says its letter, through the disk."""
    p.sh("rm -f ~/files/Projects/who", check=False)
    p.type("echo $P > /home/g38/files/Projects/who\n")
    time.sleep(2.5)
    got = p.sh("cat ~/files/Projects/who 2>/dev/null", check=False).strip()
    say("who", tag, repr(got))
    return got


def mark(letter):
    p.type(f"P={letter}; clear; echo pane {letter}\n")
    time.sleep(1.5)


def state(tag):
    look(p, tag, TERM, 30)
    say(tag, "panes:", len(screens()), sizes(), "tabs:", [t[1] for t in tabs()])


def new_shell_if_none():
    if not screens():
        tap(p, TERM, lambda n: str(n[0]).startswith("terminal-new-"), "new shell", 60)
        time.sleep(8)


def press(i):
    tap(p, TERM, byid(i), i)
    time.sleep(6)


def build():
    """Tab 1: panes a (left), b over c (right). Tab 2: d. Tab 3: e."""
    mark("a")
    press("terminal-split-right")
    mark("b")
    press("terminal-split-below")
    mark("c")
    d.key(NEWTAB)
    time.sleep(6)
    mark("d")
    d.key(NEWTAB)
    time.sleep(6)
    mark("e")
    state("built")


def tab_to(i):
    t = [n for n in nodes(p, TERM) if n[1] == "tab" and n[3]]
    d.click(*at(p, TERM, t[i]))
    time.sleep(1.5)
    p.ui()


def menus(tag):
    p.ui()
    got = [(n[2], n[3]) for n in p.u["shell"] if str(n[0]).startswith("menu-bar-app-menu-") and n[3]]
    for i, (title, b) in enumerate(got):
        x, y, w, h = b
        d.click(x + w / 2, y + h / 2)
        time.sleep(1.5)
        p.shot(f"{tag}-menu-{i}")
        p.ui()
        say(tag, "menu", title, [(n[2], "off" if "disabled" in (n[4] or []) else "") for n in p.u["shell"] if n[1].startswith("menuitem") and n[3] and n[3][1] >= 26 and not str(n[0]).startswith("dock")])
        d.key("esc")
        time.sleep(0.6)


def control_keys():
    """As the machine starts: a PC keyboard, Control is the shortcut key."""
    global NEWTAB
    NEWTAB = "ctrl+shift+t"
    launch(p, "terminal", TERM, settle=15)
    look(p, "first-ever-open", TERM, 30)
    verdict("T507 the first open ever, Developer Mode on: a shell without a press", bool(screens()), says=texts(p, TERM)[:20])
    new_shell_if_none()
    menus("control")
    mark("a")
    d.key("ctrl+shift+t")
    time.sleep(7)
    mark("b")
    state("control-two-tabs")
    verdict("Control chosen: Control-Shift-T opens a tab", len(tabs()) == 2, tabs=tabs())
    p.sh("rm -f ~/files/Projects/w", check=False)
    p.type("echo one two")
    d.key("ctrl+w")
    p.type("ok > /home/g38/files/Projects/w\n")
    time.sleep(2)
    got = p.sh("cat ~/files/Projects/w 2>&1", check=False).strip()
    verdict("Control chosen: Control-W is the shell's (erases a word), nothing closes", got == "one ok" and len(tabs()) == 2, got=got, tabs=len(tabs()))
    d.key("ctrl+shift+w")
    time.sleep(4)
    verdict("T3156 Control chosen: Control-Shift-W closes the window with two tabs", not wins(p, TERM), windows=brief(p))
    launch(p, "terminal", TERM, settle=10)
    state("control-reopened")


def command_keys():
    global NEWTAB
    NEWTAB = "meta_l+t"
    look(p, "before-command-chosen", TERM)
    keys_mode(p, "command")
    look(p, "after-command-chosen", TERM)
    say("journal after the change:", p.sh("journalctl --user -b --no-pager | grep -i -E 'terminal|shortcut|segfault|panic|core' | tail -25", check=False))
    if not wins(p, TERM):
        verdict("Terminal stays open when the shortcut key changes", False, windows=brief(p))
        launch(p, "terminal", TERM, settle=10)
    front(p, TERM)
    # Down to one tab with one pane.
    for _ in range(6):
        if len(screens()) <= 1 and len(tabs()) <= 1:
            break
        d.key("meta_l+w")
        time.sleep(3)
    state("command-start")
    menus("command")
    front(p, TERM)
    new_shell_if_none()
    build()


def arrows():
    front(p, TERM)
    tab_to(0)
    tap(p, TERM, lambda n: str(n[0]).startswith("terminal-screen-"), "first pane")
    first = who("press on the first pane of tab 1")
    seen = []
    for k in ("meta_l+right", "meta_l+down", "meta_l+up", "meta_l+left", "meta_l+left", "meta_l+right", "meta_l+right", "meta_l+right", "meta_l+right", "meta_l+right"):
        d.key(k)
        time.sleep(2)
        seen.append((k, who(k), len(screens())))
    say("Command-arrows walk from", first, seen)
    p.shot("arrows-end")
    tab_to(0)
    walk = []
    for k in ("meta_l+shift+right", "meta_l+shift+right", "meta_l+shift+right", "meta_l+shift+left", "meta_l+shift+left", "meta_l+shift+left"):
        d.key(k)
        time.sleep(2)
        walk.append((k, who(k), len(screens())))
    say("Command-Shift-arrows:", walk)
    letters = [w[1] for w in walk]
    verdict("T3158 Command-Shift-arrows go round the tabs with the keyboard in the shell",
            [w[2] for w in walk] == [1, 1, 3, 1, 1, 3] and all(letters), walk=walk)


def sep_nodes():
    p.ui()
    return [n for n in nodes(p, TERM) if n[1] in ("separator", "splitter") and n[3]]


def widths():
    got = {}
    for _, b in screens():
        got[round(b[0])] = round(b[2])
    return [got[x] for x in sorted(got)]


def share():
    w = widths()
    return [round(x / sum(w), 3) for x in w]


def sep_xy(i=0):
    s = sorted(sep_nodes(), key=lambda n: n[3][0])
    say("separators:", [(n[0], n[2], n[3], n[4]) for n in s])
    return at(p, TERM, s[i])


def resize(dx, tag):
    front(p, TERM)
    w = wins(p, TERM)[-1]
    before = w["width"]
    for off in (1, -2, 3, -5, 6):
        x, y = w["x"] + w["width"] + off, w["y"] + w["height"] * 0.75
        drag(p, x, y, x + dx, y)
        time.sleep(1.5)
        w = wins(p, TERM)[-1]
        if w["width"] != before:
            break
    p.shot(tag)
    say(tag, "window width", before, "->", w["width"], "panes", widths(), share())
    return w["width"] != before


def shares():
    front(p, TERM)
    tab_to(0)
    move(p, TERM, 40)
    say("two columns:", widths(), share())
    x, y = sep_xy()
    drag(p, x, y, x - 160, y)
    time.sleep(1.5)
    want = share()
    p.shot("dragged")
    say("after dragging the divider:", widths(), want)
    ok = resize(350, "wider")
    verdict("T3162 wider window keeps the shares", ok and max(abs(a - b) for a, b in zip(share(), want)) < 0.02, want=want, got=share(), widths=widths())
    ok = resize(-520, "narrower")
    verdict("T3162 narrower window keeps the shares", ok and max(abs(a - b) for a, b in zip(share(), want)) < 0.03, want=want, got=share(), widths=widths())
    resize(250, "wider-again")
    verdict("T3162 back wider: the shares again", max(abs(a - b) for a, b in zip(share(), want)) < 0.02, want=want, got=share())
    d.key("meta_l+q")
    time.sleep(5)
    launch(p, "terminal", TERM, settle=12)
    state("reopened-dragged")
    verdict("T3162 reopened: the shares again", len(share()) == 2 and max(abs(a - b) for a, b in zip(share(), want)) < 0.02, want=want, got=share())
    x, y = sep_xy()
    d.click(x, y, count=2)
    time.sleep(2)
    w = widths()
    p.shot("double-click")
    verdict("T3163 double click evens the two sides", len(w) == 2 and abs(w[0] - w[1]) <= 2, widths=w)
    resize(200, "evened-wider")
    w = widths()
    verdict("T3163 evened, then wider: still even", abs(w[0] - w[1]) <= 2, widths=w)
    d.key("meta_l+q")
    time.sleep(5)
    launch(p, "terminal", TERM, settle=12)
    state("reopened-evened")
    w = widths()
    verdict("T3163 reopened: still even", len(w) == 2 and abs(w[0] - w[1]) <= 2, widths=w)
    press("terminal-split-right")
    mark("f")
    say("three columns:", widths(), share())
    x, y = sep_xy(0)
    drag(p, x, y, x - 80, y)
    time.sleep(1.5)
    before = widths()
    x, y = sep_xy(1)
    d.click(x, y, count=2)
    time.sleep(2)
    after = widths()
    p.shot("three-double")
    verdict("T3163 three columns: the two beside the pressed divider even, the third stays",
            len(after) == 3 and abs(after[1] - after[2]) <= 2 and abs(after[0] - before[0]) <= 2, before=before, after=after)


def closing():
    front(p, TERM)
    tab_to(0)
    state("before-closing")
    log = []
    p.sh("rm -f ~/files/Projects/who", check=False)
    for i in range(1, 10):
        if not wins(p, TERM):
            break
        d.key("meta_l+w")
        time.sleep(4)
        if not wins(p, TERM):
            log.append((i, "window closed"))
            break
        p.shot(f"close-{i}")
        log.append((i, "panes", len(screens()), "tabs", len(tabs()), "keyboard in", who(f"after close {i}")))
        say("close", log[-1])
    say("Command-W steps:", log)
    verdict("T3156 Command-W ends by closing the window", not wins(p, TERM), steps=log)
    launch(p, "terminal", TERM, settle=10)
    state("after-closing-all")
    d.key("meta_l+w")
    time.sleep(3)
    verdict("T3156 Command-W with no tab (picker) closes the window", not wins(p, TERM), windows=brief(p))
    launch(p, "terminal", TERM, settle=10)
    new_shell_if_none()
    press("terminal-split-right")
    d.key(NEWTAB)
    time.sleep(6)
    d.key("meta_l+shift+w")
    time.sleep(4)
    verdict("T3156 Command-Shift-W closes the whole window at once", not wins(p, TERM), windows=brief(p))
    launch(p, "terminal", TERM, settle=10)
    state("after-shift-w")


def setup():
    dev(p)
    quit_(p, SETTINGS)


NEWTAB = "ctrl+shift+t"
for name, fn in (("setup", setup), ("control keys", control_keys), ("command keys", command_keys), ("arrows", arrows), ("shares", shares), ("closing", closing)):
    part(p, name, fn)
summary()
