# Bluetooth devices stay paired over a restart: BlueZ's folder is in the
# machine area, shared by everyone who uses the computer (D35, task T896).
# See files/bluetooth/50-rouge-bluetooth.conf.
# License texts: none. Only our own files (MIT): that text is in the image with rouge/memory-guard.bst.
kind: manual

sources:
- kind: local
  path: files/bluetooth

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

# BlueZ comes with rouge/system.bst, which lists this element.
depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
- rouge/machine-area.bst

variables:
  strip-binaries: ''

config:
  install-commands:
  - install -Dm755 bluetooth-forget-nearby "%{install-root}%{libexecdir}/rouge/bluetooth-forget-nearby"
  - install -Dm644 50-rouge-bluetooth.conf "%{install-root}%{indep-libdir}/systemd/system/bluetooth.service.d/50-rouge-bluetooth.conf"
  # Its folder's size limit in the machine area (files/machine-area).
  - install -Dm644 bluetooth-area.conf "%{install-root}%{indep-libdir}/rouge/area.d/bluetooth.conf"
