# The picture helper (os/docs/picture-helper.md; task T675): the pixels of a
# picture, or of one page of a PDF, that a program does not trust, decoded in
# a sandbox made for that one file. An app starts it as its child, with the
# open file as standard input. It is no service: it has no socket and no name
# on a bus, and it holds no privilege (no setuid, no file capabilities).
#
#   /usr/libexec/rouge/picture-helper     what a program starts; it links glibc
#                                         only, and reads no more of the file
#                                         than its first 4 KiB
#   /usr/libexec/rouge/picture-decoders/  what it starts inside the sandbox:
#     jpeg      libjpeg-turbo and LittleCMS
#     library   the picture library (libglycin), whose loaders are started by
#     loader    this one, which puts the strict system-call filter on first
#     page      starts Poppler's pdfinfo and pdftoppm
#     processors.so  loaded into all of these: tells their libraries that
#               the machine has four processors, on every machine
#
# TEST and dev images only for now, with the framework and Files, which use
# it: os/files/product-absent names this element. The image test is G11.
#
# Licences: the source is ours (GPL-3.0-only). libjpeg-turbo (IJG, BSD, zlib) and
# LittleCMS (MIT) are linked as shared libraries, and so is libglycin
# (MPL-2.0 or LGPL-2.1-or-later). Poppler is GPL: its commands are started
# as programs of their own and nothing of it is linked. The one crate
# compiled in is libc.
kind: manual

sources:
- kind: local
  path: picture-helper
  directory: picture-helper
- kind: cargo-vendor
  manifest: picture-helper/Cargo.toml
  ref: 441b1856edc771eaad694ebae890236b0286fdf4f9d3aa0be5b52d250e2a1968

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-rust.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
- freedesktop-sdk.bst:components/bubblewrap.bst
- freedesktop-sdk.bst:components/fontconfig.bst
- freedesktop-sdk.bst:components/glib.bst
- freedesktop-sdk.bst:components/glycin.bst
- freedesktop-sdk.bst:components/jpeg.bst
- freedesktop-sdk.bst:components/lcms.bst
- freedesktop-sdk.bst:components/libglycin.bst
- freedesktop-sdk.bst:components/poppler.bst

environment:
  CARGO_HOME: '%{build-root}/.cargo-home'
  MAXJOBS: '%{max-jobs}'

environment-nocache:
- MAXJOBS

variables:
  helperdir: '%{libexecdir}/rouge'
  licensedir: '%{datadir}/licenses/rouge-picture-helper'

config:
  build-commands:
  - cargo build --release --frozen --offline --manifest-path picture-helper/Cargo.toml --jobs "${MAXJOBS}"
  # The filters' tests run under the kernel's own seccomp, each in a process
  # of its own.
  - cargo test --release --frozen --offline --manifest-path picture-helper/Cargo.toml --jobs "${MAXJOBS}"
  install-commands:
  - |
    cd picture-helper/target/release
    install -Dm755 -t "%{install-root}%{helperdir}" picture-helper
    install -Dm755 -t "%{install-root}%{helperdir}/picture-decoders" jpeg library loader page
    install -Dm755 libpicture_helper.so "%{install-root}%{helperdir}/picture-decoders/processors.so"
  - install -Dm644 picture-helper/LICENSE "%{install-root}%{licensedir}/LICENSE"
  # The licence of the crate in the binaries.
  - |
    for d in .cargo-home/vendor/*/; do
      c=$(basename "$d")
      install -Dm644 -t "%{install-root}%{licensedir}/crates/$c" "$d"LICENSE*
    done
