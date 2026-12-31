# TEST IMAGE ONLY (spec 22, "Evidence for a stuck suspend or resume"): the
# journal is kept on disk across restarts and power cuts, and the TEST
# image's preset file enables the unit that does it. The restart after a
# panic and the crash logs are the product's (rouge/crash-logs.bst, D157).
# License texts: none. Only our own files (GPL-3.0-only): that text is in the image with rouge/memory-guard.bst.
kind: manual

sources:
- kind: local
  path: files/test

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

variables:
  strip-binaries: ''
  unitdir: '%{indep-libdir}/systemd/system'

config:
  install-commands:
  - install -Dm644 99-zz-rouge-test-persistent-journal.conf "%{install-root}%{indep-libdir}/systemd/journald.conf.d/99-zz-rouge-test-persistent-journal.conf"
  - install -Dm644 -t "%{install-root}%{unitdir}" rouge-test-journal.service
  - install -d "%{install-root}%{unitdir}/systemd-journal-flush.service.wants"
  - ln -s ../rouge-test-journal.service "%{install-root}%{unitdir}/systemd-journal-flush.service.wants/rouge-test-journal.service"
  # The TEST image's own preset: what it enables on top of the product's
  # list (rouge/presets.bst).
  - install -Dm644 -t "%{install-root}%{indep-libdir}/systemd/system-preset" 05-rouge-test.preset
