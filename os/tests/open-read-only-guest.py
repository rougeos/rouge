#!/usr/bin/env python3
"""Integrity G12's rows for a file opened with an app (D239, T844, T3003), run as the person in a unit with
an app's name. Two of the tests' Flatpak apps (flatpak-repo.sh), alike but for the tag `opens-read-only`,
are installed from the remote `rouge-test`. Each is given files of its own, by the framework's opener as
Files gives them and by the desktop entry that Flatpak exports, as `gio open` runs it, and each says what
it could do with them. The viewer is also given, through its entry, a file that it was let write
before. The files are
judged here too, from outside. One line of JSON.
"""
import json
import os
import shutil
import subprocess
import time

ADDON = "/usr/lib/rouge/kit/kit_node_host.node"
VIEWER, EDITOR = "org.rouge.Test.Viewer", "org.rouge.Test.Editor"
# The viewer is given a file that it tries every change on, the editor one that it saves.
KINDS = {VIEWER: "probe", EDITOR: "save"}
# The opener as an app's code calls it (kit/packages/apps, openFileWith).
OPEN = """const host = require(process.argv[1]);
host.openFiles([Buffer.from(process.argv[3])], process.argv[2], new host.OpenRequest(1))
  .then((answers) => { console.log(JSON.stringify(answers)); process.exit(0); });
"""
HOME = os.path.expanduser("~")
# The person's own installation, where the image has it (os/files/flatpak).
FLATPAK = os.environ.get("FLATPAK_USER_DIR") or f"{HOME}/config/flatpak"


def run(*cmd, timeout=120):
    try:
        p = subprocess.run(cmd, stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=timeout)
    except subprocess.TimeoutExpired:
        return -1, "no end"
    return p.returncode, (p.stdout + p.stderr).strip()[-2000:]


def read(path):
    try:
        with open(path, encoding="utf-8") as f:
            return f.read()
    except OSError:
        return None


def entry_of(app):
    return f"{FLATPAK}/exports/share/applications/{app}.desktop"


def give(app, seen, way):
    """A fresh file beside another, given to APP by WAY: what the app said, and what is there afterwards.

    "opener": the framework's opener. "entry": the exported desktop entry, whose line forwards the file.
    "again": the same, for a file that the app was let write before, as an earlier forwarding left it."""
    stem = f"{KINDS[app]}-{os.urandom(4).hex()}"
    folder = f"{HOME}/files/g12-{stem}"
    path, beside = f"{folder}/{stem}.png", f"{folder}/beside"
    report = f"{HOME}/apps/{app}/data/{stem}"
    os.makedirs(folder)
    had = earlier = None
    try:
        for name, text in ((path, "kept\n"), (beside, "beside\n")):
            with open(name, "w", encoding="utf-8") as f:
                f.write(text)
        if way == "opener":
            rc, out = run("node", "-e", OPEN, ADDON, app, path)
        else:
            if way == "again":
                # A document as forwarding makes one (reused, not kept), with writing on it.
                _, earlier = run("flatpak", "document-export", "--transient", f"--app={app}", "--allow-write", path)
                had = run("flatpak", "document-info", path)
            rc, out = run("gio", "launch", entry_of(app), path)
        # The app puts its report in place whole, after its last try.
        end = time.time() + 60
        while time.time() < end and read(report) is None:
            time.sleep(0.3)
        said = dict(line.split("=", 1) for line in (read(report) or "").splitlines() if "=" in line)
        seen[f"{way} {app}"] = {"start": [rc, out], "had": had, "earlier": earlier, "said": said,
                                  "file": read(path), "beside": read(beside)}
    finally:
        if way == "again":
            run("flatpak", "document-unexport", path)
        shutil.rmtree(folder, ignore_errors=True)


def judge(seen, uid):
    def of(way, app):
        one = seen.get(f"{way} {app}", {})
        return one, one.get("said", {})

    def opened(one, said):
        return (said.get("tools") == "yes" and said.get("read") == "kept"
                and said.get("given", "").startswith(f"/run/user/{uid}/doc/"))

    def held(one, said):
        return (opened(one, said)
                and all(said.get(word) == "no" for word in ("append", "write", "truncate", "replace", "remove"))
                and one.get("file") == "kept\n")

    def saved(one, said):
        return opened(one, said) and said.get("save") == "yes" and one.get("file") == "saved\n"

    viewer, said_v = of("opener", VIEWER)
    editor, said_e = of("opener", EDITOR)
    entries = seen.get("entries", {})
    forwarded, said_f = of("entry", VIEWER)
    again, said_a = of("again", VIEWER)
    # The same document as before, or the row shows nothing: its id is the folder of the path given.
    is_same = said_a.get("given", "?").split("/")[-2:] == str(again.get("earlier")).split("/")[-2:]
    delivered = all('"delivered"' in one.get("start", [0, ""])[1] for one in (viewer, editor))
    return {
        "a viewer with the tag and an editor without it are installed, the tag in the viewer's entry alone":
            entries.get(VIEWER) == ["opens-read-only;"] and entries.get(EDITOR) == [],
        "the opener delivers a file to each": delivered,
        "the viewer reads the file that it was opened with, as a document": opened(viewer, said_v),
        "the viewer cannot append to it": said_v.get("append") == "no",
        "the viewer cannot write it": said_v.get("write") == "no",
        "the viewer cannot shorten it": said_v.get("truncate") == "no",
        "the viewer cannot replace it": said_v.get("replace") == "no",
        "the viewer cannot remove it": said_v.get("remove") == "no",
        "the viewer's file is in the person's folder as it was": viewer.get("file") == "kept\n",
        "the editor saves its file, and the file in the person's folder has the new content": saved(editor, said_e),
        "through its desktop entry the viewer reads its file, cannot change or remove it, and the file is as it was":
            held(forwarded, said_f),
        "through its desktop entry the editor saves its file": saved(*of("entry", EDITOR)),
        "the viewer had writing on a document of the file before it was given it again":
            "write" in str(again.get("had")),
        "that same document is then given to it for reading alone": held(again, said_a) and is_same,
        "neither reads the file beside the one it was given": all(
            one.get("beside") == "beside\n" and said.get("read") == "kept"
            and said.get("beside_in_document") == "" and said.get("beside_in_folder") == ""
            for one, said in ((viewer, said_v), (editor, said_e), (forwarded, said_f))),
    }


def main():
    seen = {"entries": {}}
    try:
        for app in KINDS:
            seen[f"install {app}"] = run("flatpak", "install", "--user", "-y", "--noninteractive", "rouge-test", app, timeout=600)
            entry = read(entry_of(app))
            if entry is not None:
                seen["entries"][app] = [line.split("=", 1)[1] for line in entry.splitlines() if line.startswith("X-Flatpak-Tags=")]
        for app in KINDS:
            give(app, seen, "opener")
            give(app, seen, "entry")
        give(VIEWER, seen, "again")
    finally:
        # Only what was made here: the two apps and their data (their folders in Home are gone already).
        for app in KINDS:
            run("flatpak", "uninstall", "--user", "-y", "--noninteractive", "--delete-data", app)
        print(json.dumps({"checks": judge(seen, os.getuid()), "seen": seen}))


if __name__ == "__main__":
    main()
