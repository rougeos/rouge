# rouge-setup, the setup screens (task T1561): their user and the units that
# show them. The installer's stick starts its own (T2512; test/install.bst,
# whose rouge-stick.target wants it); the installer's service runs as root
# and is not part of this. In the TEST/dev image only
# (os/files/product-absent).
# The first start's setup (task T1757) is its other unit; what that unit may
# do, and what root does around it, is the base's (rouge/setup-rights.bst).
# License texts: none. Only our own files (GPL-3.0-only): that text is in the image with rouge/memory-guard.bst.
kind: manual

sources:
- kind: local
  path: services/setup
  directory: services/setup

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
- rouge/setup-rights.bst

variables:
  strip-binaries: ''
  unitdir: '%{indep-libdir}/systemd/system'

config:
  install-commands:
  - install -Dm644 -t "%{install-root}%{unitdir}" services/setup/units/rouge-setup-screen.service services/setup/units/rouge-setup-first.service
  - install -Dm644 services/setup/area.conf "%{install-root}%{indep-libdir}/rouge/area.d/rouge-setup.conf"
  - install -Dm644 services/setup/sysusers.conf "%{install-root}%{indep-libdir}/sysusers.d/rouge-setup.conf"
