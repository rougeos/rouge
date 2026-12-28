#!/usr/bin/env python3
"""Store identical files once, as hard links: link-identical.py [--expect-some] [--only DIR]... DIR...

For the compiled locales (T095): localedef writes many identical files
(LC_COLLATE, LC_CTYPE and others are the same for most locales), and
BuildStream's artifacts keep no hard links, so every copy reached the image
as a file of its own: 1,018 MB in the layer for 233 MB of content. A hard
link survives the rest of the pipeline: build-oci writes it as a tar link
entry, layerkeep keeps it in its target's layer (spec 29), and composefs
keeps it as one inode.

Two regular files are linked when their bytes, mode, owner, group, time
and extended attributes are all the same, so that the tree differs only in
how many names each inode has. The first path in byte order is kept; every
other becomes a hard link to it. The result does not depend on the order in
which the file system lists directories. With --expect-some, linking
nothing is an error (the files' times or owners no longer agree, say).

--only DIR, under one of the DIRs walked: only names under it become links.
The file kept is then the first identical one outside it, else the first in
it; the rest of the tree stays as it was. For the image's app installation,
whose files are copies of the image's own (task T515).
"""
import hashlib
import os
import sys
from collections import defaultdict


def key(p, st):
    h = hashlib.sha256()
    with open(p, "rb") as f:
        for b in iter(lambda: f.read(1 << 20), b""):
            h.update(b)
    xattrs = tuple(sorted((a, os.getxattr(p, a, follow_symlinks=False))
                          for a in os.listxattr(p, follow_symlinks=False)))
    return (st.st_size, h.digest(), st.st_mode, st.st_uid, st.st_gid, st.st_mtime_ns, xattrs)


def main(dirs, expect_some, only=()):
    groups = defaultdict(list)
    for top in dirs:
        for dirpath, dirnames, filenames in os.walk(top):
            for fn in filenames:
                p = os.path.join(dirpath, fn)
                st = os.lstat(p)
                if os.path.isfile(p) and not os.path.islink(p) and st.st_size > 0:
                    groups[key(p, st)].append(p)
    files = linked = saved = 0
    for k, paths in groups.items():
        paths.sort(key=os.fsencode)
        under = [p for p in paths if any(p.startswith(o.rstrip("/") + "/") for o in only)]
        if only:
            # A name outside comes first, to be what the ones under it link to.
            paths = ([p for p in paths if p not in under][:1] or under[:1]) + under
        files += len(paths)
        first = paths[0]
        for p in paths[1:]:
            if p == first:
                continue
            if os.path.samefile(first, p):
                continue
            tmp = p + ".link-identical"
            os.link(first, tmp)
            os.replace(tmp, p)
            linked += 1
            saved += k[0]
    print(f"link-identical: {files} files, {linked} made hard links, {saved} bytes stored once instead of again")
    if expect_some and not linked:
        raise SystemExit("link-identical: no identical files found, and some were expected")


if __name__ == "__main__":
    args = sys.argv[1:]
    expect = "--expect-some" in args
    args = [a for a in args if a != "--expect-some"]
    only = []
    while "--only" in args[:-1]:
        at = args.index("--only")
        only.append(args[at + 1])
        del args[at:at + 2]
    if not args or "--only" in args:
        raise SystemExit(__doc__)
    main(args, expect, only)
