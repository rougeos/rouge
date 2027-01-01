"""integrity.py's steps for a web link from a sandboxed app (T2055, D255), recorded as G46 from G7's machine."""
import contextlib
import json
import os
import re
import shlex
import time

__all__ = ["g46_links"]

from integrity_lib import *  # noqa: E402,F401,F403

APP = "org.rouge.Test.Wayland"
# Not A: integrity.py gives every module its arguments under that name.
FIRST, SECOND = "org.example.BrowserA", "org.example.BrowserB"
LINK = "https://example.invalid/t2055/{}?a=1&b=%20x#part"
REFUSED = "error org.freedesktop.portal.Error.NotAllowed"
NO_WEB = [["OpenURI", "mailto:someone@example.invalid"], ["OpenURI", "file:///.flatpak-info"],
          ["OpenURI", "HTTPS://example.invalid/upper"], ["OpenFile", "/.flatpak-info"], ["OpenDirectory", "/.flatpak-info"],
          ["OpenDirectory", "/usr"], ["OpenURI", "file:///usr/"], ["OpenURI", "javascript:alert(1)"], ["OpenURI", "data:text/plain,x"],
          ["OpenURI", "blob:https://example.invalid/1"], ["OpenURI", "about:blank"], ["OpenURI", "tel:+10000000000"],
          ["OpenURI", "rouge-settings://defaults"], ["OpenURI", "com.rougeos.files://x"], ["OpenURI", "T2597-app://x"], ["OpenURI", "t2597_app://x"]]
# Two apps of the tests' that declare one kind of link of their own (flatpak-repo.sh).
LINK_A, LINK_B = "org.rouge.Test.LinkA", "org.rouge.Test.LinkB"
APP_LINK = "t2597-app://back/{}?code=a%20b&s=1#f"

title46 = "A sandboxed app opens a web link in the person's browser, only right after a press in it"
crit46 = ("os/tests/integrity_links.py and links-guest.py, in the signed-in user's second session: the tests' Flatpak app asks "
          "org.freedesktop.portal.OpenURI from inside its sandbox, with two stand-in browsers in the person's apps and presses on the "
          "machine's pointer. With no press: the request is answered 1 and nothing starts. Right after a press in the app's window: "
          "answered 0, one browser starts with exactly that address, a token and no sandbox of the app's. A second link from the same "
          "press, one more than 10 s after its press, and one after a press in another program's window: answered 1, nothing starts. "
          "3 s after a press, with the person's choice saved: the chosen browser. A mail address, file:, javascript:, data:, blob:, "
          "about: and tel: addresses, the system's own names, a kind in capitals or with _, HTTPS:// in capitals, OpenFile and "
          "OpenDirectory: NotAllowed, nothing starts, and the same press still opens a web link. "
          "SchemeSupported says yes for https and no for mailto. A caller that asks and ends at once, as the runtime's "
          "xdg-open does (a stand-in in the sandbox that leaves the bus once the request is taken): with no press "
          "nothing starts; right after a press the browser gets the link, with a token; two such callers after one "
          "press start one browser; after 200 that leave without a press the front end holds no request, no more "
          "descriptors than before and less than 16 MiB more memory, and the next link after a press opens. After a press, "
          "200 requests each closed as soon as it is taken: nothing opens. A caller that leaves without waiting for "
          "its reply may be gone before the portal can know who it is, and is then given nothing: after a press it "
          "opens one browser with that address or none, the front end holds no request afterwards, and the next link "
          "after a press opens. With the "
          "stand-in in the desktop's place and answers held back: a web link's request stays when its caller ends, an "
          "app's own link's goes with it, and a caller that stays can close its request. With no browser: answered 1, nothing hangs. An app's own kind of "
          "link (D473, T2597), declared by two more of the tests' Flatpak apps: the apps service names both with source, "
          "installation and entry, none for mailto, and SchemeSupported says no for it; with the desktop as built the link is answered 1 and neither app gets it. With a stand-in in the "
          "desktop's place (links-guest.py, until T2596): nothing while two declare it; with one, the link of an asker that is the "
          "person's choice for web links reaches that app as it was written, and of one that is not, nothing")


def free_point(rect, other, inset=20):
    """A place well inside RECT and clear of OTHER, both [x, y, width, height], or None."""
    x, y, w, h = rect
    ox, oy, ow, oh = other
    across = (x + w / 2, x + inset, x + w - inset)
    down = (y + h / 2, y + h - inset, y + inset + 30)
    for px, py in ((px, py) for px in across for py in down):
        if not (ox - 5 <= px <= ox + ow + 5 and oy - 5 <= py <= oy + oh + 5):
            return px, py
    return None


def opened_is(opened, browser, link):
    """One start, of BROWSER, with exactly LINK, a token, and outside the app's sandbox."""
    if browser is None:
        return opened == []
    return (len(opened) == 1 and len(opened[0]) == 5 and opened[0][:4] == [browser, link, "yes", "no"]
            and APP not in opened[0][4])


def declared(answer):
    """Links' answer, with each installation that has the form of one said as that: what it is, no test can know."""
    parameters = json.loads(json.dumps(answer.get("parameters", {})))
    for app in parameters.get("apps", []):
        if re.fullmatch(r"[0-9a-f]+-[0-9a-f]+", str(app.get("installation"))):
            app["installation"] = "one"
    return parameters


def claimant(app):
    """What Links says of one of the two apps, as flatpak-repo.sh makes them and the account installs them."""
    return {"id": app, "name_missing": "not-given", "source": "rouge-test", "place": "account", "installation": "one",
            "entries": [app]}


def own_links(guest, press_in, row, checks, ev):
    """The rows for an app's own kind of link (T2597)."""
    def say(name, held, seen):
        checks[name] = held
        ev.append(f"{name}: {json.dumps(seen)}")

    def reaches(name, links, answer, given):
        """The app asks for the link right after a press: the portal's answer, and what each app has been given."""
        time.sleep(1)
        press_in("app", "other")
        row(name, [["OpenURI", links]], [answer])
        time.sleep(3)
        got = guest("got")
        say(f"{name}: what arrived", got == given, got)

    say("two apps that declare one kind are installed", guest("claimers", "2")["installed"] == [LINK_A, LINK_B], [LINK_A, LINK_B])
    both = guest("declare", "t2597-app")
    say("the apps service names both, each with its source, installation and entry",
        declared(both) == {"scheme": "t2597-app", "kind": "app", "apps": [claimant(LINK_A), claimant(LINK_B)]}, both)
    row("SchemeSupported says no for a kind that an installed app declares", [["SchemeSupported", "t2597-app"]], ["no"])
    mail = guest("declare", "mailto")
    say("the apps service names no app for a kind of the system's own", declared(mail) == {"scheme": "mailto", "kind": "system", "apps": []}, mail)
    nothing = {LINK_A: [], LINK_B: []}
    reaches("with the desktop as built, an app's own link is answered 1", APP_LINK.format(1), "response 1", nothing)
    guest("stand", "on")
    guest("choose", APP)
    reaches("a browser's link, while two apps declare the kind: nothing", APP_LINK.format(2), "response 1", nothing)
    say("one of the two is removed", guest("claimers", "1")["installed"] == [LINK_A], [LINK_A])
    reaches("a browser's link reaches the app that declares it", APP_LINK.format(3), "response 0", {LINK_A: [APP_LINK.format(3)]})
    guest("choose", FIRST)
    reaches("the same link from an app that is no browser does not", APP_LINK.format(4), "response 1", {LINK_A: [APP_LINK.format(3)]})

    # What outlives its caller and what does not (T2812): the stand-in holds these answers back.
    def held(name, asked, answers, requests):
        row(name, asked, answers)
        time.sleep(2)
        front = guest("front")
        say(f"{name}: the front end holds {requests}", front["requests"] == requests, front)

    held("a web link's request stays when its caller has ended", [["Leave", "https://example.invalid/hold/web"]], ["left"], 1)
    held("an app's own link's request goes with its caller", [["Leave", "t2597-app://hold/own"]], ["left"], 1)
    held("a caller that stays can close its request", [["Close", "https://example.invalid/hold/closed"]], ["closed"], 1)
    guest("stand", "off")
    guest("claimers", "0")
    guest("choose", SECOND)


def g46_links(v, qsock, user, checks, ev):
    here = os.path.dirname(os.path.abspath(__file__))
    t0 = time.time()

    def guest(*words):
        _, out = v.run(f"python3 -I /run/g7/links-guest.py {user} {APP} {shlex.join(words)} 2>&1 | tail -1", timeout=180)
        try:
            return json.loads(out.strip().splitlines()[-1])
        except (IndexError, ValueError):
            raise RuntimeError(f"links-guest {' '.join(words)}: {out[-1500:]}") from None

    def press_in(name, other):
        s = guest("windows")
        point = free_point(s[name]["rect"], s[other]["rect"])
        if point is None:
            raise RuntimeError(f"no place to press in {name}: {s}")
        press(qsock, *point, size=s["screen"])
        s = guest("windows")
        if not s[name]["focused"]:
            checks[f"the press at {point} reached the {name}'s window"] = False
            ev.append(f"after a press in {name}: {s}")

    def row(name, asked, answers, browser=None, link=None):
        got = guest("ask", json.dumps(asked))
        checks[name] = got["answers"] == answers and opened_is(got["opened"], browser, link)
        ev.append(f"[{time.time() - t0:.1f} s] {name}: {json.dumps(got)}")

    def opens(name, browser, answer="response 0"):
        link = LINK.format(len(checks))
        row(name, [["OpenURI", link]], [answer], browser, link)

    def leaving(name, browser, callers=1):
        """As opens, by callers that ask and end at once, as the runtime's xdg-open does (T2812)."""
        link = LINK.format(len(checks))
        asked = ["Leave", link] if callers == 1 else ["Crowd", f"{callers} {link}"]
        row(name, [asked], ["left" if callers == 1 else f"left {callers}"], browser, link)

    try:
        push_file(v, os.path.join(here, "links-guest.py"), "/run/g7/links-guest.py")
        v.run("chmod 644 /run/g7/links-guest.py")
        ev.append(f"windows: {json.dumps(guest('setup'))}")
        ev.append(f"browsers: {json.dumps(guest('browsers', 'on'))}")
        row("SchemeSupported says yes for https and no for mailto",
            [["SchemeSupported", "https"], ["SchemeSupported", "mailto"]], ["yes", "no"])
        opens("with no press nothing starts, and the app is told", None, "response 1")
        time.sleep(1)  # an app that asked with no press is not asked about for a moment
        press_in("app", "other")
        opens("right after a press in the app the browser gets the address", FIRST)
        opens("a second link from the same press: nothing", None, "response 1")
        guest("choose", SECOND)
        time.sleep(1)
        press_in("app", "other")
        time.sleep(3)
        opens("3 s after a press: the browser that the person chose", SECOND)
        press_in("app", "other")
        time.sleep(11)
        opens("more than 10 s after a press: nothing", None, "response 1")
        time.sleep(1)
        press_in("app", "other")
        press_in("other", "app")
        opens("a press in another program's window since: nothing", None, "response 1")
        time.sleep(1)
        press_in("app", "other")
        row("no web link, no file and no folder is opened", NO_WEB, [REFUSED] * len(NO_WEB))
        opens("and the same press still opens a web link", SECOND)
        leaving("a caller that ends at once, with no press: nothing", None)
        time.sleep(1)
        press_in("app", "other")
        leaving("right after a press the browser gets the link though the caller has ended", SECOND)
        time.sleep(1)
        press_in("app", "other")
        leaving("two callers that end at once, after one press: one browser", SECOND, 2)
        time.sleep(1)
        before = guest("front")
        leaving("200 callers that end at once with no press: nothing", None, 200)
        after = guest("front")
        checks["and the front end holds none of them"] = (
            after["pid"] == before["pid"] and after["requests"] == 0 and after["descriptors"] <= before["descriptors"] + 4
            and after["kib"] < before["kib"] + 16 * 1024)
        ev.append(f"the front end before and after: {json.dumps([before, after])}")
        press_in("app", "other")
        leaving("and the next link after a press opens", SECOND)
        time.sleep(1)
        press_in("app", "other")
        got = guest("ask", json.dumps([["Close", LINK.format(len(checks))]] * 200))
        checks["after a press, 200 requests each closed at once: nothing opens"] = (
            got["opened"] == [] and len(got["answers"]) == 200 and "closed" in got["answers"])
        ev.append(f"closed at once: {got['answers'].count('closed')} of {len(got['answers'])} closed, opened {json.dumps(got['opened'])}")
        time.sleep(1)
        press_in("app", "other")
        link = LINK.format(len(checks))
        got = guest("ask", json.dumps([["Bolt", link]]))
        front = guest("front")
        checks["after a press, a caller that does not wait for its reply: one browser with its address or none"] = (
            got["answers"] == ["gone"] and (got["opened"] == [] or opened_is(got["opened"], SECOND, link))
            and front["requests"] == 0)
        ev.append(f"left without waiting: {json.dumps(got)}; the front end: {json.dumps(front)}")
        time.sleep(1)
        press_in("app", "other")
        leaving("and the next link after it opens", SECOND)
        own_links(guest, press_in, row, checks, ev)
        ev.append(f"browsers: {json.dumps(guest('browsers', 'off'))}")
        press_in("app", "other")
        opens("with no browser the app is told", None, "response 1")
        checks["ran to its end"] = True
    except Exception as e:  # noqa: BLE001  (G7's own rows go on)
        checks["ran to its end"] = False
        ev.append(f"ended early: {type(e).__name__}: {e}")
        with contextlib.suppress(Exception):
            screendump(qsock, "G46-end")
    with contextlib.suppress(Exception):
        guest("done")
    ev.append(f"G46 took {time.time() - t0:.1f} s")
