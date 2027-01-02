"""Software: Remove while all apps are updated (T3144), Install after Remove (T3051), a failed install tried again (T3094)."""
import os
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from h import *  # noqa: E402,F401,F403

d = D  # noqa: F821
p = boot(d)
NAME, TERM_, ID = "Calculator", "calculator", None
CALL = "varlinkctl call $XDG_RUNTIME_DIR/rouge-apps/apps com.rougeos.Apps.UpdateAll '{}'"


def root(cmd):
    return d.call("root", cmd)["out"].strip()


def now_():
    return root("date +%s")


def journal(since, n=120):
    return root(f"journalctl -o short-precise --since=@{since} --no-pager | grep -E 'rouge-apps' | grep -v probe.py | cut -c1-300 | tail -{n}")


def button(word):
    p.ui()
    return next((n for n in nodes(p, STORE) if n[3] and n[1] == "button" and str(n[2]).startswith(word)), None)


def say_page(tag):
    p.ui()
    p.shot(tag)
    say(tag, "page:", texts(p, STORE)[-30:])


def open_page():
    launch(p, "software", STORE, settle=8)
    p.until("catalog", lambda u: len(p.texts("Store")) > 30, 240)
    tap(p, STORE, bytext("Discover"), "discover")
    n = find(p, STORE, lambda n: (n[0] or "").endswith("-search") or n[1] in ("searchbox", "textbox", "textinput"))
    d.click(*at(p, STORE, n))
    time.sleep(1)
    p.type(TERM_)
    time.sleep(8)
    tap(p, STORE, lambda n: str(n[2]) == NAME and n[3][0] > 190 and n[3][1] > 60, "row", 60)
    time.sleep(6)
    say_page("page")


def wait_for(word, seconds=600):
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        n = button(word)
        if n:
            return n
        time.sleep(3)
    return None


def install_offered():
    """Where the page has no Install after a removal (T3051), Reload brings it back so that the rest can go on."""
    if not button("Install") and not button("Remove"):
        b = button("Reload")
        say("no Install and no Remove; pressing Reload:", bool(b))
        if b:
            d.click(*at(p, STORE, b))
            wait_for("Install", 60)


def installed():
    if not button("Remove"):
        install_offered()
        d.click(*at(p, STORE, wait_for("Install", 30)))
        wait_for("Remove")


def failed_then_again():
    for n in (1, 2):
        install_offered()
        root("nmcli networking off")
        time.sleep(3)
        since = now_()
        d.click(*at(p, STORE, wait_for("Install", 30)))
        time.sleep(12)
        say_page(f"failed-{n}")
        again = button("Try Again")
        say("apps lines:\n" + journal(since, 20))
        verdict(f"T3094 a failed install says so and offers Try Again ({n})", bool(again))
        root("nmcli networking on")
        time.sleep(15)
        b = again or button("Install")
        d.click(*at(p, STORE, b))
        done = wait_for("Remove")
        say_page(f"again-{n}")
        verdict(f"T3094 the next try installs ({n})", bool(done))
        if n == 1:
            remove_once("first-remove")


def remove_once(tag):
    installed()
    d.click(*at(p, STORE, button("Remove")))
    time.sleep(4)
    p.ui()
    sure = [n for n in nodes(p, STORE) if n[3] and n[1] == "button" and str(n[2]) in ("Remove", "Remove App")]
    say_page(tag + "-asks")
    if not sure:
        verdict(f"{tag}: Remove asks", False)
        return
    d.click(*at(p, STORE, sure[-1]))
    back = wait_for("Install", 90)
    time.sleep(5)
    say_page(tag + "-after")
    verdict(f"T3051 {tag}: Install is offered after Remove, on the page reached by search, without Reload", bool(back and button("Install")))


def during_update():
    installed()
    say("the call, once:", p.sh(CALL + " 2>&1; true", check=False))
    since = now_()
    # Updates of all apps one after another for as long as the presses last.
    p.sh(f"systemd-run --user --quiet --collect --unit=i43-updates sh -c 'for i in $(seq 400); do {CALL.replace(chr(39), chr(34))} >/dev/null 2>&1; sleep 0.1; done'")
    asked = []
    for n in range(1, 11):
        time.sleep(1 + (n % 5) * 0.17)
        at_ = now_()
        d.click(*at(p, STORE, button("Remove")))
        time.sleep(4)
        p.ui()
        sure = [x for x in nodes(p, STORE) if x[3] and x[1] == "button" and str(x[2]) in ("Remove", "Remove App")]
        asked.append(bool(sure))
        p.shot(f"during-{n:02d}")
        say("press", n, "asked", bool(sure), "lines of those seconds:\n" + journal(at_, 12))
        if sure:
            d.key("esc")
            time.sleep(2)
        else:
            say("page without a question:", texts(p, STORE)[-30:])
    p.sh("systemctl --user stop i43-updates", check=False)
    verdict("T3144 each press on Remove asks while all apps are updated", all(asked), asked=asked)
    say("apps journal of the presses:\n" + journal(since, 200))


open_page()
part(p, "failed then again", failed_then_again)
part(p, "remove during update", during_update)
part(p, "last remove", lambda: (installed(), remove_once("last-remove")))
summary()
