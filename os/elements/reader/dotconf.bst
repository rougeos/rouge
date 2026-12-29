# dotconf 1.4.1: the library that speech-dispatcher reads its settings with
# (task T2423). freedesktop-sdk has none. LGPL-2.1.
# TEST/dev image only for now (os/files/product-absent).
kind: manual

sources:
- kind: git_repo
  url: github:williamh/dotconf.git
  track: v1.*
  ref: v1.4.1-0-g7c3e0515c29efce45de6aae29befb2ab4396bd60

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-autotools.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst

environment:
  MAXJOBS: '%{max-jobs}'

environment-nocache:
- MAXJOBS

variables:
  licensedir: '%{datadir}/licenses/rouge-reader/dotconf'

config:
  configure-commands:
  - autoreconf -fi
  - ./configure --prefix="%{prefix}" --libdir="%{libdir}" --disable-static
  build-commands:
  - make -j "${MAXJOBS}"
  install-commands:
  - make DESTDIR="%{install-root}" install
  - find "%{install-root}" -name '*.la' -delete
  # Its examples and documents.
  - rm -rf "%{install-root}%{datadir}/doc"
  - install -Dm644 COPYING "%{install-root}%{licensedir}/COPYING"
