"""The border between the two licenses of the repository (D477), from git's list of files alone.
notices.py runs it.

kit/ is "MIT OR Apache-2.0", so that an app under any license can be built on it: nothing there may
import, link, embed or build from a GPL-3.0-only part, and everything else is GPL-3.0-only. Also
holds each manifest to the license of its folder.

A file that says itself that it is MIT stays MIT wherever it lies, and may be used from kit/; so may
the services' interface files (os/**/*.varlink). Tests that only read a file at run time are not
judged: reading is none of the four."""
import json, os, re, tomllib

PERMISSIVE, COPYLEFT, OLD = "MIT OR Apache-2.0", "GPL-3.0-only", "MIT"

# Folders of kit/ that are GPL-3.0-only for a time, and why.
EXCEPTIONS = {
    "kit/apps/canvas/": "our own tool; moves to tools/ once T2594, T2595 and T372 are answered",
    "kit/apps/prototypes/": "our own tool; moves to tools/ once T2594, T2595 and T372 are answered",
}
# Folders that other areas switch themselves: "MIT" is still accepted there, and counted.
NOT_YET = ("os/", "apps/", "hardware/", "web/")
# Manifests of packages that hold others' code.
OTHERS = {
    "desktop/compositor/crates/wayland-backend/Cargo.toml": "MIT",
    "kit/packages/icons/package.json": "ISC AND (MIT OR Apache-2.0)",
}
# What kit/ uses of a GPL-3.0-only part and nobody has decided yet (T2563).
OPEN = {
    "desktop/compositor/protocols/rouge-painter-v1.xml": "a protocol that says it is licensed as the compositor is",
    "desktop/compositor/protocols/rouge-quit-v1.xml": "a protocol with no license line",
    "os/accounts/examples.jsonl": "a service's examples, in a unit test: D477 names the .varlink files only",
    "os/services/network/examples.jsonl": "a service's examples, in a unit test: D477 names the .varlink files only",
}

RUST = [re.compile(r'\b(include|include_str|include_bytes)!\s*\(\s*"([^"]+)"'),
        re.compile(r'\b(generate_\w+)!\s*\(\s*"([^"]+)"'),
        re.compile(r'#\[(path)\s*=\s*"([^"]+)"'),
        re.compile(r'\b(CARGO_MANIFEST_DIR)"\s*\)\s*,\s*"/?([^"]+)"')]
SCRIPT = re.compile(r"""(?:\bfrom|\bimport|\brequire\s*\()\s*\(?\s*["']([^"'\n]+)["']""")
ASSET = re.compile(r"""new URL\(\s*["'](\.[^"'\n]+)["']\s*,\s*import\.meta\.url""")
STYLE = re.compile(r"""@(?:import|source|reference|config|plugin)\s+(?:url\(\s*)?["']([^"'\n]+)["']""")
SCRIPTS = (".ts", ".tsx", ".mts", ".js", ".mjs", ".cjs")


def permissive(path):
    return path.startswith("kit/") and not path.startswith(tuple(EXCEPTIONS))


def manifest_license(path, data):
    """The license a manifest names, "" for none; None for a Cargo.toml that names no package."""
    if path.endswith("package.json"):
        return data.get("license") or ""
    package = data.get("package") or data.get("workspace", {}).get("package")
    if package is None:
        return None
    license = package.get("license", "")
    # license.workspace = true: the workspace's own manifest is judged.
    return None if isinstance(license, dict) else license


def check(root, tracked):
    """(failures, lines to tell)"""
    failed, told, old, open_used = [], [], [], set()
    there = set(tracked)

    def read(path):
        with open(os.path.join(root, path), errors="replace") as f:
            return f.read()

    def load(path):
        return json.loads(read(path)) if path.endswith(".json") else tomllib.loads(read(path))

    manifests = {p: load(p) for p in tracked if os.path.basename(p) in ("Cargo.toml", "package.json")
                 and "/tests/fixtures/" not in p and os.path.isfile(os.path.join(root, p))}

    for path, data in manifests.items():
        license = manifest_license(path, data)
        if license is None:
            continue
        want = OTHERS.get(path) or (PERMISSIVE if permissive(path) else COPYLEFT)
        if path.startswith(NOT_YET):
            if license == OLD:
                old.append(path)
            elif license not in (COPYLEFT, PERMISSIVE, ""):
                failed.append(f"{path}: license is {license!r}, not {COPYLEFT!r}, {PERMISSIVE!r} or still {OLD!r}")
        elif license != want:
            failed.append(f"{path}: license is {license!r}, this folder's is {want!r}")

    if "package-lock.json" in there:
        for folder, entry in load("package-lock.json")["packages"].items():
            manifest = os.path.join(folder, "package.json")
            if manifest in manifests and entry.get("license", "") != manifests[manifest].get("license", ""):
                failed.append(f"package-lock.json: {folder or 'the root'} has license {entry.get('license')!r}, "
                              f"{manifest} {manifests[manifest].get('license')!r}")

    gpl_packages = {d["name"] for p, d in manifests.items()
                    if p.endswith("package.json") and p != "package.json" and not permissive(p) and "name" in d}

    def judge(source, target, how):
        """`source` of kit/ uses `target`, a path of the repository."""
        if permissive(target) or not target.startswith(("desktop/", "tools/", *NOT_YET, *EXCEPTIONS)):
            return
        if target.startswith("os/") and target.endswith(".varlink"):
            return
        if target in there:
            head = "\n".join(read(target).split("\n")[:30])
            if re.search(r"SPDX-License-Identifier:\s*MIT\b|Permission is hereby granted, free of charge", head):
                return
        if target in OPEN:
            open_used.add(target)
            return
        failed.append(f"{source} {how} {target}, a {COPYLEFT} part")

    def beside(source, relative):
        return os.path.normpath(os.path.join(os.path.dirname(source), relative))

    for path in tracked:
        if not permissive(path) or "/docs/" in path or not os.path.isfile(os.path.join(root, path)):
            continue
        name = os.path.basename(path)
        if name == "Cargo.toml":
            def paths(table):
                for key, value in table.items():
                    if key == "path" and isinstance(value, str):
                        yield value
                    for inner in value if isinstance(value, list) else [value]:
                        if isinstance(inner, dict):
                            yield from paths(inner)
            for value in paths(manifests.get(path, {})):
                target = beside(path, value)
                if target.startswith(("desktop/", "tools/", *NOT_YET, *EXCEPTIONS)):
                    failed.append(f"{path} depends by path on {target}, a {COPYLEFT} part")
        elif name == "package.json":
            for table in ("dependencies", "devDependencies", "peerDependencies", "optionalDependencies"):
                for package, value in manifests.get(path, {}).get(table, {}).items():
                    if package in gpl_packages:
                        failed.append(f"{path} depends on {package}, a {COPYLEFT} package")
                    elif value.startswith(("file:", "link:")):
                        judge(path, beside(path, value.partition(":")[2]), "depends on")
        elif name.endswith(".rs"):
            text = read(path)
            crate = os.path.dirname(path)
            while crate and f"{crate}/Cargo.toml" not in there:
                crate = os.path.dirname(crate)
            for pattern in RUST:
                for how, value in pattern.findall(text):
                    # The macros of wayland-scanner and CARGO_MANIFEST_DIR start at the crate.
                    from_crate = how.startswith(("generate_", "CARGO"))
                    target = os.path.normpath(os.path.join(crate, value)) if from_crate else beside(path, value)
                    judge(path, target, "builds from" if how.startswith("generate_") else "embeds")
        elif name.endswith((*SCRIPTS, ".css")):
            text = read(path)
            specifiers = STYLE.findall(text) if name.endswith(".css") else SCRIPT.findall(text)
            if name.endswith(SCRIPTS) and "/test" not in path:
                specifiers += ASSET.findall(text)
            for specifier in specifiers:
                if specifier.startswith("."):
                    judge(path, beside(path, specifier), "imports")
                else:
                    package = "/".join(specifier.split("/")[:2 if specifier.startswith("@") else 1])
                    if package in gpl_packages:
                        failed.append(f"{path} imports {specifier}, of a {COPYLEFT} package")

    for folder, reason in EXCEPTIONS.items():
        told.append(f"FOR A TIME licenses: {folder} is {COPYLEFT} inside kit/: {reason}")
    for target in sorted(open_used):
        told.append(f"NOT DECIDED licenses: kit/ uses {target}: {OPEN[target]}")
    unmarked = [p for p in tracked if p.startswith("os/") and p.endswith(".varlink")
                and f"SPDX-License-Identifier: {PERMISSIVE}" not in read(p)]
    told.append(f"STILL OLD licenses: {len(old)} manifests of {', '.join(NOT_YET)} say {OLD!r}; "
                f"{len(unmarked)} interface files of os/ have no {PERMISSIVE!r} line")
    return failed, told
