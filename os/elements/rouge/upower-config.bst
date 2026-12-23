# One writer for the keyboard's light: a bus rule that refuses UPower's own
# setter, which asks nobody who they are (task T896). See
# files/upower/rouge-upower-keyboard-light.conf.
kind: manual

sources:
- kind: local
  path: files/upower

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

# UPower comes with rouge/system.bst, which lists this element.
depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst

variables:
  strip-binaries: ''

config:
  install-commands:
  - install -Dm644 -t "%{install-root}%{datadir}/dbus-1/system.d" rouge-upower-keyboard-light.conf
