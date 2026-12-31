# libhangul 0.2.0: the library that puts typed Korean letters into syllables
# (task T2308, lot 1; desktop/compositor/docs/proposals/input-methods.md,
# section 16). freedesktop-sdk has none. To build only, as fcitx5 and its
# Korean engine: what the image holds of them is rouge/typing.bst's list.
#
# Licences: the library LGPL-2.1-or-later (COPYING). Its tables of Chinese
# characters and of symbols (data/hanja) BSD-3-Clause, whose text stands at
# the head of each table and is installed beside COPYING too.
kind: manual

sources:
- kind: git_repo
  url: github:libhangul/libhangul.git
  track: libhangul-*
  ref: libhangul-0.2.0-0-g41c702f5d3581325b646ef6249f1f641b0427ae0

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-cmake.bst
# The commands below cut the licence notices out of the tables with these two;
# the cmake stack has neither.
- freedesktop-sdk.bst:components/grep.bst
- freedesktop-sdk.bst:components/sed.bst
- freedesktop-sdk.bst:components/gettext.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst

environment:
  MAXJOBS: '%{max-jobs}'

environment-nocache:
- MAXJOBS

variables:
  licensedir: '%{datadir}/licenses/rouge-typing/libhangul'

config:
  # External keyboard files are an experiment of upstream's, off by default.
  configure-commands:
  - |
    cmake -S . -B _build -G Ninja \
      -DCMAKE_BUILD_TYPE=RelWithDebInfo \
      -DCMAKE_C_FLAGS_RELWITHDEBINFO="-DNDEBUG" \
      -DCMAKE_INSTALL_PREFIX="%{prefix}" \
      -DCMAKE_INSTALL_LIBDIR="%{lib}" \
      -DBUILD_TESTING=OFF \
      -DENABLE_UNIT_TEST=OFF \
      -DENABLE_EXTERNAL_KEYBOARDS=OFF
  build-commands:
  - ninja -C _build -j "${MAXJOBS}"
  install-commands:
  - env DESTDIR="%{install-root}" cmake --install _build
  # Upstream's CMake build writes no pkg-config file (only its autotools build
  # does), and fcitx5-hangul finds the library by one: without it, it would
  # also not know that the version is 0.2. From upstream's own template.
  - |
    sed -e 's|@prefix@|%{prefix}|' -e 's|@exec_prefix@|%{prefix}|' \
      -e 's|@libdir@|%{libdir}|' -e 's|@includedir@|%{includedir}|' \
      -e 's|@PACKAGE_VERSION@|0.2.0|' libhangul.pc.in > libhangul.pc
    install -Dm644 libhangul.pc "%{install-root}%{libdir}/pkgconfig/libhangul.pc"
  - install -Dm644 COPYING "%{install-root}%{licensedir}/COPYING"
  - |
    set -eu
    for table in hanja mssymbol; do
      sed -n '/^#/!q;p' "data/hanja/${table}.txt" > "${table}.notice"
      grep -q 'Redistribution and use' "${table}.notice"
      install -Dm644 "${table}.notice" "%{install-root}%{licensedir}/${table}-BSD-3-Clause.txt"
    done
