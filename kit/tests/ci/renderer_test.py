#!/usr/bin/env python3
"""Which run `renderer.sh find` takes an artifact from: the newest of any branch, on main of main or
the joint tree, made by this repository's own runs. `gh` is a stand-in that gives a recorded answer of the
artifacts API to the script's own filter, through jq; nothing is asked of GitHub. And what
`renderer.sh key` tells apart.

    python3 kit/tests/ci/unittest-lines.py ci.artifact kit/tests/ci/renderer_test.py
"""
import json, os, shutil, stat, subprocess, tempfile, unittest

SCRIPT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "renderer.sh")
HERE, ELSEWHERE = 1491958792, 1500000001
GH = """#!/usr/bin/env bash
# gh api PATH --jq FILTER
[ "$1" = api ] && [ "$3" = --jq ] || { echo "unexpected: gh $*" >&2; exit 2; }
exec jq -r "$4" "$ANSWER"
"""


def artifact(run, branch, at, *, source=HERE, expired=False, **over):
    """One entry as the API gives it (recorded 2026-12-23 from main's run 51269673389)."""
    made = {"id": run, "repository_id": HERE, "head_repository_id": source, "head_branch": branch,
            "head_sha": "e2b84dd2beada10c9acffc62da1d05299336c231"}
    made.update(over)
    return {"id": 17637425478, "name": "KEY", "size_in_bytes": 759046697, "expired": expired,
            "digest": "sha256:3d43499fc5e65198dce47db750d5c67b8a893b57354b47719736679b7cb3245d",
            "created_at": at, "expires_at": "2027-01-22T07:01:53Z", "workflow_run": made}


def find(*artifacts, branch="kit/mine"):
    with tempfile.TemporaryDirectory() as d:
        gh, answer = os.path.join(d, "gh"), os.path.join(d, "answer.json")
        with open(gh, "w") as f:
            f.write(GH)
        os.chmod(gh, os.stat(gh).st_mode | stat.S_IXUSR)
        with open(answer, "w") as f:
            json.dump({"total_count": len(artifacts), "artifacts": list(artifacts)}, f)
        env = {**os.environ, "PATH": d + os.pathsep + os.environ["PATH"], "ANSWER": answer,
               "GITHUB_REPOSITORY": "o/r", "GITHUB_REF_NAME": branch}
        p = subprocess.run(["bash", SCRIPT, "find", "KEY"], env=env, capture_output=True, text=True)
        if p.returncode:
            raise AssertionError(p.stderr)
        return p.stdout.strip()


class Find(unittest.TestCase):
    def test_main(self):
        self.assertEqual(find(artifact(1, "main", "2026-12-23T07:00:00Z")), "1")

    def test_own_branch(self):
        self.assertEqual(find(artifact(2, "kit/mine", "2026-12-23T07:00:00Z")), "2")

    def test_newest(self):
        self.assertEqual(find(artifact(1, "main", "2026-12-23T07:00:00Z"), artifact(2, "kit/mine", "2026-12-23T08:00:00Z"),
                              artifact(3, "main", "2026-12-23T06:00:00Z")), "2")

    def test_another_branch(self):
        self.assertEqual(find(artifact(3, "kit/other", "2026-12-23T07:00:00Z")), "3")

    def test_on_main_no_other_branch(self):
        self.assertEqual(find(artifact(1, "main", "2026-12-23T07:00:00Z"), artifact(3, "kit/other", "2026-12-23T08:00:00Z"), branch="main"), "1")
        for other in ("kit/other", "kit/jointed", "other/kit/joint-68"):
            self.assertEqual(find(artifact(3, other, "2026-12-23T08:00:00Z"), branch="main"), "", other)

    def test_on_main_the_joint_trees(self):
        self.assertEqual(find(artifact(1, "main", "2026-12-23T07:00:00Z"), artifact(3, "kit/joint-68", "2026-12-23T08:00:00Z"), branch="main"), "3")

    def test_expired(self):
        self.assertEqual(find(artifact(1, "main", "2026-12-23T07:00:00Z", expired=True)), "")

    def test_another_repository(self):
        for branch in ("main", "kit/mine"):
            for of in (branch, "kit/joint-68"):
                self.assertEqual(find(artifact(4, of, "2026-12-23T09:00:00Z", source=ELSEWHERE), branch=branch), "", (branch, of))

    def test_another_repository_newer_than_ours(self):
        for branch in ("main", "kit/mine"):
            self.assertEqual(find(artifact(1, branch, "2026-12-23T07:00:00Z"),
                                  artifact(4, branch, "2026-12-23T09:00:00Z", source=ELSEWHERE)), "1", branch)

    def test_source_not_said(self):
        self.assertEqual(find(artifact(5, "main", "2026-12-23T07:00:00Z", source=None)), "")
        self.assertEqual(find(artifact(5, "main", "2026-12-23T07:00:00Z", source=None, repository_id=None)), "")

    def test_none(self):
        self.assertEqual(find(), "")


KIT = os.path.join(os.path.dirname(SCRIPT), "..", "..")
BOTH = ["Cargo.toml", "Cargo.lock", "rust-toolchain.toml", "crates/node-host/build-addon.sh", "tests/ci/renderer.sh"]
LINUX = ["tests/ci/suite.sh", "tests/ci/setup-fedora.sh", "tests/ci/box-base"]


class Key(unittest.TestCase):
    """A copy of the files that the key is made from, one of them changed."""

    def setUp(self):
        d = tempfile.TemporaryDirectory()
        self.addCleanup(d.cleanup)
        self.kit, self.bin = os.path.join(d.name, "kit"), os.path.join(d.name, "bin")
        os.mkdir(self.bin)
        for f in BOTH + LINUX:
            os.makedirs(os.path.dirname(os.path.join(self.kit, f)), exist_ok=True)
            shutil.copy(os.path.join(KIT, f), os.path.join(self.kit, f))

    def key(self, system="Linux", ok=True):
        uname = os.path.join(self.bin, "uname")
        with open(uname, "w") as f:
            f.write(f'#!/bin/sh\n[ "$1" = -s ] && echo {system} || echo {"arm64" if system == "Darwin" else "aarch64"}\n')
        os.chmod(uname, 0o755)
        p = subprocess.run(["bash", os.path.join(self.kit, "tests/ci/renderer.sh"), "key"], capture_output=True, text=True,
                           env={**os.environ, "PATH": self.bin + os.pathsep + os.environ["PATH"]})
        self.assertEqual(p.returncode == 0, ok, p.stdout + p.stderr)
        return p.stdout.strip()

    def change(self, file, old, new):
        path = os.path.join(self.kit, file)
        with open(path) as f:
            text = f.read()
        self.assertIn(old, text)
        with open(path, "w") as f:
            f.write(text.replace(old, new, 1))

    def test_name(self):
        self.assertRegex(self.key(), r"^kit-renderer-arm64-[0-9a-f]{12}-rust[0-9.]+-[0-9a-f]{12}$")
        self.assertRegex(self.key("Darwin"), r"^kit-renderer-macos-arm64-[0-9a-f]{12}-rust[0-9.]+-[0-9a-f]{12}$")

    def test_a_change_of_how_it_is_built(self):
        for file, old, new in (("crates/node-host/build-addon.sh", "cargo build --release", "RUSTFLAGS=-g cargo build --release"),
                               ("Cargo.toml", 'opt-level = "s"', "opt-level = 1"), ("Cargo.lock", "version = ", "version =  "),
                               ("tests/ci/renderer.sh", "zstd -q", "zstd -q -v"),
                               ("tests/ci/suite.sh", "KIT_ADDON_FEATURES='test-hooks", "KIT_ADDON_FEATURES='more test-hooks"),
                               ("tests/ci/suite.sh", "cargo test --release --locked --no-fail-fast -p", "cargo test --release --no-fail-fast -p"),
                               ("tests/ci/setup-fedora.sh", "gcc-c++ clang", "gcc-c++ clang19"), ("tests/ci/box-base", "@sha256:", "@sha256:0")):
            linux, mac = self.key(), self.key("Darwin")
            self.change(file, old, new)
            self.assertNotEqual(self.key(), linux, new)
            (self.assertEqual if file in LINUX else self.assertNotEqual)(self.key("Darwin"), mac, new)

    def test_a_cargo_config(self):
        for folder in (os.path.join(self.kit, ".cargo"), os.path.join(self.kit, "..", ".cargo")):
            before = self.key()
            os.mkdir(folder)
            with open(os.path.join(folder, "config.toml"), "w") as f:
                f.write("[build]\n")
            self.assertNotEqual(self.key(), before, folder)

    def test_what_builds_nothing_else(self):
        before = self.key()
        self.change("crates/node-host/build-addon.sh", "set -euo pipefail", "# A comment.\n\nset -euo pipefail")
        self.change("tests/ci/suite.sh", "\nunit)", "\nunit) true;")
        self.change("tests/ci/suite.sh", "kit-system-fake-{helper", "kit-system-fake-{more,helper")
        self.change("tests/ci/setup-fedora.sh", "pkgs=(sway ", "pkgs=(sway more ")
        self.assertEqual(self.key(), before)

    def test_no_key_without_a_file(self):
        self.change("tests/ci/suite.sh", '  stage build "', '  stage built "')
        self.key(ok=False)
        self.change("tests/ci/suite.sh", '  stage built "', '  stage build "')
        self.key()
        self.change("tests/ci/setup-fedora.sh", '[ -n "$rust" ] && pkgs+=', '[ "$rust" ] && pkgs+=')
        self.key(ok=False)
        os.remove(os.path.join(self.kit, "Cargo.lock"))
        self.key("Darwin", ok=False)


if __name__ == "__main__":
    unittest.main()
