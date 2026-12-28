# libime 1.1.18, with KenLM as its submodule pins it: the library behind
# fcitx5's pinyin (task T2308, lot 2). To build only: the image holds the two
# libraries pinyin loads, by rouge/typing.bst's list. Its data (the word list
# and the language model) is rouge/pinyin-words.bst's, so that either can be
# replaced without this element.
#
# Licences: LGPL-2.1-or-later, both; small parts of KenLM under BSD and other
# permissive licences, named in KenLM's LICENSE.
kind: manual

sources:
- kind: git_repo
  url: github:fcitx/libime.git
  track: 1.1.*
  ref: 1.1.18-0-g53df6a248793f9a00c1769e658630de313f3e419
- kind: git_repo
  url: github:kpu/kenlm.git
  track: master
  ref: 4cb443e60b7bf2c0ddf3c745378f76cb59e254e5
  directory: src/libime/core/kenlm

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-cmake.bst
- freedesktop-sdk.bst:components/extra-cmake-modules.bst
- freedesktop-sdk.bst:components/systemd-libs.bst
- freedesktop-sdk.bst:components/util-linux-libs.bst
- freedesktop-sdk.bst:components/zstd.bst
- rouge/boost-iostreams.bst
- rouge/fcitx5.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst

environment:
  MAXJOBS: '%{max-jobs}'

environment-nocache:
- MAXJOBS

variables:
  licensedir: '%{datadir}/licenses/rouge-typing/libime'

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
      -DENABLE_DATA=OFF \
      -DENABLE_DOC=OFF \
      -DENABLE_TOOLS=ON
  build-commands:
  - ninja -C _build -j "${MAXJOBS}"
  install-commands:
  - env DESTDIR="%{install-root}" cmake --install _build
  - install -Dm644 LICENSES/LGPL-2.1-or-later.txt "%{install-root}%{licensedir}/LGPL-2.1-or-later.txt"
  - install -Dm644 src/libime/core/kenlm/LICENSE "%{install-root}%{licensedir}/KenLM-LICENSE"
