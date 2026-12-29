# TEST IMAGE ONLY (task T2477): a made-up sound card with sockets that can be
# plugged in and out, which the virtual machine has no other way to have.
# Integrity G24 (os/tests/sound-choice-guest.py).
# License texts: none. Only our own file (GPL-3.0-only): that text is in the image with rouge/memory-guard.bst.
kind: manual

sources:
- kind: local
  path: files/sound-card

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-make.bst
- freedesktop-sdk.bst:components/pkg-config.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
- freedesktop-sdk.bst:components/pipewire.bst

variables:
  testdir: '%{libexecdir}/rouge-test/sound'

config:
  build-commands:
  - gcc ${CFLAGS} ${LDFLAGS} -o card card.c $(pkg-config --cflags --libs libpipewire-0.3)
  install-commands:
  - install -Dm755 card "%{install-root}%{testdir}/card"
