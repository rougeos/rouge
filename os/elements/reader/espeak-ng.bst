# eSpeak NG 1.52.0: the screen reader's first voice (task T2423, D478).
# freedesktop-sdk has none. It puts over a hundred languages into sound, all of
# them compiled here, the extra dictionaries (Russian, Chinese, Cantonese)
# among them.
#
# Built as the library that speech-dispatcher's module asks for, and nothing
# else: no MBROLA, no libpcaudio (the module takes the samples and
# speech-dispatcher plays them), no sonic (for rates above the module's 449
# words a minute), no program of its own, no tests, no manual pages.
#
# Licences: GPL-3.0-or-later (COPYING), with parts under Apache-2.0, BSD-2-Clause
# and the Unicode terms. A program of its own kind: nothing of ours links it.
# TEST/dev image only for now (os/files/product-absent).
kind: manual

sources:
- kind: git_repo
  url: github:espeak-ng/espeak-ng.git
  track: '1.*'
  ref: 1.52.0-0-g4870adfa25b1a32b4361592f1be8a40337c58d6c

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-cmake.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst

environment:
  MAXJOBS: '%{max-jobs}'

environment-nocache:
- MAXJOBS

variables:
  licensedir: '%{datadir}/licenses/rouge-reader/espeak-ng'

config:
  # cmake/deps.cmake downloads sonic when it finds none, used or not: the two
  # made-up paths keep it from doing that.
  configure-commands:
  - |
    cmake -S . -B _build -G Ninja \
      -DCMAKE_BUILD_TYPE=RelWithDebInfo \
      -DCMAKE_C_FLAGS_RELWITHDEBINFO="-DNDEBUG" \
      -DCMAKE_CXX_FLAGS_RELWITHDEBINFO="-DNDEBUG" \
      -DCMAKE_INSTALL_PREFIX="%{prefix}" \
      -DCMAKE_INSTALL_LIBDIR="%{lib}" \
      -DBUILD_SHARED_LIBS=ON \
      -DBUILD_TESTING=OFF \
      -DESPEAK_BUILD_MANPAGES=OFF \
      -DSONIC_LIB=/nonexistent -DSONIC_INC=/nonexistent \
      -DUSE_LIBSONIC=OFF \
      -DUSE_LIBPCAUDIO=OFF \
      -DUSE_MBROLA=OFF
  build-commands:
  - ninja -C _build -j "${MAXJOBS}"
  install-commands:
  - env DESTDIR="%{install-root}" cmake --install _build
  # Upstream's pkg-config file goes to lib/ and says the library is there,
  # which is not where it is: speech-dispatcher finds it by this file.
  - |
    set -eu
    rm "%{install-root}%{prefix}/lib/pkgconfig/espeak-ng.pc"
    rmdir "%{install-root}%{prefix}/lib/pkgconfig"
    mkdir -p "%{install-root}%{libdir}/pkgconfig"
    printf '%s\n' 'Name: espeak-ng' 'Description: speech synthesizer' 'Version: 1.52.0' \
      'Libs: -L%{libdir} -lespeak-ng' 'Cflags: -I%{includedir}' \
      > "%{install-root}%{libdir}/pkgconfig/espeak-ng.pc"
  # The command line program and vim's files for eSpeak's dictionaries.
  - rm "%{install-root}%{bindir}/espeak-ng"
  - rm -r "%{install-root}%{datadir}/vim"
  - |
    install -Dm644 -t "%{install-root}%{licensedir}" COPYING COPYING.APACHE COPYING.BSD2 COPYING.UCD
