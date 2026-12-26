#!/usr/bin/env python3
"""Firmware the kernel as built can use, and the check that the image has it.

    firmware.py keep --firmware DIR --kernel ROOT --out DIR --report FILE --list FILE
    firmware.py check --root ROOT --unfiltered FILE [--absent DIR/]...

keep: copies into --out the part of the firmware tree DIR (linux-firmware as
freedesktop-sdk installs it: zstd-compressed files and symbolic links) that
the kernel staged at ROOT can ask for. Nothing is listed by hand except the
ALWAYS table below; the rest is derived from the kernel:

  - every firmware name a module declares (MODULE_FIRMWARE, `modinfo -F
    firmware`), and every name a built-in driver declares
    (modules.builtin.modinfo), wildcards included;
  - every firmware path the drivers' code names without declaring it: the
    printable strings of every module and, when the kernel ships it (our
    kernel's relink kit), of vmlinux.

Files are judged by group, not one by one, because drivers try names they do
not declare (older API versions of a declared file, files chosen by board or
by chip at run time): a group is a directory two levels deep (intel/iwlwifi,
qcom/sm8250, ath11k/WCN6855) or, for a file one level deep, its top directory
(mellanox, amd-ucode). Files at the top of the tree are always kept. A group
is kept when a declared name falls in it, when a string names it ("qcom/
sm8250/", or "nvidia/%s" for every nvidia/ group, or a bare "ath11k" with
"WCN6855/..." for drivers that join the two at run time), or when ALWAYS
lists it. A symbolic link kept keeps what it points to. When in doubt, keep:
every rule only adds.

--report gets the groups kept and removed, with sizes and the reason each
was kept. --list gets every path of the unfiltered tree, for the check.

check: for every firmware name a module or built-in driver of the image at
ROOT declares, every file of the unfiltered tree that the name matches
(itself, or compressed with .zst or .xz) must be in ROOT and readable; and no
link in ROOT's firmware tree may dangle. A superseded file (SUPERSEDED) may
be absent where its newer version is in ROOT. Exit status 1 otherwise. --absent
names a directory of linux-firmware that this image leaves out on purpose
(rouge-nvidia: nvidia/, which only nouveau asks for, T1508): its files are
not asked for, and one that is there is a problem.
"""
import argparse
import fnmatch
import gzip
import lzma
import os
import re
import shutil
import struct
import subprocess
import sys
from collections import defaultdict

FW = "usr/lib/firmware"
SUFFIXES = (".zst", ".xz")
GLOB = re.compile(r"[*?\[]")

# Loaded by name at run time by code that neither declares the name nor holds
# it as a string the scan can see. Each entry says why.
ALWAYS = {
    # AMD CPU microcode: loaded by the built-in microcode loader, from a name
    # it formats ("amd-ucode/microcode_amd_fam%02xh.bin"). Built-in code is
    # only scanned when vmlinux is staged (our kernel's kit); fdsdk's kernel
    # does not ship it.
    "amd-ucode": "CPU microcode, built-in loader",
}

# Firmware versions that a driver only falls back to, left out where the newer
# one is beside it: (directory, old, new), the version as the file name holds
# it. nouveau tries 570.144 before 535.113.01 and goes on to the older only
# when a file cannot be loaded, or by an option naming it (task T322).
SUPERSEDED = (("nvidia/", "535.113.01", "570.144"),)


def superseded(path, present):
    """Whether `present` holds the newer version of the file `path`."""
    d, name = os.path.split(path)
    return any(path.startswith(top) and f"-{old}." in name
               and os.path.join(d, name.replace(f"-{old}.", f"-{new}.")) in present
               for top, old, new in SUPERSEDED)


def follow(entries, path):
    """The entry `path` leads to, links of the tree followed, those of its
    directories too (nvidia/ga104/gsp is one)."""
    for _ in range(20):
        parts = path.split("/")
        for i in range(1, len(parts) + 1):
            head = "/".join(parts[:i])
            if entries.get(head, ("",))[0] == "l":
                t = os.path.join(os.path.dirname(head), entries[head][2], *parts[i:])
                path = os.path.normpath(t)
                break
        else:
            return path
    return path


def drop_superseded(entries, kept):
    """`kept` less the superseded files, but for those that a link of another
    name leads to (nouveau's 570.144 bootloader is a link to 535's). A link to
    a whole directory asks for no file of it."""
    old = {p for p in kept if superseded(p, kept)}
    wanted = {follow(entries, p) for p in kept - old if entries[p][0] == "l"}
    return (kept - old) | (old & wanted)


# ---------------------------------------------------------------- the kernel

def read_module(path):
    with open(path, "rb") as f:
        data = f.read()
    if path.endswith(".zst"):
        data = subprocess.run(["zstd", "-dcq"], input=data, stdout=subprocess.PIPE, check=True).stdout
    elif path.endswith(".xz"):
        data = lzma.decompress(data)
    elif path.endswith(".gz"):
        data = gzip.decompress(data)
    return data


def modinfo(data, path):
    """The fields of an ELF64 little-endian module's .modinfo section."""
    if data[:6] != b"\x7fELF\x02\x01":
        raise SystemExit(f"{path}: not a 64-bit little-endian ELF file")
    shoff = struct.unpack_from("<Q", data, 0x28)[0]
    shentsize, shnum, shstrndx = struct.unpack_from("<HHH", data, 0x3A)
    secs = [struct.unpack_from("<IIQQQQ", data, shoff + i * shentsize) for i in range(shnum)]
    stro = secs[shstrndx][4]
    for name, _t, _f, _a, off, size in secs:
        if data[stro + name:data.index(b"\0", stro + name)] == b".modinfo":
            return [x.decode("utf-8", "replace") for x in data[off:off + size].split(b"\0") if x]
    return []


STRING = re.compile(rb"[\x20-\x7e]{3,}")
# Strings kept for the search: paths, and single words that could be a
# directory name (a driver that joins "ath11k" and "WCN6855/hw2.0").
TOKEN = re.compile(rb"[A-Za-z0-9_.-]{3,40}")


def kernel(root, with_strings):
    """Declared firmware names, modules read, and strings (a set)."""
    declared, strings, modules = set(), set(), 0
    mods = os.path.join(root, "usr/lib/modules")
    blobs = []
    for dirpath, dirnames, filenames in os.walk(mods):
        dirnames.sort()
        for fn in sorted(filenames):
            p = os.path.join(dirpath, fn)
            if re.search(r"\.ko(\.zst|\.xz|\.gz)?$", fn) and not os.path.islink(p):
                data = read_module(p)
                modules += 1
                declared.update(x[len("firmware="):] for x in modinfo(data, p) if x.startswith("firmware="))
                if with_strings:
                    blobs.append(data)
            elif fn == "modules.builtin.modinfo":
                with open(p, "rb") as f:
                    for x in f.read().split(b"\0"):
                        m = re.match(rb"[^.]+\.firmware=(.+)", x)
                        if m:
                            declared.add(m.group(1).decode())
    vmlinux = []
    if with_strings:
        for dirpath, dirnames, filenames in os.walk(root):
            dirnames.sort()
            if "vmlinux" in filenames and not dirpath.startswith(mods):
                vmlinux.append(os.path.join(dirpath, "vmlinux"))
        for p in vmlinux:
            with open(p, "rb") as f:
                blobs.append(f.read())
        for data in blobs:
            strings.update(x.decode() for x in STRING.findall(data) if b"/" in x or TOKEN.fullmatch(x))
    return declared, strings, modules, vmlinux


# ------------------------------------------------------------ firmware tree

def tree(top):
    """Every file and link under top: {relative path: (kind, size, target)}."""
    out = {}
    for dirpath, dirnames, filenames in os.walk(top):
        dirnames.sort()
        for name in sorted(dirnames + filenames):
            p = os.path.join(dirpath, name)
            rel = os.path.relpath(p, top)
            st = os.lstat(p)
            if os.path.islink(p):
                out[rel] = ("l", 0, os.readlink(p))
            elif os.path.isfile(p):
                out[rel] = ("f", st.st_size, "")
    return out


def logical(p):
    for s in SUFFIXES:
        if p.endswith(s):
            return p[:-len(s)]
    return p


def group(p):
    c = p.split("/")
    if len(c) >= 3:
        return "/".join(c[:2])
    return c[0] if len(c) == 2 else ""


def matches(name, entries_by_logical):
    """Paths of the tree a declared name designates."""
    if GLOB.search(name):
        return [p for lg, ps in entries_by_logical.items() if fnmatch.fnmatchcase(lg, name) for p in ps]
    return entries_by_logical.get(name, [])


def decide(entries, declared, strings):
    by_logical = defaultdict(list)
    for p in entries:
        by_logical[logical(p)].append(p)
    groups = defaultdict(list)
    for p in entries:
        groups[group(p)].append(p)
    why = defaultdict(set)
    why[""].add("top of the tree")
    for n in sorted(declared):
        for p in matches(n, by_logical):
            why[group(p)].add("declared")
        if not GLOB.search(n):
            why[group(n)].add("declared")
    # Strings. A firmware path in code starts the string or follows a format
    # ("%s/" excluded); source file names that the kernel keeps for its
    # messages ("drivers/net/ethernet/mellanox/...") must not count, so the
    # group may not follow a path character.
    with_slash = [s for s in strings if "/" in s]
    exact = set(strings)

    def named(prefix):
        r = re.compile(r"(?:^|[^A-Za-z0-9_./-])" + re.escape(prefix))
        return any(r.search(s) for s in with_slash if prefix in s)

    for g in groups:
        if not g or why[g]:
            continue
        if named(g + "/") or g in exact:
            why[g].add("named in code")
            continue
        if "/" in g:
            top, sub = g.split("/", 1)
            if named(top + "/%"):
                why[g].add(f"named in code ({top}/%...)")
            elif top in exact and any(s == sub or s.startswith(sub + "/") for s in exact):
                why[g].add(f"named in code ({top} and {sub}/...)")
    for g, reason in ALWAYS.items():
        if g in groups:
            why[g].add(reason)
    kept = {p for g, ps in groups.items() if why[g] for p in ps}
    # A kept link keeps what it points to (a file, or a whole directory).
    todo = [p for p in kept if entries[p][0] == "l"]
    while todo:
        p = todo.pop()
        t = os.path.normpath(os.path.join(os.path.dirname(p), entries[p][2]))
        for q in [t] + [q for q in entries if q.startswith(t + "/")]:
            if q in entries and q not in kept:
                kept.add(q)
                why[group(q)].add("target of a kept link")
                if entries[q][0] == "l":
                    todo.append(q)
    return drop_superseded(entries, kept), groups, why


# ----------------------------------------------------------------- commands

def cmd_keep(a):
    src = os.path.join(a.firmware, FW)
    entries = tree(src)
    declared, strings, modules, vmlinux = kernel(a.kernel, True)
    if modules < 100:
        raise SystemExit(f"only {modules} modules under {a.kernel}: is the kernel staged there?")
    kept, groups, why = decide(entries, declared, strings)
    dst = os.path.join(a.out, FW)
    for p in sorted(kept):
        s, d = os.path.join(src, p), os.path.join(dst, p)
        os.makedirs(os.path.dirname(d), exist_ok=True)
        if entries[p][0] == "l":
            os.symlink(entries[p][2], d)
        else:
            shutil.copy2(s, d)
    size = lambda ps: sum(entries[p][1] for p in ps)
    total, kept_b = size(entries), size(kept)
    with open(a.report, "w") as r:
        r.write(f"modules {modules}; vmlinux scanned: {', '.join(os.path.relpath(v, a.kernel) for v in vmlinux) or 'none'}\n")
        r.write(f"declared names {len(declared)}; strings {len(strings)}\n")
        r.write(f"entries {len(entries)} kept {len(kept)}; bytes {total} kept {kept_b} removed {total - kept_b}\n")
        for g in sorted(groups, key=lambda g: (-size(groups[g]), g)):
            ks = [p for p in groups[g] if p in kept]
            state = "keep" if ks else "remove"
            r.write(f"{state:6} {size(groups[g]):>11} {len(groups[g]):>5} {g or '(top)'}"
                    f"{'  ' + '; '.join(sorted(why[g])) if why[g] else ''}\n")
    with open(a.list, "w") as f:
        for p in sorted(entries):
            f.write(p + "\n")
    print(f"firmware: kept {len(kept)} of {len(entries)} entries, {kept_b} of {total} bytes; "
          f"{sum(1 for g in groups if not why[g])} groups removed; report in {a.report}")


def cmd_check(a):
    with open(a.unfiltered) as f:
        full = [l.rstrip("\n") for l in f if l.strip()]
    by_logical = defaultdict(list)
    for p in full:
        by_logical[logical(p)].append(p)
    declared, _s, modules, _v = kernel(a.root, False)
    present = {p for p in full if os.path.lexists(os.path.join(a.root, FW, p))}
    absent = tuple(a.absent)
    if modules < 100:
        raise SystemExit(f"only {modules} modules under {a.root}")
    fw = os.path.join(a.root, FW)
    bad = []
    named = 0
    for n in sorted(declared):
        ps = matches(n, by_logical)
        named += bool(ps)
        for p in ps:
            if (not p.startswith(absent) and not os.path.isfile(os.path.join(fw, p))
                    and not superseded(p, present)):
                bad.append(f"declared {n}: {p} is in linux-firmware but not in the image")
    bad += [f"{p}: left out of this image on purpose, and is in it"
            for p in full if p.startswith(absent) and os.path.lexists(os.path.join(fw, p))]
    for dirpath, dirnames, filenames in os.walk(fw):
        for fn in dirnames + filenames:
            p = os.path.join(dirpath, fn)
            if os.path.islink(p) and not os.path.exists(p):
                bad.append(f"{os.path.relpath(p, fw)}: link to a missing file")
    print(f"firmware check: {modules} modules, {len(declared)} declared names, {named} of them in linux-firmware, "
          f"{len(bad)} problems")
    for b in bad:
        print("  " + b)
    return 1 if bad else 0


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)
    k = sub.add_parser("keep")
    k.add_argument("--firmware", required=True)
    k.add_argument("--kernel", required=True)
    k.add_argument("--out", required=True)
    k.add_argument("--report", required=True)
    k.add_argument("--list", required=True)
    c = sub.add_parser("check")
    c.add_argument("--root", required=True)
    c.add_argument("--unfiltered", required=True)
    c.add_argument("--absent", action="append", default=[], metavar="DIR/")
    a = ap.parse_args()
    sys.exit(cmd_keep(a) if a.cmd == "keep" else cmd_check(a))


if __name__ == "__main__":
    main()
