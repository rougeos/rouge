"""Image 40: sleep times in Settings (T1751), Developer Mode with Terminal across a sign-out (T2868),
Cosmos (T503) and Task Manager's Force Quit of an app that has just started (T2895)."""
import json
import os
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from common import *  # noqa: E402,F401,F403
from moves import *  # noqa: E402,F401,F403

p = start(D)  # noqa: F821
SETTINGS, TERMINAL, COSMOS, NOTES, TM = ("com.rougeos." + n for n in ("Settings", "Terminal", "Cosmos", "Notes", "TaskManager"))


def root(code):
    return p.d.call("root", code, timeout=150)["out"].strip()


def texts(tree):
    p.ui()
    return p.texts(tree)


def has(tree, word):
    return [t for t in texts(tree) if word in str(t)]


# ---- Sleep times ----
def sleep_call(*words):
    return json.loads(p.sh("python3 -I /run/g7/sleepcall.py " + " ".join(f"'{w}'" for w in words)).strip().splitlines()[-1])


def sleep_rows():
    p.ui()
    return [[n[0], n[1], n[2]] for n in p.nodes() if "sleep" in str(n[0])]


def sleep():
    p.open_settings()
    p.area("battery")
    p.wait_node("settings-sleep-plugged", seconds=30)
    p.shot("sleep-start")
    first = sleep_call("GetTimes")["parameters"]
    say("page:", p.texts(), sleep_rows())
    verdict("T1751 no battery: one Sleep After, When Plugged In, none for battery",
            p.find("When Plugged In") and not p.find("On Battery") and not p.node("settings-sleep-battery"), service=first)
    shown = str(p.node("settings-sleep-plugged")[2])
    verdict("T1751 the value shown is the service's", first["plugged"] == 1800 and any("30 Minutes" in str(t) for t in [shown] + p.texts()), shown=shown, service=first)
    sleep_call("SetTimes", '{"plugged": 1234}')
    time.sleep(4)
    p.ui()
    p.shot("sleep-unfamiliar")
    verdict("T1751 a change made elsewhere shows without reopening, an unfamiliar time to the second",
            p.find("1234 Seconds") or "1234" in str(p.node("settings-sleep-plugged")), rows=sleep_rows(), texts=p.find("Second"))
    p.press("settings-sleep-plugged")
    time.sleep(1)
    p.ui()
    p.shot("sleep-menu")
    item = next((n for n in p.nodes() if str(n[2]) == "15 Minutes"), None)
    say("menu:", [t for t in p.texts() if "Minute" in str(t) or "Hour" in str(t) or "Never" in str(t) or "Second" in str(t)])
    if item:
        p.d.click(*p.point(p.window(SETTINGS), item))
    else:
        verdict("T1751 the menu lists 15 Minutes", False)
        p.d.key("esc")
    time.sleep(4)
    p.ui()
    p.shot("sleep-chosen")
    after = sleep_call("GetTimes")["parameters"]
    verdict("T1751 an administrator's choice is saved, the battery time is left as it was",
            after["plugged"] == 900 and after["battery"] == first["battery"], before=first, after=after, shown=str(p.node("settings-sleep-plugged")))
    say("units:", root("systemctl list-units --all --plain --no-legend 'rouge-idle*'"))
    root("systemctl stop rouge-idle-guard.socket rouge-idle-guard.service")
    time.sleep(5)
    p.ui()
    p.shot("sleep-no-service")
    verdict("T1751 with the service gone the page says so and offers to try again",
            p.find("Sleep times unavailable") and p.node("settings-sleep-check"), texts=p.texts(), rows=sleep_rows())
    root("systemctl start rouge-idle-guard.socket rouge-idle-guard.service")
    time.sleep(2)
    p.ui()
    if p.node("settings-sleep-check"):
        p.press("settings-sleep-check")
        time.sleep(3)
        p.ui()
    p.shot("sleep-back")
    verdict("T1751 with the service back, the saved time is shown again", p.node("settings-sleep-plugged") and p.find("15 Minutes") or "15 Minutes" in str(sleep_rows()), rows=sleep_rows())
    p.d.key("ctrl+q")
    gone(p, SETTINGS)


# ---- Developer Mode and Terminal ----
def env_state():
    return p.envs().get("Development")


def env_ready():
    e = env_state()
    say("Development record:", e)
    return bool(e) and (e.get("setup") or {}).get("state", "ready") == "ready"


def terminal_shell(tag):
    """Terminal from the launcher, a shell in Development, one command typed into it."""
    took = launch(p, TERMINAL, "terminal")
    time.sleep(3)
    say("Terminal window after", took, "texts:", texts("Terminal")[:30])
    if not p.find("Shell", "Terminal") or not any(str(n[0]).startswith("terminal-screen") for n in p.nodes("Terminal")):
        button = next((n for n in p.nodes("Terminal") if str(n[0]).startswith("terminal-new-")), None)
        say("the button:", button)
        if button:
            p.d.click(*p.point(p.window(TERMINAL), button))
            time.sleep(8)
    p.ui()
    p.shot("terminal-" + tag)
    p.d.type(f"pwd > {tag}.txt\n")
    time.sleep(3)
    got = p.sh(f"cat Projects/{tag}.txt 2>&1; true").strip()
    return got


def developer():
    p.open_settings()
    p.developer_mode_on()
    p.shot("developer-on")
    end = time.monotonic() + 240
    ready = env_ready()
    while time.monotonic() < end and not ready:
        time.sleep(8)
        ready = env_ready()
    say("Development:", env_state())
    verdict("T2868 on: the first environment Development is made and its download finishes", ready, record=env_state())
    p.d.key("ctrl+q")
    gone(p, SETTINGS)
    got = terminal_shell("opened")
    verdict("T2868 Terminal opens a shell in Development, in ~/files/Projects", got.endswith("/files/Projects"), pwd=got)
    p.d.key("ctrl+q")
    time.sleep(2)
    # Sign out through the System menu, sign in again.
    p.ui()
    menu = shell_node(p, lambda n: n[2] == "System menu")
    press_shell(p, menu)
    time.sleep(2)
    p.ui()
    out = shell_node(p, lambda n: str(n[2]).startswith("Sign Out") or str(n[2]).startswith("Log Out"))
    say("system menu:", [n[2] for n in p.u["shell"] if n[1].startswith("menuitem")])
    press_shell(p, out)
    time.sleep(3)
    p.ui()
    confirm = shell_node(p, lambda n: n[1] == "button" and str(n[2]).startswith("Sign Out"))
    say("after the menu:", [n[2] for n in p.u["shell"] if n[2]][-14:], p.u["windows"])
    if confirm:
        press_shell(p, confirm)
    time.sleep(20)
    p.shot("signed-out")
    left = root("pgrep -u g38 -fc 'rouge-session|rouge-compositor' ; loginctl list-sessions --no-legend")
    say("after sign-out:", left)
    p.d.call("again", timeout=900)
    time.sleep(15)
    p.shot("signed-in-again")
    p.ui()
    say("windows after signing in:", [(w["app_id"], w["focused"]) for w in p.u["windows"]])
    for w in [w for w in p.u["windows"]]:
        p.sh(f"flatpak kill {w['app_id']} 2>/dev/null; systemctl --user stop 'app-{w['app_id']}.service' 2>/dev/null; true")
    time.sleep(3)
    p.open_settings()
    p.area("account")
    time.sleep(2)
    p.ui()
    p.shot("developer-after-sign-in")
    node = p.node("settings-developer-mode")
    verdict("T2868 after signing out and in, Developer Mode is still on and Environments is there",
            node and "checked" in str(node[4]) and p.node("settings-area-environments"), switch=node)
    p.d.key("ctrl+q")
    gone(p, SETTINGS)
    got = terminal_shell("again")
    verdict("T2868 after signing in again Terminal still opens a shell in Development", got.endswith("/files/Projects"), pwd=got)
    p.d.type("sleep 7777\n")
    time.sleep(2)
    running = root("pgrep -fc 'sleep [7]777'; true")
    before = p.hashes("Projects")
    p.open_settings()
    p.area("account")
    p.press("settings-developer-mode")
    p.wait_node("settings-developer-stop-confirm")
    p.shot("developer-off-dialog")
    say("turn off dialog:", [t for t in p.texts() if len(str(t)) > 20])
    p.press("settings-developer-stop-confirm")
    time.sleep(12)
    p.ui()
    p.shot("developer-off")
    after = root("pgrep -fc 'sleep [7]777'; pgrep -fc 'rouge-env [e]ngine|[c]onmon'; true")
    verdict("T2868 off: the running command and the engine end", running.strip() == "1" and after.split() == ["0", "0"], running_before=running, after=after)
    verdict("T2868 off: Environments leaves Settings, the folder and its files stay",
            not p.node("settings-area-environments") and p.hashes("Projects") == before and len(before) >= 3, files=sorted(before))
    p.sh("ls -la ~/files/Projects; true")
    term = [w for w in p.u["windows"] if w["app_id"] == TERMINAL]
    say("Terminal's window after off:", term)
    if term:
        p.d.key("meta_l+spc")
        time.sleep(1)
        p.d.type("terminal")
        p.d.key("ret")
        time.sleep(4)
        p.ui()
        p.shot("terminal-after-off")
        say("Terminal says:", p.texts("Terminal")[:30])
    p.open_settings()
    p.developer_mode_on()
    time.sleep(5)
    say("on again:", p.envs())
    verdict("T2868 on again: the same environment and folder are back",
            list(p.envs()) == ["Development"] and p.hashes("Projects") == before, envs=list(p.envs()))
    p.d.key("ctrl+q")
    gone(p, SETTINGS)
    p.sh(f"flatpak kill {TERMINAL} 2>/dev/null; true")


# ---- Cosmos ----
def cv(nid):
    n = p.node(nid, "Cosmos")
    return n and n[2]


def title():
    p.ui()
    return cv("cosmos-title") or cv("cosmos-tab")


def address():
    p.ui()
    return cv("cosmos-address")


def visit(url):
    press(p, COSMOS, "cosmos-address")
    p.d.key("ctrl+a")
    p.d.type(url) if "?" not in url else p.type(url)
    p.d.key("ret")


def cosmos_open():
    took = launch(p, COSMOS, "cosmos")
    p.until("the address field", lambda u: p.node("cosmos-address", "Cosmos"), 60)
    time.sleep(1)
    p.ui()
    return took


def cosmos_procs():
    return root("pgrep -fc '[k]it-web-engine|[c]om.rougeos.Cosmos'; true")


def cosmos_wait(word, seconds=30):
    end = time.monotonic() + seconds
    while True:
        t = str(title())
        if word in t or time.monotonic() > end:
            return t
        time.sleep(1)


def cosmos():
    say("pages:", p.sh("python3 -I /run/g7/pages.py"))
    p.sh(f"flatpak kill {COSMOS} 2>/dev/null; true")
    took = cosmos_open()
    p.shot("cosmos-first-paint")
    field = p.node("cosmos-address", "Cosmos")
    verdict("T503 first paint: the window comes with its controls, the empty address field has the keyboard",
            took is not None and "focused" in str(field[4]), seconds=took, field=field, title=title())
    p.d.type("127.0.0.1:8767/first.html\n")
    time.sleep(3)
    p.ui()
    p.shot("cosmos-no-scheme")
    verdict("T503 an address without http is refused with a sentence and stays to be corrected",
            p.find("Enter an HTTP or HTTPS address", "Cosmos") and "first.html" in str(address()), says=p.find("HTTP", "Cosmos"), field=address())
    press(p, COSMOS, "cosmos-address")
    p.d.key("home")
    p.d.type("http")
    p.d.key("shift+semicolon")
    p.d.type("//")
    p.d.key("ret")
    got = cosmos_wait("article one")
    p.shot("cosmos-first")
    verdict("T503 corrected, the page opens and the sentence goes", "article one" in got and not p.find("Enter an HTTP or HTTPS", "Cosmos"), title=got, field=address())
    win = windows(p, COSMOS)[-1]
    # The page's link is a tall block in the middle of the window.
    p.d.click(win["x"] + win["width"] / 2, win["y"] + win["height"] * 0.5)
    got = cosmos_wait("article two")
    p.shot("cosmos-link")
    verdict("T503 a press on a link in the page goes there", "article two" in got, title=got, field=address())
    press(p, COSMOS, "cosmos-back")
    got = cosmos_wait("article one")
    p.shot("cosmos-back")
    verdict("T503 Back returns to the page before", "article one" in got and "first.html" in str(address()), title=got, field=address())
    press(p, COSMOS, "cosmos-forward")
    got = cosmos_wait("article two")
    verdict("T503 Forward goes on again", "article two" in got and "second.html" in str(address()), title=got, field=address())
    # Quit with the keyboard in the address field, a draft typed.
    press(p, COSMOS, "cosmos-address")
    p.d.key("ctrl+a")
    p.d.type("draft")
    time.sleep(0.5)
    p.ui()
    say("before Quit:", p.node("cosmos-address", "Cosmos"), "processes", cosmos_procs())
    p.d.key("ctrl+q")
    ok = gone(p, COSMOS)
    time.sleep(3)
    left = cosmos_procs()
    p.shot("cosmos-quit-field")
    verdict("T503 Control-Q from the address field quits Cosmos and its engine", ok and left == "0", window_gone=ok, processes_left=left)
    cosmos_open()
    press(p, COSMOS, "cosmos-address")
    p.d.type("http")
    p.d.key("shift+semicolon")
    p.d.type("//127.0.0.1:8767/third.html\n")
    got = cosmos_wait("article three")
    win = windows(p, COSMOS)[-1]
    p.d.click(win["x"] + win["width"] * 0.8, win["y"] + win["height"] * 0.9)
    time.sleep(1)
    p.ui()
    say("the field after a press in the page:", p.node("cosmos-address", "Cosmos"))
    p.shot("cosmos-page-focus")
    p.d.key("ctrl+q")
    ok = gone(p, COSMOS)
    time.sleep(3)
    left = cosmos_procs()
    verdict("T503 Control-Q from a focused page quits Cosmos and its engine", "article three" in got and ok and left == "0", title=got, window_gone=ok, processes_left=left)
    # The page's own text field focused, then Quit.
    cosmos_open()
    press(p, COSMOS, "cosmos-address")
    p.d.type("http")
    p.d.key("shift+semicolon")
    p.d.type("//127.0.0.1:8767/first.html\n")
    cosmos_wait("article one")
    p.d.key("tab")
    p.d.key("tab")
    p.d.type("words in a page")
    time.sleep(1)
    p.shot("cosmos-page-field")
    p.d.key("ctrl+q")
    ok = gone(p, COSMOS)
    verdict("T503 Control-Q while typing in a field of the page quits", ok, window_gone=ok)
    # One public page, then offline.
    cosmos_open()
    press(p, COSMOS, "cosmos-address")
    p.d.type("http")
    p.d.type("s")
    p.d.key("shift+semicolon")
    p.d.type("//example.com\n")
    got = cosmos_wait("Example Domain", 40)
    p.shot("cosmos-public")
    verdict("T503 a real public page opens", "Example Domain" in got, title=got, field=address())
    say("offline:", root("nmcli networking off; sleep 3; nmcli -t -f STATE general"))
    press(p, COSMOS, "cosmos-address")
    p.d.key("ctrl+a")
    p.d.type("http")
    p.d.type("s")
    p.d.key("shift+semicolon")
    p.d.type("//www.example.org/\n")
    time.sleep(8)
    p.ui()
    p.shot("cosmos-offline")
    off, said = str(title()), [t for t in p.texts("Cosmos")]
    verdict("T503 offline: the page is not shown, the address stays, the window works", "Example Domain" not in off and "example.org" in str(address()) and windows(p, COSMOS),
            title=off, field=address(), says=said[:20])
    say("online:", root("nmcli networking on; sleep 8; nmcli -t -f STATE general"))
    press(p, COSMOS, "cosmos-reload")
    got = cosmos_wait("Example Domain", 40)
    p.shot("cosmos-online")
    verdict("T503 online again, Reload brings it", "Example Domain" in got, title=got)
    press(p, COSMOS, "cosmos-back")
    time.sleep(5)
    p.ui()
    p.shot("cosmos-back-after")
    say("Back after the offline visit:", title(), address())
    p.d.key("ctrl+q")
    gone(p, COSMOS)


# ---- Force Quit ----
QUESTION = "taskManager-confirm-confirm"


def tm_state():
    p.ui()
    status = p.node("taskManager-status", "TaskManager")
    return {"status": status and status[2], "question": bool(p.node(QUESTION, "TaskManager")),
            "button": (p.node("taskManager-force", "TaskManager") or [0, 0, None])[2],
            "selected": [n[2] or n[0] for n in p.nodes("TaskManager") if "selected" in str(n[4]) and "table" in str(n[0])][:2]}


def notes_row():
    return next((n for n in p.nodes("TaskManager") if str(n[2]) == "Notes" or str(n[0]) == "taskManager-table-com.rougeos.Notes"), None)


def to_front(app, word):
    p.d.key("meta_l+spc")
    time.sleep(0.5)
    p.d.type(word)
    time.sleep(0.6)
    p.d.key("ret")
    end = time.monotonic() + 15
    while time.monotonic() < end:
        p.ui()
        if any(w["focused"] for w in windows(p, app)):
            return True
        time.sleep(0.2)
    return False


def start_notes():
    p.sh(f"systemctl --user set-environment KIT_INSPECT=$XDG_RUNTIME_DIR/app/{NOTES}/inspect.sock")
    to_front(NOTES, "notes")
    p.sh("systemctl --user unset-environment KIT_INSPECT")
    return bool(windows(p, NOTES))


def pick_and_force(tag, settle):
    """Selects the Notes row at once, presses Force Quit, watches five seconds."""
    end = time.monotonic() + 15
    while not notes_row() and time.monotonic() < end:
        p.ui()
    row = notes_row()
    if not row:
        return None, [], "no row"
    win = windows(p, TM)[-1]
    p.d.click(*p.point(win, row))
    time.sleep(settle)
    p.ui()
    before = tm_state()
    button = p.node("taskManager-force", "TaskManager")
    p.d.click(*p.point(windows(p, TM)[-1], button))
    began, seen, came, dropped = time.monotonic(), [], False, False
    while time.monotonic() - began < 5:
        now = tm_state()
        came = came or now["question"]
        dropped = dropped or (came and not now["question"])
        if not seen or seen[-1][1] != now:
            seen.append((round(time.monotonic() - began, 1), now))
    outcome = "closed by itself" if dropped else "asks" if came else "never came"
    return outcome, [("before", before)] + seen, outcome


def places():
    return {n[0].split(".")[-1]: n[3][1] for n in p.nodes("TaskManager") if str(n[0]).startswith("taskManager-table-com.")}


PROBED = []


def probe():
    """Dump, picture, dump, with their times and nothing pressed between, at once and 2 s and 10 s
    later; then Task Manager alone, quiet, and again after one read of every app (T3075)."""
    if len(PROBED) >= 3:
        return
    n = len(PROBED)
    PROBED.append(1)
    zero = time.monotonic()

    def rows(tag):
        began = round(time.monotonic() - zero, 2)
        try:
            tree = p.d.call("tm", json.dumps({"op": "tree"}), timeout=60)["ok"]
        except Exception as e:  # noqa: BLE001
            return say("probe", n, tag, "failed", str(e)[:200])
        got = []

        def walk(x):
            if str(x.get("id", "")).startswith("taskManager-table-com."):
                got.append([x["bounds"][1], str(x.get("label", "")).replace("\u2068", "").replace("\u2069", "")])
            for c in x.get("children", []) or []:
                walk(c)
        for top in tree if isinstance(tree, list) else [tree]:
            walk(top)
        say("probe", n, tag, "at", began, "to", round(time.monotonic() - zero, 2), json.dumps(got))

    for tag, wait in (("now", 0), ("after2", 2), ("after10", 8)):
        time.sleep(wait)
        rows(tag + "-dump1")
        p.shot(f"probe-{n}-{tag}")
        say("probe", n, tag, "picture taken by", round(time.monotonic() - zero, 2))
        rows(tag + "-dump2")
    for k in range(12):
        # At rest: the same order 2 s apart, then the picture, then the same order again.
        rows(f"rest{k}-dumpA")
        time.sleep(2)
        rows(f"rest{k}-dumpB")
        p.shot(f"probe-{n}-rest{k}")
        rows(f"rest{k}-dumpC")
    p.ui()
    say("probe", n, "every app was read, done at", round(time.monotonic() - zero, 2))
    for i in range(8):
        rows(f"read{i}")
        time.sleep(0.4)


def select_notes():
    """A press on the Notes row, repeated until the buttons say it is Notes that is selected. What
    the tree and the screen said at each press that went elsewhere is kept."""
    for attempt in range(6):
        p.ui()
        row = notes_row()
        if row:
            read = places()
            p.shot("tm-before-press")
            p.d.click(*p.point(windows(p, TM)[-1], row))
            time.sleep(0.8)
            p.ui()
            if "Notes" in str(tm_state()["button"]):
                return True
            say("press", attempt, "on the Notes row read at", read, "selected instead:", tm_state()["button"], "rows after:", places())
            p.shot(f"tm-missed-{attempt}-after")
            os.replace(f"{OUT}/tm-before-press.png", f"{OUT}/tm-missed-{attempt}-before.png")
            probe()
    return False


def force():
    p.sh(f"flatpak kill {NOTES} 2>/dev/null; true")
    p.ui()
    say("Notes starts:", start_notes())
    time.sleep(4)
    launch(p, TM, "task manager")
    p.until("Task Manager's rows", lambda u: notes_row(), 30)
    time.sleep(3)
    outcomes, quits = {}, []
    for n in range(1, 25):
        if len(PROBED) >= 3:
            break
        # Quit in Task Manager, as the Air's steps have it.
        to_front(TM, "task manager")
        if not select_notes():
            p.ui()
            say("could not select Notes", n, tm_state(), "Notes windows:", windows(p, NOTES),
                "table:", [[x[0], x[2], x[3], x[4]] for x in p.nodes("TaskManager") if "table" in str(x[0])][:24])
            p.shot(f"tm-cannot-select-{n}")
            break
        press(p, TM, "taskManager-quit")
        quits.append(gone(p, NOTES))
        end = time.monotonic() + 10
        while notes_row() and time.monotonic() < end:
            p.ui()
        before_start = tm_state()
        started = time.monotonic()
        if not start_notes():
            say("Notes did not start", n)
            break
        # At once: to Task Manager, the row as soon as it is there, Force Quit.
        front = to_front(TM, "task manager")
        outcome, seen, word = pick_and_force(n, (0.0, 0.1, 0.6)[n % 3])
        after = round(time.monotonic() - started - 5, 1)
        outcomes[word] = outcomes.get(word, 0) + 1
        say(f"try {n}: front {front}, Force Quit about {after}s after the launcher's Return: {word}", "before the start", json.dumps(before_start), json.dumps(seen)[:900])
        if outcome != "asks" or n == 1:
            p.shot(f"tm-try-{n}-{'asks' if outcome == 'asks' else 'no'}")
        if p.node(QUESTION, "TaskManager"):
            p.d.key("esc")
            time.sleep(1.5)
    verdict("T2895 Quit in Task Manager ends Notes, each time", quits and all(quits), quits=quits)
    verdict("T2895 quit, started again, picked at once: Force Quit asks, 30 tries", outcomes.get("asks") == 30, outcomes=outcomes)
    to_front(TM, "task manager")
    if select_notes():
        press(p, TM, "taskManager-force")
        if p.node(QUESTION, "TaskManager"):
            p.shot("tm-question")
            press(p, TM, QUESTION)
    verdict("T2895 confirmed Force Quit ends Notes", gone(p, NOTES))
    p.d.key("ctrl+q")
    gone(p, TM)


for name in os.environ.get("I40_PARTS", "force cosmos developer").split():
    part(p, name, {"force": force, "sleep": sleep, "developer": developer, "cosmos": cosmos}[name])
summary()
