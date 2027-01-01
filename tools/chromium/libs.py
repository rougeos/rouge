#!/usr/bin/env python3
"""Part of stage 3, inside `box`. First: every file the goals are made from is on
the disk or written by a step, and every program a command calls by a bare name
is on this machine.

Then: the build makes programs and then runs them,
and they load libraries of the build machine. Finds each such program in the
files `gn gen` wrote (each program that a goal is made from, at any depth), and asks this machine's own loader for each library it is linked with.
What a program loads only by itself while running is not seen here.

    ninja -t commands GOAL... | python3 -I libs.py OUT GOAL...     (in `box`)
"""
import ctypes
import glob
import os
import re
import shutil
import struct
import sys

# The rules of ninja that make a program, whatever the toolchain.
PROGRAM_RULE = re.compile(r"(^|_)(link|rust_bin)$")


def paths(text):
    """The paths of one side of a `build` line, ninja's escapes undone."""
    return [os.path.normpath(re.sub(r"\$(.)", r"\1", p)) for p in re.findall(r"(?:\$.|[^ $\n])+", text)
            if p not in ("|", "||", "|@")]


def graph(out):
    """(what each output is made from, {program: {variable: value}}), as the
    ninja files declare them. Every kind of input counts, the order-only ones
    too: `ninja -t inputs` does not list a program that an action only waits for."""
    made_from, found = {}, {}
    for folder, _, names in os.walk(out):
        for name in (n for n in names if n.endswith(".ninja")):
            with open(os.path.join(folder, name), errors="replace") as f:
                current = None
                for line in f:
                    if line.startswith("build "):
                        outputs, _, rest = line[6:].partition(": ")
                        rule, _, inputs = rest.strip().partition(" ")
                        outputs, inputs = paths(outputs), paths(inputs)
                        for output in outputs:
                            made_from.setdefault(output, []).extend(inputs)
                        current = found.setdefault(outputs[0], {}) if PROGRAM_RULE.search(rule) else None
                    elif current is not None and line.startswith("  ") and "=" in line:
                        key, _, value = line.strip().partition("=")
                        current[key.strip()] = value.strip()
                    else:
                        current = None
    return made_from, found


def needed(made_from, goals):
    """Everything the goals are made from, and the goals."""
    seen, left = set(), list(goals)
    while left:
        path = left.pop()
        if path not in seen:
            seen.add(path)
            left.extend(made_from.get(path, ()))
    return seen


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


def judge(out, goals, load=load):
    """(the programs looked at, what is missing as {what: [programs]})."""
    looked, missing, names = [], {}, {}
    made_from, found = graph(out)
    used = needed(made_from, goals)
    for program, variables in sorted(found.items()):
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


# What the browser's build runs, and the program whose library was missed once: a
# walk that does not reach these has looked at too little to mean anything.
RUNS = ("mksnapshot", "torque", "v8_context_snapshot_generator")


def absent(out, made_from, goals):
    """(every file the goals are made from, at any depth; those of them that no
    step writes and that are not on the disk)."""
    used = needed(made_from, goals)
    return used, sorted(p for p in used if p not in made_from and not os.path.exists(os.path.join(out, p)))


# Names that mean a program of the machine also when they are an argument.
TOOLS = {"awk", "bash", "bison", "eu-strip", "flex", "gperf", "java", "m4", "node", "objcopy", "objdump", "perl",
         "pkg-config", "pkgconf", "python", "python3", "readelf", "ruby", "sh", "strip"}
BUILTINS = {"(", ":", "[", "cd", "echo", "exec", "exit", "export", "test", "true"}


def tools(commands):
    """{name: a command that calls it} for each program named with no folder:
    the first word of a command, and any argument or `=value` in TOOLS."""
    found = {}
    for command in commands:
        for part in re.split(r" (?:&&|\|\||;|\|) ", command.strip()):
            words = [w.strip("\"'()") for w in part.split()]
            while words and re.match(r"\w+=", words[0]):
                del words[0]
            if not words:
                continue
            if "/" not in words[0] and re.fullmatch(r"[\w.+-]+", words[0]) and words[0] not in BUILTINS:
                found.setdefault(words[0], command)
            for word in words[1:]:
                word = word.rpartition("=")[2]
                if word in TOOLS:
                    found.setdefault(word, command)
    return found


def main(out, *goals):
    """Reads `ninja -t commands GOAL...` from its input."""
    used, gone = absent(out, graph(out)[0], goals)
    print(f"{out}: {len(used)} files and names in the graph of the goals, "
          f"{sum(p.endswith('.o') for p in used)} object files")
    if gone:
        print(f"MISSING SOURCES ({len(gone)}): {' '.join(gone[:50])}")
    called = tools(sys.stdin)
    print(f"{out}: programs called by a bare name: {' '.join(sorted(called)) or 'none'}")
    unfound = sorted(n for n in called if not shutil.which(n))
    for name in unfound:
        print(f"NOT ON THIS MACHINE: {name}, called by: {called[name][:300].strip()}")
    looked, missing = judge(out, goals)
    unseen = set(RUNS) - {os.path.basename(p) for p in looked} if "chrome" in goals else set()
    if not looked or unseen:
        sys.exit(f"the check did not reach {' '.join(sorted(unseen)) or 'any program'}: nothing was shown")
    print(f"{out}: {len(looked)} programs of the build machine: {' '.join(looked)}")
    for what, who in sorted(missing.items()):
        print(f"NOT LOADABLE: {what} (wanted by {' '.join(who[:6])}{' and more' if len(who) > 6 else ''})")
    if missing or gone or unfound or not called:
        sys.exit(1)
    print(f"{out}: every source is there, every tool is found and every library loads")


if __name__ == "__main__":
    main(*sys.argv[1:])
