# TEST IMAGE ONLY: root is logged in automatically on the serial console.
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
