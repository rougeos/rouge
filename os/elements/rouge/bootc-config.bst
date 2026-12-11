# Configuration that makes the image a composefs-native bootc image.
kind: manual

sources:
- kind: local
  path: files/bootc

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

variables:
  strip-binaries: ''

config:
  install-commands:
  - install -Dm644 setup-root-conf.toml "%{install-root}%{indep-libdir}/composefs/setup-root-conf.toml"
  - install -Dm644 00-rouge.toml "%{install-root}%{indep-libdir}/bootc/install/00-rouge.toml"
  - install -Dm644 10-bootc-var.conf "%{install-root}%{indep-libdir}/tmpfiles.d/10-bootc-var.conf"
  - install -Dm644 dracut-rouge.conf "%{install-root}%{indep-libdir}/dracut/dracut.conf.d/10-rouge.conf"
