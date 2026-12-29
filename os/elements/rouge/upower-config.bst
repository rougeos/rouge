# One writer for the keyboard's light: a bus rule that refuses UPower's own
# setter, which asks nobody who they are (task T896). See
# files/upower/rouge-upower-keyboard-light.conf.
#
# And its folders in the machine area, so that battery history and the charge
# limit survive a restart (task T1537): files/upower/50-rouge-upower-area.conf.
# License texts: none. Only our own files (GPL-3.0-only): that text is in the image with rouge/memory-guard.bst.
kind: manual

sources:
- kind: local
  path: files/upower

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

# UPower comes with rouge/system.bst, which lists this element.
depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
- rouge/machine-area.bst

variables:
  strip-binaries: ''

config:
  install-commands:
  - install -Dm644 -t "%{install-root}%{datadir}/dbus-1/system.d" rouge-upower-keyboard-light.conf
  - install -Dm644 50-rouge-upower-area.conf "%{install-root}%{indep-libdir}/systemd/system/upower.service.d/50-rouge-upower-area.conf"
  # Their size limits in the machine area (files/machine-area).
  - install -Dm644 upower-area.conf "%{install-root}%{indep-libdir}/rouge/area.d/upower.conf"
