#!/usr/bin/env python3
"""An app already built, on today's framework (docs/interface-number.md, "The older bundle"; T427).

Each published number of the framework's interface keeps the bundle of one small app
(interface/app/), built as that number was first published. The one of today's number is started
here on today's native module and launcher, and driven with real input: `opens`, `press`,
`switch`, `type`, `scroll`, `choose` (a click on a row, then the Down key), `dialog` (from a menu),
`launch` (an action from the bus), `close` (the person's), `again` (an Activate opens the window,
with its state) and `quit` (from the menu, status 0). A bundle of an earlier number must be refused.

The same steps run on the bundle as today's code builds it (`today`), so that they are known to work
before the first number is published. And they run on bundles spoiled on purpose, in each of which
one name the module says or takes is another: the step it is about must fail (`spoiled`). One that
says an earlier number must be refused (`earlier`). One whose styles say a word this framework does not
know must do every step all the same, the log naming each such prop once (`later-word`, T975).

    kit/packages/components/test/behaviour.sh --only older-bundle

Linux, in the headless session. Each check prints PASS or FAIL with what it saw; a step that fails
ends its bundle's run. The exit status is the number of failures."""
import glob, json, os, re, shutil, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, os.path.join(KIT, "packages", "components", "test"))
from kitapp import CLI, NODE, App, find, pointer  # noqa: E402
from checks import check, failures  # noqa: E402
from driving import click, key, typed, wait_for  # noqa: E402
from behaviour import walk  # noqa: E402
from lifetime import sway_close, sway_windows  # noqa: E402

INTERFACE = os.path.join(HERE, "..", "interface")
WORK = os.path.join(KIT, "tests", "run", "older-bundle")
TODAY = os.path.join(WORK, "today")
ID = "com.rougeos.test.Interface"
PATH = "/com/rougeos/test/Interface"
# The step that must fail, what the bundle's code says once, and what stands there instead.
SPOILED = [
    ("press", 'case"press":', 'case"pressed":'),
    ("type", 'case"input":', 'case"typed":'),
    ("launch", '==="launch"', '==="launched"'),
    ("quit", '{op:"quit"}', '{op:"leave"}'),
]


def call(member, *args):
    p = subprocess.run(["gdbus", "call", "--session", "--dest", ID, "--object-path", PATH, "--method",
                        f"org.freedesktop.Application.{member}", *args], capture_output=True, text=True, timeout=10)
    return (p.stdout + p.stderr).strip()


def steps(a):
    """Each step's name, whether it did what it should, and what was seen."""
    def label(id):
        return (find(a.tree(), id) or {}).get("label")

    def says(id, text):
        wait_for(lambda: label(id) == text)
        return label(id) == text, label(id)

    def rows():
        shown = [n for n in walk(find(a.tree(), "rows") or {}) if n.get("role") == "option"]
        return sorted(shown, key=lambda n: n["bounds"][1])

    def names():
        return [n.get("label") for n in rows()]

    def pick(value):
        click(a, "menu")
        wait_for(lambda: find(a.tree(), f"menu-menu-{value}"))
        click(a, f"menu-menu-{value}")

    a.wait_first_frame()
    a.wait_sockets()
    a.inspect.idle(5)
    first = wait_for(lambda: names()[:2] == ["Row 1", "Row 2"] and names())
    yield "opens", bool(first) and label("presses") == "0 presses", {"rows": names()[:3], "text": label("presses")}

    click(a, "press")
    click(a, "press")
    yield ("press", *says("presses", "2 presses"))

    click(a, "switch")
    on = wait_for(lambda: "checked" in (find(a.tree(), "switch") or {}).get("states", []))
    yield "switch", bool(on), (find(a.tree(), "switch") or {}).get("states")

    click(a, "field")
    typed("bread")
    key("Return")
    wait_for(lambda: names()[:1] == ["bread"])
    value = (find(a.tree(), "field") or {}).get("value")
    yield "type", names()[:2] == ["bread", "Row 1"] and not value, {"rows": names()[:3], "field": value}

    middle = rows()[3]["id"]
    click(a, middle)
    for _ in range(10):
        pointer("scroll", 120)
    a.inspect.idle(5)
    far = wait_for(lambda: "Row 1" not in names() and len(names()) > 5 and names())
    yield "scroll", bool(far), {"rows": names()[:3]}

    # One in the middle of the list: the rows drawn go on past both its ends.
    _, top, _, height = find(a.tree(), "rows")["bounds"]
    row = min(rows(), key=lambda r: abs(r["bounds"][1] + r["bounds"][3] / 2 - top - height / 2))
    n = int(row["label"].split()[1])
    click(a, row["id"])
    clicked = says("chosen", f"Chosen: r{n}")
    key("Down")
    yield "choose", clicked[0] and says("chosen", f"Chosen: r{n + 1}")[0], [clicked[1], label("chosen")]

    pick("ask")
    asked = wait_for(lambda: find(a.tree(), "dialog"))
    key("Escape")
    gone = wait_for(lambda: find(a.tree(), "dialog") is None)
    yield "dialog", bool(asked) and bool(gone), {"opened": bool(asked), "closed": bool(gone)}

    said = call("ActivateAction", "say", "[<'hello'>]", "{}")
    yield ("launch", *says("said", "Told: hello")) if said == "()" else ("launch", False, said)

    sway_close(a.p.pid)
    wait_for(lambda: not sway_windows(a.p.pid))
    time.sleep(0.3)
    yield "close", not sway_windows(a.p.pid) and a.p.poll() is None, {"windows": sway_windows(a.p.pid), "status": a.p.poll()}

    said = call("Activate", "{}")
    wait_for(lambda: sway_windows(a.p.pid) and names()[:1] == ["bread"])
    a.inspect.idle(5)
    yield "again", len(sway_windows(a.p.pid)) == 1 and names()[:1] == ["bread"] and label("presses") == "2 presses", {"said": said, "rows": names()[:2], "text": label("presses")}

    pick("quit")
    wait_for(lambda: a.p.poll() is not None)
    yield "quit", a.p.poll() == 0, {"status": a.p.poll()}


def drive(folder):
    """The steps of the bundle in `folder`, up to the first that fails: a list of what each saw, and
    the app's log."""
    a = App(bundle=os.path.join(folder, "app.mjs"), size=None, cwd=folder, env={"KIT_NEW_INSTANCE": None})
    done = []
    try:
        for name, ok, seen in steps(a):
            done.append((name, ok, seen))
            if not ok:
                break
    except Exception as e:  # what the app did not have for a step to use
        done.append(("stopped", False, f"after {done[-1][0] if done else 'its start'}: {e!r}"))
    finally:
        a.stop()
    with open(a.err_path, errors="replace") as f:
        log = f.read()
    if not done[-1][1]:
        done[-1] = (*done[-1][:2], {"saw": done[-1][2], "log": log[-600:]})
    return done, log


def served(label, folder):
    for name, ok, seen in drive(folder)[0]:
        check(f"older-bundle.{label}.{name}", ok, seen)


def refused(number, folder):
    p = subprocess.run([NODE, CLI, "start", "--bundle", os.path.join(folder, "app.mjs")], cwd=folder, capture_output=True, text=True, timeout=20)
    check(f"older-bundle.{number}.refused", p.returncode == 1 and "the app is too old" in p.stderr, {"code": p.returncode, "stderr": p.stderr[-300:]})


def spoiled():
    text = open(os.path.join(TODAY, "app.mjs"), encoding="utf-8").read()
    for step, says, instead in SPOILED:
        folder = os.path.join(WORK, f"spoiled-{step}")
        shutil.copytree(TODAY, folder, dirs_exist_ok=True)
        if text.count(says) != 1:
            check(f"older-bundle.spoiled.{step}", False, f"the bundle says {says} {text.count(says)} times, not once: look for its new form")
            continue
        with open(os.path.join(folder, "app.mjs"), "w", encoding="utf-8") as f:
            f.write(text.replace(says, instead))
        name, ok, seen = drive(folder)[0][-1]
        check(f"older-bundle.spoiled.{step}", name == step and not ok, {"ended at": name, "ok": ok, "seen": seen})


def earlier():
    folder = os.path.join(WORK, "earlier")
    shutil.copytree(TODAY, folder, dirs_exist_ok=True)
    with open(os.path.join(TODAY, "app.mjs"), encoding="utf-8") as f, open(os.path.join(folder, "app.mjs"), "w", encoding="utf-8") as out:
        f.readline()
        out.write("// kit-interface 0.9\n" + f.read())
    refused("earlier", folder)


def later_word():
    folder = os.path.join(WORK, "later-word")
    shutil.copytree(TODAY, folder, dirs_exist_ok=True)
    with open(os.path.join(TODAY, "app.mjs"), encoding="utf-8") as f:
        text, word = f.read(), 'curve:"continuous"'
    with open(os.path.join(folder, "app.mjs"), "w", encoding="utf-8") as f:
        f.write(text.replace(word, 'curve:"wavy"'))
    done, log = drive(folder)
    name, ok, seen = done[-1]
    named = re.findall(r"^kit: (\w+: the prop \S+) cannot be read and is left out: ", log, re.M)
    good = word in text and name == "quit" and ok and "view: the prop tw.curve" in named and len(named) == len(set(named))
    check("older-bundle.later-word", good, {"ended at": name, "ok": ok, "named": named, "seen": seen})


def main():
    number = json.load(open(os.path.join(INTERFACE, "version.json")))["version"].split(".")[0]
    served("today", TODAY)
    spoiled()
    earlier()
    later_word()
    for folder in sorted(glob.glob(os.path.join(INTERFACE, "published", "*"))):
        n = os.path.basename(folder)
        if re.fullmatch(r"\d+", n):
            served(n, folder) if n == number else refused(n, folder)
    print(f"{len(failures)} failures", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
