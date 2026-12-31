# Bluetooth devices stay paired over a restart: BlueZ's folder is in the
# machine area, shared by everyone who uses the computer (D35, task T896).
# See files/bluetooth/50-rouge-bluetooth.conf, and for who may call it
# files/bluetooth/rouge-bluetooth.conf (T2246).
# License texts: none. Only our own files (GPL-3.0-only): that text is in the image with rouge/memory-guard.bst.
kind: manual

sources:
- kind: local
  path: files/bluetooth

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

depends:
- freedesktop-sdk.bst:components/bluez.bst
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
- rouge/machine-area.bst

variables:
  strip-binaries: ''

config:
  install-commands:
  - install -Dm755 bluetooth-forget-nearby "%{install-root}%{libexecdir}/rouge/bluetooth-forget-nearby"
  - install -Dm644 50-rouge-bluetooth.conf "%{install-root}%{indep-libdir}/systemd/system/bluetooth.service.d/50-rouge-bluetooth.conf"
  # Also each time the machine area is opened again (the drop-in's PartOf=
  # stops it when that is closed).
  - install -d "%{install-root}%{indep-libdir}/systemd/system/rouge-machine-area.service.wants"
  - ln -s ../bluetooth.service "%{install-root}%{indep-libdir}/systemd/system/rouge-machine-area.service.wants/bluetooth.service"
  # Its folder's size limit in the machine area (files/machine-area).
  - install -Dm644 bluetooth-area.conf "%{install-root}%{indep-libdir}/rouge/area.d/bluetooth.conf"
  # Who may call BlueZ on the system bus.
  - install -Dm644 -t "%{install-root}%{datadir}/dbus-1/system.d" rouge-bluetooth.conf

# The bus file that comes with BlueZ is left out: ours stands alone for that
# name, so that nothing rests on the order in which files are read, and the
# image is not made with another file that speaks of it. Done when the image
# is composed, as it is another element's file. os/tools/image-absent checks it.
public:
  bst:
    integration-commands:
    - |
      cd "%{datadir}/dbus-1/system.d"
      rm bluetooth.conf
      others="$(grep -rlF '"org.bluez"' . %{sysconfdir}/dbus-1 | grep -vxE '\./rouge-bluetooth(-service)?\.conf' || true)"
      if [ -n "${others}" ]; then echo "another bus file for Bluetooth: ${others}" >&2; exit 1; fi
