# Boost 1.90.0: its headers, which libime and the Chinese add-ons of fcitx5 are
# built with, and its iostreams library, which libime links (task T2308, lot 2).
# freedesktop-sdk has no Boost. To build only: the image holds the one library,
# by rouge/typing.bst's list. 1.90.0 is the release these two were tried with.
#
# The compression filters of iostreams are left out: libime has its own for
# zstd, so the library needs none of zlib, bzip2, xz or zstd.
#
# Licence: BSL-1.0.
kind: manual

sources:
- kind: tar
  url: github:boostorg/boost/releases/download/boost-1.90.0/boost-1.90.0-b2-nodocs.tar.xz
  ref: 9e6bee9ab529fb2b0733049692d57d10a72202af085e553539a05b4204211a6f

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-make.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst

environment:
  MAXJOBS: '%{max-jobs}'

environment-nocache:
- MAXJOBS

variables:
  licensedir: '%{datadir}/licenses/rouge-typing/boost'

config:
  configure-commands:
  - ./bootstrap.sh --with-libraries=iostreams
  build-commands:
  - |
    ./b2 -j "${MAXJOBS}" variant=release link=shared threading=multi \
      -sNO_ZLIB=1 -sNO_BZIP2=1 -sNO_LZMA=1 -sNO_ZSTD=1 stage
  install-commands:
  - |
    ./b2 -j "${MAXJOBS}" variant=release link=shared threading=multi \
      -sNO_ZLIB=1 -sNO_BZIP2=1 -sNO_LZMA=1 -sNO_ZSTD=1 \
      --prefix="%{install-root}%{prefix}" --libdir="%{install-root}%{libdir}" \
      --includedir="%{install-root}%{includedir}" install
  - install -Dm644 LICENSE_1_0.txt "%{install-root}%{licensedir}/LICENSE_1_0.txt"
