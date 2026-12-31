#!/usr/bin/env python3
"""A language changed while the program runs (T2957; test/language/src/main.tsx). A person types a
name, chooses, scrolls a list and picks rows; then the program goes to German, to Japanese and back.
After each change what assistive technology reads, the commands' titles and the picture are those of
a program that was started in that language and was done the same to, so that no text, date,
number or width of the language before is left, and the focus, what was typed and chosen and where
the list stands are as they were.

- `language.<l>.tree`: the accessibility tree, every label, value, state and place.
- `language.<l>.menus`: the titles of the commands and menus published.
- `language.<l>.picture`: the window's picture (the caret blinks, so one of the pictures taken over a
  second is one of the other program's).
- `language.<l>.kept`: the focus is in the same field, with what was typed, and typing goes on.
- `language.twice`: two changes in one press end in the second.
- `language.unknown`: a language with no translation at all is English, whole.

Printed: the time from the call to the end of the commit that follows it.

    python3 language.py   # in the headless session (tests/lib/session.sh). Linux only."""
import hashlib, json, os, re, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import App, find  # noqa: E402
from driving import click, key, typed, wait_for  # noqa: E402
from reading import walk  # noqa: E402

OUT = os.path.join(KIT, "tests", "results", "language")
BUNDLE = os.path.join(HERE, "language", "dist", "app.mjs")
fails = 0


def check(name, ok, detail=""):
    global fails
    fails += not ok
    print(f"{'PASS' if ok else 'FAIL'} {name}" + ("" if ok else f": {detail}"), flush=True)


def settle(a):
    a.inspect.idle(5)
    time.sleep(0.6)
    a.inspect.idle(5)


def start(language, n):
    a = App(bundle=BUNDLE, size="760x760", n=n, env={"KIT_LANG": language})
    a.wait_first_frame()
    a.wait_sockets()
    settle(a)
    return a


def use(a):
    """What a person does, the same in every language."""
    click(a, "name")
    typed("Ada")
    click(a, "second")
    typed("den")
    click(a, "look-dark")
    click(a, "agree")
    click(a, "steps-2")
    key("End")
    click(a, "disks-two")
    click(a, "places-music")
    click(a, "pictures-b")
    click(a, "fewer")
    click(a, "name")
    key("End")
    settle(a)


def read(a):
    """Every node of the tree: its id, role, words, state and place."""
    return [json.dumps({k: n.get(k) for k in ("id", "role", "label", "description", "value", "states", "bounds")}, ensure_ascii=False, sort_keys=True)
            for n in walk(a.tree())]


def menus(a):
    said = a.inspect.call("commands")
    titles = [c["title"] for c in said["commands"]]

    def of(items):
        for it in items:
            titles.append(it.get("title"))
            of(it.get("items", []))
    of(said["menus"])
    return titles


def pictures(a, name):
    """The pictures the window has over a second, by their bytes."""
    seen = {}
    for i in range(6):
        path = os.path.join(OUT, f"{name}-{i}.png")
        a.inspect.snapshot(path)
        seen[hashlib.sha256(open(path, "rb").read()).hexdigest()] = path
        time.sleep(0.2)
    return seen


def differences(got, want):
    return {"only now": [n for n in got if n not in want][:8], "only fresh": [n for n in want if n not in got][:8], "count": [len(got), len(want)]}


def taken(a, name):
    return {"tree": read(a), "menus": menus(a), "pictures": pictures(a, name)}


def like(name, got, want):
    check(f"{name}.tree", got["tree"] == want["tree"], differences(got["tree"], want["tree"]))
    check(f"{name}.menus", got["menus"] == want["menus"], (got["menus"], want["menus"]))
    check(f"{name}.picture", set(got["pictures"]) & set(want["pictures"]), (sorted(got["pictures"].values())[:1], sorted(want["pictures"].values())[:1]))


def change(a, button):
    a.action(f"lang-{button}")
    settle(a)


def field(a, id):
    n = find(a.tree(), id) or {}
    return n.get("value"), "focused" in (n.get("states") or [])


def main():
    os.makedirs(OUT, exist_ok=True)
    fresh = {}
    for n, language in enumerate(("en", "de", "ja")):
        a = start(language, n)
        try:
            use(a)
            fresh[language] = taken(a, f"fresh-{language}")
        finally:
            a.stop()
    words = lambda t: " ".join(t["tree"] + t["menus"])
    check("language.fresh", "Willkommen" in words(fresh["de"]) and "コンピュータへようこそ" in words(fresh["ja"]) and "Welcome" in words(fresh["en"]), "a fresh start is not in its language")

    a = start("en", 3)
    try:
        use(a)
        like("language.start", taken(a, "start"), fresh["en"])
        for step, (button, language) in enumerate((("de", "de"), ("ja", "ja"), ("en", "en"), ("de", "de"), ("sv", "en"), ("twice", "de"), ("en", "en"))):
            change(a, button)
            name = {"sv": "language.unknown", "twice": "language.twice"}.get(button, f"language.{step}-{button}")
            like(name, taken(a, f"{step}-{button}"), fresh[language])
            check(f"{name}.kept", field(a, "name") == ("Ada", True) and field(a, "second")[0] == "den", (field(a, "name"), field(a, "second")))
        change(a, "de")
        typed("x")
        settle(a)
        check("language.typing-goes-on", field(a, "name") == ("Adax", True), field(a, "name"))
    finally:
        a.stop()
    times = [json.loads(m)["ms"] for m in re.findall(r'\{"event":"language-drawn"[^}]*\}', open(a.err_path).read())]
    print(f"language: from the call to the drawn commit, ms: {[round(t, 1) for t in times]}", flush=True)
    check("language.timed", len(times) == 8, times)
    sys.exit(fails)


if __name__ == "__main__":
    main()
