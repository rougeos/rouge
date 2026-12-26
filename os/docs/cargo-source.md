# The cargo-vendor source: Rust crates for an element

`cargo-vendor` (`os/plugins/cargo-vendor.py`, MIT, task T221) gives an element the crates of a Cargo workspace, so that `cargo build --offline --frozen` works in BuildStream's sandbox, which has no network. It replaces the community plugin `cargo2` for our own elements: that plugin is LGPL while this repository is MIT (D122), and it could not read the renderer fork (git crates only among workspace members, inheritance missing in some dependency tables).

## How it works

Crate resolution is Cargo's, not ours. At track and fetch time, on the machine that fetches and with the network, the plugin runs `cargo vendor --locked --versioned-dirs` on the workspace that the element's earlier sources stage (BuildStream's "previous sources", the mechanism it documents for package managers). So registry crates, git crates, patched crates kept in folders outside the workspace members, and workspace inheritance are handled exactly as Cargo handles them. `--locked` means the lock file is the input: a workspace whose lock file is out of date fails the fetch instead of being re-resolved.

The ref is a sha256 over what was vendored: every path in sorted order, each file's content and executable bit (other mode bits, owners and times are left out), link targets, and the table of sources Cargo replaces. `bst source track` vendors and writes it. `bst source fetch` vendors again and fails with `cargo-vendor-mismatch` if the digest is not the ref: a crate that changed, vanished or was added, or a workspace moved without a track, stops the fetch. The same ref therefore stages the same tree on any machine. The vendored tree is kept in BuildStream's source directory under `cargo-vendor/trees/<ref>`, and an element's staged sources in BuildStream's source cache (CAS), from which BuildStream serves them without fetching again ("When the ref is checked", below).

Staged, relative to the source's `directory`:

- `<home>/vendor/<crate>-<version>/`: the crates, as Cargo vendored them;
- `<home>/config.toml`: replaces crates.io and every git source in the lock file with that folder, and sets `net.offline`.

`home` defaults to `.cargo-home`. The element points `CARGO_HOME` at it. Cargo reads the relative path in that file against the folder that holds `<home>`, so the build may run from any folder. A `.cargo/config.toml` of the workspace's own (the renderer fork has one, for aliases and an `[env]`) is left alone; Cargo merges the two.

## When the ref is checked

Every time BuildStream fetches the source. It fetches an element's sources when its source cache does not hold that combination of them, by a key made of every source's own: the workspace's ref (or, for a `local` source, its files) and this ref among them. So a lock file that moved, or a ref edited by hand, is a new combination and is vendored and compared, whatever the machine holds; a combination that has passed is served from the source cache. The fetch is `bst source fetch <element>.bst`, and a build does the same before it compiles.

Until 2026-12-25 (task T585) the check could be skipped: the plugin called itself cached whenever `cargo-vendor/trees/<ref>` existed, without looking at the workspace. Shown on a workspace with a git dependency, moved to a new commit while the ref stayed:

| Cache | `bst source fetch` and `bst build` |
| --- | --- |
| the machine had fetched the old ref | both passed, with the old crate staged |
| empty, as in a workflow run | both failed, `do not match the ref` |

The plugin's `trees` folder alone decided it: with it removed the fetch failed, and with it alone it passed. Cargo's download cache plays no part. `cargo build --offline --frozen` then compiled the old commit and said nothing, so the build would not have caught it either. The workflows restore artifacts between runs but no sources, so their fetches were checked.

A machine that staged such a combination before this change still holds it in its source cache and serves it. A fetch with an empty cache checks it, at the price of every download: `BST_CACHE=<an empty folder> os/tools/bst source fetch <element>.bst`.

One change makes no new combination: `manifest` is not in the source's key, so another `manifest` with the same ref and the same workspace is not compared until the sources are fetched in an empty cache.

## Using it in an element

The workspace comes first, from any source kind; `cargo-vendor` follows it.

```yaml
kind: manual

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-rust.bst

sources:
- kind: git_repo
  url: github:rougeos/rune.git
  track: pin-*
  ref: pin-2026-12-18d-0-g752c5e70de5ecd65629a513ee07912555daf944d
- kind: cargo-vendor
  ref: 7ff7cc3e9252d670a03ea26bcca34b760f162f64b8798d7b40417f4ac8a72c2e

environment:
  CARGO_HOME: '%{build-root}/.cargo-home'

config:
  build-commands:
  - cargo build --offline --frozen --release -p <the crate the element ships>
```

That is the renderer fork at the commit `kit/Cargo.toml` pins (2026-12-18), with the ref the plugin computes for it. It is an example, not the desktop's element: the desktop team writes theirs. If the element builds kit's own workspace instead (which names the fork as a git dependency), the first source is kit's folder or checkout and the plugin vendors the fork with every other crate.

Options: `manifest` (default `Cargo.toml`), the path of the workspace's `Cargo.toml` among the earlier sources, for a workspace in a subfolder; `home` (default `.cargo-home`), as above.

The test element `os/elements/test/cargo-vendor.bst` builds and tests the workspace in `os/tests/fixtures/cargo-source/` this way: a registry crate, a git crate, a path crate outside the workspace patched in for a registry crate, and inheritance in normal, dev- and build-dependencies.

## Moving a pin

Move the workspace's source (its `ref`, or `bst source track` on it), then track this source so its ref follows:

```sh
os/tools/bst source track <element>.bst      # tracks every source of the element, in order
```

Tracking the element tracks the workspace's source first, then vendors the workspace at its new ref and writes the new digest. To check that a workspace's crates still vendor to the ref's tree, with neither moved (a crate that changed or vanished upstream), run `bst source fetch` in an empty cache: it fails if they do not.

## What the fetching machine needs

- `cargo`, with the network, for every combination of sources not yet in the source cache, even when the plugin's `trees` folder holds the ref. The plugin runs Cargo with a `CARGO_HOME` of its own in BuildStream's source directory (a download cache shared by its fetches), never the user's, and with `CARGO_*`, `RUSTUP_*` and `RUSTC*` variables of the caller removed. `rustc` is not needed: Cargo's resolver 3 would ask rustc for its version, and the plugin sets `CARGO_RESOLVER_INCOMPATIBLE_RUST_VERSIONS=allow`, which cannot change what is vendored under `--locked`.
- Downloads go to crates.io and to the git hosts named in the lock file directly, not through the project's source aliases; BuildStream's source cache is the mirror.
- The builder image that `os/tools/bst` runs (freedesktop-sdk's bst2 image, pinned by digest) has cargo 1.100.0, which is what fetches in CI and on the Mac's build machines. The renderer fork vendored to the same digest with Cargo 1.100.0 and 1.99.1 (2026-12-18). The same refs (the fork's and the test workspace's) were met from clean caches on the Mac's build machine and on GitHub's x86_64 and aarch64 runners (run [50414983196](https://github.com/rougeos/rouge/actions/runs/50414983196), a throwaway workflow), and the fork's crates, so fetched, resolved and checked offline in the sandbox (`cargo metadata`, `cargo tree --target all`, `cargo check` of a member that uses the patched path crates and of one that uses the git crate). Cargo is not pinned by the plugin: a Cargo whose vendoring differs gives a different digest, and the fetch says so rather than building something else.

Registering the plugin moves no cache key: `bst show --deps all` of `oci/image.bst`, `oci/owners.bst`, `rouge/seal-tools.bst` and `test/graphics.bst` gave the same keys for all 781 elements (x86_64) and 779 (aarch64), freedesktop-sdk's and ours, before and after (2026-12-18).

## Tests

`os/tests/cargo_vendor.py` needs no network: the digest, the source table, the staged config, and BuildStream itself on a throwaway project (track, fetch in a fresh cache, checkout, a fetch with a wrong ref that must fail, and a lock file that moved while the ref did not, in a cache that holds the old ref's crates; that last one needs `git`). It runs where BuildStream and cargo are installed, for example the builder image:

```sh
podman run --rm --privileged --device /dev/fuse -v "$PWD/os:/src" -w /src \
  <the image in os/tools/bst> python3 -B -m unittest tests/cargo_vendor.py
```

## How the plugin was written

From public documentation only, so that it can be MIT:

- BuildStream 2's API reference for `Source` and `Plugin` (the documentation in `buildstream/source.py` and `buildstream/plugin.py` of BuildStream 2.8, which is what docs.buildstream.build publishes): the ref methods, track, fetch, stage, previous sources, `is_cached`, `get_unique_key`, and how a project declares a local plugin;
- BuildStream's own core source plugins `local`, `tar` and `remote` (Apache-2.0), read as examples of that interface;
- Cargo's documentation: `cargo vendor`, source replacement and directory sources, `Cargo.lock`, `--locked`, `--offline` and `--frozen`, `CARGO_HOME`, configuration files and how relative paths in them are read, and the resolver's `incompatible-rust-versions` setting;
- our own `os/plugins/file-owners.py`, for how this project registers a plugin.

The source of the `cargo2` plugin (buildstream-plugins-community, LGPL) and of any other BuildStream plugin for Cargo, including `cargo` in buildstream-plugins and the modified copy made for the desktop's element, was not read.
