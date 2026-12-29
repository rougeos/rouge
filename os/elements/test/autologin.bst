# TEST IMAGE ONLY: root is logged in automatically on the serial console
# and on the virtual consoles (the screen), and the lab desktop's wired card
# wakes on a magic packet.
# License texts: none. Only our own files (GPL-3.0-only): that text is in the image with rouge/memory-guard.bst.
kind: manual

sources:
- kind: local
  path: files/test

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

variables:
  strip-binaries: ''

config:
  install-commands:
  - install -Dm644 autologin.conf "%{install-root}%{indep-libdir}/systemd/system/serial-getty@.service.d/50-rouge-test-autologin.conf"
  - install -Dm644 autologin-vt.conf "%{install-root}%{indep-libdir}/systemd/system/getty@.service.d/50-rouge-test-autologin.conf"
  - install -Dm644 wake-on-lan.link "%{install-root}%{indep-libdir}/systemd/network/50-rouge-test-wake-on-lan.link"
