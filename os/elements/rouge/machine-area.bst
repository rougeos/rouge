# The machine area (spec 04 section 3.6, decisions D110 and D111): a small
# encrypted image on @machine, opened at boot with a secret the TPM computes,
# holding shared config and homed's records (the account cards). homed
# starts only once it is open. See files/machine-area/rouge-machine-area.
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
  - install -Dm644 -t "%{install-root}%{unitdir}" rouge-machine-area.service
  - install -Dm644 50-rouge-machine-area.conf "%{install-root}%{unitdir}/systemd-homed.service.d/50-rouge-machine-area.conf"
  - install -Dm644 50-rouge-no-deactivate-all.conf "%{install-root}%{unitdir}/systemd-homed-activate.service.d/50-rouge-no-deactivate-all.conf"
  - install -d "%{install-root}%{unitdir}/multi-user.target.wants"
  - ln -s ../rouge-machine-area.service "%{install-root}%{unitdir}/multi-user.target.wants/rouge-machine-area.service"
  # The empty skeleton the account service gives homed for new folders.
  - install -d "%{install-root}%{indep-libdir}/rouge/skel"
