"""Image 43: T3128 (an environment renamed with Terminal beside) and T3064 (an editor installed and removed with its page open)."""
import os
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from h import *  # noqa: E402,F401,F403

d = D  # noqa: F821
p = boot(d)


def rename(new):
    tap(p, SETTINGS, byid(ENVS + "-rename"), "rename")
    p.wait_node(ENVS + "-name")
    p.press(ENVS + "-name")
    d.key("ctrl+a")
    p.type(new)
    time.sleep(0.5)
    p.press(ENVS + "-edit-confirm")
    p.until("the dialog closed", lambda u: not p.node(ENVS + "-name"), 40)
    time.sleep(3)
    p.ui()


def terminal(tag):
    got = texts(p, TERM)
    titles = [w["title"] for w in wins(p, TERM, read=False)]
    p.shot(tag)
    say(tag, "Terminal titles", titles, "says", got)
    return got, titles


def front(app):
    w = wins(p, app)[-1]
    if not w["focused"]:
        p.dock(app)
        time.sleep(1.5)


def env_setup():
    p.open_settings()
    p.developer_mode_on()
    p.area("environments")
    p.wait_node(ENVS + "-new")
    say("environments:", list(p.envs()))
    p.sh(f"{RE} run {p.envs()['Development']['id']} -- true 2>&1", check=False, timeout=900)


def t3128():
    p.open_environment(p.envs()["Development"]["id"])
    launch(p, "terminal", TERM, settle=12)
    say("windows:", brief(p))
    # A shell is open while the name changes: reading the names again must not close it.
    tap(p, TERM, lambda n: str(n[0]).startswith("terminal-new-"), "new shell", 60)
    time.sleep(8)
    terminal("term-start")
    shells = lambda: sorted(str(n[0]) for n in nodes(p, TERM) if str(n[0]).startswith("terminal-screen"))
    first = shells()
    say("shells at the start:", first)
    # Side by side: Terminal by its title bar to the right, Settings to the left.
    w = wins(p, TERM)[-1]
    drag(p, w["x"] + w["width"] / 2, w["y"] + 14, 1270 - w["width"] / 2, w["y"] + 14)
    front(SETTINGS)
    w = wins(p, SETTINGS)[-1]
    drag(p, w["x"] + w["width"] / 2, w["y"] + 14, 10 + w["width"] / 2, w["y"] + 14)
    say("placed:", brief(p))
    old = "Development"
    for i, new in enumerate(("Orchard", "Harbor"), 1):
        front(SETTINGS)
        rename(new)
        time.sleep(5)
        say("renamed", old, "to", new, "-> envs", list(p.envs()))
        away, ta = terminal(f"rename{i}-beside")
        # Not promised before T3127: recorded only.
        say("beside, before coming back, shows the new name:", any(new in str(x) for x in away + ta))
        front(TERM)
        time.sleep(6)
        back, tb = terminal(f"rename{i}-back")
        verdict(f"T3128 part 1, round {i}: the new name after coming back to Terminal", any(new in str(x) for x in back + tb), says=back, titles=tb)
        verdict(f"T3128 part 1, round {i}: ... and the open shell is still there", first and shells() == first, before=first, after=shells())
        p.sh(f"flatpak kill {TERM}; true", check=False)
        time.sleep(3)
        launch(p, "terminal", TERM, settle=10)
        again, tc = terminal(f"rename{i}-restart")
        verdict(f"T3128 round {i}: ... after a restart of Terminal", any(new in str(x) for x in again + tc), says=again, titles=tc)
        old = new


APPS = (("com.visualstudio.code", "Visual Studio Code", "visual studio code"), ("dev.zed.Zed", "Zed", "zed"))


def store_node(test, seconds=20):
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        n = find(p, STORE, test)
        if n:
            return n
        time.sleep(1)
    return None


def store_open(name, term):
    if not wins(p, STORE):
        launch(p, "software", STORE, settle=8)
        p.until("catalog", lambda u: len(p.texts("Store")) > 30, 240)
    front(STORE)
    tap(p, STORE, bytext("Discover"), "discover")
    n = find(p, STORE, lambda n: (n[0] or "").endswith("-search") or n[1] in ("searchbox", "textbox", "textinput"))
    d.click(*at(p, STORE, n))
    time.sleep(1)
    d.key("ctrl+a")
    p.type(term)
    time.sleep(6)
    row = lambda n: str(n[2]) == name and n[3][0] > 190 and n[3][1] > 60
    if not store_node(row, 60):
        say("no row", name, texts(p, STORE)[:60])
        p.shot("no-row")
        raise LookupError(name)
    tap(p, STORE, row, "row")
    time.sleep(3)
    say("page:", [n[2] for n in nodes(p, STORE) if n[1] == "button"])


def store_install(tag):
    tap(p, STORE, bytext("Install", "button"), "install")
    time.sleep(4)
    p.shot(tag + "-install-pressed")
    say("after Install:", texts(p, STORE)[-25:])
    end = time.monotonic() + 600
    while time.monotonic() < end:
        time.sleep(5)
        b = [str(n[2]) for n in nodes(p, STORE) if n[1] == "button"] if p.ui() else []
        if any(x in ("Open", "Remove…", "Remove") for x in b):
            say("installed:", b)
            return True
    p.shot(tag + "-not-installed")
    return False


def store_remove(tag):
    tap(p, STORE, lambda n: n[1] == "button" and str(n[2]).startswith("Remove"), "remove")
    time.sleep(2)
    p.shot(tag + "-remove-confirm")
    p.ui()
    got = [n for n in nodes(p, STORE) if n[1] == "button" and str(n[2]) in ("Remove", "Remove App")]
    if got:
        d.click(*at(p, STORE, got[-1]))
    time.sleep(15)
    p.shot(tag + "-removed")
    say("after Remove:", texts(p, STORE)[-25:])


def switch_on_page(app):
    p.ui()
    return bool(p.node(f"{ENVS}-{app}"))


def t3064():
    envs = p.envs()
    eid = next(iter(envs.values()))["id"]
    p.open_settings()
    p.open_environment(eid)
    say("page before:", p.texts()[-14:])
    p.shot("page-before")
    for rnd, (app, name, term) in enumerate((APPS[0], APPS[1], APPS[0]), 1):
        tag = f"r{rnd}-{app.split('.')[-1]}"
        store_open(name, term)
        ok = store_install(tag)
        say("flatpak:", p.sh("flatpak list --app --columns=application,version,origin", check=False))
        if not verdict(f"{tag}: Software installed it (script)", ok):
            continue
        time.sleep(3)
        behind = switch_on_page(app)
        p.shot(tag + "-with-software-in-front")
        front(SETTINGS)
        time.sleep(3)
        now = switch_on_page(app)
        p.shot(tag + "-settings-back")
        verdict(f"T3064 {tag}: installed, its switch is on the open page without restarting Settings", now, while_behind=behind, page=p.texts()[-14:])
        front(STORE)
        store_remove(tag)
        gone_flatpak = app not in p.sh("flatpak list --app --columns=application", check=False)
        behind = switch_on_page(app)
        front(SETTINGS)
        time.sleep(3)
        now = switch_on_page(app)
        p.shot(tag + "-settings-after-remove")
        verdict(f"T3064 {tag}: removed, its switch is gone from the open page", gone_flatpak and not now, removed=gone_flatpak, while_behind=behind, page=p.texts()[-14:])


for name, fn in (("env setup", env_setup),) + {"t3064.py": (("t3064", t3064),), "t3128.py": (("t3128", t3128),)}[WHICH]:
    part(p, name, fn)
summary()
