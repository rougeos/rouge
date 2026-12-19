# Scratch proof for T221 (not committed): the renderer fork's crates through
# cargo-vendor, resolved and checked offline in the sandbox.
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
  CARGO_BUILD_JOBS: '4'

config:
  build-commands:
  - cargo --version
  - cargo metadata --offline --frozen --format-version 1 > /dev/null
  - cargo tree --offline --frozen --target all -e normal,build,dev --prefix none | sort -u | wc -l
  - cargo check --offline --frozen -p rune-text
  - cargo check --offline --frozen -p rune-psychoscript --no-default-features --features compiler
  install-commands:
  - mkdir -p '%{install-root}'
