# fcitx5 5.1.25: the program that turns typed keys into the letters of a
# typing method (task T2308; D263;
# desktop/compositor/docs/proposals/input-methods.md, section 16). The
# compositor will start it and draw what it has to show. To build only: the
# image holds the files of rouge/typing.bst's list and no other of these.
#
# Built without X11 and Wayland, so it draws nothing and needs no Cairo, Pango
# or picture library; without spell checking, emoji, a file that starts it at a
# sign-in, documents and tests. ENABLE_TESTING_ADDONS stays on:
# fcitx5-hangul does not configure without the add-on for tests, which is in no
# image. It talks to a D-Bus through systemd's library.
#
# Licences: LGPL-2.1-or-later (Unicode's data of characters and emoji is in no
# image).
kind: manual

sources:
- kind: git_repo
  url: github:fcitx/fcitx5.git
  track: 5.1.*
  ref: 5.1.25-0-g373a3ad4983ac07054d6ce3967a59c356af942ec

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-cmake.bst
- freedesktop-sdk.bst:components/expat.bst
- freedesktop-sdk.bst:components/extra-cmake-modules.bst
- freedesktop-sdk.bst:components/gettext.bst
- freedesktop-sdk.bst:components/iso-codes.bst
- freedesktop-sdk.bst:components/libxkbcommon.bst
- freedesktop-sdk.bst:components/systemd-libs.bst
- freedesktop-sdk.bst:components/util-linux-libs.bst
- freedesktop-sdk.bst:components/xorg-data-xkeyboard-config.bst
- rouge/nlohmann-json.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst

environment:
  MAXJOBS: '%{max-jobs}'

environment-nocache:
- MAXJOBS

variables:
  licensedir: '%{datadir}/licenses/rouge-typing/fcitx5'

config:
  configure-commands:
  - |
    cmake -S . -B _build -G Ninja \
      -DCMAKE_BUILD_TYPE=RelWithDebInfo \
      -DCMAKE_C_FLAGS_RELWITHDEBINFO="-DNDEBUG" \
      -DCMAKE_CXX_FLAGS_RELWITHDEBINFO="-DNDEBUG" \
      -DCMAKE_INSTALL_PREFIX="%{prefix}" \
      -DCMAKE_INSTALL_LIBDIR="%{lib}" \
      -DCMAKE_INSTALL_SYSCONFDIR="%{sysconfdir}" \
      -DENABLE_X11=OFF \
      -DENABLE_WAYLAND=OFF \
      -DENABLE_ENCHANT=OFF \
      -DENABLE_EMOJI=OFF \
      -DENABLE_XDGAUTOSTART=OFF \
      -DBUILD_SPELL_DICT=OFF \
      -DENABLE_DOC=OFF \
      -DENABLE_TEST=OFF \
      -DENABLE_TESTING_ADDONS=ON \
      -DEVENT_LOOP_BACKEND=systemd
  build-commands:
  - ninja -C _build -j "${MAXJOBS}"
  install-commands:
  - env DESTDIR="%{install-root}" cmake --install _build
  - install -Dm644 LICENSES/LGPL-2.1-or-later.txt "%{install-root}%{licensedir}/LGPL-2.1-or-later.txt"
