#!/usr/bin/env python3
"""The limits of the machine area's folders (os/files/machine-area, tasks T916
and T2653), read from the source: every folder that a unit keeps there has a
limit, and the limits, as the area's own script computes them, fit."""
import pathlib
import re
import subprocess
import tempfile
import unittest

OS = pathlib.Path(__file__).resolve().parents[1]
SCRIPT = OS / "files/machine-area/rouge-machine-area"
# Of the area's 128 MiB about 32 MiB can hold files (measured, T916). The
# accounts have no limit, and this much of it has to be left for them.
FILES_KIB = 32 * 1024
ACCOUNTS_KIB = 8 * 1024
# No service's folder: the computer's own name, language and the others, four
# small files that systemd writes, held by shared/'s limit.
NO_LIMIT_OF_ITS_OWN = {"shared/computer"}


def kib(size):
    return int(size[:-1]) * (1024 if size[-1] == "M" else 1)


def declarations():
    """(the image's files that declare limits, the variants' ones)."""
    named = [p for g in ("files/*/area.conf", "files/*/*-area.conf", "services/*/area.conf") for p in OS.glob(g)]
    # A unit's drop-in may be named like one.
    common = [p for p in named if not re.search(r"(?m)^\[", p.read_text())]
    return common, list(OS.glob("files/variants/*/area.d/*.conf"))


def wanted(files):
    """{folder: KiB}, by the script's own limits_wanted."""
    text = SCRIPT.read_text()
    parts = [re.search(r'(?ms)^top_limits=".*?"\n', text), re.search(r"(?m)^services_margin=.*\n", text),
             re.search(r"(?ms)^limits_wanted\(\) \{.*?^\}\n", text)]
    with tempfile.TemporaryDirectory() as d:
        for i, f in enumerate(files):
            pathlib.Path(d, f"{i}.conf").write_text(f.read_text())
        code = "".join(m.group(0) for m in parts) + 'warn() { echo "$*"; }\ndeclared=$1\nlimits_wanted\n'
        r = subprocess.run(["bash", "-euc", code, "bash", d], capture_output=True, text=True, check=True)
    if r.stderr:
        raise AssertionError(r.stderr)
    return {folder: kib(size) for folder, size in (line.split() for line in r.stdout.splitlines())}


class AreaLimits(unittest.TestCase):
    def setUp(self):
        self.common, self.variants = declarations()
        self.limits = wanted(self.common + self.variants)

    def test_every_installed_declaration_is_read(self):
        installed = sum(len(re.findall(r"install -Dm644 .*/rouge/area\.d/", p.read_text()))
                        for p in (OS / "elements").rglob("*.bst"))
        self.assertEqual(installed, len(self.common), [str(p) for p in self.common])

    def test_every_folder_of_a_unit_has_a_limit(self):
        used = {}
        for p in [*(OS / "files").rglob("*"), *(OS / "services").rglob("*")]:
            if p.suffix not in (".service", ".conf") or not p.is_file():
                continue
            for line in p.read_text(errors="replace").splitlines():
                if line.startswith(("StateDirectory=", "BindPaths=", "ReadWritePaths=")):
                    for f in re.findall(r"rouge/area/((?:services|shared)/[a-z0-9-]+)", line):
                        used[f] = str(p.relative_to(OS))
        self.assertGreater(len(used), 8, used)
        self.assertEqual({f: p for f, p in used.items() if f not in self.limits and f not in NO_LIMIT_OF_ITS_OWN}, {})

    def test_shared_holds_what_is_declared_in_it(self):
        inside = sum(v for f, v in self.limits.items() if f.startswith("shared/"))
        self.assertLessEqual(inside, self.limits["shared"])

    def test_services_is_the_sum_and_the_margin(self):
        inside = sum(v for f, v in self.limits.items() if f.startswith("services/"))
        self.assertEqual(self.limits["services"], inside + 1024)

    def test_the_top_folders_leave_the_accounts_their_room(self):
        top = {f: v for f, v in self.limits.items() if "/" not in f}
        self.assertEqual(set(top), {"shared", "crash", "services"})
        self.assertLessEqual(sum(top.values()), FILES_KIB - ACCOUNTS_KIB, f"KiB: {top}")


if __name__ == "__main__":
    unittest.main()
