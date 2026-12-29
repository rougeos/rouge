# rouge-cable-write (T2345): writes a wired card's place into networkd's
# settings for rouge-network (os/services/cable-write/README.md). What its
# user may do beyond nothing is the base's (rouge/networkd.bst).
# License texts: none but our own (GPL-3.0-only).
kind: manual

sources:
- kind: local
  path: services/cable-write

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
# The program's language, and busctl, by which it asks networkd.
- freedesktop-sdk.bst:components/python3.bst
- freedesktop-sdk.bst:components/systemd.bst

variables:
  name: rouge-cable-write
  unitdir: '%{indep-libdir}/systemd/system'
  strip-binaries: ''

config:
  install-commands:
  - install -Dm755 -t "%{install-root}%{libexecdir}/%{name}" rouge-cable-write
  - install -Dm644 -t "%{install-root}%{unitdir}" units/rouge-cable-write-ask.socket 'units/rouge-cable-write-ask@.service'
  - install -Dm644 sysusers.conf "%{install-root}%{indep-libdir}/sysusers.d/%{name}.conf"
  - install -Dm644 LICENSE "%{install-root}%{datadir}/licenses/%{name}/LICENSE"
