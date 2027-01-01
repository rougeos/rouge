# Configuration that makes the image a composefs-native bootc image, with
# /etc and /var rebuilt in memory at every boot, the users' and machine's
# subvolumes mounted from the OS's own btrfs filesystem, and a machine ID
# derived from the TPM, or kept on @machine on a machine without one.
# License texts: none. Our own files (GPL-3.0-only, the text is in the image with rouge/memory-guard.bst); 10-bootc-var.conf carries gnome-build-meta's notice in itself, and the TPM entries are systemd's, whose texts the image has.
kind: manual

sources:
- kind: local
  path: files/bootc
- kind: local
  path: files/splash
  directory: splash

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst
- freedesktop-sdk.bst:components/python3.bst

variables:
  strip-binaries: ''
  kargsdir: '%{indep-libdir}/bootc/kargs.d'

config:
  install-commands:
  - install -Dm644 setup-root-conf.toml "%{install-root}%{indep-libdir}/composefs/setup-root-conf.toml"
  - install -Dm644 00-rouge.toml "%{install-root}%{indep-libdir}/bootc/install/00-rouge.toml"
  - install -Dm644 10-bootc-var.conf "%{install-root}%{indep-libdir}/tmpfiles.d/10-bootc-var.conf"
  - install -Dm644 dracut-rouge.conf "%{install-root}%{indep-libdir}/dracut/dracut.conf.d/10-rouge.conf"
  - install -Dm644 -t "%{install-root}%{kargsdir}" 20-rouge-root.toml 30-rouge-initrd.toml 40-rouge-credentials.toml 50-rouge-volatile.toml 75-rouge-device-memory.toml 80-rouge-preempt.toml 85-rouge-thunderbolt.toml
  # The picture of start-up (T217, D424): os/tools/seal-image puts it into the
  # signed start file (its .splash section), where the boot stub draws it.
  # How the real picture takes the placeholder's place: splash/make-splash.
  - |
    install -d "%{install-root}%{datadir}/rouge"
    python3 -I splash/make-splash "%{install-root}%{datadir}/rouge/splash.bmp"
  - install -Dm755 rouge-data-mounts "%{install-root}%{indep-libdir}/systemd/system-generators/rouge-data-mounts"
  # A failed mount of the generator's is tried again (T3000).
  - install -Dm755 rouge-mount-retry "%{install-root}%{libexecdir}/rouge/mount-retry"
  - install -Dm644 rouge-mount-retry@.service "%{install-root}%{indep-libdir}/systemd/system/rouge-mount-retry@.service"
  # The machine ID of a machine without a TPM, kept on @machine (T260).
  - install -Dm755 rouge-machine-id-keep "%{install-root}%{libexecdir}/rouge/machine-id-keep"
  - install -Dm644 rouge-machine-id-keep.service "%{install-root}%{indep-libdir}/systemd/system/rouge-machine-id-keep.service"
  - install -d "%{install-root}%{indep-libdir}/systemd/system/multi-user.target.wants"
  - ln -s ../rouge-machine-id-keep.service "%{install-root}%{indep-libdir}/systemd/system/multi-user.target.wants/rouge-machine-id-keep.service"
  - |
    m="%{install-root}%{indep-libdir}/dracut/modules.d/90rouge-machine-id"
    install -Dm755 -t "$m" dracut/90rouge-machine-id/module-setup.sh dracut/90rouge-machine-id/rouge-machine-id.sh
    install -Dm644 -t "$m" dracut/90rouge-machine-id/rouge-machine-id.service
  - |
    m="%{install-root}%{indep-libdir}/dracut/modules.d/90rouge-boot-failed"
    install -Dm755 -t "$m" dracut/90rouge-boot-failed/module-setup.sh dracut/90rouge-boot-failed/rouge-boot-failed.sh
    install -Dm644 -t "$m" dracut/90rouge-boot-failed/50-rouge-no-terminal.conf dracut/90rouge-boot-failed/70-rouge-initrd-no-status.conf
    # The same program counts in the running system (rouge/update.bst).
    install -Dm755 dracut/90rouge-boot-failed/rouge-boot-failed.sh "%{install-root}%{libexecdir}/rouge/count-failed"
  - install -Dm755 -t "%{install-root}%{indep-libdir}/dracut/modules.d/90rouge-tpm2-hwdb" dracut/90rouge-tpm2-hwdb/module-setup.sh
  - install -Dm644 -t "%{install-root}%{indep-libdir}/dracut/modules.d/90rouge-tpm2-hwdb" dracut/90rouge-tpm2-hwdb/60-tpm2.hwdb
  (?):
  - kernel == "rouge":
      install-commands:
        (>):
        - install -Dm644 -t "%{install-root}%{kargsdir}" 60-rouge-lockdown.toml
