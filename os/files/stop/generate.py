#!/usr/bin/env python3
"""Write words.h for cannot-start.c from words.en and address, and chars.txt:
the characters the letters are rasterised for (glyphs.c), body and heading.

    generate.py WORDS ADDRESS_FILE OUT_DIR

Refuses what the program cannot show: a line that is not ASCII or too long for
the firmware's text screen, an unknown choice, an address too long for the QR
code.
"""
import os
import re
import sys

CHOICES = {"try-again": 1, "try-earlier": 2, "turn-off": 3, "restart": 4}
SCREENS = ("cannot-start", "installation")
MAX_LINE = 72
MAX_ROWS = 24
# The QR code holds 84 bytes (version 5, level M); "https://", "?code=" and
# the longest code (letter, "-", 24 of the version) take 40 of them.
MAX_ADDRESS = 44


def fail(why):
    sys.exit("generate.py: " + why)


def address(path):
    with open(path, encoding="ascii") as f:
        lines = [l.strip() for l in f if l.strip() and not l.startswith("#")]
    if len(lines) != 1 or not re.fullmatch(r"[A-Za-z0-9./_-]+", lines[0]):
        fail(path + " must hold one address, without https://")
    if len(lines[0]) > MAX_ADDRESS:
        fail("the address is longer than %d characters" % MAX_ADDRESS)
    return lines[0]


def screens(path):
    found, name = {}, None
    with open(path, encoding="ascii") as f:
        for line in f.read().split("\n"):
            if line.startswith("#"):
                continue
            head = re.fullmatch(r"\[([a-z-]+)\]", line)
            if head:
                name = head.group(1)
                found[name] = []
            elif name is not None:
                found[name].append(line)
            elif line:
                fail("a line before the first screen: " + line)
    if tuple(found) != SCREENS:
        fail("the screens must be " + ", ".join(SCREENS))
    out = {}
    for name, lines in found.items():
        while lines and not lines[-1]:
            lines.pop()
        rows = []
        for line in lines:
            choice = 0
            if line.startswith("= "):
                _, key, line = line.split(" ", 2)
                if key not in CHOICES:
                    fail("unknown choice " + key)
                choice = CHOICES[key]
            if len(line) > MAX_LINE:
                fail("too long a line: " + line)
            if not all(32 <= ord(c) < 127 for c in line):
                fail("not plain ASCII: " + line)
            rows.append((line, choice))
        # One blank row above.
        if len(rows) + 1 > MAX_ROWS:
            fail("[%s] does not fit a screen of 25 rows" % name)
        out[name] = rows
    return out


def quoted(s):
    return '"' + s.replace("\\", "\\\\").replace('"', '\\"') + '"'


def main():
    words, addr, out = sys.argv[1:]
    addr = address(addr)
    found = screens(words)
    # The words and the address, and whatever a code can hold.
    body = set(addr + "".join(t for rows in found.values() for t, _ in rows[1:]))
    body |= set(" .-0123456789ABCDEabcdefghijklmnopqrstuvwxyz")
    body -= set("{}")
    heading = set("".join(rows[0][0] for rows in found.values()))
    with open(os.path.join(out, "chars.txt"), "w", encoding="ascii") as f:
        f.write("".join(sorted(body)) + "\n" + "".join(sorted(heading)) + "\n")
    with open(os.path.join(out, "words.h"), "w", encoding="ascii") as f:
        f.write("/* Written by generate.py. */\n#define ADDRESS %s\n" % quoted(addr))
        for name, rows in found.items():
            c = name.replace("-", "_")
            f.write("static const struct row words_%s[] = {\n" % c)
            for text, choice in rows:
                f.write("    { %s, %d },\n" % (quoted(text), choice))
            f.write("    { 0, 0 },\n};\n")


if __name__ == "__main__":
    main()
