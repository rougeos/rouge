"""integrity.py's steps for a web link from a sandboxed app (T2055, D255), recorded as G46 from G7's machine."""
import contextlib
import json
import os
import shlex
import time

__all__ = ["g46_links"]

from integrity_lib import *  # noqa: E402,F401,F403

APP = "org.rouge.Test.Wayland"
# Not A: integrity.py gives every module its arguments under that name.
FIRST, SECOND = "org.example.BrowserA", "org.example.BrowserB"
LINK = "https://example.invalid/t2055/{}?a=1&b=%20x#part"
REFUSED = "error org.freedesktop.portal.Error.NotAllowed"
NO_WEB = [["OpenURI", "mailto:someone@example.invalid"], ["OpenURI", "file:///.flatpak-info"], ["OpenURI", "t2055-unknown://x"],
          ["OpenURI", "HTTPS://example.invalid/upper"], ["OpenFile", "/.flatpak-info"], ["OpenDirectory", "/.flatpak-info"]]

title46 = "A sandboxed app opens a web link in the person's browser, only right after a press in it"
crit46 = ("os/tests/integrity_links.py and links-guest.py, in the signed-in user's second session: the tests' Flatpak app asks "
          "org.freedesktop.portal.OpenURI from inside its sandbox, with two stand-in browsers in the person's apps and presses on the "
          "machine's pointer. With no press: the request is answered 1 and nothing starts. Right after a press in the app's window: "
          "answered 0, one browser starts with exactly that address, a token and no sandbox of the app's. A second link from the same "
          "press, one more than 10 s after its press, and one after a press in another program's window: answered 1, nothing starts. "
          "3 s after a press, with the person's choice saved: the chosen browser. A mail address, a file: address, an unknown kind, "
          "HTTPS:// in capitals, OpenFile and OpenDirectory: NotAllowed, nothing starts, and the same press still opens a web link. "
          "SchemeSupported says yes for https and no for mailto. With no browser: answered 1, nothing hangs")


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

    try:
        push_file(v, os.path.join(here, "links-guest.py"), "/run/g7/links-guest.py")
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
