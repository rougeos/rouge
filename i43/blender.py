"""Image 43: Blender, and Stremio if time, from Flatport in Software (T3093). Runs unchanged on image 44 but for the pin."""
import json
import os
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from h import *  # noqa: E402,F401,F403

d = D  # noqa: F821
p = boot(d)
BEGAN = time.monotonic()


def root(cmd):
    return d.call("root", cmd)["out"].strip()


def journal(since):
    return root(f"journalctl -o short-precise --since=@{since} --no-pager | grep -E 'rouge-apps' | grep -v probe.py | cut -c1-400 | tail -80")


def now_():
    return root("date +%s")


def page_state():
    p.ui()
    t = [str(x) for x in p.texts("Store")]
    keys = ("Cancel", "Install", "Open", "Remov", "ownload", "nstall", "%", "Waiting", "ailed", "ouldn", "Canceled", "GB", "MB", "Getting", "Check", "Prepar")
    return [x for x in t if len(x) < 160 and any(k in x for k in keys)]


def disk():
    say("disk:", p.sh("df -h ~ / /var 2>&1 | tail -3", check=False))


def parts(tag):
    say(tag, "installed apps:", p.sh("flatpak list --app --columns=application,version,origin,installation,size", check=False))
    say(tag, "shared parts:", p.sh("flatpak list --runtime --columns=application,branch,origin,installation,size", check=False))


def shared():
    out = p.sh("flatpak list --runtime --columns=application,branch,origin,installation", check=False)
    return {tuple(line.split()) for line in out.splitlines() if line.strip()}


def app(name, term, appid, shortname):
    if not wins(p, STORE):
        launch(p, "software", STORE, settle=8)
        p.until("catalog", lambda u: len(p.texts("Store")) > 30, 240)
    elif not wins(p, STORE)[-1]["focused"]:
        p.dock(STORE)
    tap(p, STORE, bytext("Discover"), "discover")
    n = find(p, STORE, lambda n: (n[0] or "").endswith("-search") or n[1] in ("searchbox", "textbox", "textinput"))
    d.click(*at(p, STORE, n))
    time.sleep(1)
    d.key("ctrl+a")
    p.type(term)
    time.sleep(8)
    p.shot(shortname + "-search")
    tap(p, STORE, lambda n: str(n[2]) == name and n[3][0] > 190 and n[3][1] > 60, "row " + name, 60)
    time.sleep(6)
    p.shot(shortname + "-page")
    say(shortname, "page says:", texts(p, STORE))
    src = find(p, STORE, lambda n: n[1] in ("button", "combobox", "popupbutton") and str(n[2]) in ("Flatport", "Flathub"))
    say(shortname, "source control:", src and src[:5])
    if src and str(src[2]) != "Flatport":
        d.click(*at(p, STORE, src))
        time.sleep(1.5)
        tap(p, STORE, lambda n: "Flatport" in str(n[2]), "flatport in the source menu")
        time.sleep(4)
    say(shortname, "remote-info:", p.sh(f"flatpak remote-info flatport {appid} 2>&1 | head -20", check=False, timeout=200))
    disk()
    since = now_()
    had = shared()
    t0 = time.monotonic()
    tap(p, STORE, bytext("Install", "button"), "install", 60)
    seen, last = [], None
    done = failed = False
    while time.monotonic() - t0 < 15 * 60:
        s = page_state()
        if s != last:
            stamp = round(time.monotonic() - t0, 1)
            seen.append((stamp, s))
            say(shortname, "t+", stamp, "Software shows", s[:14])
            p.shot(f"{shortname}-step{len(seen):02d}")
            last = s
        words = [str(n[2]) for n in nodes(p, STORE) if n[1] == "button" and n[2]]
        if any(w == "Open" or w.startswith("Remove") for w in words):
            done = True
            break
        busy = "Cancel" in words or any(str(x).startswith(("Installing", "Downloading", "Waiting")) for x in s)
        if not busy and time.monotonic() - t0 > 20:
            failed = True
            break
        time.sleep(2)
    took = round(time.monotonic() - t0, 1)
    p.shot(shortname + "-install-end")
    say(shortname, "end after", took, "s; page:", texts(p, STORE))
    say(shortname, "apps service lines:\n" + journal(since))
    parts(shortname)
    disk()
    verdict(f"{shortname}: installs from Flatport", done, seconds=took, failed=failed, last=last)
    if shortname == "stremio" and done:
        new = sorted(shared() - had)
        again = [r for r in new if any(r[:2] == o[:2] for o in had)]
        verdict("stremio: five shared parts fetched, all from Flatport, none from Flathub", len(new) == 5 and all(r[2] == "flatport" for r in new), new=new)
        verdict("stremio: no second copy of a part the computer has (GL.default 26.08)", not again, again=again, had=sorted(had))
    if not done:
        return
    say(shortname, "info:", p.sh(f"flatpak info {appid} 2>&1", check=False))
    before = {w["id"] for w in wins(p)}
    t0 = time.monotonic()
    b = find(p, STORE, bytext("Open", "button"))
    if b:
        d.click(*at(p, STORE, b))
    else:
        say(shortname, "no Open on the page; by the launcher")
        d.key("meta_l+spc")
        time.sleep(1.2)
        p.type(name.lower())
        time.sleep(1.5)
        d.key("ret")
    new, asked = [], False
    while time.monotonic() - t0 < 120:
        p.ui()
        card = [n for n in p.u["shell"] if (n[0] or "").startswith("question-")]
        if card and not asked:
            p.shot(shortname + "-question")
            say(shortname, "first dialog:", [(n[0], n[1], n[2]) for n in card if n[2]])
            button = next((n for n in card if n[1] == "button" and str(n[2]).strip("\u2068\u2069") == "Open"), None)
            if button:
                asked = True
                time.sleep(2)
                x, y, w, h = button[3]
                d.click(x + w / 2, y + h / 2)
        new = [w for w in p.u["windows"] if w["id"] not in before]
        if new:
            break
        time.sleep(3)
    say(shortname, "window after", round(time.monotonic() - t0, 1), "s, question asked:", asked, "windows:", brief(p))
    p.shot(shortname + "-window-first")
    time.sleep(30)
    p.shot(shortname + "-window-30s")
    say(shortname, "windows 30 s on:", brief(p), "running:", p.sh("flatpak ps --columns=application", check=False))
    say(shortname, "its journal:", p.sh(f"journalctl --user -o cat --since=-4min | grep -i -E '{shortname}|{appid}' | cut -c1-250 | tail -25", check=False))
    verdict(f"{shortname}: a window appears (drawing is judged by the picture)", bool(new), asked=asked)
    say(shortname, "kill:", p.sh(f"flatpak kill {appid} 2>&1; true", check=False))
    time.sleep(5)
    p.ui()
    if not wins(p, STORE, read=False)[-1]["focused"]:
        p.dock(STORE)
    b = find(p, STORE, lambda n: n[1] == "button" and str(n[2]).startswith("Remove"))
    if not b:
        say(shortname, "no Remove on the page:", texts(p, STORE))
        return verdict(f"{shortname}: Remove is offered", False)
    since = now_()
    pressed = 0
    got = []
    for pressed in (1, 2, 3):
        b = find(p, STORE, lambda n: n[1] == "button" and str(n[2]).startswith("Remove"))
        say(shortname, "press", pressed, "on", b and b[:5], brief(p), "job lines so far:", journal(since)[-300:])
        d.click(*at(p, STORE, b))
        time.sleep(5)
        p.shot(f"{shortname}-remove-press{pressed}")
        p.ui()
        got = [n for n in nodes(p, STORE) if n[1] == "button" and str(n[2]) in ("Remove", "Remove App")]
        if got:
            break
        say(shortname, "press", pressed, "on Remove brought no question:", texts(p, STORE)[-15:])
    verdict(f"{shortname}: the first press on Remove asks", bool(got) and pressed == 1, presses=pressed, asked=bool(got))
    if got:
        d.click(*at(p, STORE, got[-1]))
    end = time.monotonic() + 120
    while time.monotonic() < end and appid in p.sh("flatpak list --app --columns=application", check=False):
        time.sleep(5)
    time.sleep(8)
    p.shot(shortname + "-removed")
    say(shortname, "after Remove:", texts(p, STORE)[-20:])
    say(shortname, "apps service lines at Remove:\n" + journal(since))
    parts(shortname + " after Remove")
    disk()
    verdict(f"{shortname}: removed", appid not in p.sh("flatpak list --app --columns=application", check=False))


part(p, "stremio", lambda: app("Stremio", "stremio", "com.stremio.Stremio", "stremio"))
if time.monotonic() - BEGAN < 12 * 60:
    part(p, "blender", lambda: app("Blender", "blender", "org.blender.Blender", "blender"))
summary()
