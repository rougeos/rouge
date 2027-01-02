# The video translator (os/video-translator; task T2078, D444): our VA-API
# driver, through which players use a Mac's video decoder. libva picks a driver
# by the name of the graphics driver, which on a Mac is `asahi`.
#
# In the dev image for Macs alone (oci/test/stack.bst): product images wait
# until the decoder's driver is made ready for apps. os/files/product-absent
# names this element and its paths.
#
# Installed twice, the same file:
#
#   %{libdir}/dri/                  where the image's own libva looks
#   .../flatpak/core/extension/org.freedesktop.Platform.GL.host/...
#                                   for apps in a sandbox: an unmanaged
#                                   extension of the graphics extension point
#                                   of their runtime, in the image's own app
#                                   installation (delivery/core.bst)
#
# The name `host` is one of the graphics drivers that Flatpak always counts as
# active (beside `default`), so nothing has to set FLATPAK_GL_DRIVERS. Branch
# 1.4 is in the list of versions of every runtime's extension point. Flatpak
# looks for unmanaged extensions in every system installation, so apps of every
# installation get it. The image stores the two copies once
# (include/oci-image.yml).
#
# Licences: the source is ours (MIT OR Apache-2.0); its NOTICE names what was
# written after libva's (MIT) and the kernel's (BSD-3-Clause) headers. The one
# crate compiled in is libc.
kind: manual

sources:
- kind: local
  path: video-translator
  directory: video-translator
- kind: cargo-vendor
  manifest: video-translator/Cargo.toml
  ref: '441b1856edc771eaad694ebae890236b0286fdf4f9d3aa0be5b52d250e2a1968'

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-rust.bst
# What tests/needs reads the library with.
- freedesktop-sdk.bst:components/gawk.bst
- freedesktop-sdk.bst:components/grep.bst
- freedesktop-sdk.bst:components/sed.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst

environment:
  CARGO_HOME: '%{build-root}/.cargo-home'
  MAXJOBS: '%{max-jobs}'

environment-nocache:
- MAXJOBS

variables:
  # Cargo strips it itself (Cargo.toml).
  strip-binaries: ''
  extensiondir: '%{datadir}/rouge/flatpak/core/extension/org.freedesktop.Platform.GL.host/%{arch}/1.4'
  licensedir: '%{datadir}/licenses/rouge-video-translator'

config:
  build-commands:
  - cargo build --release --frozen --offline --manifest-path video-translator/Cargo.toml --jobs "${MAXJOBS}"
  - cargo test --release --frozen --offline --manifest-path video-translator/Cargo.toml --jobs "${MAXJOBS}"
  install-commands:
  # It is loaded next to the glibc of an app's runtime (the README, "The app
  # runtimes"): nothing newer than 2.33, and no library a runtime may lack.
  - bash video-translator/tests/needs video-translator/target/release/libvideo_translator.so 2.33
  - |
    for d in "%{libdir}/dri" "%{extensiondir}/lib/dri"; do
      install -Dm755 video-translator/target/release/libvideo_translator.so "%{install-root}$d/asahi_drv_video.so"
    done
  - install -Dm644 -t "%{install-root}%{licensedir}" video-translator/LICENSE video-translator/LICENSE-MIT video-translator/LICENSE-APACHE video-translator/NOTICE
  - |
    for d in .cargo-home/vendor/*/; do
      c=$(basename "$d")
      install -Dm644 -t "%{install-root}%{licensedir}/crates/$c" "$d"LICENSE*
    done
