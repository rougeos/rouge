"""The helper's crates against their list of record (README.md, "Crates"), so that an update cannot
bring in a crate, or a licence, that nobody looked at.

    python3 tests/licences.py            the lock against the list (no network; the unit job)
    python3 tests/licences.py --metadata the same, and each licence as cargo reads it from the
                                         crate itself (needs the crates; the helper's stage)

Fails when a crate of Cargo.lock (but the workspace's own) is not in the list at its version, when
the list names a crate the lock does not hold, when a licence of the list has no MIT, Apache-2.0,
ISC, BSD or Unicode choice, or (with --metadata) when cargo reads another licence than the list's.
The list is the tables headed `| Crate | Version | Licence |`, and nothing else of the file: another
table of the same shape (the families' costs) is not a crate.
"""
import json, os, re, subprocess, sys, tomllib

here = os.path.dirname(os.path.abspath(__file__))
root = os.path.dirname(here)
ALLOWED = re.compile(r"^(MIT|MIT-0|Apache-2\.0|ISC|BSD-[0-9]-Clause|0BSD|Unicode-3\.0|Unicode-DFS-2016)$")
failed = []


def has_allowed_choice(expr):
    """True when the SPDX expression can be taken under an allowed licence: an OR offers a choice,
    an AND needs both, a WITH exception does not change the licence it is on."""
    tokens = re.findall(r"\(|\)|[A-Za-z0-9.+-]+", expr)
    pos = 0

    def primary():
        nonlocal pos
        if tokens[pos] == "(":
            pos += 1
            v = disjunction()
            pos += 1  # ")"
            return v
        name = tokens[pos]
        pos += 1
        if pos < len(tokens) and tokens[pos] == "WITH":
            pos += 2
        return bool(ALLOWED.match(name.rstrip("+")))

    def conjunction():
        nonlocal pos
        v = primary()
        while pos < len(tokens) and tokens[pos] == "AND":
            pos += 1
            v = primary() and v
        return v

    def disjunction():
        nonlocal pos
        v = conjunction()
        while pos < len(tokens) and tokens[pos] == "OR":
            pos += 1
            v = conjunction() or v
        return v

    return disjunction()


with open(os.path.join(root, "Cargo.lock"), "rb") as f:
    lock = tomllib.load(f)
own = {"kit-system", "kit-artwork", "kit-system-fake-power", "kit-system-fake-units", "kit-system-fake-player", "kit-system-fake-artwork", "kit-system-fake-helper"}
locked = {(p["name"], p["version"]) for p in lock["package"] if p["name"] not in own}

HEADER = "| Crate | Version | Licence |"


def crates_table(text):
    """The rows of the tables whose header is HEADER (the crates built, and those only in the lock):
    {(crate, version): licence}, or an error. Other tables of the file, of any shape, are not read."""
    lines = text.splitlines()
    starts = [i for i, l in enumerate(lines) if l.strip() == HEADER]
    if not starts:
        return None, f"README.md has no table headed {HEADER!r}"
    rows, bad = {}, []
    for start in starts:
        for line in lines[start + 2:]:
            if not line.startswith("|"):
                break
            m = re.match(r"^\| `([^`]+)` \| ([^ |]+) \| ([^|]+?) \|$", line.strip())
            if m:
                rows[(m.group(1), m.group(2))] = m.group(3).strip()
            else:
                bad.append(line)
    return rows, (f"rows of a crates' table not read as a crate: {bad}" if bad else None)


# The reading itself, on a file with tables of the same shape before and after the crates' ones.
sample = ("| Family | Threads | Resident |\n| --- | --- | --- |\n| `power` | 2 | 5.4 MB |\n\n"
          f"{HEADER}\n| --- | --- | --- |\n| `a` | 1.0.0 | MIT |\n\nText.\n\n"
          f"{HEADER}\n| --- | --- | --- |\n| `b` | 2.0.0 | Apache-2.0 |\n\n"
          "| Other | Version | Licence |\n| --- | --- | --- |\n| `c` | 3.0.0 | GPL-3.0 |\n")
if crates_table(sample) != ({("a", "1.0.0"): "MIT", ("b", "2.0.0"): "Apache-2.0"}, None):
    failed.append(f"the crates' table is not read alone from a file with other tables: {crates_table(sample)}")

with open(os.path.join(root, "README.md")) as f:
    listed, error = crates_table(f.read())
if error:
    failed.append(error)
listed = listed or {}

for crate in sorted(locked - set(listed)):
    failed.append(f"{crate[0]} {crate[1]} is in Cargo.lock but not in README.md's list of crates")
for crate in sorted(set(listed) - locked):
    failed.append(f"{crate[0]} {crate[1]} is in README.md's list but not in Cargo.lock")
for crate, licence in sorted(listed.items()):
    if not has_allowed_choice(licence):
        failed.append(f"{crate[0]} {crate[1]}: {licence} offers no MIT, Apache-2.0, ISC, BSD or Unicode choice")

if "--metadata" in sys.argv:
    meta = json.loads(subprocess.run(["cargo", "metadata", "--locked", "--format-version", "1", "--manifest-path",
                                      os.path.join(root, "Cargo.toml")], capture_output=True, text=True, check=True).stdout)
    for p in meta["packages"]:
        key = (p["name"], p["version"])
        if key in listed and (p.get("license") or "") != listed[key]:
            failed.append(f"{key[0]} {key[1]}: cargo reads {p.get('license')!r}, the list says {listed[key]!r}")

for f in failed:
    print(f"FAIL licences: {f}")
if not failed:
    print(f"PASS licences: {len(locked)} crates, each in the list at its version, each with an allowed choice"
          + (", each licence as cargo reads it" if "--metadata" in sys.argv else ""))
sys.exit(1 if failed else 0)
