#!/usr/bin/env python3
"""Give the image's font folders and GStreamer plugins dates that follow
from their content.

Every file and folder of an image has one date. Two caches of a person's
trust a date, and kept what they had read from an older image after an
update:

- fontconfig holds a cache of a folder valid when the folder's date is
  exactly the one written in it, and among several valid caches it takes the
  newest file: a person's old one hid the image's new fonts (task T1147). A
  folder's cache holds its own files and the names of its subfolders, so
  that is what its date is taken from.
- GStreamer reads a plugin anew when its date or size differs from its list:
  a changed plugin of the same size kept its old entry (task T1157).

So the date is a fixed one less a number taken from the content: the same
content gives the same date in every build, other content another. The dates
lie before SOURCE_DATE_EPOCH, because fc-cache writes that one instead of
any later date.

Usage: content-dates.py [--check] [--folders DIR...] [--plugins DIR...]
  (SOURCE_DATE_EPOCH in the environment)
--folders dates every folder at and under DIR, --plugins every *.so file in
it. Prints "date path" for each, which normalize-layers reads. With --check
nothing is changed: it fails unless everything named has its date, and some
of each kind asked for is there.
"""
import argparse
import hashlib
import os
import sys

# How many dates there are: 34 years of seconds. Two contents of one folder
# share a date once in a billion.
SPAN = 1 << 30


def date_of(digest, epoch):
    return epoch - 1 - int.from_bytes(digest[:8], "big") % SPAN


def file_digest(path):
    with open(path, "rb") as f:
        return hashlib.file_digest(f, "sha256").digest()


def folder_digest(path):
    h = hashlib.sha256()
    for name in sorted(os.listdir(path)):
        full = os.path.join(path, name)
        h.update(os.fsencode(name) + b"\0")
        if os.path.isdir(full):
            h.update(b"folder\0")
        elif os.path.exists(full):
            h.update(file_digest(full))
        else:
            h.update(b"link\0" + os.fsencode(os.readlink(full)) + b"\0")
    return h.digest()


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--folders", nargs="+", default=[])
    ap.add_argument("--plugins", nargs="+", default=[])
    a = ap.parse_args()
    epoch = int(os.environ["SOURCE_DATE_EPOCH"])
    if epoch <= SPAN:
        raise SystemExit("content-dates: SOURCE_DATE_EPOCH is too early")
    folders = [path for root in a.folders for path, _, _ in os.walk(root)]
    plugins = sorted(e.path for root in a.plugins if os.path.isdir(root) for e in os.scandir(root)
                     if e.name.endswith(".so") and e.is_file(follow_symlinks=False))
    wrong = 0
    for path, digest in [(p, folder_digest) for p in folders] + [(p, file_digest) for p in plugins]:
        date = date_of(digest(path), epoch)
        if not a.check:
            os.utime(path, (date, date))
            print(f"{date} {path}")
        elif int(os.stat(path).st_mtime) != date:
            print(f"content-dates: {path} has not the date of its content", file=sys.stderr)
            wrong += 1
    if a.check:
        print(f"content-dates: {len(folders)} folders and {len(plugins)} plugins checked, {wrong} wrong")
        if wrong or (a.folders and not folders) or (a.plugins and not plugins):
            sys.exit(1)


if __name__ == "__main__":
    main()
