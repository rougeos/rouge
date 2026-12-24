# Kernel settings that keep running programs apart, in every image: only a
# parent may attach to a running program (files/hardening). Listed by
# rouge/system.bst.
kind: manual

sources:
- kind: local
  path: files/hardening

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

variables:
  strip-binaries: ''

config:
  install-commands:
  - install -Dm644 60-rouge-ptrace.conf "%{install-root}%{indep-libdir}/sysctl.d/60-rouge-ptrace.conf"
