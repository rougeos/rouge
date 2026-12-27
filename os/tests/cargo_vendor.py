#!/usr/bin/env python3
"""Tests of the cargo-vendor source (os/plugins/cargo-vendor.py).

They need no network. Run them where BuildStream and cargo are installed,
for example in the builder image os/tools/bst uses:

    podman run --rm -v "$PWD/os:/src" -w /src <the image in os/tools/bst> \
        python3 -m unittest tests/cargo_vendor.py

The unit tests check the digest, the source table and the staged config;
the last test runs BuildStream on a throwaway project whose workspace has
only path dependencies (so vendoring needs no download): track writes a ref,
fetch with that ref passes, checkout stages config.toml, and fetch with
another ref fails; then a lock file that moved while the ref did not, in a
cache that holds the old ref's crates (task T585), with a git dependency on a
repository made beside the project. The network cases (registry and git crates) are checked by
hand with os/elements/test/cargo-vendor.bst, as os/docs/cargo-source.md says.
"""

import importlib.util
import json
import os
import shutil
import subprocess
import tempfile
import textwrap
import tomllib
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
PLUGIN = os.path.join(HERE, "..", "plugins", "cargo-vendor.py")

spec = importlib.util.spec_from_file_location("cargo_vendor", PLUGIN)
cv = importlib.util.module_from_spec(spec)
spec.loader.exec_module(cv)


def write(path, text, mode=0o644):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w") as f:
        f.write(text)
    os.chmod(path, mode)


class Digest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.mkdtemp()
        self.a = os.path.join(self.tmp, "a")
        write(os.path.join(self.a, "vendor/x-1.0.0/src/lib.rs"), "pub fn x() {}\n")
        write(os.path.join(self.a, "vendor/x-1.0.0/build.sh"), "#!/bin/sh\n", 0o755)
        write(os.path.join(self.a, "sources.json"), "{}\n")

    def tearDown(self):
        shutil.rmtree(self.tmp)

    def test_stable_under_copy_times_and_modes(self):
        before = cv.tree_digest(self.a)
        b = os.path.join(self.tmp, "b")
        cv.copy_tree(self.a, b)
        os.utime(os.path.join(b, "sources.json"), (1, 1))
        os.chmod(os.path.join(b, "vendor/x-1.0.0/src/lib.rs"), 0o600)
        os.chmod(os.path.join(b, "vendor/x-1.0.0/build.sh"), 0o700)
        self.assertEqual(before, cv.tree_digest(b))

    def test_changes(self):
        before = cv.tree_digest(self.a)
        lib = os.path.join(self.a, "vendor/x-1.0.0/src/lib.rs")
        for change, undo in (
            (lambda: write(lib, "pub fn y() {}\n"), lambda: write(lib, "pub fn x() {}\n")),
            (lambda: os.chmod(lib, 0o755), lambda: os.chmod(lib, 0o644)),
            (lambda: os.mkdir(os.path.join(self.a, "empty")), lambda: os.rmdir(os.path.join(self.a, "empty"))),
            (
                lambda: os.symlink("src", os.path.join(self.a, "vendor/x-1.0.0/l")),
                lambda: os.unlink(os.path.join(self.a, "vendor/x-1.0.0/l")),
            ),
            (
                lambda: os.rename(lib, lib + ".moved"),
                lambda: os.rename(lib + ".moved", lib),
            ),
        ):
            change()
            self.assertNotEqual(before, cv.tree_digest(self.a))
            undo()
            self.assertEqual(before, cv.tree_digest(self.a))


PRINTED = """
[source."git+https://github.com/example/g?rev=abc"]
git = "https://github.com/example/g"
rev = "abc"
replace-with = "vendored-sources"

[source.crates-io]
replace-with = "vendored-sources"

[source.vendored-sources]
directory = "/somewhere/on/the/host/vendor"
"""


class Config(unittest.TestCase):
    def test_canonical_sources_drop_the_host_path(self):
        sources = cv.canonical_sources(PRINTED)
        self.assertEqual(
            sources,
            {
                "crates-io": {"replace-with": "vendored-sources"},
                "git+https://github.com/example/g?rev=abc": {
                    "git": "https://github.com/example/g",
                    "rev": "abc",
                    "replace-with": "vendored-sources",
                },
            },
        )
        self.assertNotIn("somewhere", json.dumps(sources))

    def test_nothing_to_vendor(self):
        self.assertEqual(cv.canonical_sources(""), {})

    def test_render_is_valid_toml(self):
        text = cv.render_config(cv.canonical_sources(PRINTED), ".cargo-home/vendor")
        doc = tomllib.loads(text)
        self.assertEqual(doc["source"]["vendored-sources"]["directory"], ".cargo-home/vendor")
        self.assertEqual(doc["source"]["crates-io"]["replace-with"], "vendored-sources")
        self.assertEqual(doc["source"]["git+https://github.com/example/g?rev=abc"]["rev"], "abc")
        self.assertIs(doc["net"]["offline"], True)


@unittest.skipUnless(shutil.which("bst") and shutil.which("cargo"), "needs bst and cargo")
class InBuildStream(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.mkdtemp()
        p = self.project = os.path.join(self.tmp, "project")
        write(
            os.path.join(p, "project.conf"),
            textwrap.dedent(
                """\
                name: cargo-vendor-test
                min-version: 2.0
                element-path: elements
                plugins:
                - origin: local
                  path: plugins
                  sources:
                  - cargo-vendor
                """
            ),
        )
        os.makedirs(os.path.join(p, "plugins"))
        shutil.copy(PLUGIN, os.path.join(p, "plugins", "cargo-vendor.py"))
        write(
            os.path.join(p, "ws/Cargo.toml"),
            '[package]\nname = "ws"\nversion = "0.1.0"\nedition = "2021"\n\n'
            '[dependencies]\nlocal = { path = "../local" }\n',
        )
        write(os.path.join(p, "ws/src/main.rs"), "fn main() { local::f() }\n")
        write(os.path.join(p, "local/Cargo.toml"), '[package]\nname = "local"\nversion = "0.1.0"\nedition = "2021"\n')
        write(os.path.join(p, "local/src/lib.rs"), "pub fn f() {}\n")
        subprocess.run(
            ["cargo", "generate-lockfile", "--offline", "--manifest-path", os.path.join(p, "ws/Cargo.toml")],
            check=True,
            env=dict(os.environ, CARGO_HOME=os.path.join(self.tmp, "cargo-home")),
        )
        self.element(None)
        self.env = dict(os.environ, XDG_CACHE_HOME=os.path.join(self.tmp, "cache"))

    def tearDown(self):
        shutil.rmtree(self.tmp)

    def element(self, ref):
        ref_line = "  ref: {}\n".format(ref) if ref else ""
        write(
            os.path.join(self.project, "elements/ws.bst"),
            "kind: import\nsources:\n- kind: local\n  path: .\n- kind: cargo-vendor\n  manifest: ws/Cargo.toml\n"
            + ref_line,
        )

    def bst(self, *args, check=True):
        return subprocess.run(
            ["bst", "--no-interactive", "--directory", self.project, *args],
            env=self.env,
            capture_output=True,
            text=True,
            check=check,
        )

    def ref(self):
        with open(os.path.join(self.project, "elements/ws.bst")) as f:
            return [line.split()[1] for line in f if line.strip().startswith("ref:")][0]

    def commit_dependency(self, body):
        dep = os.path.join(self.tmp, "dep")
        write(os.path.join(dep, "src/lib.rs"), body)
        for args in (["init", "-q"], ["add", "-A"], ["commit", "-q", "--no-gpg-sign", "-m", "dep"]):
            subprocess.run(
                ["git", "-C", dep, "-c", "user.name=t", "-c", "user.email=t@example.invalid", *args], check=True
            )

    def cargo(self, *args):
        subprocess.run(
            ["cargo", *args, "--manifest-path", os.path.join(self.project, "ws/Cargo.toml")],
            check=True,
            capture_output=True,
            env=dict(os.environ, CARGO_HOME=os.path.join(self.tmp, "cargo-home")),
        )

    @unittest.skipUnless(shutil.which("git"), "needs git")
    def test_moved_lock_with_old_ref_in_a_warm_cache(self):
        dep = os.path.join(self.tmp, "dep")
        write(os.path.join(dep, "Cargo.toml"), '[package]\nname = "dep"\nversion = "0.1.0"\nedition = "2021"\n')
        self.commit_dependency("pub fn f() {}\n")
        write(
            os.path.join(self.project, "ws/Cargo.toml"),
            '[package]\nname = "ws"\nversion = "0.1.0"\nedition = "2021"\n\n'
            '[dependencies]\ndep = {{ git = "file://{}" }}\n'.format(dep),
        )
        write(os.path.join(self.project, "ws/src/main.rs"), "fn main() { dep::f() }\n")
        self.cargo("generate-lockfile")
        self.bst("source", "track", "ws.bst")
        old = self.ref()
        self.bst("source", "fetch", "ws.bst")

        # The crate and the lock file move; the ref and the cache stay.
        self.commit_dependency("pub fn f() {}\npub fn g() {}\n")
        self.cargo("update")
        for command in (("source", "fetch"), ("build",)):
            result = self.bst(*command, "ws.bst", check=False)
            self.assertNotEqual(result.returncode, 0, command)
            self.assertIn("do not match the ref", result.stderr + result.stdout)

        # Tracked, it passes; so does a fetch whose crates the mirror holds
        # but whose sources BuildStream has not staged, which vendors again.
        self.bst("source", "track", "ws.bst")
        self.assertNotEqual(old, self.ref())
        self.bst("source", "fetch", "ws.bst")
        shutil.rmtree(os.path.join(self.tmp, "cache/buildstream/elementsources"))
        self.bst("source", "fetch", "ws.bst")

        # The old ref written back by hand, its crates still in the mirror.
        self.element(old)
        result = self.bst("source", "fetch", "ws.bst", check=False)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("do not match the ref", result.stderr + result.stdout)

    def test_track_fetch_stage_and_mismatch(self):
        self.bst("source", "track", "ws.bst")
        with open(os.path.join(self.project, "elements/ws.bst")) as f:
            ref = [line.split()[1] for line in f if line.strip().startswith("ref:")][0]
        self.assertRegex(ref, "^[0-9a-f]{64}$")

        # A fresh cache: fetch vendors again and gets the same digest.
        shutil.rmtree(os.path.join(self.tmp, "cache"))
        self.bst("source", "fetch", "ws.bst")
        out = os.path.join(self.tmp, "checkout")
        self.bst("source", "checkout", "--directory", out, "ws.bst")
        out = os.path.join(out, "ws")  # one folder per element
        found = sorted(os.path.relpath(os.path.join(d, n), out) for d, _, fs in os.walk(out) for n in fs)
        self.assertIn(".cargo-home/config.toml", found, found)
        with open(os.path.join(out, ".cargo-home/config.toml"), "rb") as f:
            doc = tomllib.load(f)
        self.assertEqual(doc["source"]["vendored-sources"]["directory"], ".cargo-home/vendor")
        self.assertTrue(os.path.isdir(os.path.join(out, ".cargo-home/vendor")))

        self.element("0" * 64)
        shutil.rmtree(os.path.join(self.tmp, "cache"))
        result = self.bst("source", "fetch", "ws.bst", check=False)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("do not match the ref", result.stderr + result.stdout)


if __name__ == "__main__":
    unittest.main()
