#!/usr/bin/env python3
"""Give each font folder of the image a date that follows from its content.

fontconfig holds a cache of a folder valid when the folder's date is exactly
the one written in the cache, and among several valid caches it takes the
newest file. With one date for every folder of every image, a cache that a
person or an app made under an older image stayed valid after an update and
won over the image's own: new fonts were not found (task T1147).

So the date is a fixed one less a number taken from what is in the folder:
the same content gives the same date in every build, other content another.
A folder's cache holds its own files and the names of its subfolders, so
that is what counts. The dates lie before SOURCE_DATE_EPOCH, because
fc-cache writes that one instead of any later date.

Usage: font-dates.py FONT_DIR     (SOURCE_DATE_EPOCH in the environment)
"""
import hashlib
import os
import sys

# How many dates there are: 34 years of seconds. Two contents of one folder
# share a date once in a billion.
SPAN = 1 << 30


def folder_date(path, epoch):
    h = hashlib.sha256()
    for name in sorted(os.listdir(path)):
        full = os.path.join(path, name)
        h.update(os.fsencode(name) + b"\0")
        if os.path.isdir(full):
            h.update(b"folder\0")
        elif os.path.exists(full):
            with open(full, "rb") as f:
                h.update(hashlib.file_digest(f, "sha256").digest())
        else:
            h.update(b"link\0" + os.fsencode(os.readlink(full)) + b"\0")
    return epoch - 1 - int.from_bytes(h.digest()[:8], "big") % SPAN


def main():
    root, epoch = sys.argv[1], int(os.environ["SOURCE_DATE_EPOCH"])
    if epoch <= SPAN:
        raise SystemExit("font-dates: SOURCE_DATE_EPOCH is too early")
    for path, _, _ in os.walk(root):
        date = folder_date(path, epoch)
        os.utime(path, (date, date))
        print(f"{date} {path}")


if __name__ == "__main__":
    main()
