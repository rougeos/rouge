# The cargo-vendor source (docs/cargo-source.md) on its test workspace,
# tests/fixtures/cargo-source: a registry crate, a git crate, a path crate
# outside the workspace patched in for a registry crate, and workspace
# inheritance. Built offline in the sandbox; never part of an image.
# License texts: none. It enters no image.
kind: manual

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-rust.bst

sources:
- kind: local
  path: tests/fixtures/cargo-source
- kind: cargo-vendor
  manifest: ws/Cargo.toml
  ref: e8d8c802cdb0463a1adbf057c8a1d6884a804cefa9219a8b042b1493959d241a

environment:
  CARGO_HOME: '%{build-root}/.cargo-home'

config:
  build-commands:
  - cargo build --offline --frozen --release --manifest-path ws/Cargo.toml
  - cargo test --offline --frozen --release --manifest-path ws/Cargo.toml
  - ws/target/release/app > app.out
  - test "$(head -n1 app.out)" = "42 726f756765 patched 42"
  install-commands:
  - install -D -m 0755 ws/target/release/app '%{install-root}%{bindir}/cargo-vendor-test'
