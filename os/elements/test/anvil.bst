# TEST IMAGE ONLY (task T069): Smithay's example compositor, anvil, with its
# udev backend only: DRM/KMS, GBM, libinput and libseat, drawing with
# OpenGL ES through EGL. No XWayland, winit or X11 backend. From the
# Smithay commit pinned in include/graphics-test-sources.yml, through our
# small wrapper (graphics-test/anvil), with three patches of ours
# (graphics-test/patches). Two are inert unless their variable is set: the
# output's scale from ANVIL_SCALE, so that a test can start it at a
# fractional scale with nobody at the keyboard; and ANVIL_ALLOW_SOFTWARE,
# which lets it render with a software EGL device (llvmpipe), for the VM
# test, where stock anvil refuses to start. The third builds it without
# libdisplay-info: the Rust bindings Smithay uses accept only versions
# below 0.4, and freedesktop-sdk has 0.4.0; anvil only read the screen's
# make, model and serial number with it, and logs "Unknown" instead.
# Started by rouge-test-graphics (test/graphics-helper.bst) in a logind
# session of its own, through libseat's logind backend. libseat also brings
# seatd's program and unit, which nothing enables (T140). Never in the
# product image.
kind: manual

(@):
- include/graphics-test-sources.yml

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-rust.bst
- freedesktop-sdk.bst:components/patch.bst
- freedesktop-sdk.bst:components/pkg-config.bst
# libgbm to link against; at run time Mesa's own libgbm is found first
# (freedesktop-sdk's vm/mesa-default.bst) and loads the card's GBM backend.
- freedesktop-sdk.bst:components/dummy-gbm.bst

# What anvil links against. EGL (libEGL.so.1, glvnd) and the Vulkan loader
# are loaded at run time; they come with the image's Mesa
# (rouge/system.bst).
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

variables:
  testdir: '%{libexecdir}/rouge-test/graphics'

config:
  build-commands:
  - |
    for p in patches/*.patch; do
      patch -d smithay -p1 --no-backup-if-mismatch -i "$(pwd)/${p}"
    done
  - cargo build --release --frozen -p rouge-test-anvil --jobs "${MAXJOBS}"
  install-commands:
  - install -Dm755 target/release/anvil "%{install-root}%{testdir}/anvil"
  - install -Dm644 smithay/LICENSE.txt "%{install-root}%{datadir}/licenses/rouge-test-anvil/LICENSE.txt"
