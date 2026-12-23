# Universal M1-M5 Apple Silicon kernel (7.4.0-rouge-apple, 16 KiB pages,
# aarch64 only), built the Rouge way by composing elements/kernel/linux.bst:
# modules unsigned, empty SYSTEM_EXTRA_CERTIFICATE slot, MODULE_SIG_FORCE,
# relink kit in split domain devel (signed later by os/tools/seal-image).
#
# Per D186 and D195, the Apple Silicon kernel fork lives in our public
# repository rougeos/linux-apple and is fetched by pinned immutable tag+commit.
kind: manual

(@):
- elements/kernel/linux.bst

sources:
- kind: git_repo
  url: github:rougeos/linux-apple.git
  track: rouge-apple-7.4-rev2
  ref: rouge-apple-7.4.0-rev2-0-g066e2f26b595825a7d2372661825e407c0732036
- kind: git_repo
  url: gitlab:freedesktop-sdk/freedesktop-sdk.git
  ref: freedesktop-sdk-26.08.6-0-gc5c56bafc5ffd18a979e91622533d0b6bc1b9406
  directory: .fdsdk
- kind: local
  path: files/kernel
  directory: .rouge
- kind: local
  path: files/variants/apple/kernel
  directory: .apple

variables:
  # Slimmer universal Apple Silicon + virtio config (~230 modules vs >1000).
  min-modules: '200'

config:
  install-commands:
    (<):
    - |
      set -e
      [ "%{arch}" = aarch64 ] || { echo "variant apple: aarch64 only" >&2; exit 1; }
      scripts/config --file arch/arm64/configs/defconfig \
        -d ARM64_4K_PAGES -d ARM64_64K_PAGES -e ARM64_16K_PAGES \
        -d HZ_PERIODIC -e NO_HZ_IDLE \
        -e WQ_POWER_EFFICIENT_DEFAULT -e CPU_IDLE_GOV_TEO \
        -e CPU_FREQ_DEFAULT_GOV_SCHEDUTIL \
        -e GPIO_SHARED_PROXY \
        --set-str LOCALVERSION "-rouge-apple"
      if [ -f .apple/defconfig-fragment ]; then
        cat .apple/defconfig-fragment >> arch/arm64/configs/defconfig
      fi
      grep -E '^CONFIG_(ARM64_[0-9]+K_PAGES|LOCALVERSION|NO_HZ_IDLE|GPIO_SHARED_PROXY)=' arch/arm64/configs/defconfig
    (>):
    - |
      set -e
      rel=$(ls %{install-root}%{indep-libdir}/modules)
      cfg="%{install-root}%{indep-libdir}/modules/${rel}/config"
      grep -qx 'CONFIG_ARM64_16K_PAGES=y' "${cfg}"
      if grep -q '^CONFIG_ARM64_4K_PAGES=y' "${cfg}"; then exit 1; fi
      grep -qx 'CONFIG_ADVISE_SYSCALLS=y' "${cfg}"
      grep -qx 'CONFIG_NO_HZ_IDLE=y' "${cfg}"
      grep -qx 'CONFIG_GPIO_SHARED_PROXY=y' "${cfg}"
      grep -qx 'CONFIG_NVME_APPLE=y' "${cfg}"
      grep -qx 'CONFIG_PCIE_APPLE=y' "${cfg}"
      grep -qx 'CONFIG_DRM_ASAHI=m' "${cfg}"
      grep -qx 'CONFIG_APPLE_SEP=m' "${cfg}"
      grep -qx 'CONFIG_APPLE_AOP=y' "${cfg}"
      case "${rel}" in *-rouge-apple) ;; *) echo "release ${rel} lacks -rouge-apple" >&2; exit 1;; esac
      echo "kernel ${rel}: 16 KiB pages, ADVISE_SYSCALLS, NO_HZ_IDLE, GPIO_SHARED_PROXY, NVME_APPLE, PCIE_APPLE, DRM_ASAHI, APPLE_SEP, APPLE_AOP"
