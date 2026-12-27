# rouge-setup, the setup screens (task T1561): their user and, for now, a
# placeholder for them. The installer's stick starts it (test/install.bst,
# whose rouge-stick.target wants it); the installer's own service runs as
# root and is not part of this. In the TEST/dev image only
# (os/files/product-absent).
# License texts: none. Only our own files (MIT): that text is in the image with rouge/memory-guard.bst.
kind: manual

sources:
- kind: local
  path: services/setup
  directory: services/setup

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

variables:
  strip-binaries: ''
  unitdir: '%{indep-libdir}/systemd/system'

config:
  install-commands:
  - install -Dm644 -t "%{install-root}%{unitdir}" services/setup/units/rouge-setup-screen.service
  - install -Dm644 services/setup/sysusers.conf "%{install-root}%{indep-libdir}/sysusers.d/rouge-setup.conf"
