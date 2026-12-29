# What the base gives the service rouge-answers (T1733): the folder of its files
# that say that something changed. Apart from the service's own element
# (services/answers/answers.bst), which os/tools/service-check allows no
# tmpfiles.d file: so a change to the service cannot widen its rights.
# License texts: none. Only our own files (GPL-3.0-only): that text is in the image with rouge/memory-guard.bst.
kind: manual

sources:
- kind: local
  path: files/answers-rights

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

variables:
  strip-binaries: ''

config:
  install-commands:
  - install -Dm644 -t "%{install-root}%{indep-libdir}/tmpfiles.d" rouge-answers-changed.conf
