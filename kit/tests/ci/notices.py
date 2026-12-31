"""The list of what needs a notice (settings-notices.toml at the repository's root) against the repository
and its lock files (kit/docs/notices.md).

    python3 kit/tests/ci/notices.py                  the check
    python3 kit/tests/ci/notices.py --list           every package of what ships, with its license
    python3 kit/tests/ci/notices.py --under desktop  the packages of the locks under that folder only
    python3 kit/tests/ci/notices.py --files          the check without the packages: git alone

Fails when a license or notice file of the repository is on no line, when a lock file is not named,
when a file that a line names is gone, and when a license is outside the set (desktop/system/tests/spdx.py)
with no decision of its own, and when the border between the repository's two licenses is crossed
(border.py). Needs git and, but for --files, cargo, which fetches what a lock names.
"""
import glob, json, os, re, subprocess, sys, tomllib

root = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
sys.path.insert(0, os.path.join(root, "desktop", "system", "tests"))
from spdx import has_allowed_choice  # noqa: E402
sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import border  # noqa: E402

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

# The repository's own licenses (D477), but where one folder's packages are asked for.
if not under:
    crossed, state = border.check(root, tracked)
    failed += crossed
    told += state

# License and notice files that no line names. Documents, decisions, tasks, reports and specs only talk
# of them.
NOTICE_FILE = re.compile(r"(?i)^(licen[cs]e|notice|copying|unlicense|ofl|third.party.notices)([-._]|$)|-licen[cs]e(\.[a-z]+)?$")
named = {path for line in notices for path in line.get("text", [])}
files = [p for p in tracked if NOTICE_FILE.search(os.path.basename(p)) and not p.startswith(("decisions/", "tasks/", "reports/", "specs/"))
         and "/docs/" not in p]
for path in files:
    if path not in named:
        failed.append(f"{path} is a license or notice file that no line of settings-notices.toml names")

# The index of license texts that the elements give what brings none (os/files/license-texts).
TEXTS = os.path.join(root, "os", "files", "license-texts")

def lines(path):
    with open(path) as f:
        return [row.split("|") for row in f.read().splitlines() if row and not row.startswith("#")]


index = lines(os.path.join(TEXTS, "index"))
# One element's own lines: its lock may not be in the repository, or not be one of what ships.
own = [row for path in sorted(glob.glob(os.path.join(TEXTS, "index.d", "*", "index"))) for row in lines(path)]
locked, sources = set(), {}
for p in locks:
    if p["ships"] and p["lock"].endswith("Cargo.lock") and os.path.isfile(os.path.join(root, p["lock"])):
        with open(os.path.join(root, p["lock"]), "rb") as f:
            for c in tomllib.load(f)["package"]:
                locked.add((c["name"], c["version"]))
                if c.get("source", "").startswith("git+"):
                    url, _, commit = c["source"][4:].partition("#")
                    sources.setdefault(url.partition("?")[0], set()).add(commit)
names = {name for name, _ in locked}
for row in index + own:
    kind = row[0]
    if kind == "crate" and (row[1], row[2]) not in locked and row not in own:
        failed.append(f"license texts: {row[1]} {row[2]} has a line and no lock of what ships holds it")
    if kind in ("source", "part"):
        url, commit = row[1:3] if kind == "source" else row[2:4]
        if sources.get(url) != {commit}:
            failed.append(f"license texts: {url} is read at {commit}, and the locks hold {', '.join(sorted(sources.get(url, []))) or 'no such source'}: read its notices again")
    if kind in ("crate", "source", "part"):
        for license in row[3 if kind != "part" else 4].split(" OR "):
            if not there(f"os/files/license-texts/texts/{license}"):
                failed.append(f"license texts: there is no text for {license}")
    if kind == "below" and row[1] not in names:
        failed.append(f"license texts: {row[1]} has a line and no lock of what ships holds it")
    if kind == "protocol" and not there(row[1]):
        failed.append(f"license texts: names {row[1]}, which is not in the repository")

# The lock files.
in_repository = {p for p in tracked if os.path.basename(p) in ("Cargo.lock", "package-lock.json", "yarn.lock")}
for lock in sorted(in_repository - {p["lock"] for p in locks}):
    failed.append(f"{lock} is a lock file that settings-notices.toml does not name")
for lock in sorted({p["lock"] for p in locks} - in_repository):
    failed.append(f"settings-notices.toml names {lock}, which is not in the repository")


def yarn_packages(lock):
    """The same from a yarn.lock: what the workspaces' `dependencies` reach (never their
    devDependencies), each with the license its installed package.json names (yarn.lock holds none,
    so this needs `tools/yarn install` to have run)."""
    with open(os.path.join(root, lock)) as f:
        blocks = f.read().split("\n\n")
    entries, asked = {}, {}
    for block in blocks:
        rows = block.strip("\n").split("\n")
        resolution = next((r.split('"')[1] for r in rows if r.startswith('  resolution: "')), None)
        if not resolution:
            continue
        deps, inside = [], False
        for row in rows[1:]:
            if not row.startswith("    "):
                inside = row in ("  dependencies:", "  optionalDependencies:")
            elif inside:
                name, _, wanted = row.strip().partition(": ")
                deps.append(f"{name.strip(chr(34))}@{wanted.strip(chr(34))}")
        entries[resolution] = deps
        for key in rows[0].removesuffix(":").strip('"').split(", "):
            asked[key] = resolution
    todo = []
    for resolution in entries:
        name, _, place = resolution.partition("@workspace:")
        if place:
            with open(os.path.join(root, os.path.dirname(lock), place, "package.json")) as f:
                todo += [f"{n}@{v}" for n, v in json.load(f).get("dependencies", {}).items()]
    seen, found = set(), {}
    while todo:
        wanted = todo.pop()
        name = wanted[:wanted.index("@", 1)]
        value = wanted[len(name) + 1:]
        resolution = asked.get(wanted) or asked.get(f"{name}@npm:{value}")
        if not resolution:
            failed.append(f"{lock}: nothing answers {wanted}")
            continue
        if resolution in seen:
            continue
        seen.add(resolution)
        # Ours: its `dependencies` are in the list to begin with, and the lock's line for it has its
        # devDependencies too.
        if "@workspace:" in resolution:
            continue
        todo += entries[resolution]
        version = resolution.rsplit("npm:", 1)[1]
        # The copy installed at this version, hoisted or nested.
        places = glob.glob(os.path.join(root, os.path.dirname(lock), "node_modules", name, "package.json")) \
            + glob.glob(os.path.join(root, os.path.dirname(lock), "node_modules", "**", "node_modules", name, "package.json"), recursive=True)
        for path in places:
            with open(path) as f:
                data = json.load(f)
            if data.get("version") == version:
                found[(name, version)] = data.get("license") or ""
                break
        else:
            failed.append(f"{lock}: {name} {version} is not installed, so its license cannot be read: run tools/yarn install")
    return found


def packages(lock):
    """{(name, version): license} of what the lock puts into what ships, for Linux."""
    folder = os.path.dirname(lock["lock"])
    if lock["lock"].endswith("yarn.lock"):
        return yarn_packages(lock["lock"])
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



def unnamed_in_the_fork():
    """Crates of our renderer fork whose sources name another project and which no line names."""
    meta = subprocess.run(["cargo", "metadata", "--manifest-path", os.path.join(root, "kit", "Cargo.toml"), "--locked",
                           "--format-version", "1"], capture_output=True, text=True)
    if meta.returncode:
        failed.append(f"cargo metadata failed: {meta.stderr.strip().splitlines()[-1]}")
        return
    built = {name for name, _ in packages(next(p for p in locks if p["lock"] == "kit/Cargo.lock"))}
    covered = {crate for line in notices for crate in line.get("crates", [])}
    head = re.compile(r"^//!?\s.*(SPDX-License-Identifier|[Dd]erived from .* under the .* license)")
    for p in json.loads(meta.stdout)["packages"]:
        if "github.com/rougeos/rune" not in (p["source"] or "") or p["name"] not in built or p["name"] in covered:
            continue
        for folder, inner, files in os.walk(os.path.dirname(p["manifest_path"])):
            inner[:] = [x for x in inner if x not in ("target", "tests", "examples", "benches")]
            for file in files:
                path = os.path.join(folder, file)
                if re.match(r"(?i)third.?party", file):
                    failed.append(f"{p['name']} holds {file} and no line of settings-notices.toml names the crate")
                elif file.endswith(".rs"):
                    with open(path, errors="replace") as f:
                        if any(head.match(row) for row in f.read().splitlines()[:15]):
                            failed.append(f"{p['name']}: {file} says its code is from elsewhere and no line names the crate")


if not files_only and not under:
    unnamed_in_the_fork()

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
