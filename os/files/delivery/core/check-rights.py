#!/usr/bin/env python3
"""Stops the image's build when an app of the image asks for more than the
repository says (task T515): check-rights.py RIGHTS INSTALLATION ARCH FRAMEWORK PLATFORM

RIGHTS holds one file for each app, named by its id: the metadata the image
accepts, line for line, under the group each line is in. A line of an app's
metadata that its file does not have under that group is refused, and so is
an app with no file. Fewer lines are accepted. @ARCH@, @FRAMEWORK@ and
@PLATFORM@ in a file stand for this build's.

It refuses, too, an app that Flatpak has no name for: Software and the apps
service would show its id (task T2851). Flatpak takes the name, when it
installs the app, from the entry that os/tools/app-catalogue packs into it.
"""
import os
import sys


def lines(text):
    """{(group, line)} of a metadata file."""
    group, found = None, set()
    for line in text.split("\n"):
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        if line.startswith("["):
            group = line
            found.add((group, ""))
        else:
            found.add((group, line))
    return found


def refused(rights, installation, arch, framework, platform):
    """What is wrong with the apps of the installation: a list of sentences."""
    apps = os.path.join(installation, "app")
    ids = sorted(os.listdir(apps)) if os.path.isdir(apps) else []
    wrong = [] if ids else [f"no app in {installation}"]
    for app in ids:
        try:
            with open(os.path.join(rights, app), encoding="utf-8") as f:
                allowed = lines(f.read().replace("@ARCH@", arch).replace("@FRAMEWORK@", framework).replace("@PLATFORM@", platform))
        except FileNotFoundError:
            wrong.append(f"{app} has no list of rights")
            continue
        # What Flatpak wrote when it installed the app; a key of it ends in a zero byte.
        with open(os.path.join(apps, app, "current/active/deploy"), "rb") as f:
            if b"appdata-name\0" not in f.read():
                wrong.append(f"{app} has no name: no catalogue entry in its files")
        with open(os.path.join(apps, app, "current/active/metadata"), encoding="utf-8") as f:
            asked = lines(f.read())
        wrong += [f"{app} asks for what its list does not have: {group} {line}".rstrip()
                  for group, line in sorted(asked - allowed, key=str)]
    return wrong


if __name__ == "__main__":
    if len(sys.argv) != 6:
        raise SystemExit(__doc__)
    found = refused(*sys.argv[1:])
    for sentence in found:
        print(sentence)
    raise SystemExit(1 if found else 0)
