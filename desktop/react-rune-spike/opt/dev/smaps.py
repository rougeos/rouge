#!/usr/bin/env python3
"""Breaks a process's memory down by owner from /proc/PID/smaps: PSS, private and shared per
category. Anonymous memory is split by shape, which is a heuristic and is labelled as such:
glibc arenas are 64 MiB-aligned reservations named by their size, thread stacks are 8 MiB (+guard)
or the stack size the runtime asks for, the rest is "other anonymous" (JavaScript heaps, mmap'd
allocations, code space).

    opt/dev/smaps.py PID        -> JSON
"""
import json, re, sys

HDR = re.compile(r"^([0-9a-f]+)-([0-9a-f]+) (\S+) \S+ \S+ \S+\s*(.*)$")


def category(path, size, perms):
    p = path
    if p.endswith(".node") or "rune_react_host" in p:
        return "addon (.node)"
    if re.search(r"/(node|bun|deno|qjs-rune|rr-node|rr-[\w-]+)$", p) or p.endswith("/llrt"):
        return "runtime binary"
    if re.search(r"\.(ttf|otf|ttc|pfb|woff2?)$", p, re.I):
        return "font files"
    if "fontconfig" in p or p.endswith(".cache-9") or p.endswith(".cache-8"):
        return "fontconfig cache"
    if p.startswith("/memfd:") or p.startswith("/dev/shm") or "wayland" in p or "shm" in p.lower():
        return "shared buffers (memfd/shm)"
    if p == "[heap]":
        return "malloc main heap ([heap])"
    if p == "[stack]":
        return "main stack"
    if p.startswith("[") or p.startswith("/dev/"):
        return "kernel/special"
    if ".so" in p or "/lib" in p:
        return "shared libraries"
    if p:
        return "other files"
    mib = size / (1024 * 1024)
    if 7.9 < mib < 8.1 or 0.9 < mib < 1.1 and "rw" in perms:
        return "anon: thread-stack-sized"
    if 60 < mib <= 64.1:
        return "anon: malloc-arena-sized"
    return "anon: other (JS heaps, mmap'd allocations)"


def breakdown(pid):
    cats = {}
    cur = None
    for line in open(f"/proc/{pid}/smaps"):
        m = HDR.match(line)
        if m:
            lo, hi, perms, path = int(m.group(1), 16), int(m.group(2), 16), m.group(3), m.group(4).strip()
            cur = cats.setdefault(category(path, hi - lo, perms), {"pss": 0, "private": 0, "shared": 0, "rss": 0, "maps": 0})
            cur["maps"] += 1
            continue
        if cur is None:
            continue
        k, _, v = line.partition(":")
        if k == "Pss":
            cur["pss"] += int(v.split()[0])
        elif k == "Rss":
            cur["rss"] += int(v.split()[0])
        elif k in ("Private_Clean", "Private_Dirty"):
            cur["private"] += int(v.split()[0])
        elif k in ("Shared_Clean", "Shared_Dirty"):
            cur["shared"] += int(v.split()[0])
    return dict(sorted(cats.items(), key=lambda kv: -kv[1]["pss"]))


if __name__ == "__main__":
    print(json.dumps(breakdown(int(sys.argv[1])), indent=1))
