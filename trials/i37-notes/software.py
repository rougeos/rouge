"""Installed Software: install with one press, Library, start, update while it runs, remove while it
runs with its document open."""
import json, time
from box import say, HERE

STORE = "com.rougeos.Store"
APP = "org.rouge.Test.Keeper"


def run(m):
    u = m.user
    data = lambda: m.run(f"for f in $(find /home/{u} -name document.txt -o -name starts.log 2>/dev/null); do echo \"== $f\"; head -8 $f; done")[1].strip()
    inst = lambda: m.run(f"{m.mgr} env FLATPAK_USER_DIR=/home/{u}/config/flatpak flatpak list --user --app --columns=application,version,active 2>&1 | grep Keeper; true")[1].strip() or "not installed"
    procs = lambda: m.run(f"echo n=$(pgrep -u {m.uid} -f 'rouge-gfx-client shm' | wc -l); ls -l /proc/$(pgrep -u {m.uid} -f 'rouge-gfx-client shm' | tail -1)/fd 2>/dev/null | grep -o '[^ ]*document.txt.*'")[1].split("\n")
    for name in ("flatpak-repo.sh", "software-guest.py", "repo.py"):
        m.push(f"{HERE}/{name}", f"/run/i37/{name}")
    rc, out = m.run("python3 -I /run/i37/repo.py serve 2>&1 | tail -4", 600)
    say("repository:", rc, out.strip()[-300:])
    rc, out = m.run(f"{m.mgr} systemd-run --user --quiet --collect --pipe --wait python3 -I /run/i37/software-guest.py fetch 2>&1 | tail -2", 300)
    say("source fetched:", rc, out.strip()[-500:])

    def nodes():
        return [n for n in m.tree(STORE) if n["bounds"]]

    def words(limit=2500):
        return json.dumps([n["label"] or n.get("head") for n in nodes() if n["label"] or n.get("head")])[:limit]

    def find(label, role=None):
        got = [n for n in nodes() if (n["label"] == label or n.get("head") == label) and (role is None or n["role"] == role)]
        return got[-1] if got else None

    def starts(text):
        got = [n for n in nodes() if (n["label"] or "").startswith(text) and n["role"] not in ("text", "window", "heading")]
        return got[0] if got else None

    def press(node, wait=2):
        if not node:
            see("stopped-here")
            raise SystemExit("what was to be pressed is not there (stopped-here.png)")
        m.click(*m.center(STORE, node))
        time.sleep(wait)

    def see(name):
        m.shot(name)
        say(f"-- {name}: {words()}")

    w = m.launch(STORE, "software")
    say("Software window", json.dumps(w))
    time.sleep(3)
    see("s0-open")
    search = m.node(STORE, "software-search") or find("Search apps")
    press(search, 1)
    m.type("aardvark")
    time.sleep(4)
    see("s1-search")
    tile = m.wait(lambda: starts("Aardvark Keeper"), 60, 2)
    say("tile:", json.dumps(tile))
    press(tile, 5)
    see("s2-page")
    choose = find("Choose a Source") or starts("Choose a Source")
    if choose:
        say("the page asks for a source first (the image's first source is out of reach here); choosing ours by two presses")
        press(choose, 2)
        see("s2b-sources")
        option = find("A test source") or starts("A test source")
        press(option, 5)
        see("s2c-chosen")
    install = m.wait(lambda: find("Install", "button"), 45, 2)
    if not install:
        see("s2d-no-install")
        say("no Install button 45 s after choosing the source; pressing Reload, as the page says")
        press(find("Reload", "button"), 8)
        see("s2e-reloaded")
        install = m.wait(lambda: find("Install", "button"), 30, 2)
    say("Install button:", json.dumps(install), "| before:", inst())
    press(install, 1)
    t = time.time()
    m.wait(lambda: find("Remove…"), 180, 2)
    say(f"STEP5 one press on Install; Remove… seen {find('Remove…') is not None} after {time.time() - t:.0f} s; installed:", inst())
    jobs = m.run("journalctl -b --no-pager -o cat | grep -E '(install|update|remove) org.rouge.Test.Keeper' | tail -5")[1]
    say("service said:", jobs.strip()[-500:])
    see("s3-installed")
    say("apps service in the journal:", m.run(f"journalctl -b --no-pager -o cat _UID={m.uid} | grep -iE 'rouge-apps|room|space' | tail -8")[1].strip()[-1500:])
    say("room:", m.run(f"df -h /home/{u} | tail -1")[1].strip())
    if inst() == "not installed":
        say("STEP5 NOT installed; stopping here")
        return

    press(find("Library"), 3)
    see("s4-library")
    say("STEP5 Library lists it:", bool(starts("Aardvark Keeper")))

    m.key("w", "ctrl")
    m.gone(STORE)
    m.key("spc", "meta_l")
    time.sleep(1)
    m.type("aardvark")
    time.sleep(2)
    m.shot("s5-launcher")
    m.key("ret")
    m.wait(lambda: m.window(APP), 12)
    time.sleep(3)
    m.shot("s6-first-start")
    if not m.window(APP):
        say("no window yet; the question at a first start is on the screen (s6-first-start.png): pressing Open")
        m.click(784, 476)
        m.wait(lambda: m.window(APP), 30)
        time.sleep(3)
        m.shot("s6b-opened")
    say("STEP5 start from the launcher: window", json.dumps(m.window(APP)), "| windows", json.dumps([[x["app"], x["title"]] for x in m.windows()]))
    say("processes/open document:", procs())
    say(data())

    # Update while it runs.
    rc, out = m.run("python3 -I /run/i37/repo.py publish 2 2>&1 | tail -3", 300)
    say("newer build published:", rc, out.strip())
    m.launch(STORE, "software")
    press(find("Library"), 3)
    reload = find("Reload", "button")
    if reload:
        press(reload, 6)
    see("s7-library-reloaded")
    press(starts("Aardvark Keeper"), 6)
    see("s8-page-after-publish")
    update = m.wait(lambda: find("Update", "button"), 30, 3)
    say("Update offered after Reload and opening the page:", bool(update), "| installed:", inst())
    if not update:
        rc, out = m.run(f"{m.mgr} systemd-run --user --quiet --collect --pipe --wait python3 -I /run/i37/software-guest.py fetch 2>&1 | tail -1", 300)
        say("(the test asks the apps service to fetch the source again, as the service's daily look would):", rc, out.strip()[-200:])
        time.sleep(8)
        see("s9-after-fetch")
        update = m.wait(lambda: find("Update", "button"), 30, 3)
        say("Update offered now:", bool(update), "| installed:", inst())
    if update:
        press(update, 2)
        confirm = find("Close and Update")
        say("a question before updating:", bool(confirm))
        if confirm:
            press(confirm, 2)
        m.wait(lambda: not find("Update", "button") and "2." in inst(), 120, 3)
        time.sleep(5)
    see("s10-updated")
    say("STEP5 updated while running: installed", inst(), "| still running:", procs(), "| window:", bool(m.window(APP)))

    # Remove while it runs with its document open.
    remove = m.wait(lambda: find("Remove…", "button"), 30, 2)
    press(remove, 2)
    see("s11-remove-asked")
    press(find("Remove", "button"), 2)
    m.wait(lambda: inst() == "not installed", 90, 3)
    time.sleep(5)
    see("s12-removed")
    say("STEP5 removed: installed:", inst(), "| process:", procs(), "| window still there:", bool(m.window(APP)))
    m.shot("s13-desktop-after")
    say("document after removal:\n" + data())
    press(find("Library"), 3)
    see("s14-library-after")
    say("Library still lists it:", bool(starts("Aardvark Keeper")))
    press(find("Updates"), 3)
    see("s15-updates")
