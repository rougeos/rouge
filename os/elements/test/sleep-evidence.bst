# TEST IMAGE ONLY (spec 22, "Evidence for a stuck suspend or resume"): a
# kernel panic restarts the machine after 10 s, and the journal is kept on
# disk across restarts and power cuts. Also the TEST image's preset file,
# which enables these units and rouge/crash-logs.bst's.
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
  - install -Dm644 70-rouge-test-panic.toml "%{install-root}%{indep-libdir}/bootc/kargs.d/70-rouge-test-panic.toml"
  - install -Dm644 99-zz-rouge-test-persistent-journal.conf "%{install-root}%{indep-libdir}/systemd/journald.conf.d/99-zz-rouge-test-persistent-journal.conf"
  - install -Dm644 -t "%{install-root}%{unitdir}" rouge-test-journal.service
  - install -d "%{install-root}%{unitdir}/systemd-journal-flush.service.wants"
  - ln -s ../rouge-test-journal.service "%{install-root}%{unitdir}/systemd-journal-flush.service.wants/rouge-test-journal.service"
  # The TEST image's own preset: what it enables on top of the product's
  # list (rouge/presets.bst), the crash logs' unit included.
  - install -Dm644 -t "%{install-root}%{indep-libdir}/systemd/system-preset" 05-rouge-test.preset
