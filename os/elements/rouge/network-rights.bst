# What the base gives the service rouge-network (T898): the folder of its
# file, and its start beside NetworkManager. Apart from the service's own
# element (services/network/network.bst), whose files os/tools/service-check
# holds to units that run as its own user and to no tmpfiles.d file: so a
# change to the service cannot widen its rights. Its calls to NetworkManager
# are opened in files/network (rouge/network.bst).
# License texts: none. Only our own files (GPL-3.0-only): that text is in the image with rouge/memory-guard.bst.
kind: manual

sources:
- kind: local
  path: files/network-rights

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

variables:
  strip-binaries: ''

config:
  install-commands:
  - install -Dm644 -t "%{install-root}%{indep-libdir}/tmpfiles.d" rouge-network-state.conf
  - install -Dm644 -t "%{install-root}%{indep-libdir}/systemd/system/NetworkManager.service.d" 60-rouge-network-service.conf
