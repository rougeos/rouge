"""Cosmos's keys, pressed on our desktop under our compositor, with either choice of shortcut key
(T3165), over the stand-in engine (KIT_WEB_ENGINE). The page never has the keyboard here: a page that
has it takes every key but Quit's until Kit changes the web view (kit/docs/web-view.md), so the keys
are pressed from the window and from the address field. What Stop does to a loading page is not seen
(the stand-in ignores it); the app's own test holds it. Build the app first (`yarn run build`).
UNJUDGED without the compositor or the engine."""
import os
from pathlib import Path
import subprocess
import sys
import time

APP = Path(__file__).resolve().parents[1]
KIT = APP.parents[1] / "kit"
ENGINE = os.environ.get("KIT_WEB_ENGINE") or str(KIT / "target/release/kit-web-stand-in")
sys.path.insert(0, str(KIT / "tests/lib"))
from checks import check, failures, not_judged  # noqa: E402
from compositor import COMPOSITOR  # noqa: E402
from desktop_app import app_on_desktop  # noqa: E402
from driving import wait_for  # noqa: E402
from reading import focused, node  # noqa: E402

FIRST, SECOND = "http://one.example/", "http://two.example/"
# The stand-in shows such a page as refused, and loads once more a moment later: Stop shows briefly.
SLOW = "http://slow.example/,refuses"
# A search is read from the address that is asked for. Only the stand-in loads it without a network.
WORDS = "3.14"  # One word, as the shared keys have no space.
SEARCHED = "https://www.google.com/search?q=3.14"


def run(chosen, n):
    name = "cosmos." + chosen
    env = {"KIT_WEB_ENGINE": ENGINE, "KIT_WEB_DATA": None, "COSMOS_START_URL": FIRST}
    with app_on_desktop(chosen, str(APP / "dist/app.mjs"), APP, "1080x700", n, env=env, painter="shipped") as (app, press, _):
        address = lambda: node(app, "cosmos-address").get("value")
        is_loading = lambda: bool(node(app, "cosmos-stop"))
        check(name + ".open", wait_for(lambda: address() == FIRST, tries=100), node(app, "cosmos-address"))
        press("l", "mod")
        check(name + ".location", wait_for(lambda: "cosmos-address" in focused(app)), focused(app))
        # Its words are selected: what is typed takes their place.
        press.write(SECOND)
        press("enter")
        check(name + ".visit", wait_for(lambda: address() == SECOND), address())
        press("[", "mod")
        check(name + ".back", wait_for(lambda: address() == FIRST), address())
        press("]", "mod")
        check(name + ".forward", wait_for(lambda: address() == SECOND), address())
        if Path(ENGINE).name == "kit-web-stand-in":
            press("l", "mod")
            press.write(WORDS)
            press("enter")
            check(name + ".search", wait_for(lambda: address() == SEARCHED), address())
        else:
            not_judged(name + ".search", "no stand-in engine: the search would reach the network", ENGINE)
        press("l", "mod")
        press.write(SLOW)
        press("enter")
        wait_for(is_loading)
        check(name + ".slow", wait_for(lambda: not is_loading()), address())
        time.sleep(1.5)
        press("r", "mod")
        check(name + ".reload", wait_for(is_loading, tries=100), address())
        press(".", "mod")
        app.inspect.idle(5)
        check(name + ".stop-taken", app.p.poll() is None and address() == SLOW, address())
        press("w", "mod")
        try:
            app.p.wait(5)
        except subprocess.TimeoutExpired:
            pass
        check(name + ".close", app.p.poll() is not None, "the app is still running")


def main():
    if not os.path.exists(COMPOSITOR) or not os.path.exists(ENGINE):
        not_judged("cosmos.keys", "no compositor or stand-in engine", [COMPOSITOR, ENGINE])
        return 0
    run("command", 86)
    run("control", 87)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
