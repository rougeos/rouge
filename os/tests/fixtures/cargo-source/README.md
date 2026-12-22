A small Cargo workspace for the cargo-vendor source (os/plugins/cargo-vendor.py,
os/docs/cargo-source.md). It has each kind of dependency the renderer has:

- a registry crate (`itoa`, `cfg-if`),
- a git crate (`scopeguard`, pinned by commit),
- a path crate outside the workspace, patched in for a registry crate
  (`outside/hex` replaces crates.io's `hex` through `[patch.crates-io]`),
- workspace inheritance in a member's package fields and in its normal,
  dev- and build-dependencies.

Built by os/elements/test/cargo-vendor.bst, offline in the sandbox.
