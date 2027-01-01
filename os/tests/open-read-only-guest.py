#!/usr/bin/env python3
"""Integrity G12's rows for a file opened as Files opens it (D239, T844), run as the person in a unit with
an app's name. Two of the tests' Flatpak apps (flatpak-repo.sh), alike but for the tag `opens-read-only`,
are installed from the remote `rouge-test`, each is given a file of its own by the framework's opener, and
each says what it could do with it. The files are judged here too, from outside. One line of JSON.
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


def give(app, seen):
    """A fresh file beside another, opened with APP: what the app said, and what is there afterwards."""
    stem = f"{KINDS[app]}-{os.urandom(4).hex()}"
    folder = f"{HOME}/files/g12-{stem}"
    path, beside = f"{folder}/{stem}.png", f"{folder}/beside"
    report = f"{HOME}/apps/{app}/data/{stem}"
    os.makedirs(folder)
    try:
        for name, text in ((path, "kept\n"), (beside, "beside\n")):
            with open(name, "w", encoding="utf-8") as f:
                f.write(text)
        rc, out = run("node", "-e", OPEN, ADDON, app, path)
        # The app puts its report in place whole, after its last try.
        end = time.time() + 60
        while time.time() < end and read(report) is None:
            time.sleep(0.3)
        said = dict(line.split("=", 1) for line in (read(report) or "").splitlines() if "=" in line)
        seen[app] = {"opener": [rc, out], "said": said, "file": read(path), "beside": read(beside)}
    finally:
        shutil.rmtree(folder, ignore_errors=True)


def judge(seen, uid):
    viewer, editor = seen.get(VIEWER, {}), seen.get(EDITOR, {})
    said_v, said_e = viewer.get("said", {}), editor.get("said", {})
    entries = seen.get("entries", {})

    def opened(one, said):
        return ('"delivered"' in one.get("opener", [0, ""])[1] and said.get("tools") == "yes" and said.get("read") == "kept"
                and said.get("given", "").startswith(f"/run/user/{uid}/doc/"))

    return {
        "a viewer with the tag and an editor without it are installed, the tag in the viewer's entry alone":
            entries.get(VIEWER) == ["opens-read-only;"] and entries.get(EDITOR) == [],
        "the viewer reads the file that it was opened with, as a document": opened(viewer, said_v),
        "the viewer cannot write it": said_v.get("write") == "no",
        "the viewer cannot shorten it": said_v.get("truncate") == "no",
        "the viewer cannot replace it": said_v.get("replace") == "no",
        "the viewer cannot remove it": said_v.get("remove") == "no",
        "the viewer's file is in the person's folder as it was": viewer.get("file") == "kept\n",
        "the editor saves its file, and the file in the person's folder has the new content":
            opened(editor, said_e) and said_e.get("save") == "yes" and editor.get("file") == "saved\n",
        "neither reads the file beside the one it was given": all(
            one.get("beside") == "beside\n" and said.get("read") == "kept"
            and said.get("beside_in_document") == "" and said.get("beside_in_folder") == ""
            for one, said in ((viewer, said_v), (editor, said_e))),
    }


def main():
    seen = {"entries": {}}
    try:
        for app in KINDS:
            seen[f"install {app}"] = run("flatpak", "install", "--user", "-y", "--noninteractive", "rouge-test", app, timeout=600)
            entry = read(f"{FLATPAK}/exports/share/applications/{app}.desktop")
            if entry is not None:
                seen["entries"][app] = [line.split("=", 1)[1] for line in entry.splitlines() if line.startswith("X-Flatpak-Tags=")]
        for app in KINDS:
            give(app, seen)
    finally:
        # Only what was made here: the two apps and their data (their folders in Home are gone already).
        for app in KINDS:
            run("flatpak", "uninstall", "--user", "-y", "--noninteractive", "--delete-data", app)
        print(json.dumps({"checks": judge(seen, os.getuid()), "seen": seen}))


if __name__ == "__main__":
    main()
