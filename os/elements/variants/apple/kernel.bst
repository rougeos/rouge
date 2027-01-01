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
  track: rouge-apple-7.4-rev10
  ref: rouge-apple-7.4.0-rev10-0-g15052e09a8be467f48328a177c94406f7e259dac
- kind: git_repo
  url: gitlab:freedesktop-sdk/freedesktop-sdk.git
  ref: freedesktop-sdk-26.08.6-240-g54059bef8f1ade4a78e8a87fdcf46b1cfbc405e8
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
      if [ -f .apple/pruned-configs ]; then
        args=""
        for sym in $(sed 's/#.*//' .apple/pruned-configs); do
          args="${args} -d ${sym}"
        done
        scripts/config --file arch/arm64/configs/defconfig --keep-case ${args}
        cat >> .fdsdk/files/linux/config-utils.sh <<'ROUGE_PRUNE_EOF'

      # variant=apple (T840): skip pruned non-Apple symbols without adding them to expected-configs
      _rouge_pruned=" $(sed 's/#.*//' .apple/pruned-configs | tr -s '[:space:]' ' ') "
      _rouge_is_pruned() {
        case "${_rouge_pruned}" in
          *" ${1#CONFIG_} "*) return 0 ;;
          *) return 1 ;;
        esac
      }
      module() {
        if _rouge_is_pruned "${1}"; then
          scripts/config --keep-case -d "${1}"
          return 0
        fi
        echo "${1}" >>expected-configs
        has "${1}" || scripts/config --keep-case -m "${1}"
      }
      enable() {
        if _rouge_is_pruned "${1}"; then
          scripts/config --keep-case -d "${1}"
          return 0
        fi
        echo "${1}" >>expected-configs
        scripts/config --keep-case -e "${1}"
      }
      value() {
        _rouge_is_pruned "${1}" && return 0
        scripts/config --keep-case --set-val "${1}" "${2}"
      }
      value_str() {
        _rouge_is_pruned "${1}" && return 0
        scripts/config --keep-case --set-str "${1}" "${2}"
      }
      ROUGE_PRUNE_EOF
      fi
      if [ -f .apple/defconfig-fragment ]; then
        cat .apple/defconfig-fragment >> arch/arm64/configs/defconfig
      fi
      grep -E '^CONFIG_(ARM64_[0-9]+K_PAGES|LOCALVERSION|NO_HZ_IDLE|GPIO_SHARED_PROXY|ARM64_MEMORY_MODEL_CONTROL)=' arch/arm64/configs/defconfig
    (>):
    - |
      set -e
      rel=$(ls %{install-root}%{indep-libdir}/modules)
      cfg="%{install-root}%{indep-libdir}/modules/${rel}/config"
      grep -qx 'CONFIG_ARCH_APPLE=y' "${cfg}"
      grep -qx 'CONFIG_ARM64_16K_PAGES=y' "${cfg}"
      if grep -q '^CONFIG_ARM64_4K_PAGES=y' "${cfg}"; then exit 1; fi
      grep -qx 'CONFIG_ARM64_MEMORY_MODEL_CONTROL=y' "${cfg}"
      grep -qx 'CONFIG_ADVISE_SYSCALLS=y' "${cfg}"
      grep -qx 'CONFIG_NO_HZ_IDLE=y' "${cfg}"
      grep -qx 'CONFIG_UCLAMP_TASK=y' "${cfg}"
      grep -qx 'CONFIG_GPIO_SHARED_PROXY=y' "${cfg}"
      grep -qx 'CONFIG_PINCTRL_APPLE_GPIO=y' "${cfg}"
      grep -qx 'CONFIG_NVME_APPLE=y' "${cfg}"
      grep -qx 'CONFIG_PCIE_APPLE=y' "${cfg}"
      grep -qx 'CONFIG_DRM_APPLE=m' "${cfg}"
      grep -qx 'CONFIG_DRM_ADP=m' "${cfg}"
      grep -qx 'CONFIG_DRM_PANEL_SUMMIT=m' "${cfg}"
      grep -qx 'CONFIG_DRM_ASAHI=m' "${cfg}"
      grep -qx 'CONFIG_TIGON3=m' "${cfg}"
      grep -qx 'CONFIG_AQTION=m' "${cfg}"
      grep -qx 'CONFIG_USB_UAS=m' "${cfg}"
      grep -qx 'CONFIG_APPLE_SEP=m' "${cfg}"
      grep -qx 'CONFIG_APPLE_AOP=y' "${cfg}"
      grep -qx 'CONFIG_ZRAM=m' "${cfg}"
      grep -qx 'CONFIG_ZRAM_BACKEND_ZSTD=y' "${cfg}"
      grep -qx 'CONFIG_ZRAM_BACKEND_WKDM=y' "${cfg}"
      grep -qx 'CONFIG_IP_ADVANCED_ROUTER=y' "${cfg}"
      grep -qx 'CONFIG_IP_MULTIPLE_TABLES=y' "${cfg}"
      grep -qx 'CONFIG_IPV6_ROUTER_PREF=y' "${cfg}"
      grep -qx 'CONFIG_INET_DIAG=m' "${cfg}"
      grep -qx 'CONFIG_INET_TCP_DIAG=m' "${cfg}"
      grep -qx 'CONFIG_DRM_ACCEL=y' "${cfg}"
      grep -qx 'CONFIG_DRM_ACCEL_ANE=m' "${cfg}"
      for pruned in ARCH_QCOM ARCH_ROCKCHIP ARCH_TEGRA ARCH_MEDIATEK ARCH_EXYNOS \
                    DRM_AMDGPU DRM_NOUVEAU DRM_RADEON DRM_PANFROST DRM_MSM \
                    HYPERV XEN CHROME_PLATFORMS MELLANOX_PLATFORM \
                    MODULE_COMPRESS_ZSTD UCLAMP_TASK_GROUP USB4_NET USB4_STREAM \
                    INET_DIAG_DESTROY DRM_ACCEL_ANE_T6021 \
                    DRM_ACCEL_ANE_KUNIT_TEST DRM_ACCEL_ANE_FW_KUNIT_TEST DRM_ACCEL_ANE_PM_KUNIT_TEST; do
        if grep -q "^CONFIG_${pruned}=[ym]\$" "${cfg}"; then
          echo "unexpected enabled config: CONFIG_${pruned}" >&2
          exit 1
        fi
      done
      [ -f "%{install-root}%{indep-libdir}/modules/${rel}/kernel/drivers/accel/ane/ane.ko" ] || { echo "missing ane.ko" >&2; exit 1; }
      [ ! -e "%{install-root}%{indep-libdir}/modules/${rel}/kernel/drivers/accel/ane/ane_t6021.ko" ] || { echo "unexpected ane_t6021.ko" >&2; exit 1; }
      dtbs="%{install-root}%{indep-libdir}/modules/${rel}/dtbs"
      [ -d "${dtbs}/apple" ] || { echo "missing ${dtbs}/apple" >&2; exit 1; }
      find "${dtbs}" -mindepth 1 -maxdepth 1 ! -name apple -exec rm -rf {} +
      dtb_vendors=$(find "${dtbs}" -mindepth 1 -maxdepth 1 -type d | wc -l)
      [ "${dtb_vendors}" -eq 1 ] || { echo "expected 1 DTB vendor dir (apple), got ${dtb_vendors}" >&2; exit 1; }
      dtb_count=$(find "${dtbs}/apple" -name '*.dtb' | wc -l)
      [ "${dtb_count}" -gt 0 ] || { echo "no Apple DTBs installed in ${dtbs}/apple" >&2; exit 1; }
      case "${rel}" in *-rouge-apple) ;; *) echo "release ${rel} lacks -rouge-apple" >&2; exit 1;; esac
      echo "kernel ${rel}: 16 KiB pages, TSO, ADVISE_SYSCALLS, NO_HZ_IDLE, GPIO_SHARED_PROXY, PINCTRL_APPLE_GPIO, NVME_APPLE, PCIE_APPLE, DRM_APPLE, DRM_ASAHI, APPLE_SEP, APPLE_AOP, ${dtb_count} Apple DTBs"
