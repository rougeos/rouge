"""The list of what needs a notice (settings-notices.toml at the repository's root) against the repository
and its lock files (kit/docs/notices.md).

    python3 kit/tests/ci/notices.py                  the check
    python3 kit/tests/ci/notices.py --list           every package of what ships, with its license
    python3 kit/tests/ci/notices.py --under desktop  the packages of the locks under that folder only
    python3 kit/tests/ci/notices.py --files          the check without the packages: git alone

Fails when a license or notice file of the repository is on no line, when a lock file is not named,
when a file that a line names is gone, and when a license is outside the set (kit/system/tests/spdx.py)
with no decision of its own. Needs git and, but for --files, cargo, which fetches what a lock names.
"""
import glob, json, os, re, subprocess, sys, tomllib

root = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
sys.path.insert(0, os.path.join(root, "kit", "system", "tests"))
from spdx import has_allowed_choice  # noqa: E402

listing = "--list" in sys.argv
files_only = "--files" in sys.argv
under = sys.argv[sys.argv.index("--under") + 1] + "/" if "--under" in sys.argv else ""
failed, told = [], []

with open(os.path.join(root, "settings-notices.toml"), "rb") as f:
    listed = tomllib.load(f)
notices, locks = listed["notice"], listed["packages"]
tracked = subprocess.run(["git", "-C", root, "ls-files"], capture_output=True, text=True, check=True).stdout.splitlines()


def there(path):
    return path in tracked and os.path.isfile(os.path.join(root, path))


def decided(number):
    return bool(glob.glob(os.path.join(root, "decisions", f"D{int(number[1:]):03d}-*.md")))


# The lines.
for line in notices:
    name = line.get("name", "?")
    missing = [k for k in ("name", "license", "used", "keeper") if not line.get(k)]
    if missing or not (line.get("text") or line.get("elsewhere")):
        failed.append(f"{name}: a line needs name, license, used, keeper, and text or elsewhere")
        continue
    for path in line.get("text", []) + line.get("files", []):
        if not there(path):
            failed.append(f"{name}: names {path}, which is not in the repository")
    if "decision" in line and not decided(line["decision"]):
        failed.append(f"{name}: there is no decision {line['decision']}")
    if not has_allowed_choice(line["license"]):
        if line.get("undecided"):
            told.append(f"NOT DECIDED notices: {name}: {line['license']}, no decision allows it")
        elif "decision" not in line:
            failed.append(f"{name}: {line['license']} is not in the allowed set and the line names no decision")
    if line.get("image"):
        told.append(f"NOT IN IMAGE notices: {name}: {line['image']}")

# License and notice files that no line names. Documents, decisions, tasks, reports and specs only talk
# of them.
NOTICE_FILE = re.compile(r"(?i)^(licen[cs]e|notice|copying|unlicense|ofl|third.party.notices)([-._]|$)|-licen[cs]e(\.[a-z]+)?$")
named = {path for line in notices for path in line.get("text", [])}
files = [p for p in tracked if NOTICE_FILE.search(os.path.basename(p)) and not p.startswith(("decisions/", "tasks/", "reports/", "specs/"))
         and "/docs/" not in p]
for path in files:
    if path not in named:
        failed.append(f"{path} is a license or notice file that no line of settings-notices.toml names")

# The lock files.
in_repository = {p for p in tracked if os.path.basename(p) in ("Cargo.lock", "package-lock.json")}
for lock in sorted(in_repository - {p["lock"] for p in locks}):
    failed.append(f"{lock} is a lock file that settings-notices.toml does not name")
for lock in sorted({p["lock"] for p in locks} - in_repository):
    failed.append(f"settings-notices.toml names {lock}, which is not in the repository")


def packages(lock):
    """{(name, version): license} of what the lock puts into what ships, for Linux."""
    folder = os.path.dirname(lock["lock"])
    if lock["lock"].endswith("package-lock.json"):
        with open(os.path.join(root, lock["lock"])) as f:
            entries = json.load(f)["packages"]
        return {(k.rsplit("node_modules/", 1)[1], v["version"]): v.get("license") or ""
                for k, v in entries.items() if "node_modules/" in k and not v.get("dev") and not v.get("link")}
    found = {}
    for target in ("x86_64-unknown-linux-gnu", "aarch64-unknown-linux-gnu"):
        tree = subprocess.run(["cargo", "tree", "--manifest-path", os.path.join(root, folder, "Cargo.toml"), "--locked",
                               "--target", target, "-e", "normal", "--prefix", "none", "--format", "{p}|{l}",
                               *lock.get("args", [])], capture_output=True, text=True)
        if tree.returncode:
            failed.append(f"{lock['lock']}: cargo tree failed: {tree.stderr.strip().splitlines()[-1]}")
            break
        for row in tree.stdout.splitlines():
            package, _, license = row.removesuffix(" (*)").partition("|")
            # An empty row parts two packages' trees; "(/" is a crate of our own, by its path.
            if not package or "(/" in package:
                continue
            name, version = package.split()[:2]
            found[(name, version.removeprefix("v"))] = license
    return found


exceptions = {(e["package"], e["license"]): e["decision"] for e in listed.get("package_license", [])}
for (package, license), number in exceptions.items():
    if not decided(number):
        failed.append(f"{package}: there is no decision {number}")
count = 0
for lock in [] if files_only else locks:
    if not lock["ships"] or not lock["lock"].startswith(under) or lock["lock"] not in in_repository:
        continue
    found = packages(lock)
    count += len(found)
    for (name, version), license in sorted(found.items()):
        if listing:
            print(f"{lock['lock']}\t{name}\t{version}\t{license}")
        if not has_allowed_choice(license) and (name, license) not in exceptions:
            failed.append(f"{lock['lock']}: {name} {version}: {license or 'no license field'} is not in the allowed set")

if not listing:
    for line in told:
        print(line)
for f in failed:
    print(f"FAIL notices: {f}", file=sys.stderr if listing else sys.stdout)
if not failed and not listing:
    print(f"PASS notices: {len(notices)} lines, {len(files)} license and notice files each named, "
          f"{len(in_repository)} lock files each named, "
          + ("the packages not looked at (--files)" if files_only else f"{count} packages of what ships each with an allowed license"))
sys.exit(1 if failed else 0)
