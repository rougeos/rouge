# fcitx5-chinese-addons 5.1.16: fcitx5's pinyin engine with its punctuation
# (task T2308, lot 2). To build only: the image holds the files of
# rouge/typing.bst's list.
#
# Built without its windows, its browser and its cloud pinyin, which asks a
# server on the internet: no Qt and no curl; and without OpenCC, for the
# conversion to Traditional Chinese is not yet asked for (its add-on is built
# all the same, and is in no image). Its helper add-on is built, because pinyin
# is compiled against it, and is in no image; it takes the two tables below,
# which its build would otherwise fetch.
#
# Licences: LGPL-2.1-or-later. GPL-2.0-or-later stands in one Lua file
# (pinyin.lua), which is not installed without Lua.
kind: manual

sources:
- kind: git_repo
  url: github:fcitx/fcitx5-chinese-addons.git
  track: 5.1.*
  ref: 5.1.16-0-g4836e698890ec093dc8fe94506f1e2311ede171b
- kind: remote
  url: fcitx:py_stroke-20250329.tar.gz
  ref: c1a7ca7225d3614ab83353fc827503006a980447762018f53760425d7b5303a6
  directory: modules/pinyinhelper
- kind: remote
  url: fcitx:py_table-20121124.tar.gz
  ref: 42146ac97de6c13d55f9e99ed873915f4c66739e9c11532a34556badf9792c04
  directory: modules/pinyinhelper

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-cmake.bst
- freedesktop-sdk.bst:components/extra-cmake-modules.bst
- freedesktop-sdk.bst:components/gettext.bst
- freedesktop-sdk.bst:components/systemd-libs.bst
- freedesktop-sdk.bst:components/util-linux-libs.bst
- freedesktop-sdk.bst:components/zstd.bst
- rouge/boost-iostreams.bst
- rouge/fcitx5.bst
- rouge/libime.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst

environment:
  MAXJOBS: '%{max-jobs}'

environment-nocache:
- MAXJOBS

variables:
  licensedir: '%{datadir}/licenses/rouge-typing/fcitx5-chinese-addons'

config:
  configure-commands:
  - |
    cmake -S . -B _build -G Ninja \
      -DCMAKE_BUILD_TYPE=RelWithDebInfo \
      -DCMAKE_C_FLAGS_RELWITHDEBINFO="-DNDEBUG" \
      -DCMAKE_CXX_FLAGS_RELWITHDEBINFO="-DNDEBUG" \
      -DCMAKE_INSTALL_PREFIX="%{prefix}" \
      -DCMAKE_INSTALL_LIBDIR="%{lib}" \
      -DENABLE_TEST=OFF \
      -DENABLE_GUI=OFF \
      -DENABLE_BROWSER=OFF \
      -DENABLE_CLOUDPINYIN=OFF \
      -DENABLE_TOOLS=OFF \
      -DENABLE_DATA=ON \
      -DENABLE_OPENCC=OFF
  build-commands:
  - ninja -C _build -j "${MAXJOBS}"
  install-commands:
  - env DESTDIR="%{install-root}" cmake --install _build
  - install -Dm644 LICENSES/LGPL-2.1-or-later.txt "%{install-root}%{licensedir}/LGPL-2.1-or-later.txt"
