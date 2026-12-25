# Two of the sleep rules (D166, spec 22 section 12.6): what may wake the
# computer, and a record of each sleep. See files/sleep.
kind: manual

sources:
- kind: local
  path: files/sleep

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
- rouge/machine-area.bst

variables:
  strip-binaries: ''
  unitdir: '%{indep-libdir}/systemd/system'

config:
  install-commands:
  - install -Dm755 rouge-sleep-record "%{install-root}%{libexecdir}/rouge/sleep-record"
  - install -Dm755 rouge-wake-asked "%{install-root}%{libexecdir}/rouge/wake-asked"
  - install -Dm644 -t "%{install-root}%{unitdir}" rouge-sleep-record.service rouge-sleep-lost.service
  - install -d "%{install-root}%{unitdir}/sleep.target.wants" "%{install-root}%{unitdir}/multi-user.target.wants"
  - ln -s ../rouge-sleep-record.service "%{install-root}%{unitdir}/sleep.target.wants/rouge-sleep-record.service"
  - ln -s ../rouge-sleep-lost.service "%{install-root}%{unitdir}/multi-user.target.wants/rouge-sleep-lost.service"
  # Its folder's size limit in the machine area (files/machine-area).
  - install -Dm644 sleep-area.conf "%{install-root}%{indep-libdir}/rouge/area.d/sleep.conf"
  - install -Dm644 81-rouge-wake.rules "%{install-root}%{indep-libdir}/udev/rules.d/81-rouge-wake.rules"
