#!/usr/bin/env python3
"""The program without the feature `test-hooks`, the one for people, holds nothing of the checks
(T1995): each option of theirs ends as an unknown one does, no name of their variables is in the
program's bytes, and nothing of the control socket. The options and names are read from
src/test_hooks.rs, so that a new one cannot be forgotten.

    cargo build --locked --profile checked
    python3 -I test/plain-check.py --target target/checked

Ends 0 with PASS lines, 1 with a FAIL line; the last line says which.
"""

import argparse
import os
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))

# What a person or the system sets, in every build (README, "Run").
STAY = [b"ROUGE_COMPOSITOR_LOG", b"ROUGE_COMPOSITOR_RENDERER", b"ROUGE_COMPOSITOR_SCANOUT", b"ROUGE_COMPOSITOR_SCREENS",
        b"ROUGE_CURSOR_RECOGNITION", b"ROUGE_REDUCED_MOTION", b"ROUGE_SHELL_FEED", b"ROUGE_SHELL_LOCK", b"ROUGE_SHELL_SETUP",
        b"ROUGE_VOICE_SOCKET", b"ROUGE_READER_SOCKET", b"ROUGE_SETUP"]
# The names of our protocols' tables (protocols/*.xml), in the program's symbols: no variables.
PROTOCOL = re.compile(rb"ROUGE_[A-Z_]+_V[0-9]+_INTERFACE")
# A value that each test option takes (None: it takes none).
VALUES = {"--headless": None, "--size": "800x600", "--physical-size": "300x200", "--internal": None, "--scale-way": "exact",
          "--control": None, "--control-path": "control"}
# Answers of the control socket's that stand nowhere else.
CONTROL = ["not here: only a password opens it", "busy: another picture is being sent", "no shadow piece for this radius at this scale"]

counts = {"PASS": 0, "FAIL": 0}


def check(ok, what):
    word = "PASS" if ok else "FAIL"
    counts[word] += 1
    print(f"{word} {what}", flush=True)


def read(*path):
    with open(os.path.join(HERE, "..", *path), encoding="utf-8") as f:
        return f.read()


def end_of(binary, args):
    """How a start with `args` ends. Without XDG_RUNTIME_DIR, so that one that takes them ends too."""
    env = {k: v for k, v in os.environ.items() if k != "XDG_RUNTIME_DIR"}
    try:
        done = subprocess.run([binary, *args], env=env, capture_output=True, text=True, timeout=10)
    except subprocess.TimeoutExpired:
        return "still running after 10 s"
    return done.returncode, done.stderr


def main():
    args = argparse.ArgumentParser()
    args.add_argument("--target", default="target/checked")
    binary = os.path.abspath(os.path.join(args.parse_args().target, "rouge-compositor"))
    with open(binary, "rb") as f:
        program = f.read()
    hooks = read("src", "test_hooks.rs")

    options = re.findall(r'^\s*"(--[a-z-]+)" => ', hooks, re.M)
    check(sorted(options) == sorted(VALUES), f"each test option of the module has a value here to be tried with: {options}")
    unknown = end_of(binary, ["--no-such-option"])
    check(unknown[0] == 2 and unknown[1].startswith("usage: "), f"an unknown option ends with the usage and 2: {unknown[0]}")
    for option in options:
        value = VALUES.get(option)
        got = end_of(binary, [option] if value is None else [option, value])
        check(got == unknown, f"{option} ends as an unknown option does" + ("" if got == unknown else f": {got}"))

    names = re.findall(r'"(ROUGE_[A-Z_]+)"', hooks)
    check(len(names) > 40, f"the module's names are read: {len(names)}")
    there = [name for name in names if name.encode() in program]
    check(not there, f"no name of a test variable is in the program: {there}")
    # A variable read past the module has a name too: every one of ours in the program is one that stays.
    others = sorted({program[m.start():m.start() + 48].split(b"\0")[0] for m in re.finditer(b"ROUGE_", program)
                     if not PROTOCOL.match(program, m.start()) and not any(program.startswith(name, m.start()) and not re.match(rb"_[A-Z]", program[m.start() + len(name):m.start() + len(name) + 2])
                                for name in STAY)})
    check(not others, f"every ROUGE_ name in the program is one that stays: {others}")

    source = read("src", "control.rs")
    check(all(said in source for said in CONTROL), "the control socket's answers looked for are its own")
    there = [said for said in CONTROL if said.encode() in program]
    check(not there, f"nothing of the control socket is in the program: {there}")

    print(f"{'FAIL' if counts['FAIL'] else 'PASS'}: {counts['FAIL']} failed, {counts['PASS']} passed")
    return 1 if counts["FAIL"] else 0


if __name__ == "__main__":
    sys.exit(main())
