#!/usr/bin/env python3
"""Part of stage 3, inside `box`: the build makes programs and then runs them,
and they load libraries of the build machine. Finds each such program in the
files `gn gen` wrote (a program that some step of the goals reads, and each
goal), and asks this machine's own loader for each library it is linked with.
What a program loads only by itself while running is not seen here.

    tools/chromium/box WORK python3 -I /scripts/libs.py OUT GOAL...
"""
import ctypes
import glob
import os
import re
import struct
import sys

# The rules of ninja that make a program, whatever the toolchain.
PROGRAM_RULE = re.compile(r"(^|_)(link|rust_bin)$")


def programs(out):
    """{program: {variable: value}} of every program the ninja files declare."""
    found = {}
    for folder, _, names in os.walk(out):
        for name in (n for n in names if n.endswith(".ninja")):
            with open(os.path.join(folder, name), errors="replace") as f:
                current = None
                for line in f:
                    if line.startswith("build "):
                        outputs, _, rest = line[6:].partition(": ")
                        rule = rest.split(" ", 1)[0].strip()
                        current = None
                        if PROGRAM_RULE.search(rule):
                            current = found.setdefault(os.path.normpath(outputs.split(" ")[0]), {})
                    elif current is not None and line.startswith("  ") and "=" in line:
                        key, _, value = line.strip().partition("=")
                        current[key.strip()] = value.strip()
                    else:
                        current = None
    return found


def soname(path):
    """The name the loader knows an ELF library by, or None."""
    with open(path, "rb") as f:
        head = f.read(64)
        if head[:6] != b"\x7fELF\x02\x01":
            return None
        table, = struct.unpack_from("<Q", head, 0x28)
        each, count = struct.unpack_from("<HH", head, 0x3a)
        f.seek(table)
        raw = f.read(each * count)
        entries = [struct.unpack_from("<IIQQQQI", raw, i * each) for i in range(count)]
        for entry in entries:
            if entry[1] != 6:  # .dynamic
                continue
            f.seek(entry[4])
            dynamic = f.read(entry[5])
            strings = entries[entry[6]]
            for tag, value in struct.iter_unpack("<qQ", dynamic):
                if tag == 14:  # DT_SONAME
                    f.seek(strings[4] + value)
                    return f.read(512).split(b"\0")[0].decode()
    return None


def wanted(sysroot, name):
    """What the loader is asked for when a program is linked with -lNAME: the
    library's own name; "" for a static one; None when the sysroot lacks it."""
    folders = [f for pattern in ("usr/lib/*-linux-gnu", "lib/*-linux-gnu", "usr/lib", "lib",
                                 "usr/lib/gcc/*-linux-gnu/*") for f in glob.glob(os.path.join(sysroot, pattern))]
    for folder in folders:
        path = os.path.join(folder, f"lib{name}.so")
        if os.path.islink(path) and os.readlink(path).startswith("/"):
            path = sysroot + os.readlink(path)
        if not os.path.isfile(path):
            continue
        with open(path, "rb") as f:
            start = f.read(4096)
        if start.startswith(b"\x7fELF"):
            return soname(path) or os.path.basename(os.path.realpath(path))
        # A linker script, as libm.so: the first shared library it names.
        named = re.search(rb"(lib[\w+.-]*\.so\.[\d.]+)", start)
        return named.group(1).decode() if named else ""
    if any(os.path.isfile(os.path.join(f, f"lib{name}.a")) for f in folders):
        return ""
    return None


def load(name):
    """Why this machine cannot load it, or None."""
    try:
        ctypes.CDLL(name)
    except OSError as error:
        return str(error)
    return None


def judge(out, used, load=load):
    """(the programs looked at, what is missing as {what: [programs]})."""
    looked, missing, names = [], {}, {}
    for program, variables in sorted(programs(out).items()):
        if program not in used:
            continue
        sysroot = re.search(r"--sysroot=(\S+)", variables.get("ldflags", ""))
        # A program of the target (arm64) does not run on this machine.
        if not sysroot or "amd64" not in sysroot[1]:
            continue
        looked.append(program)
        for flag in variables.get("libs", "").split():
            if not flag.startswith("-l"):
                continue
            key = (sysroot[1], flag[2:])
            if key not in names:
                name = wanted(os.path.normpath(os.path.join(out, sysroot[1])), flag[2:])
                if name is None:
                    names[key] = f"{flag} is not in the sysroot"
                else:
                    names[key] = load(name) if name else None
            if names[key]:
                missing.setdefault(names[key], []).append(program)
    return looked, missing


def main(out, *goals):
    with open(os.path.join(out, "inputs.txt")) as f:
        used = {os.path.normpath(line.strip()) for line in f}
    used.update(goals)
    looked, missing = judge(out, used)
    declared = programs(out)  # TEMPORARY: why some programs are left out.
    raw = [line.strip() for line in open(os.path.join(out, "inputs.txt"))]
    for n in ("torque", "mksnapshot", "nasm", "v8_context_snapshot_generator"):
        print(f"DEBUG {n}: declared={[k for k in declared if os.path.basename(k) == n]} "
              f"inputs={[r for r in raw if os.path.basename(r) == n][:4]} "
              f"ldflags={declared.get(n, {}).get('ldflags', '')[:600]!r} libs={declared.get(n, {}).get('libs')!r}")
    if not looked:
        sys.exit("no program found in the ninja files: nothing was checked")
    print(f"{out}: {len(looked)} programs of the build machine: {' '.join(looked)}")
    for what, who in sorted(missing.items()):
        print(f"NOT LOADABLE: {what} (wanted by {' '.join(who[:6])}{' and more' if len(who) > 6 else ''})")
    if missing:
        sys.exit(1)
    print(f"{out}: every library they are linked with loads")


if __name__ == "__main__":
    main(*sys.argv[1:])
