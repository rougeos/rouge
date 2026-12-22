---
id: T221
title: A source plugin of our own for Rust crates (MIT), so the renderer builds as an element
status: done
owner: cargo source agent
area: os
created: 2026-12-18
updated: 2026-12-19T00:07Z
---

## Goal

Part of brick 3 (the desktop as an image element; T210, with the desktop's T074).

The stock BuildStream source plugin for Rust crates (cargo2, from the plugins freedesktop-sdk pins) fails on our renderer fork:

it looks for git crates only among workspace members while the fork keeps patched crates in a folder outside the workspace, and it does not resolve workspace inheritance in some dependency tables.

The desktop's agent fixed a local copy, but that plugin is LGPL and our tree is MIT (D122). The owner, 2026-12-18: 'Is that only a build-time thing?

Can we just write a new custom plugin to do the same thing under our MIT license?' Yes to both.

Wanted: a source plugin of our own, MIT, written from the public documentation of BuildStream's plugin interface and of Cargo (the lock file, vendoring, source replacement), by someone who has not read the LGPL plugin's source.

The coordinator's design lean:
- do not reimplement crate resolution;
- let Cargo's own vendoring do it at fetch time (cargo vendor --locked, which handles git crates, folders outside the workspace and inheritance), with the result pinned by a digest in the element so that the input is as fixed as any other, and staged for an offline build.

## Done when

- [x] A source plugin under os/plugins, MIT, with a note on how it was written (from which public documents; the LGPL plugin not read)
- [x] It fetches and stages the renderer fork's crates at the pinned commit so that cargo builds offline in the sandbox; a changed or missing crate fails the fetch
- [x] Its ref pins the content: the same ref gives the same staged tree on two machines
- [x] Registering it does not move the cache keys of freedesktop-sdk's elements, or the cost is measured and said
- [x] Checked by the coordinator and merged

## Log

- 2026-12-18T23:32Z started
- 2026-12-18T23:32Z started
- 2026-12-18T23:32Z Started: worktree build/worktrees/cargo-source on branch base/cargo-source from origin/main.
  - Writing from BuildStream's and Cargo's public documentation and BuildStream's Apache-2.0 core plugins only; the LGPL cargo2 plugin is not read.
- 2026-12-18T23:40Z Plugin written: os/plugins/cargo-vendor.py (kind cargo-vendor).
  - Uses BuildStream's previous-sources mechanism: fetch and track run 'cargo vendor --locked --versioned-dirs' on the workspace staged by the element's earlier sources;
  - ref = sha256 of the vendored tree + source table; stages <home>/vendor and <home>/config.toml (CARGO_HOME).
  - Offline tests (os/tests/cargo_vendor.py, 6 tests incl. a bst track/fetch/checkout/mismatch run in a throwaway project) pass in the bst2 image. Fixture workspace in os/tests/fixtures/cargo-source.
- 2026-12-18T23:49Z Cache keys: registering cargo-vendor under the existing local plugin origin moves no key. bst show --deps all of oci/image, oci/owners, rouge/seal-tools, test/graphics (kernel=rouge): 781 elements on x86_64 and 779 on aarch64, freedesktop-sdk's and ours, identical before and after.
  - Cargo version: the renderer fork at 752c5e70 vendors to the same digest (7ff7cc3e...) with cargo 1.100.0 (the bst2 image) and 1.99.1, in clean CARGO_HOMEs;
  - an older cargo could not be pulled (the registry served 1.99.1 for older rust tags).
  - Found: the bst2 image has no rustc, and resolver 3 asks rustc for its version; the plugin sets CARGO_RESOLVER_INCOMPATIBLE_RUST_VERSIONS=allow, harmless under --locked.
- 2026-12-18T23:56Z Fixture proven: test/cargo-vendor.bst (aarch64) tracked, fetched and built in the sandbox without network: cargo build and cargo test --offline --frozen of the fixture (registry, git, outside path crate via [patch], inheritance in dev/build deps), binary output checked.
- 2026-12-19T00:02Z Renderer fork proven (aarch64, Mac's build machine): test element with git_repo github:rougeos/rune.git at pin-2026-12-18d (752c5e70, kit's pin) + cargo-vendor with ref 7ff7cc3e... (the digest predicted by separate vendoring runs). bst fetch vendored 605 crates (622 MB) in 27 s and matched the ref;
  - in the sandbox without network, cargo 1.100.0: cargo metadata --offline --frozen, cargo tree --target all (576 lines), cargo check -p rune-text (patched path crates in vendor/, inheritance) and cargo check -p rune-psychoscript --no-default-features --features compiler (the git crate) all passed.
  - Main crate not compiled.
- 2026-12-19T00:06Z Determinism on other machines: throwaway workflow run 50414983196 on base/cargo-source (since removed from the branch): on GitHub's x86_64 and aarch64 runners, clean caches, the unit tests passed and bst source fetch of the fixture and the renderer fork met both refs (e8d8c802..., 7ff7cc3e...).
  - Same refs therefore give the same tree on the Mac's build machine and two runners. Branch base/cargo-source is ready for review (3 commits, signed).
- 2026-12-19T00:06Z checked: A source plugin under os/plugins, MIT, with a note on how it was written (from which public documents; the LGPL plugin not read)
- 2026-12-19T00:06Z checked: It fetches and stages the renderer fork's crates at the pinned commit so that cargo builds offline in the sandbox; a changed or missing crate fails the fetch
- 2026-12-19T00:06Z checked: Its ref pins the content: the same ref gives the same staged tree on two machines
- 2026-12-19T00:06Z checked: Registering it does not move the cache keys of freedesktop-sdk's elements, or the cost is measured and said
- 2026-12-19T00:07Z Checked by the coordinator: read the plugin whole (325 lines; Cargo's own vendoring at fetch, a digest of the tree as the ref, a mismatch fails the fetch; nothing of another Cargo plugin read, as its header and doc say);
  - fetched and built the test element myself in the Mac's build machine: built, tested and ran offline in the sandbox. The branch changes no workflow.
  - Open, for brick 3: nothing in CI builds the test element or runs the plugin's unit tests yet; the desktop's element will be its first user in a run. Merged to main
- 2026-12-19T00:07Z checked: Checked by the coordinator and merged
- 2026-12-19T00:07Z done
