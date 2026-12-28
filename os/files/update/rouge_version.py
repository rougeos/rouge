#!/usr/bin/python3 -I
"""rouge_version: the version of a published build of Rouge (D194, task T325).

    rouge_version.py of [COMMIT]   the version of COMMIT (default HEAD), from
                                   the git history of the folder it is run in
    rouge_version.py check TEXT    exit 0 when TEXT is a version, else 1
    rouge_version.py title TEXT    the version as a Release's title shows it
    rouge_version.py sort          the lines of standard input, oldest first
    rouge_version.py steps FILE [OWN]
                                   the versions that FILE lists (os/files/update/steps)
                                   as the label of an image of version OWN holds them;
                                   exit 1 when the list is not in order
    rouge_version.py self-test

A version is 1.<YYYYMMDD>.<N> (for example 1.20261221.2124): the constant 1,
the committer date of the commit that was built, in UTC, and the number of
commits reachable from it (git rev-list --count). Every workflow computes the
same version for the same commit, and N rises with every new head of main.

Versions are ordered by the date, then N, both as integers. Anything that is
not a version (the "0.1" that every image carried before T325, an empty
label, a label of another form) is not refused when it is read: it orders as
older than every version and is shown as "unversioned", never as an error.
Whoever must refuse it (the going-back rules, T265) asks parse(), which
gives None for it.

The version is in the image's labels only (org.opencontainers.image.version,
set by os/tools/seal-image), never in its files, so two builds of one commit
stay identical.

Used by rouge-update (installed beside it, in /usr/lib/rouge/update) and by
the publishing tools in CI. Standard library only.
"""
import datetime
import re
import subprocess
import sys

FORM = re.compile(r"1\.(\d{8})\.([1-9]\d{0,9})", re.ASCII)
UNVERSIONED = "unversioned"
# The label bootc reads (bootc 1.17.6, bootc_composefs/status.rs).
LABEL = "org.opencontainers.image.version"
# The versions no computer may skip (task T1489): the image's label, the
# versions oldest first, separated by commas.
STEPS_LABEL = "org.rouge.update.steps"
STEPS_MAX = 32
STEPS_FILE_MAX = 64 << 10


def parse(text):
    """(date as YYYYMMDD, N) as integers, or None when `text` is not a
    version: of another form, a date that is not a day of the calendar, or N
    with leading zeros."""
    if not isinstance(text, str):
        return None
    m = FORM.fullmatch(text)
    if not m:
        return None
    try:
        datetime.datetime.strptime(m.group(1), "%Y%m%d")
    except ValueError:
        return None
    return int(m.group(1)), int(m.group(2))


def key(text):
    """A sort key: every version after anything that is not one; versions by
    date, then N."""
    p = parse(text)
    return (0, 0, 0) if p is None else (1,) + p


def compare(a, b):
    """-1, 0 or 1 as `a` is older than, the same as, or later than `b`.
    Two texts that are not versions are the same (neither is ordered)."""
    ka, kb = key(a), key(b)
    return (ka > kb) - (ka < kb)


def shown(text):
    """The version as a person reads it: itself, or "unversioned"."""
    return text if parse(text) else UNVERSIONED


def title(text):
    """The version as a Release's title shows it: YYYY-MM-DD.N (D194)."""
    p = parse(text)
    if p is None:
        raise ValueError(f"not a version: {text!r}")
    d = str(p[0])
    return f"{d[:4]}-{d[4:6]}-{d[6:]}.{p[1]}"


def make(committer_epoch, count):
    """The version of a commit from its committer time (seconds since the
    epoch) and the number of commits reachable from it."""
    if not isinstance(count, int) or isinstance(count, bool) or count < 1:
        raise ValueError(f"not a number of commits: {count!r}")
    day = datetime.datetime.fromtimestamp(committer_epoch, datetime.timezone.utc).strftime("%Y%m%d")
    v = f"1.{day}.{count}"
    if parse(v) is None:
        raise ValueError(f"not a version: {v}")
    return v


def of_commit(commit="HEAD", cwd=None):
    """The version of `commit` in the git repository at `cwd`. Needs the
    commit's whole history (a history-only fetch is enough: no trees or
    blobs); a shallow repository is refused, since its count is short."""
    def git(*args):
        r = subprocess.run(["git", *args], cwd=cwd, capture_output=True, text=True)
        if r.returncode:
            raise ValueError(f"git {' '.join(args)}: {r.stderr.strip()[-300:]}")
        return r.stdout.strip()
    if git("rev-parse", "--is-shallow-repository") != "false":
        raise ValueError("the repository is shallow: the count of commits would be short")
    return make(int(git("show", "-s", "--format=%ct", commit)), int(git("rev-list", "--count", commit)))


def check_steps(steps, own=None):
    """`steps` if it is a list of at most STEPS_MAX versions, oldest first,
    each older than `own` when that is a version; else ValueError."""
    if len(steps) > STEPS_MAX:
        raise ValueError(f"more than {STEPS_MAX} versions")
    for i, v in enumerate(steps):
        if parse(v) is None:
            raise ValueError(f"not a version: {v[:64]!r}")
        if i and compare(v, steps[i - 1]) <= 0:
            raise ValueError(f"{v} is listed after {steps[i - 1]} and is not later than it")
        if parse(own) is not None and compare(v, own) >= 0:
            raise ValueError(f"{v} is not older than the image's own version, {own}")
    return steps


def read_steps(text, own=None):
    """The versions of the source file: one a line, `#` starts a comment."""
    lines = (line.split("#", 1)[0].strip() for line in text.splitlines())
    return check_steps([line for line in lines if line], own)


def read_steps_file(path, own=None):
    """read_steps() of the file at `path`; one longer than STEPS_FILE_MAX is
    refused, not cut."""
    with open(path, "rb") as f:
        data = f.read(STEPS_FILE_MAX + 1)
    if len(data) > STEPS_FILE_MAX:
        raise ValueError(f"{path} is longer than {STEPS_FILE_MAX} bytes")
    return read_steps(data.decode(), own)


def label_steps(label, own=None):
    """The versions of an image's label (None or "": none)."""
    return check_steps(label.split(",") if label else [], own)


# -- self-test ----------------------------------------------------------------

def self_test():
    import os
    import tempfile
    failed = 0

    def check(name, got, want):
        nonlocal failed
        ok = got == want
        failed += not ok
        print(f"{'ok' if ok else 'FAILED'}: {name}" + ("" if ok else f" (got {got!r}, want {want!r})"))

    check("the form", parse("1.20261221.2124"), (20261221, 2124))
    for text in ("0.1", "", None, 1.2, "1.20261221", "2.20261221.5", "1.2026122.5", "1.20261221.0", "1.20261221.012",
                 "1.20261321.5", "1.20260230.5", " 1.20261221.5", "1.20261221.5\n", "1.20261221.5-x86_64",
                 "1.20261221.12345678901", "v1.20261221.5"):
        check(f"not a version: {text!r}", parse(text), None)
    check("a leap day is a day", parse("1.20240229.7"), (20240229, 7))
    check("shown: a version is itself", shown("1.20261221.2124"), "1.20261221.2124")
    for text in ("0.1", "", None):
        check(f"shown: {text!r} is unversioned", shown(text), UNVERSIONED)
    check("ordered by date, then N", sorted(["1.20261222.30", "1.20261221.2124", "1.20261222.4", "0.1", "1.20251231.9999",
                                              None, "x"], key=key),
          ["0.1", None, "x", "1.20251231.9999", "1.20261221.2124", "1.20261222.4", "1.20261222.30"])
    check("N as an integer, not text", compare("1.20261222.10", "1.20261222.9"), 1)
    check("the date before N", compare("1.20261223.1", "1.20261222.9999"), 1)
    check("the same", compare("1.20261222.5", "1.20261222.5"), 0)
    check("unversioned is older than every version", compare("0.1", "1.20000101.1"), -1)
    check("two unversioned are not ordered", compare("0.1", ""), 0)
    check("the title", title("1.20261221.2124"), "2026-12-21.2124")
    try:
        title("0.1")
        check("no title for what is not a version", "titled", "refused")
    except ValueError:
        check("no title for what is not a version", "refused", "refused")
    # 2026-12-21T23:59:59Z and the second after, in UTC whatever the zone.
    check("the day in UTC", make(1797897599, 2124), "1.20261221.2124")
    check("the next day in UTC", make(1797897600, 2125), "1.20261222.2125")
    a, b, c = "1.20261220.5", "1.20261221.9", "1.20261222.20"
    check("steps: comments and blank lines", read_steps(f"# why\n\n{a}  # one\n{b}\n", c), [a, b])
    check("steps: none", read_steps("# nothing yet\n"), [])
    check("steps: the label", label_steps(f"{a},{b}", c), [a, b])
    check("steps: no label", label_steps(None), [])
    for name, steps, own in (("not a version", ["0.1"], c), ("out of order", [b, a], c), ("twice", [a, a], c),
                             ("the image's own", [c], c), ("newer than the image", [c], b),
                             ("more than 32", [f"1.20261220.{n}" for n in range(1, 34)], c)):
        try:
            check_steps(steps, own)
            check(f"steps refused: {name}", "taken", "refused")
        except ValueError:
            check(f"steps refused: {name}", "refused", "refused")
    check("only ASCII digits", parse("1.\u0662\u0660\u0662\u0666\u0661\u0662\u0662\u0661.5"), None)
    # os/tools/seal-image's part that writes the label (in a checkout only).
    seal = os.path.join(os.path.dirname(os.path.realpath(__file__)), "..", "..", "tools", "seal-image")
    if os.path.exists(seal):
        with open(seal) as f:
            part = f.read().split("# list:begin\n", 1)[1].split("# list:end", 1)[0]
        with tempfile.TemporaryDirectory() as d:
            def sealing(root):
                return subprocess.run(["bash", "-euc", f'labels=()\n{part}printf "%s" "${{labels[*]-}}"'], capture_output=True,
                                      text=True, env=dict(os.environ, version=c, root=root, here=os.path.dirname(seal)))
            check("sealing: a versioned image with no list file fails", sealing(d).returncode != 0, True)
            os.makedirs(os.path.join(d, "usr/lib/rouge/update"))
            with open(os.path.join(d, "usr/lib/rouge/update/steps"), "w") as f:
                f.write(f"{a}\n")
            r = sealing(d)
            check("sealing: the list becomes the label", (r.returncode, r.stdout), (0, f"org.rouge.update.steps={a}"))
    with tempfile.TemporaryDirectory() as d:
        p = os.path.join(d, "steps")
        for size, takes in ((STEPS_FILE_MAX, True), (STEPS_FILE_MAX + 1, False)):
            with open(p, "w") as f:
                f.write(f"{a}\n#".ljust(size, "x"))
            try:
                got = read_steps_file(p) == [a]
            except ValueError:
                got = False
            check(f"a list file of {size} bytes", got, takes)
    for bad in (0, -1, True, "5"):
        try:
            make(1797897600, bad)
            check(f"no version for {bad!r} commits", "made", "refused")
        except ValueError:
            check(f"no version for {bad!r} commits", "refused", "refused")
    # A small history: three commits, the last committed at a known time.
    with tempfile.TemporaryDirectory() as d:
        env = dict(os.environ, GIT_AUTHOR_NAME="t", GIT_AUTHOR_EMAIL="t@t", GIT_COMMITTER_NAME="t",
                   GIT_COMMITTER_EMAIL="t@t", TZ="Pacific/Kiritimati")

        def g(*a, **e):
            subprocess.run(["git", "-C", d, "-c", "commit.gpgsign=false", *a], check=True, capture_output=True,
                           env=dict(env, **e))
        g("init", "-q", "-b", "main")
        for i, when in enumerate(("1797760800", "1797847200", "1797897599")):
            g("commit", "-q", "--allow-empty", "-m", str(i), GIT_COMMITTER_DATE=f"@{when} +1400",
              GIT_AUTHOR_DATE="@1700000000 +0000")
        check("of a commit: its committer date in UTC and its count", of_commit("HEAD", d), "1.20261221.3")
        check("of an older commit", of_commit("HEAD~2", d), "1.20261220.1")
        with tempfile.TemporaryDirectory() as s:
            subprocess.run(["git", "clone", "-q", "--depth", "1", f"file://{d}", s], check=True, capture_output=True)
            try:
                of_commit("HEAD", s)
                check("a shallow repository is refused", "counted", "refused")
            except ValueError:
                check("a shallow repository is refused", "refused", "refused")
    print(f"{failed} failed")
    return 1 if failed else 0


def main(args):
    try:
        if args == ["self-test"]:
            return self_test()
        if args[:1] == ["of"] and len(args) <= 2:
            print(of_commit(args[1] if len(args) == 2 else "HEAD"))
            return 0
        if len(args) == 2 and args[0] == "check":
            return 0 if parse(args[1]) else 1
        if len(args) == 2 and args[0] == "title":
            print(title(args[1]))
            return 0
        if args[:1] == ["steps"] and len(args) in (2, 3):
            listed = read_steps_file(args[1], args[2] if len(args) == 3 else None)
            print(",".join(listed))
            return 0
        if args == ["sort"]:
            for line in sorted(sys.stdin.read().splitlines(), key=key):
                print(line)
            return 0
    except (OSError, ValueError) as e:
        print(f"rouge_version: {e}", file=sys.stderr)
        return 1
    print(__doc__.split("\n\n")[1], file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
