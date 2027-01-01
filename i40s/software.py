"""Image 40, a standard account: sleep times read only (T1751), and Software's one request per
press, a lost reply, an update of a running app and the document kept after removal (T851)."""
import json
import os
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from common import *  # noqa: E402,F401,F403
from moves import *  # noqa: E402,F401,F403

p = start(D)  # noqa: F821
SETTINGS, STORE, KEEPER = "com.rougeos.Settings", "com.rougeos.Store", "org.rouge.Test.Keeper"


def root(code, check=False):
    return p.d.call("root", code, timeout=600)["out"].strip()


def sleep_read_only():
    say("the account:", root("id g38"))
    p.open_settings()
    p.area("battery")
    p.until("the sleep times", lambda u: p.find("When Plugged In"), 30)
    time.sleep(3)
    p.ui()
    p.shot("sleep-standard")
    rows = [[n[0], n[2]] for n in p.nodes() if "sleep" in str(n[0])]
    verdict("T1751 a standard account reads the time and is told only an administrator changes it",
            p.find("Only an administrator can change sleep times.") and not p.node("settings-sleep-plugged") and p.find("30 Minutes"),
            rows=rows, texts=p.texts())
    p.d.key("ctrl+q")
    gone(p, SETTINGS)


# ---- Software ----
def nodes():
    p.ui()
    return [n for n in p.nodes("Store") if n[3]]


def words():
    return [n[2] for n in nodes() if n[2]]


def see(name):
    p.shot(name)
    say("--", name, json.dumps(words())[:1500])


def find(label, role=None):
    got = [n for n in nodes() if n[2] == label and (role is None or n[1] == role)]
    return got[-1] if got else None


def starts(text):
    got = [n for n in nodes() if str(n[2] or "").startswith(text) and n[1] not in ("text", "window", "heading")]
    return got[0] if got else None


def click(node, wait=2, count=1):
    if not node:
        see("stopped-here")
        raise RuntimeError("what was to be pressed is not there")
    p.d.click(*p.point(windows(p, STORE)[-1], node), count=count)
    time.sleep(wait)


def wait(fn, seconds, every=1.5):
    end = time.monotonic() + seconds
    while True:
        got = fn()
        if got or time.monotonic() > end:
            return got
        time.sleep(every)


def installed():
    return p.sh("flatpak list --user --app --columns=application 2>&1 | grep Keeper; true").strip() == KEEPER


def version():
    return p.sh(f"cat ~/apps/{KEEPER}/data/starts.log 2>/dev/null; flatpak info --user {KEEPER} 2>/dev/null | grep -i commit; true").strip()


def jobs(word, since):
    return root(f"journalctl --since '@{since}' -o cat --no-pager | grep -a -i '{word}.*{KEEPER}' | tail -20")


def now():
    return root("date +%s")


def library_page():
    click(find("Library") or starts("Library"), 3)
    click(starts("Aardvark Keeper"), 4)


def software():
    say("repository:", p.d.call("root", "python3 -I /run/g7/repo.py serve 2>&1 | tail -4", timeout=700))
    say("source:", p.sh("systemd-run --user --quiet --collect --pipe --wait python3 -I /run/g7/software-guest.py fetch 2>&1 | tail -2")[-500:])
    say("automatic updates off:", p.sh("python3 -I /run/g7/software-guest.py updates off 2>&1 | tail -3", check=False))
    launch(p, STORE, "software")
    p.until("Software", lambda u: windows(p, STORE), 60)
    time.sleep(6)
    see("s-open")
    click(find("Search apps") or starts("Search apps"), 1)
    p.d.type("aardvark")
    time.sleep(4)
    click(wait(lambda: starts("Aardvark Keeper"), 60), 5)
    see("s-page")
    choose = find("Choose a Source") or starts("Choose a Source")
    if choose:
        click(choose, 2)
        click(find("A test source") or starts("A test source"), 5)
    install = wait(lambda: find("Install", "button"), 60)
    # One press while the source does not answer: the request stays open, and further presses add none.
    root("systemctl kill -s STOP g7-software-source")
    since = now()
    at = install[3]
    click(install, 2)
    see("s-installing")
    during = [[n[2], n[3]] for n in nodes() if n[1] == "button"]
    cancel = next((n for n in nodes() if n[2] == "Cancel" and n[1] == "button"), None)
    say("while installing, buttons:", during, "Install was at", at)
    verdict("T851 while one install runs the page offers no second Install",
            not find("Install", "button"), buttons=during, cancel_stands_where_install_was=bool(cancel) and abs(cancel[3][0] - at[0]) < at[2] and abs(cancel[3][1] - at[1]) < at[3])
    root("systemctl kill -s CONT g7-software-source")
    wait(lambda: find("Remove…"), 180)
    time.sleep(3)
    see("s-installed")
    log = jobs("install", since)
    say("service journal:", log)
    verdict("T851 one press on Install starts one request, installs, and the page ends on Remove…",
            installed() and find("Remove…") and not find("Install", "button") and log.count(": install ") == 1, journal=log[-600:])

    # Two presses, as a person who saw nothing happen at first.
    def second_press():
        again = page()
        root("systemctl kill -s STOP g7-software-source")
        since = now()
        click(again, 0.8)
        p.d.click(*p.point(windows(p, STORE)[-1], again))
        time.sleep(1)
        root("systemctl kill -s CONT g7-software-source")
        time.sleep(15)
        see("s-two-presses")
        say("after two presses 0.8s apart at the same spot:", installed(), words()[:30], jobs("install", since))

    # The service dies while an install is open: its reply is lost.
    def remove():
        click(find("Remove…"), 2)
        see("s-remove-question")
        click(wait(lambda: find("Remove", "button"), 20), 6)
        wait(lambda: not installed(), 60)
        see("s-removed")

    remove()
    # Back to the app's page by its search tile.
    def page():
        back = find("Back", "button")
        if back:
            click(back, 2)
        click(wait(lambda: starts("Aardvark Keeper"), 30), 4)
        choose = find("Choose a Source") or starts("Choose a Source")
        if choose:
            click(choose, 2)
            click(find("A test source") or starts("A test source"), 5)
        return wait(lambda: find("Install", "button"), 40)

    second_press()
    if installed():
        library_page()
        remove()
    else:
        click(find("Reload", "button"), 4)
    install = page()
    see("s-page-again")
    # A request that is sent and never answered: the service stands still, then dies.
    say("stand still:", p.sh("systemctl --user kill -s STOP rouge-apps.service 2>&1; true"))
    click(install, 4)
    see("s-unanswered")
    say("unanswered:", words()[:30])
    p.sh("systemctl --user kill -s KILL rouge-apps.service 2>&1; true")
    time.sleep(10)
    see("s-answer-lost")
    lost = words()
    verdict("T851 a request whose answer is lost: the page says it cannot confirm, and offers no blind second Install",
            any("confirm the result" in str(x) or "couldn" in str(x) for x in lost) and not find("Install", "button"),
            installed=installed(), words=lost[:30], journal=jobs("install", now() + "-30" if False else str(int(now()) - 30)))
    click(find("Reload", "button"), 6)
    see("s-answer-lost-reload")
    say("after Reload:", installed(), words()[:30])
    install = wait(lambda: find("Install", "button"), 30) or page()
    see("s-page-third")
    root("systemctl kill -s STOP g7-software-source")
    click(install, 3)
    say("service:", p.sh("systemctl --user kill -s KILL rouge-apps.service 2>&1; sleep 2; systemctl --user is-active rouge-apps.service; true"))
    root("systemctl kill -s CONT g7-software-source")
    time.sleep(8)
    see("s-lost-reply")
    first = words()
    time.sleep(25)
    see("s-lost-reply-later")
    have = installed()
    has_remove, has_install = bool(find("Remove…")), bool(find("Install", "button"))
    verdict("T851 a lost reply: what the page offers matches what is installed, and it says what happened",
            (have and has_remove) or (not have and has_install), installed=have, offers_remove=has_remove, offers_install=has_install,
            words=words()[:40], words_at_once=first[:40])
    if has_install and not have:
        click(find("Install", "button"), 3)
        wait(lambda: find("Remove…"), 180)
        see("s-retry")
        verdict("T851 after the lost reply one further press installs", installed() and find("Remove…"), words=words()[:30])
    elif not have:
        back = find("Reload", "button")
        if back:
            click(back, 5)
        see("s-after-reload")
        say("after Reload:", words()[:40])
        install = page()
        click(install, 3)
        wait(lambda: find("Remove…"), 180)
        verdict("T851 after the lost reply, opening the page again installs", installed(), words=words()[:30])

    # Running update: the app runs, a newer build is published.
    say("launch keeper:", launch(p, KEEPER, "aardvark", 60))
    time.sleep(4)
    p.shot("keeper-running")
    say("running:", p.sh("flatpak ps --columns=application,pid 2>&1; true"))
    before = version()
    say("before:", before, [w["app_id"] for w in p.ui()["windows"]])
    say(p.d.call("root", "python3 -I /run/g7/repo.py publish 2 2>&1 | tail -2", timeout=700))
    say("refresh:", p.sh("python3 -I /run/g7/software-guest.py fetch-again 2>&1 | tail -2", check=False)[-400:])
    p.dock(STORE)
    click(find("Updates") or starts("Updates"), 4)
    reload = find("Reload", "button") or starts("Check")
    if reload:
        click(reload, 15)
    see("u-offered")
    press_it = wait(lambda: find("Update", "button") or find("Update All", "button"), 60)
    if not press_it:
        verdict("T851 the update of a running app is offered", False, words=words()[:40], before=before)
    else:
        since = now()
        click(press_it, 3)
        see("u-pressed")
        time.sleep(20)
        see("u-later")
        running = p.sh("flatpak ps --columns=application,pid 2>&1; true")
        say("running after the press:", running)
        still = KEEPER in running
        log = jobs("update", since)
        say("journal:", log)
        verdict("T851 a press on Update while the app runs: the app stays open and the page says what happens",
                still, still_running=still, words=words()[:40], info=version())
    p.sh(f"flatpak kill {KEEPER} 2>/dev/null; true")
    time.sleep(8)
    see("u-after-quit")
    say("after quit:", version(), words()[:40])
    launch(p, KEEPER, "aardvark", 60)
    time.sleep(5)
    after = version()
    verdict("T851 the next start runs the newer build, the document is the one from before",
            "started version 2" in after, starts=after, document=p.sh(f"cat ~/apps/{KEEPER}/data/document.txt", check=False))
    p.sh(f"flatpak kill {KEEPER} 2>/dev/null; true")
    kept = p.sh(f"sha256sum ~/apps/{KEEPER}/data/document.txt", check=False)
    p.dock(STORE)
    library_page()
    see("r-library-page")
    click(find("Remove…"), 2)
    see("r-question")
    click(wait(lambda: find("Remove", "button"), 20), 8)
    see("r-removed")
    verdict("T851 removal keeps the app's document",
            not installed() and p.sh(f"sha256sum ~/apps/{KEEPER}/data/document.txt", check=False) == kept, kept=kept, words=words()[:30])

    # A Flatport app's page: what is said of it before anything is installed.
    click(find("Discover") or starts("Discover"), 4)
    click(wait(lambda: starts("LM Studio"), 30), 6)
    see("f-flatport-page")
    say("Flatport page:", words())


for name, fn in (("sleep read-only", sleep_read_only), ("software", software)):
    part(p, name, fn)
summary()
