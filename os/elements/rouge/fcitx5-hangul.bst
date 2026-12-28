# fcitx5-hangul 5.1.11: fcitx5's engine for Korean, over libhangul (task
# T2308, lot 1). To build only: the image holds the files of
# rouge/typing.bst's list. Its symbol table is BSD-3-Clause, with the text at
# its head; the rest is LGPL-2.1-or-later (GPL stands in its test files only,
# which are not built).
kind: manual

sources:
- kind: git_repo
  url: github:fcitx/fcitx5-hangul.git
  track: 5.1.*
  ref: 5.1.11-0-gede437b2d38bcc37abf382d9136f3ccbf8e16c08

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-cmake.bst
# The commands below cut the licence notices out of the tables with these two;
# the cmake stack has neither.
- freedesktop-sdk.bst:components/grep.bst
- freedesktop-sdk.bst:components/sed.bst
- freedesktop-sdk.bst:components/extra-cmake-modules.bst
- freedesktop-sdk.bst:components/gettext.bst
- freedesktop-sdk.bst:components/systemd-libs.bst
- freedesktop-sdk.bst:components/util-linux-libs.bst
- rouge/fcitx5.bst
- rouge/libhangul.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst

environment:
  MAXJOBS: '%{max-jobs}'

environment-nocache:
- MAXJOBS

variables:
  licensedir: '%{datadir}/licenses/rouge-typing/fcitx5-hangul'

config:
  configure-commands:
  - |
    cmake -S . -B _build -G Ninja \
      -DCMAKE_BUILD_TYPE=RelWithDebInfo \
      -DCMAKE_CXX_FLAGS_RELWITHDEBINFO="-DNDEBUG" \
      -DCMAKE_INSTALL_PREFIX="%{prefix}" \
      -DCMAKE_INSTALL_LIBDIR="%{lib}" \
      -DENABLE_TEST=OFF
  build-commands:
  - ninja -C _build -j "${MAXJOBS}"
  install-commands:
  - env DESTDIR="%{install-root}" cmake --install _build
  - install -Dm644 LICENSES/LGPL-2.1-or-later.txt "%{install-root}%{licensedir}/LGPL-2.1-or-later.txt"
  - |
    set -eu
    sed -n '/^#/!q;p' data/symbol.txt > symbol.notice
    grep -q 'Redistribution and use' symbol.notice
    install -Dm644 symbol.notice "%{install-root}%{licensedir}/symbol-BSD-3-Clause.txt"
