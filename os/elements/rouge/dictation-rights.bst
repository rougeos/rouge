# What the base grants rouge-dictation (services/dictation/dictation.bst;
# T2621): the dedicated rouge-accel group (GID 846, zero static members) used
# by accelerator udev isolation rules and SupplementaryGroups=rouge-accel.
# Kept apart from the service's own element so the service cannot widen its
# device group or trust anchors.
# License texts: none. Only our own sysusers file (GPL-3.0-only): that text is in the image with rouge/memory-guard.bst.
kind: manual

sources:
- kind: local
  path: files/dictation-rights/sysusers
  directory: sysusers

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst

variables:
  strip-binaries: ''

config:
  install-commands:
  - install -Dm644 sysusers/50-rouge-accel.conf "%{install-root}%{indep-libdir}/sysusers.d/50-rouge-accel.conf"
