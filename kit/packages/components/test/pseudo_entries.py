#!/usr/bin/env python3
"""The component library's words in the pseudo-language (@rouge-kit/intl, KIT_LANG=pseudo-long):
every canvas entry of the library and of the Tasks app is drawn with the language set, and the
tree of each is read for a word the library writes by itself left in English: the words its table
of strings held before they became messages (T170, stage 2), and the keys' names in a shortcut.
An entry's own text is its own and stays English (a button the entry labels "Cancel" is the
entry's), so a word is looked for only where the library writes it: on the element it makes for
it (a window's Close, a dialog's default Cancel, a list's No Items), by the element's id.

    python3 packages/components/test/pseudo_entries.py     # a session already started

Prints PASS or FAIL per group of entries; the exit status is the number of failures.
"""
import json, os, re, shutil, subprocess, sys, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402

# Where the library writes a word by itself: the end of the element's id, and the word ({name}
# for any text). The element may carry an entry's own text instead (a dialog's confirmLabel), and
# then it is another word, not this one.
ELEMENTS = [("-close", "Close"), ("-minimize", "Minimize"), ("-zoom", "Zoom"), ("-controls", "Window Controls"),
            ("-clear", "Clear"), ("-confirm", "OK"), ("-cancel", "Cancel"), ("-empty", "No Items"),
            ("-copy", "Copy"), ("-copy", "Copied"), (re.compile(r"-resize-[^-]+$"), "{name} Width")]
# Words the library writes wherever they are: a row's disclosure button, a search field's
# placeholder; and a key's name in a shortcut's group of caps ("Ctrl+Shift+P"; an entry writes
# shortcuts in the notation as its own labels, "Alt+Enter", so only the group is read).
ANYWHERE = ["Expand {name}", "Collapse {name}"]
PLACEHOLDER = ["Search"]
KEYS = ["Space", "Ctrl", "Alt", "Shift", "Super", "Esc", "Enter", "Backspace", "Delete", "Tab", "Page Up", "Page Down", "Insert"]
PSEUDO = re.compile(r"⟦[^⟦⟧]*⟧")


def pattern(word):
    return re.compile("^" + re.escape(word).replace(re.escape("{name}"), ".+") + "$")


def library_words(id, role, key, text):
    """The library's own words this text could be, from where it is."""
    words = [w for end, w in ELEMENTS if id and (re.search(end, id) if isinstance(end, re.Pattern) else id.endswith(end))]
    words += ANYWHERE
    if key == "placeholder":
        words += PLACEHOLDER
    if role == "group" and "+" in text:
        words += KEYS
    return [pattern(w) for w in words]


def english(text):
    """What of a text is outside every bracket of the pseudo-language."""
    while True:
        rest = PSEUDO.sub("\0", text)
        if rest == text:
            return [p.strip(" ,·:+") for p in re.split(r"\0|, | · |\+", text) if p.strip(" ,·:+")]
        text = rest


def walk(n):
    yield n
    for c in n.get("children", []):
        yield from walk(c)


def run(folder, out):
    env = {**os.environ, "KIT_LANG": "pseudo-long"}
    r = subprocess.run(["node", os.path.join(KIT, "packages/canvas/node/cli.mjs"), "snapshot", folder, "--out", out, "--scale", "1"],
                       cwd=KIT, env=env, capture_output=True, text=True, timeout=900)
    return r.returncode, (r.stdout + r.stderr)[-2000:]


def main():
    work = tempfile.mkdtemp(prefix="pseudo-entries-")
    try:
        for name, folder in (("library", "packages/components"), ("tasks", "../tools/tasks")):
            out = os.path.join(work, name)
            code, log = run(folder, out)
            trees = [f for f in sorted(os.listdir(out)) if f.endswith(".tree.json")] if os.path.isdir(out) else []
            found, bracketed = [], 0
            for f in trees:
                entry = f[: -len(".tree.json")]
                for n in walk(json.load(open(os.path.join(out, f)))):
                    for k in ("label", "placeholder"):
                        v = n.get(k)
                        if not isinstance(v, str) or not v:
                            continue
                        bracketed += "⟦" in v
                        words = library_words(n.get("id") or "", n.get("role"), k, v)
                        for piece in english(v):
                            if any(w.match(piece) for w in words):
                                found.append([entry, n.get("id"), k, piece])
            for e in found[:30]:
                print(f"  English: {e}", flush=True)
            check(f"pseudo-entries.{name}", code == 0 and trees and not found and bracketed > 0,
                  {"entries": len(trees), "bracketed": bracketed, "english": len(found), "snapshot": code if code else "ok", "log": log[-300:] if code else ""})
    finally:
        shutil.rmtree(work, ignore_errors=True)
    print(f"{len(failures)} failures", flush=True)
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
