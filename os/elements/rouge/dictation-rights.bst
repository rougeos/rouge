# What the base grants rouge-dictation (services/dictation/dictation.bst;
# T2621):
# - the dedicated rouge-accel group (GID 846, zero static members) used by
#   accelerator udev isolation rules and SupplementaryGroups=rouge-accel;
# - the root-owned trust-anchor directory /usr/share/rouge/dictation/keys
#   (empty by default so the service fails closed with `no_keys` until a signed
#   image trust-anchor element provisions production `.pub` keys);
# - the folders on the machine's subvolume where the computer keeps its
#   dictation models, made at each boot (root's until the part that puts models
#   in place has a user of its own). Where that subvolume is not mounted they
#   are made in /var, which is in memory: what puts models there has to check
#   for the mount first.
#
# Hardware-specific accelerator udev rules (e.g. 72-accel-rouge-apple.rules in
# variants/apple/config.bst) intentionally live in each hardware variant rather
# than as a dependency here so that services/dictation/dictation.bst stays
# hardware-agnostic and never pulls in `variants/*`.
#
# Kept apart from the service's own element so the service cannot widen its
# device group or trust anchors.
# License texts: none. Only our own sysusers and tmpfiles files (GPL-3.0-only): that text is in the image with rouge/memory-guard.bst.
kind: manual

sources:
- kind: local
  path: files/dictation-rights/sysusers
  directory: sysusers
- kind: local
  path: files/dictation-rights/tmpfiles
  directory: tmpfiles

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst

variables:
  strip-binaries: ''

config:
  install-commands:
  - install -Dm644 sysusers/50-rouge-accel.conf "%{install-root}%{indep-libdir}/sysusers.d/50-rouge-accel.conf"
  - install -Dm644 tmpfiles/rouge-dictation-models.conf "%{install-root}%{indep-libdir}/tmpfiles.d/rouge-dictation-models.conf"
  - install -dm755 "%{install-root}%{datadir}/rouge/dictation/keys"
