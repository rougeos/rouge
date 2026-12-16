# Crash logs (spec 22, "Evidence for a stuck suspend or resume"): what the
# kernel saved in pstore at its last panic or oops is copied into the
# machine area at the next boot, then erased from pstore (UEFI variables on
# PCs). See files/crash-logs/rouge-crash-logs.
#
# In the TEST image only for now (oci/test/stack.bst). Whether the product
# image keeps crash logs, and where, is the owner's decision (spec 22).
kind: manual

sources:
- kind: local
  path: files/crash-logs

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
  - install -Dm755 rouge-crash-logs "%{install-root}%{libexecdir}/rouge/crash-logs"
  - install -Dm644 -t "%{install-root}%{unitdir}" rouge-crash-logs.service
  - install -Dm644 50-rouge.conf "%{install-root}%{indep-libdir}/systemd/pstore.conf.d/50-rouge.conf"
  - install -d "%{install-root}%{unitdir}/multi-user.target.wants"
  - ln -s ../rouge-crash-logs.service "%{install-root}%{unitdir}/multi-user.target.wants/rouge-crash-logs.service"
