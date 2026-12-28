# What the base gives the service rouge-bluetooth (T2252): the folder of its
# file, its start beside BlueZ, its calls to BlueZ on the system bus and the
# size of its folder. Apart from the service's own element
# (services/bluetooth/bluetooth.bst), whose files os/tools/service-check holds
# to units that run as its own user: so a change to the service cannot widen
# its rights.
# License texts: none. Only our own files (MIT): that text is in the image with rouge/memory-guard.bst.
kind: manual

sources:
- kind: local
  path: files/bluetooth-rights

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

depends:
- rouge/bluetooth.bst

variables:
  strip-binaries: ''

config:
  install-commands:
  - install -Dm644 -t "%{install-root}%{indep-libdir}/tmpfiles.d" rouge-bluetooth-state.conf
  - install -Dm644 -t "%{install-root}%{indep-libdir}/systemd/system/bluetooth.service.d" 60-rouge-bluetooth-service.conf
  - install -Dm644 -t "%{install-root}%{datadir}/dbus-1/system.d" rouge-bluetooth-service.conf
  - install -Dm644 bluetooth-service-area.conf "%{install-root}%{indep-libdir}/rouge/area.d/rouge-bluetooth.conf"
