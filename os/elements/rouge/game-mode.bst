# Game mode, the base's half (task T1955): a user unit the desktop starts while
# a game is in front, and the program it runs (files/game-mode). Integrity test
# G3. Listed by rouge/system.bst.
# License texts: none. Only our own files (GPL-3.0-only): that text is in the image with rouge/memory-guard.bst.
kind: manual

sources:
- kind: local
  path: files/game-mode

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

runtime-depends:
# /usr/bin/python3, systemctl and systemd-inhibit.
- freedesktop-sdk.bst:components/python3.bst
- freedesktop-sdk.bst:components/systemd.bst

variables:
  strip-binaries: ''

config:
  install-commands:
  - install -Dm755 rouge-game "%{install-root}%{libexecdir}/rouge-game"
  - install -Dm644 -t "%{install-root}%{indep-libdir}/systemd/user" 'rouge-game@.service' 'rouge-game-reset@.service'
