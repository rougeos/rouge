# zypak, the helper with which the web engine shuts its pages in inside an
# app's package (T2783; os/docs/web-engine-delivery.md): the engine takes it for
# the helper program it looks for, and each page's process is started in a
# smaller sandbox of the app's. It goes into the web engine's extension
# (delivery/web-engine.bst) and nowhere else.
#
# Built from its source at a pinned commit, with nickle, the one header library
# it takes as a submodule, pinned beside it at the commit the submodule names.
# Its Makefile asks git for the release's name: a sandbox has
# neither git nor the history, so the build gives the name of the pin. Patches
# of ours (patches/zypak, with its NOTICE) are applied in the order of their
# names.
#
#   %{libdir}/rouge-zypak/   zypak-helper, zypak-sandbox and the libraries they
#                            preload, stripped, in one folder
#
# Licences: BSD-3-Clause, both.
kind: manual

sources:
- kind: git_repo
  url: github:refi64/zypak.git
  track: main
  ref: v2025.09-0-g693a71c5ffa80ec9c9ce2ae03b1ccc493c698e53
- kind: git_repo
  url: github:refi64/nickle.git
  track: master
  ref: 0ac7f5dbf659caa8d1d45cb57e942f2bc565da1e
  directory: nickle
- kind: local
  path: patches/zypak
  directory: .rouge-patches

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-make.bst
- freedesktop-sdk.bst:components/dbus.bst
- freedesktop-sdk.bst:components/patch.bst
- freedesktop-sdk.bst:components/pkg-config.bst
- freedesktop-sdk.bst:components/systemd-libs.bst

variables:
  # Stripped below, without the copy of the debug symbols that would be kept.
  strip-binaries: ''
  zypak-release: v2025.09
  zypakdir: '%{libdir}/rouge-zypak'
  licensedir: '%{datadir}/licenses/rouge-zypak'

environment:
  MAXJOBS: '%{max-jobs}'

environment-nocache:
- MAXJOBS

config:
  configure-commands:
  - |
    set -eu
    shopt -s nullglob
    for p in .rouge-patches/*.patch; do patch -p1 --fuzz=0 --no-backup-if-mismatch < "$p"; done

  build-commands:
  - |
    set -eu
    mkdir stand-in
    printf '#!/bin/sh\necho %s\n' '%{zypak-release}' > stand-in/git
    chmod 755 stand-in/git
    PATH="$PWD/stand-in:$PATH" make -j "$MAXJOBS"

  install-commands:
  - |
    set -eu
    out="%{install-root}%{zypakdir}"
    for f in zypak-helper zypak-sandbox libzypak-preload-host.so libzypak-preload-host-mimic-strategy.so \
        libzypak-preload-host-spawn-strategy.so libzypak-preload-host-spawn-strategy-close.so \
        libzypak-preload-child.so libzypak-preload-child-mimic-strategy.so libzypak-preload-child-spawn-strategy.so; do
      install -Dm755 "build/$f" "$out/$f"
      strip --strip-unneeded "$out/$f"
    done
    install -Dm644 LICENSE "%{install-root}%{licensedir}/LICENSE"
    install -Dm644 nickle/LICENSE "%{install-root}%{licensedir}/nickle-LICENSE"
    # What says that it is changed, and under which licence.
    install -Dm644 .rouge-patches/NOTICE "%{install-root}%{licensedir}/NOTICE.rouge"
    du -sb "$out"
