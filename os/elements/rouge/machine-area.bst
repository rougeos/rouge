# The machine area (spec 04 section 3.6, decisions D110 and D111): a small
# encrypted image on @machine, opened at boot with a secret the TPM computes,
# holding shared config and the account service's records (the account
# cards). The account service starts only once it is open. See
# files/machine-area/rouge-machine-area.
# License texts: none. Only our own files (GPL-3.0-only): that text is in the image with rouge/memory-guard.bst.
kind: manual

sources:
- kind: local
  path: files/machine-area

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

# cryptsetup, btrfs-progs, tpm2-tools and util-linux come with
# rouge/system.bst, which lists this element.
depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst

variables:
  strip-binaries: ''
  unitdir: '%{indep-libdir}/systemd/system'

config:
  install-commands:
  - install -Dm755 rouge-machine-area "%{install-root}%{libexecdir}/rouge/machine-area"
  # Whether to wait for a TPM; the initramfs's machine ID module
  # (rouge/bootc-config.bst) takes it from here too.
  - install -Dm755 tpm-expected "%{install-root}%{libexecdir}/rouge/tpm-expected"
  # The seam for the machine's secret (T260): machine-secret, its TPM
  # backend, and the image's list of backends, in order.
  - install -Dm755 machine-secret "%{install-root}%{libexecdir}/rouge/machine-secret"
  - install -Dm755 machine-secret-tpm2 "%{install-root}%{libexecdir}/rouge/machine-secret.d/tpm2"
  - install -Dm644 backends "%{install-root}%{indep-libdir}/rouge/machine-secret/backends"
  - install -Dm644 -t "%{install-root}%{unitdir}" rouge-machine-area.service rouge-start-gate@.service
  - install -d "%{install-root}%{unitdir}/multi-user.target.wants"
  - ln -s ../rouge-machine-area.service "%{install-root}%{unitdir}/multi-user.target.wants/rouge-machine-area.service"
