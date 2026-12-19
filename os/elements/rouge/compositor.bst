# Our own Wayland compositor, rouge-compositor (desktop/compositor, task
# T236; this element, T240). Stage one: carried by the TEST/dev image only
# (oci/test/stack.bst) and started by nothing; the session (spec 34) still
# runs anvil. The lint job checks that no product image has
# /usr/libexec/rouge-compositor.
#
# The pin is after the outside review's fixes (d29227e7) and the shell's
# processes (9772de71): layer-shell is offered to the shell's own processes,
# which the compositor starts with `--shell <command>`; there is no
# `--layer-shell` option any more.
#
# Sources: desktop/compositor/ lives outside os/, which is all that
# os/tools/bst sees, so the element takes our repository at a pinned commit
# of main, then the cargo-vendor source (docs/cargo-source.md), which
# vendors every crate of desktop/compositor/Cargo.lock at fetch time and
# pins the tree by a digest. Smithay is a git dependency of that lock file,
# at the commit that include/graphics-test-sources.yml pins for anvil
# (82b88fd): the two pins must move together. Moving the commit:
# `os/tools/bst source track rouge/compositor.bst`. No patch of Smithay.
kind: manual

sources:
- kind: git_repo
  url: github:rougeos/rouge.git
  track: main
  ref: 6212ed31b59c18367849396f81754cf1aa267f88
- kind: cargo-vendor
  manifest: desktop/compositor/Cargo.toml
  ref: f917fd48d54ac20446e8b00154274ac62b6156e72b61c4c4752f01f9cf65bd67

# As test/anvil.bst, without its patch tool.
build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-rust.bst
- freedesktop-sdk.bst:components/pkg-config.bst
# libgbm to link against; at run time Mesa's own libgbm is found first
# (freedesktop-sdk's vm/mesa-default.bst) and loads the card's GBM backend.
- freedesktop-sdk.bst:components/dummy-gbm.bst

# What it links against. EGL (libEGL.so.1, glvnd) is loaded at run time;
# it comes with the image's Mesa (rouge/system.bst).
depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
- freedesktop-sdk.bst:components/libdrm.bst
- freedesktop-sdk.bst:components/libinput.bst
- freedesktop-sdk.bst:components/libseat.bst
- freedesktop-sdk.bst:components/libxkbcommon.bst
- freedesktop-sdk.bst:components/pixman.bst
- freedesktop-sdk.bst:components/systemd-libs.bst
- freedesktop-sdk.bst:components/wayland.bst
- freedesktop-sdk.bst:components/xorg-data-xkeyboard-config.bst

environment:
  CARGO_HOME: '%{build-root}/.cargo-home'
  MAXJOBS: '%{max-jobs}'

environment-nocache:
- MAXJOBS

variables:
  licensedir: '%{datadir}/licenses/rouge-compositor'

config:
  build-commands:
  # rust-toolchain.toml names the toolchain rustup would fetch; the element
  # builds with freedesktop-sdk's Rust instead.
  - rm -f desktop/compositor/rust-toolchain.toml
  - cargo build --release --frozen --offline --manifest-path desktop/compositor/Cargo.toml --bin rouge-compositor --jobs "${MAXJOBS}"
  install-commands:
  - install -Dm755 desktop/compositor/target/release/rouge-compositor "%{install-root}%{libexecdir}/rouge-compositor"
  - install -Dm644 LICENSE "%{install-root}%{licensedir}/LICENSE"
  - install -Dm644 .cargo-home/vendor/smithay-0.7.0/LICENSE.txt "%{install-root}%{licensedir}/smithay-LICENSE.txt"
