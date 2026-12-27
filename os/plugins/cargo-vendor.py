"""cargo-vendor: the crates of a Cargo workspace, vendored by Cargo and
pinned by the digest of what it vendored.

How it was written. From public documentation only: BuildStream 2's
documentation of the Source plugin interface (the docstrings of
buildstream/source.py and buildstream/plugin.py, which are the published
API reference), BuildStream's own core source plugins `local`, `tar` and
`remote` (Apache-2.0) as examples of that interface, and Cargo's
documentation of Cargo.lock, `cargo vendor`, source replacement, `--locked`,
`--offline`, `--frozen` and CARGO_HOME. The source of no other BuildStream
plugin for Cargo was read, in particular not the LGPL `cargo2` plugin of
buildstream-plugins-community. See os/docs/cargo-source.md.

What it does. Crate resolution is Cargo's own: at fetch time, on the host
and with the network, the plugin runs

    cargo vendor --locked --versioned-dirs

on a workspace staged by the sources listed before it in the element (a git
checkout or a local folder), so registry crates, git crates, path crates
kept outside the workspace and workspace inheritance are all handled as
Cargo handles them. The vendored tree, with the source replacement Cargo
prints for it, is kept in BuildStream's source mirror under its digest.

    sources:
    - kind: git_repo            # or local, tar, ...: the workspace
      url: github:example/workspace.git
      ref: ...
    - kind: cargo-vendor
      ref: 3f6c...              # written by `bst source track`

Configuration:

    # Path of the workspace's Cargo.toml among the previous sources.
    manifest: Cargo.toml        # default

    # Folder, relative to this source's directory, that receives
    # config.toml and vendor/. The build points CARGO_HOME at it:
    #   environment:
    #     CARGO_HOME: '%{build-root}/.cargo-home'
    home: .cargo-home           # default

A tree kept under a digest says what that digest's crates are, not that the
workspace in front of it still vendors to them: the lock file may have moved
since. So a source counts as cached only once this process has vendored its
workspace and met the ref, and BuildStream then fetches, and so checks, every
combination of sources that it has not staged before (task T585).

The ref is a sha256 over the vendored tree (sorted paths, file contents,
the executable bit only, link targets) and the source replacement table.
`bst source track` vendors and writes it; `bst source fetch` vendors again
and fails if the digest differs, so a crate that changed, vanished or was
added upstream (or a workspace whose lock file moved without a track) stops
the fetch. A ref pins content, not the commands that made it.

Staged: <home>/vendor/<crate>-<version>/... and <home>/config.toml, which
replaces every source in the lock file with the vendored folder and sets
`net.offline`, so that `cargo build --offline --frozen` works in the
sandbox. Cargo reads the relative path in that file against the parent of
<home>. A workspace's own .cargo/config.toml is left alone; Cargo merges the
two.

Host needs, at track and fetch time only: cargo (any version is accepted;
the ref says whether it vendored the same thing) and the network. The
download cache is the plugin's own CARGO_HOME in BuildStream's source
directory, never the user's.
"""

import hashlib
import json
import os
import shutil
import stat
import tomllib

from buildstream import Source, SourceError, utils

# Changes when the digest or the staged layout changes.
FORMAT = 1

# The source table in the config Cargo prints is renamed to this, and its
# directory written at stage time.
VENDORED = "vendored-sources"


def tree_digest(root):
    """sha256 over a directory tree: every entry by sorted relative path;
    a file by its content and executable bit, a link by its target, a folder
    by its name. Owners, times and other mode bits are left out."""
    h = hashlib.sha256()
    h.update(b"cargo-vendor tree 1\n")
    entries = []
    for dirpath, dirnames, filenames in os.walk(root):
        dirnames.sort()
        rel = os.path.relpath(dirpath, root)
        for name in dirnames + filenames:
            entries.append(os.path.normpath(os.path.join(rel, name)))
    for path in sorted(entries, key=lambda p: p.encode("utf-8", "surrogateescape")):
        full = os.path.join(root, path)
        st = os.lstat(full)
        name = path.encode("utf-8", "surrogateescape")
        if stat.S_ISLNK(st.st_mode):
            line = b"L " + os.readlink(full).encode("utf-8", "surrogateescape").hex().encode()
        elif stat.S_ISDIR(st.st_mode):
            line = b"D"
        elif stat.S_ISREG(st.st_mode):
            fh = hashlib.sha256()
            with open(full, "rb") as f:
                for chunk in iter(lambda: f.read(1 << 20), b""):
                    fh.update(chunk)
            line = b"F " + (b"x " if st.st_mode & 0o111 else b"- ") + fh.hexdigest().encode()
        else:
            raise ValueError("{}: not a file, folder or link".format(path))
        h.update(line + b" " + name.hex().encode() + b"\n")
    return h.hexdigest()


def canonical_sources(printed):
    """The source replacement `cargo vendor` printed (TOML), reduced to what
    matters and written in one fixed form, without the vendored folder's
    path (that is chosen at stage time)."""
    doc = tomllib.loads(printed)
    sources = doc.get("source", {})
    out = {}
    for name, table in sources.items():
        if "directory" in table:
            continue
        table = dict(table)
        if "replace-with" not in table:
            raise ValueError("source {!r} has no replace-with".format(name))
        table["replace-with"] = VENDORED
        out[name] = {k: str(v) for k, v in table.items()}
    if out and not any("directory" in t for t in sources.values()):
        raise ValueError("no vendored directory source in cargo vendor's output")
    return out


def _toml_str(s):
    # JSON escapes are valid in TOML basic strings.
    return json.dumps(s, ensure_ascii=False)


def render_config(sources, vendor_path):
    """Cargo configuration that sends every source to the vendored folder."""
    lines = ["# Written by the cargo-vendor BuildStream source.", ""]
    for name in sorted(sources):
        lines.append("[source.{}]".format(_toml_str(name)))
        for key in sorted(sources[name]):
            lines.append("{} = {}".format(key, _toml_str(sources[name][key])))
        lines.append("")
    lines.append("[source.{}]".format(VENDORED))
    lines.append("directory = {}".format(_toml_str(vendor_path)))
    lines.append("")
    lines.append("[net]")
    lines.append("offline = true")
    return "\n".join(lines) + "\n"


def copy_tree(src, dst):
    """Copy a tree with modes normalized: 0755 for folders and executable
    files, 0644 for other files; links kept as links."""
    os.makedirs(dst, exist_ok=True)
    for dirpath, dirnames, filenames in os.walk(src):
        dirnames.sort()
        rel = os.path.relpath(dirpath, src)
        out = os.path.normpath(os.path.join(dst, rel))
        for name in dirnames:
            full = os.path.join(dirpath, name)
            target = os.path.join(out, name)
            if os.path.islink(full):
                os.symlink(os.readlink(full), target)
            else:
                os.makedirs(target, exist_ok=True)
                os.chmod(target, 0o755)
        for name in sorted(filenames):
            full = os.path.join(dirpath, name)
            target = os.path.join(out, name)
            st = os.lstat(full)
            if stat.S_ISLNK(st.st_mode):
                os.symlink(os.readlink(full), target)
            else:
                shutil.copyfile(full, target)
                os.chmod(target, 0o755 if st.st_mode & 0o111 else 0o644)


class CargoVendorSource(Source):
    BST_MIN_VERSION = "2.0"
    BST_REQUIRES_PREVIOUS_SOURCES_TRACK = True
    BST_REQUIRES_PREVIOUS_SOURCES_FETCH = True

    def configure(self, node):
        node.validate_keys(Source.COMMON_CONFIG_KEYS + ["ref", "manifest", "home"])
        self.ref = node.get_str("ref", None)
        self.manifest = node.get_str("manifest", "Cargo.toml")
        self.home = node.get_str("home", ".cargo-home").strip("/")
        for value, what in ((self.manifest, "manifest"), (self.home, "home")):
            if os.path.isabs(value) or ".." in value.split("/") or not value:
                raise SourceError("{}: {} must be a relative path inside the build directory".format(self, what))

    def preflight(self):
        self.host_cargo = utils.get_host_tool("cargo")
        # The digest the previous sources have vendored to in this process.
        self.checked = None

    def get_unique_key(self):
        return [FORMAT, self.ref, self.home]

    def load_ref(self, node):
        self.ref = node.get_str("ref", None)

    def get_ref(self):
        return self.ref

    def set_ref(self, ref, node):
        self.ref = node["ref"] = ref

    # Not "the mirror holds the ref's tree": that would skip the check above.
    # BuildStream does not ask again for sources it has staged before, whose
    # key has the workspace's ref and this one in it.
    def is_cached(self):
        return self.checked is not None and self.checked == self.ref and os.path.isdir(self._tree(self.ref))

    def track(self, *, previous_sources_dir):
        with self.tempdir() as tmp:
            digest = self._vendor(previous_sources_dir, tmp)
            self._keep(tmp, digest)
        return digest

    def fetch(self, *, previous_sources_dir):
        if self.is_cached():
            return
        with self.tempdir() as tmp:
            digest = self._vendor(previous_sources_dir, tmp)
            if digest != self.ref:
                raise SourceError(
                    "{}: the vendored crates do not match the ref".format(self),
                    detail="ref:      {}\nvendored: {}\n\nThe workspace's lock file, or a crate it names, is not "
                    "what the ref was made from. If the workspace was moved on purpose, run "
                    "`bst source track` on this element.".format(self.ref, digest),
                    reason="cargo-vendor-mismatch",
                )
            self._keep(tmp, digest)
        self.checked = digest

    def stage(self, directory):
        tree = self._tree(self.ref)
        home = os.path.join(directory, self.home)
        with self.timed_activity("Staging vendored crates into {}".format(self.home)):
            copy_tree(os.path.join(tree, "vendor"), os.path.join(home, "vendor"))
            with open(os.path.join(tree, "sources.json"), encoding="utf-8") as f:
                sources = json.load(f)
            vendor_path = os.path.basename(self.home) + "/vendor"
            with open(os.path.join(home, "config.toml"), "w", encoding="utf-8") as f:
                f.write(render_config(sources, vendor_path))
            os.chmod(os.path.join(home, "config.toml"), 0o644)

    def collect_source_info(self):
        return [
            self.create_source_info(
                "Cargo.lock", "cargo-vendor", "cargo-vendor-tree-sha256", self.ref, version_guess=None
            )
        ]

    # Where a vendored tree is kept: <source dir>/cargo-vendor/trees/<ref>.
    def _tree(self, digest):
        return os.path.join(self.get_mirror_directory(), "trees", digest)

    def _keep(self, tmp, digest):
        final = self._tree(digest)
        if os.path.isdir(final):
            return
        os.makedirs(os.path.dirname(final), exist_ok=True)
        try:
            os.rename(os.path.join(tmp, "out"), final)
        except OSError:
            if not os.path.isdir(final):
                raise

    # Vendors the workspace into <tmp>/out (vendor/ and sources.json) and
    # returns the digest of that folder.
    def _vendor(self, workspace, tmp):
        manifest = os.path.join(workspace, self.manifest)
        if not os.path.isfile(manifest):
            raise SourceError("{}: no {} among the previous sources".format(self, self.manifest))
        out = os.path.join(tmp, "out")
        os.makedirs(out)
        cargo_home = os.path.join(self.get_mirror_directory(), "cargo-home")
        os.makedirs(cargo_home, exist_ok=True)
        env = {k: v for k, v in os.environ.items() if not k.startswith(("CARGO_", "RUSTUP_", "RUSTC", "RUSTFLAGS"))}
        env.update(
            {
                "CARGO_HOME": cargo_home,
                "CARGO_TERM_COLOR": "never",
                "CARGO_TERM_PROGRESS_WHEN": "never",
                "CARGO_NET_RETRY": "4",
                # Resolver 3 asks rustc for its version to prefer crates whose
                # rust-version it meets, and the fetching host need not have
                # rustc. --locked forbids any change to the lock file, so the
                # preference cannot change what is vendored.
                "CARGO_RESOLVER_INCOMPATIBLE_RUST_VERSIONS": "allow",
            }
        )
        printed = os.path.join(tmp, "printed.toml")
        with self.timed_activity("Vendoring the crates of {}".format(self.manifest)), open(printed, "w") as stdout:
            self.call(
                [
                    self.host_cargo,
                    "vendor",
                    "--locked",
                    "--versioned-dirs",
                    "--manifest-path",
                    manifest,
                    os.path.join(out, "vendor"),
                ],
                fail="cargo vendor failed",
                fail_temporarily=True,
                cwd=os.path.dirname(manifest),
                env=env,
                stdout=stdout,
            )
        with open(printed, encoding="utf-8") as f:
            text = f.read()
        try:
            sources = canonical_sources(text)
        except (ValueError, tomllib.TOMLDecodeError) as e:
            raise SourceError("{}: cannot read cargo vendor's source replacement: {}".format(self, e)) from e
        # A workspace with no crate to vendor still gets a folder to point at.
        os.makedirs(os.path.join(out, "vendor"), exist_ok=True)
        with open(os.path.join(out, "sources.json"), "w", encoding="utf-8") as f:
            json.dump(sources, f, indent=1, sort_keys=True)
            f.write("\n")
        return tree_digest(out)


def setup():
    return CargoVendorSource
