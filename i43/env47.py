"""T507 (Terminal from a clean install) and T3128 (environments changed with Terminal beside)."""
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
    return [str(n[0]) for n in nodes(p, TERM) if re.fullmatch(r"terminal-screen-[0-9a-f]+", str(n[0]))]


def term(tag):
    look(p, tag, TERM)
    t = [w["title"] for w in wins(p, TERM, read=False)]
    say(tag, "Terminal title bar:", t)
    return t, texts(p, TERM)


def run_in_shell(cmd, pause=4):
    d.type(cmd + "\n") if False else p.type(cmd + "\n")
    time.sleep(pause)


def before_developer_mode():
    launch(p, "terminal", TERM, settle=10)
    term("t507-no-developer-mode")
    d.key("ctrl+shift+q")
    time.sleep(3)


def t507():
    dev(p)
    launch(p, "terminal", TERM, settle=12)
    t, x = term("t507-first-open")
    say("shells on first open:", screens())
    verdict("T507 first open with an environment: a shell without a press", bool(screens()))
    if not screens():
        tap(p, TERM, lambda n: str(n[0]).startswith("terminal-new-"), "new shell", 60)
        time.sleep(10)
        term("t507-after-new-shell")
    verdict("T507 a shell opens in the environment", bool(screens()), shells=screens())
    p.sh("rm -f ~/files/Projects/from-env; true", check=False)
    run_in_shell("echo $PPID $$ > from-env; grep ^ID= /etc/os-release >> from-env; cat /run/.containerenv 2>/dev/null | head -2 >> from-env; MARK=kept42")
    say("from the shell (read on the computer):", p.sh("cat ~/files/Projects/from-env 2>&1; grep ^ID= /etc/os-release", check=False))
    term("t507-typed")
    d.key("ctrl+shift+w")
    time.sleep(4)
    say("after close:", brief(p))
    launch(p, "terminal", TERM, settle=10)
    run_in_shell("echo $MARK $$ > again")
    got = p.sh("cat ~/files/Projects/again 2>&1", check=False)
    term("t507-reopened")
    verdict("T507 the same session after the window closes", "kept42" in got, got=got)


def change(tag, what, new_word=None, gone_word=None):
    """WHAT changes an environment; Terminal is watched without being touched, then by its menu."""
    what()
    time.sleep(6)
    t, x = term(tag + "-beside")
    said = " | ".join(str(v) for v in t + x)
    if new_word:
        verdict(f"T3128 {tag}: title or window shows it without coming back", new_word in said, title=t, says=x[:30])
    if gone_word:
        verdict(f"T3128 {tag}: window no longer shows it without coming back", gone_word not in said, title=t, says=x[:30])


def all_texts():
    p.ui()
    return [str(n[2]) for tree in list(p.u["trees"].values()) + [p.u["shell"]] for n in tree if n[2]]


def menu_of_terminal(tag, new_word=None, gone_word=None):
    w = wins(p, TERM)[-1]
    n = find(p, TERM, byid("terminal-hosts")) or find(p, TERM, lambda n: str(n[0]).startswith("terminal-hosts"))
    if not n:
        ids(p, TERM)
        return verdict(f"{tag}: the switcher button is there", False)
    before = all_texts()
    d.click(*at(p, TERM, n, w))
    time.sleep(2.5)
    p.shot(tag + "-menu")
    after = all_texts()
    got = [t for t in after if t not in before or after.count(t) > before.count(t)]
    say(tag, "menu:", got[:50])
    d.key("esc")
    time.sleep(1.5)
    said = " | ".join(got)
    if not got:
        return verdict(f"{tag}: the switcher menu opened (script)", False)
    if new_word:
        verdict(f"T3128 {tag}: the switcher menu shows it", new_word in said, menu=got[:30])
    if gone_word:
        verdict(f"T3128 {tag}: the switcher menu no longer shows it", gone_word not in said, menu=got[:30])
    term(tag + "-after-menu")


def rename(new):
    front(p, SETTINGS)
    tap(p, SETTINGS, byid(ENVS + "-rename"), "rename")
    p.wait_node(ENVS + "-name")
    p.press(ENVS + "-name")
    d.key("ctrl+a")
    p.type(new)
    time.sleep(0.5)
    p.press(ENVS + "-edit-confirm")
    p.until("the dialog closed", lambda u: not p.node(ENVS + "-name"), 40)


def create(name):
    front(p, SETTINGS)
    p.to_list()
    p.add_environment(name, ["Projects"])


def env_id(name):
    return p.envs()[name]["id"]


def t3128():
    front(p, SETTINGS)
    p.open_environment(env_id("Development"))
    move(p, TERM, 1100)
    move(p, SETTINGS, 5)
    say("placed:", brief(p))
    shells = screens()
    for i, new in enumerate(("Orchard", "Harbor"), 1):
        change(f"rename{i}", lambda n=new: rename(n), new_word=new)
        menu_of_terminal(f"rename{i}", new_word=new)
        verdict(f"T3128 rename{i}: the open shell stays", screens() == shells, before=shells, after=screens())
    change("create", lambda: create("Second"), new_word=None)
    menu_of_terminal("create", new_word="Second")
    sec = env_id("Second")
    say("env list:", p.envs())
    change("start", lambda: p.sh(f"{RE} run {sec} -- true 2>&1", check=False, timeout=900))
    say("env list:", p.envs())
    menu_of_terminal("start")
    change("stop", lambda: say(p.sh(f"{RE} stop {sec} 2>&1", check=False)))
    say("env list:", p.envs())
    menu_of_terminal("stop")
    change("remove", lambda: say(p.sh(f"{RE} remove {sec} 2>&1", check=False)), gone_word="Second")
    menu_of_terminal("remove", gone_word="Second")


def picker():
    """No session at all: the window shows the picker. Changes made elsewhere while it is in sight."""
    front(p, TERM)
    for i in range(4):
        if not screens():
            break
        tap(p, TERM, lambda n: re.fullmatch(r"terminal-screen-[0-9a-f]+", str(n[0])), "shell")
        p.type("exit\n")
        time.sleep(5)
        term(f"exited-{i}")
        if find(p, TERM, byid("terminal-refresh")):
            tap(p, TERM, byid("terminal-refresh"), "refresh")
            time.sleep(5)
    t, x = term("picker")
    if not wins(p, TERM):
        launch(p, "terminal", TERM, settle=10)
        t, x = term("picker-again")
    move(p, TERM, 1100)
    front(p, SETTINGS)
    p.to_list()
    p.open_environment(env_id("Harbor"))
    change("picker-rename", lambda: rename("Meadow"), new_word="Meadow")
    front(p, TERM)
    time.sleep(5)
    t, x = term("picker-rename-back")
    verdict("T3128 picker: the new name after a press into Terminal", any("Meadow" in str(v) for v in x + t), says=x)
    change("picker-create", lambda: create("Third"), new_word="Third")
    front(p, TERM)
    time.sleep(5)
    term("picker-create-back")
    third = env_id("Third")
    change("picker-start", lambda: p.sh(f"{RE} run {third} -- true 2>&1", check=False, timeout=900))
    change("picker-stop", lambda: say(p.sh(f"{RE} stop {third} 2>&1", check=False)))
    change("picker-remove", lambda: say(p.sh(f"{RE} remove {third} 2>&1", check=False)), gone_word="Third")
    front(p, TERM)
    time.sleep(5)
    term("picker-remove-back")


for name, fn in (("before developer mode", before_developer_mode), ("t507", t507), ("t3128", t3128), ("picker", picker)):
    part(p, name, fn)
summary()
