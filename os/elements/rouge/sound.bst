# The sound server's settings of ours, in every image (files/sound): what a
# program gets from it is what it needs to play and to record (T1740).
# Integrity test G24. Listed by rouge/system.bst.
kind: manual

sources:
- kind: local
  path: files/sound

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

variables:
  strip-binaries: ''

config:
  install-commands:
  - install -Dm644 -t "%{install-root}%{datadir}/pipewire/pipewire-pulse.conf.d" 50-rouge-sound.conf
