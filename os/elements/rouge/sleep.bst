# Two of the sleep rules (D166, spec 22 section 12.6): what may wake the
# computer, and a record of each sleep. See files/sleep. And, on x86_64, what
# one maker's computers need around a sleep (files/hardware/<maker>).
# License texts: none. Only our own files (GPL-3.0-only): that text is in the image with rouge/memory-guard.bst.
kind: manual

sources:
- kind: local
  path: files/sleep
- kind: local
  path: files/hardware/alienware
  directory: alienware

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
  # /run/rouge/sleep, which the desktop watches: there from the start, never
  # removed. The record and the idle guard write in it.
  - install -Dm644 rouge-sleep.conf "%{install-root}%{indep-libdir}/tmpfiles.d/rouge-sleep.conf"
  # Its folder's size limit in the machine area (files/machine-area).
  - install -Dm644 sleep-area.conf "%{install-root}%{indep-libdir}/rouge/area.d/sleep.conf"
  - install -Dm644 81-rouge-wake.rules "%{install-root}%{indep-libdir}/udev/rules.d/81-rouge-wake.rules"
  (?):
  - arch == "x86_64":
      install-commands:
        (>):
        # Its own condition names the models it acts on (T1574).
        - install -Dm644 -t "%{install-root}%{unitdir}" alienware/rouge-sleep-alienware.service
        - install -d "%{install-root}%{unitdir}/sysinit.target.wants"
        - ln -s ../rouge-sleep-alienware.service "%{install-root}%{unitdir}/sysinit.target.wants/rouge-sleep-alienware.service"
