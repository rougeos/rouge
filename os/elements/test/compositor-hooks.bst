# TEST IMAGE ONLY (tasks T1915, T1995): the compositor with the feature
# `test-hooks` (the checks' options and variables, and the control socket), at
# the path of the one for people (rouge/compositor.bst), which no TEST image
# carries. Its commit and vendored crates are that element's: move them together.
kind: manual

sources:
- kind: git_repo
  url: github:rougeos/rouge.git
  track: main
  ref: 9ee16c6053be0a63d68c559f87f58d6775b7f030
- kind: cargo-vendor
  manifest: desktop/compositor/Cargo.toml
  ref: 8c7bf537263eee115ae53e792722161020110658aca5a604a11c8502255051cd

# As test/anvil.bst, without its patch tool.

variables:
  cargo-features: --features test-hooks

(@):
- include/compositor.yml
