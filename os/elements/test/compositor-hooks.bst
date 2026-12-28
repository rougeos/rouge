# TEST IMAGE ONLY (tasks T1915, T1995): the compositor with the feature
# `test-hooks` (the checks' options and variables, and the control socket), at
# the path of the one for people (rouge/compositor.bst), which no TEST image
# carries. Its commit and vendored crates are that element's: move them together.
kind: manual

sources:
- kind: git_repo
  url: github:rougeos/rouge.git
  track: main
  ref: 934a623750f18a53fa8e6ab5fd70af2b2ec32932
- kind: cargo-vendor
  manifest: desktop/compositor/Cargo.toml
  ref: dd85e27a63654478a46a77ecf6780bfb9fa50cfab813066d7053a2b110d3be7a

# As test/anvil.bst, without its patch tool.

variables:
  cargo-features: --features test-hooks

(@):
- include/compositor.yml
