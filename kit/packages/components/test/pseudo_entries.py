#!/usr/bin/env python3
"""The component library's words in the pseudo-language (@rouge-kit/intl, KIT_LANG=pseudo-long):
every canvas entry of the library and of the Tasks app is drawn with the language set, and the
tree of each is read for a word the library writes by itself left in English. The words are the
ones its table of strings held before they became messages (T170, stage 2), the keys' names and
the standard commands' titles. An entry's own text is its own and stays English; a library word
an entry passes itself is in OWN below.

    python3 packages/components/test/pseudo_entries.py     # a session already started

Prints PASS or FAIL per group of entries; the exit status is the number of failures.
"""
import json, os, re, shutil, subprocess, sys, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
from behaviour import check, failures  # noqa: E402

# What the library wrote by itself in English before stage 2: its table of strings, `{name}`
# standing for any text, and the words of keys and of the standard commands.
LIBRARY = ["Window Controls", "Close", "Minimize", "Zoom", "Expand {name}", "Collapse {name}", "Search",
           "No Items", "{name} Width", "Clear", "OK", "Cancel", "Copy", "Copied"]
KEYS = ["Space", "Ctrl", "Alt", "Shift", "Super", "Esc", "Enter", "Backspace", "Delete", "Tab", "Page Up", "Page Down", "Insert"]
COMMANDS = ["Undo", "Redo", "Cut", "Paste", "Select All", "Settings…", "Hide", "Quit", "Close Window"]
WORDS = [re.compile("^" + re.escape(w).replace(re.escape("{name}"), ".+") + "$") for w in LIBRARY + KEYS + COMMANDS]
PSEUDO = re.compile(r"⟦[^⟦⟧]*⟧")

# An entry that gives a control one of these words itself, as its own text: [entry file prefix, text].
OWN = []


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
        for name, folder in (("library", "packages/components"), ("tasks", "apps/tasks")):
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
                        for piece in english(v):
                            if any(w.match(piece) for w in WORDS) and not any(entry.startswith(e) and piece == t for e, t in OWN):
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
