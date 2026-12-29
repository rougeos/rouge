# The translator for 32-bit programs (os/translate-32/README.md; task T2408), x86_64 only:
#
#   /usr/libexec/rouge-translate-32/rouge-translate-32   the translator: one static file
#   /usr/libexec/rouge-translate-32/registration         the line that tells the kernel of it
#   /usr/libexec/rouge-translate-32/switch               what the unit runs
#   rouge-translate-32.service                           the one switch; nothing starts it
#
# TEST image only, and off there: os/files/product-absent names this element. The image
# test is G40. It has no crate of anybody else's.
kind: manual

sources:
- kind: local
  path: translate-32
  directory: translate-32

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-rust.bst
- freedesktop-sdk.bst:components/sed.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst

environment:
  MAXJOBS: '%{max-jobs}'

environment-nocache:
- MAXJOBS

variables:
  strip-binaries: ''
  name: rouge-translate-32
  helperdir: '%{libexecdir}/%{name}'
  unitdir: '%{indep-libdir}/systemd/system'
  licensedir: '%{datadir}/licenses/%{name}'

config:
  build-commands:
  - cargo build --release --frozen --offline --manifest-path translate-32/Cargo.toml --jobs "${MAXJOBS}"
  # What needs neither the kernel's source nor a 32-bit program; the rest is the workflow translate-32's.
  - cargo test --release --frozen --offline --manifest-path translate-32/Cargo.toml --jobs "${MAXJOBS}"
  install-commands:
  - install -Dm755 -t "%{install-root}%{helperdir}" translate-32/target/release/rouge-translate-32 translate-32/switch
  - sed 's|@TRANSLATOR@|%{helperdir}/rouge-translate-32|' translate-32/registration > registration
  - install -Dm644 -t "%{install-root}%{helperdir}" registration
  - install -Dm644 -t "%{install-root}%{unitdir}" translate-32/units/rouge-translate-32.service
  - install -Dm644 translate-32/LICENSE "%{install-root}%{licensedir}/LICENSE"
