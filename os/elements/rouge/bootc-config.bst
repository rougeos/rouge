# Configuration that makes the image a composefs-native bootc image, with
# /etc and /var rebuilt in memory at every boot, the users' and machine's
# subvolumes mounted from the OS's own btrfs filesystem, and a machine ID
# derived from the TPM, or kept on @machine on a machine without one.
kind: manual

sources:
- kind: local
  path: files/bootc

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

variables:
  strip-binaries: ''
  kargsdir: '%{indep-libdir}/bootc/kargs.d'

config:
  install-commands:
  - install -Dm644 setup-root-conf.toml "%{install-root}%{indep-libdir}/composefs/setup-root-conf.toml"
  - install -Dm644 00-rouge.toml "%{install-root}%{indep-libdir}/bootc/install/00-rouge.toml"
  - install -Dm644 10-bootc-var.conf "%{install-root}%{indep-libdir}/tmpfiles.d/10-bootc-var.conf"
  - install -Dm644 dracut-rouge.conf "%{install-root}%{indep-libdir}/dracut/dracut.conf.d/10-rouge.conf"
  - install -Dm644 -t "%{install-root}%{kargsdir}" 20-rouge-root.toml 30-rouge-initrd.toml 40-rouge-credentials.toml 50-rouge-volatile.toml
  - install -Dm755 rouge-data-mounts "%{install-root}%{indep-libdir}/systemd/system-generators/rouge-data-mounts"
  # The machine ID of a machine without a TPM, kept on @machine (T260).
  - install -Dm755 rouge-machine-id-keep "%{install-root}%{libexecdir}/rouge/machine-id-keep"
  # bootc's staged boot entries left by a power cut, removed at start (T270).
  - install -Dm755 rouge-staged-entries "%{install-root}%{libexecdir}/rouge/staged-entries"
  - install -Dm644 rouge-staged-entries.service "%{install-root}%{indep-libdir}/systemd/system/rouge-staged-entries.service"
  - install -d "%{install-root}%{indep-libdir}/systemd/system/multi-user.target.wants"
  - ln -s ../rouge-staged-entries.service "%{install-root}%{indep-libdir}/systemd/system/multi-user.target.wants/rouge-staged-entries.service"
  - install -Dm644 rouge-machine-id-keep.service "%{install-root}%{indep-libdir}/systemd/system/rouge-machine-id-keep.service"
  - install -d "%{install-root}%{indep-libdir}/systemd/system/multi-user.target.wants"
  - ln -s ../rouge-machine-id-keep.service "%{install-root}%{indep-libdir}/systemd/system/multi-user.target.wants/rouge-machine-id-keep.service"
  - |
    m="%{install-root}%{indep-libdir}/dracut/modules.d/90rouge-machine-id"
    install -Dm755 -t "$m" dracut/90rouge-machine-id/module-setup.sh dracut/90rouge-machine-id/rouge-machine-id.sh
    install -Dm644 -t "$m" dracut/90rouge-machine-id/rouge-machine-id.service
  - install -Dm755 -t "%{install-root}%{indep-libdir}/dracut/modules.d/90rouge-tpm2-hwdb" dracut/90rouge-tpm2-hwdb/module-setup.sh
  - install -Dm644 -t "%{install-root}%{indep-libdir}/dracut/modules.d/90rouge-tpm2-hwdb" dracut/90rouge-tpm2-hwdb/60-tpm2.hwdb
  (?):
  - kernel == "rouge":
      install-commands:
        (>):
        - install -Dm644 -t "%{install-root}%{kargsdir}" 60-rouge-lockdown.toml
