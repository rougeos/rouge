# TEST IMAGE ONLY (tasks T1915, T1995): the compositor with the feature
# `test-hooks` (the checks' options and variables, and the control socket), at
# the path of the one for people (rouge/compositor.bst), which no TEST image
# carries. Its commit and vendored crates are that element's: move them together.
kind: manual

sources:
- kind: git_repo
  url: github:rougeos/rouge.git
  track: main
  ref: c921faf3daea42bca26aa81d0b2dd05a87380d6c
- kind: cargo-vendor
  manifest: desktop/compositor/Cargo.toml
  ref: 512591319f207328b3221a2ed6d2fa17b9f940c0bc67c1f3ff19cfbb8759c05c

# As test/anvil.bst, without its patch tool.

variables:
  cargo-features: --features test-hooks

(@):
- include/compositor.yml
