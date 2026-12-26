#!/usr/bin/env python3
"""Kernel arguments: what bootc puts on an image's command line, and whether
systemd's PID 1 imports system credentials with it (task T218).

One reading, used by the image lint (base.yml), the sealed-image check
(integrity.yml) and the integrity test PC, so that the three cannot
disagree. Unit tests: os/tests/test_kargs.py.

    kargs.py image ROOT --arch ARCH
        The arguments of ROOT/usr/lib/bootc/kargs.d, in the order bootc 1.17.6
        joins them (crates/lib/src/bootc_kargs.rs, get_kargs_in_root): every
        *.toml, sorted by name in byte order, read as TOML, skipped when its
        match-architectures does not name ARCH. Prints one JSON object: the
        arguments, the values of systemd.import_credentials= in order, the
        verdict, and the kargs of any bootc install configuration
        (bootc/install/*.toml under /usr/lib, /usr/local/lib, /etc and /run).
    kargs.py cmdline FILE
        The same verdict for a command line read from FILE (for example the
        .cmdline section read back from a signed UKI).

How PID 1 of systemd 261.5 reads systemd.import_credentials=
(src/core/import-creds.c, src/basic/proc-cmdline.c):
  - proc_cmdline_get_bool() with PROC_CMDLINE_STRIP_RD_PREFIX and
    PROC_CMDLINE_TRUE_WHEN_MISSING: no occurrence means on.
  - "-" and "_" are the same in the key (relaxed_equal_char), so
    systemd.import-credentials= is the same switch.
  - rd.systemd.import_credentials= counts in the initrd only; outside it
    every rd. word is skipped (mangle_word).
  - The last occurrence with a value wins. A bare key counts as found but
    does not replace a value seen before it; a bare key with no value before
    it means on.
  - A value parse_boolean() does not take makes the call fail; PID 1 logs
    it at debug level and imports (the switch is ignored).
  - On a machine (not in a container) the words are /proc/cmdline split by
    strv_split_full(..., NULL, EXTRACT_UNQUOTE|EXTRACT_RELAX|EXTRACT_RETAIN_ESCAPE)
    (proc_cmdline_strv_internal): words are separated by space, tab, newline
    and carriage return only (WHITESPACE); quotes, single or double, may
    open anywhere in a word and are removed; a quote left open runs to the
    end of the line (EXTRACT_RELAX); a backslash is an ordinary character
    (EXTRACT_RETAIN_ESCAPE; src/basic/extract-word.c); the line ends at the
    first NUL. "--" is not special: words after it are read like the others
    (proc_cmdline_filter_pid1_args runs only in a container).
The gates do not rest on this reading alone: they also require the switch's
occurrences to be exactly the expected list, so an odd spelling fails them
whatever a later systemd makes of it.
PID 1 reads the switch twice, in the initrd and after it; import is off only
when both say off.
"""
import argparse
import json
import os
import sys
import tomllib

KEY = "systemd.import_credentials"
TRUE = {"1", "yes", "y", "true", "t", "on"}
FALSE = {"0", "no", "n", "false", "f", "off"}
INSTALL_BASES = ("usr/lib", "usr/local/lib", "etc", "run")


SEPARATORS = " \t\n\r"  # systemd's WHITESPACE (src/fundamental/string-util.h)


def split(cmdline):
    """Words of a command line as proc_cmdline_strv_internal() gets them
    (strv_split_full with EXTRACT_UNQUOTE|EXTRACT_RELAX|EXTRACT_RETAIN_ESCAPE):
    see the module's notes."""
    cmdline = cmdline.split("\0", 1)[0]
    words, cur, quote, have = [], [], None, False
    for ch in cmdline:
        if quote:
            if ch == quote:
                quote = None
            else:
                cur.append(ch)
        elif ch in "\"'":
            quote, have = ch, True
        elif ch in SEPARATORS:
            if cur or have:
                words.append("".join(cur))
            cur, have = [], False
        else:
            cur.append(ch)
    if cur or have:
        words.append("".join(cur))
    return words


def _relaxed(a, b):
    return a == b or {a, b} == {"-", "_"}


def _value_after_key(word, key):
    """None if `word` is not `key`; "" for the bare key; "=v" for a value."""
    if len(word) < len(key) or not all(_relaxed(a, b) for a, b in zip(word, key)):
        return None
    rest = word[len(key):]
    if rest == "" or rest.startswith("="):
        return rest
    return None


def _mangle(word, initrd):
    if word.startswith("rd."):
        return word[3:] if initrd else None
    return word


def import_on(args, initrd):
    """Whether PID 1 imports credentials with these arguments, in the initrd
    or after it (proc_cmdline_get_bool as import_credentials() calls it)."""
    found, value = False, None
    for a in args:
        w = _mangle(a, initrd)
        if w is None:
            continue
        rest = _value_after_key(w, KEY)
        if rest is None:
            continue
        found = True
        if rest.startswith("="):
            value = rest[1:]
    if not found:
        return True
    if value is None:
        return True
    v = value.lower()
    if v in TRUE:
        return True
    if v in FALSE:
        return False
    return True  # parse error: logged at debug level, import goes on


def verdict(args):
    """'off' when PID 1 imports nothing, in the initrd and after it; else 'on'."""
    return "off" if not import_on(args, True) and not import_on(args, False) else "on"


def switch_values(args):
    """Every occurrence of the switch, in order, as written (rd. and the
    hyphenated spelling included): for the record."""
    out = []
    for a in args:
        w = a[3:] if a.startswith("rd.") else a
        rest = _value_after_key(w, KEY)
        if rest is not None:
            out.append(a)
    return out


# What a product image's command line adds so that the picture of start-up
# stays on the screen (T217, D424); the TEST image has none of them.
QUIET_START = ["quiet", "loglevel=3", "vt.global_cursor_default=0"]


def quiet_start(args):
    """The words of ARGS that are about QUIET_START, in order, any value of
    loglevel= and vt.global_cursor_default= included, so that a later word
    that overrides one shows."""
    keys = ("quiet", "loglevel", "vt.global_cursor_default")
    return [a for a in args if a.split("=", 1)[0] in keys]


def kargs_d(root, arch):
    """The arguments of ROOT/usr/lib/bootc/kargs.d as bootc 1.17.6 joins them
    (get_kargs_in_root, parse_kargs_toml): a file's kargs joined by spaces;
    match-architectures, when present, must name ARCH, so an empty list
    matches nothing (`arches.iter().any(..)`). All files are joined into one
    line and split once, as they end up on the real command line, so a quote
    left open in one file swallows what follows it."""
    d = os.path.join(root, "usr/lib/bootc/kargs.d")
    if not os.path.isdir(d):
        return []
    parts = []
    for name in sorted(os.listdir(d), key=lambda n: n.encode()):
        if not name.endswith(".toml"):
            continue
        with open(os.path.join(d, name), "rb") as f:
            conf = tomllib.load(f)
        arches = conf.get("match-architectures")
        if arches is not None and arch not in arches:
            continue
        parts += conf.get("kargs", [])
    return split(" ".join(parts))


def install_kargs(root):
    """kargs of bootc's install configuration: {path: [args]}. bootc 1.17.6
    reads bootc/install/*.toml under these bases (liboverdrop); it uses their
    kargs for a boot entry it writes, and refuses extra arguments with a
    prebuilt UKI, whose command line is signed inside it."""
    out = {}
    for base in INSTALL_BASES:
        d = os.path.join(root, base, "bootc/install")
        if not os.path.isdir(d):
            continue
        for name in sorted(os.listdir(d), key=lambda n: n.encode()):
            if name.endswith(".toml"):
                with open(os.path.join(d, name), "rb") as f:
                    conf = tomllib.load(f)
                out[f"/{base}/bootc/install/{name}"] = split(" ".join(conf.get("install", {}).get("kargs", [])))
    return out


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    sub = ap.add_subparsers(dest="cmd", required=True)
    i = sub.add_parser("image")
    i.add_argument("root")
    i.add_argument("--arch", required=True)
    c = sub.add_parser("cmdline")
    c.add_argument("file")
    a = ap.parse_args()
    if a.cmd == "image":
        args = kargs_d(a.root, a.arch)
        inst = install_kargs(a.root)
        out = {"kargs": args, "switch": switch_values(args), "import": verdict(args),
               "quiet_start": quiet_start(args), "install_kargs": inst,
               "install_switch": {p: switch_values(v) for p, v in inst.items() if switch_values(v)}}
    else:
        with open(a.file) as f:
            args = split(f.read())
        out = {"kargs": args, "switch": switch_values(args), "import": verdict(args),
               "quiet_start": quiet_start(args)}
    json.dump(out, sys.stdout)
    print()


if __name__ == "__main__":
    main()
