# Our kernel: freedesktop-sdk's kernel (same source, same configuration
# scripts, same build commands), built UNSIGNED and without any key, so that
# two builds are bit-for-bit identical. Used when the project option
# kernel=rouge is set.
#
# Adapted from freedesktop-sdk elements/components/linux.bst at tag
# freedesktop-sdk-26.08.6 (MIT License, Copyright the Freedesktop-SDK
# Developers). Its configuration scripts are not copied: the second source
# checks out freedesktop-sdk at the junction's commit and they are used from
# there. Changes: module signing and lockdown are configured here (fdsdk
# turns them on only when a certificate is supplied), modules are not signed
# and no certificate is built in, MODULE_SIG_FORCE is on, an empty slot is
# reserved for one certificate (SYSTEM_EXTRA_CERTIFICATE), BuildStream's
# stripping is off, kernel headers and vmlinux are not installed in the
# image, and the riscv-only patch is not applied. A few options are ours
# too (routes, the packet filter, no network over a cable between two
# computers), and the virtual Wi-Fi radio is in the test images alone.
#
# Signing is a separate step that takes the key from outside (spec 21
# section 6.4; os/tools/seal-image): it writes the module certificate into
# the reserved slot with the kernel's insert-sys-cert, rebuilds the boot
# image from vmlinux with the commands recorded here (os/files/kernel/
# relink-kit), and signs every module. This element ships, outside the image
# (split domain devel, filtered by kernel/relink-kit.bst), the kit for that:
# vmlinux and every file those commands read. The build checks that the kit
# rebuilds the boot image bit for bit.
kind: manual

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-make.bst
- freedesktop-sdk.bst:components/bison.bst
- freedesktop-sdk.bst:components/cpio.bst
- freedesktop-sdk.bst:components/flex.bst
- freedesktop-sdk.bst:components/bc.bst
- freedesktop-sdk.bst:components/gzip.bst
- freedesktop-sdk.bst:components/pahole.bst
- freedesktop-sdk.bst:components/python3.bst
- freedesktop-sdk.bst:components/rsync.bst
- freedesktop-sdk.bst:components/rust.bst
- freedesktop-sdk.bst:components/rust-bindgen.bst
- freedesktop-sdk.bst:components/rust-src.bst
- freedesktop-sdk.bst:components/util-linux.bst
- freedesktop-sdk.bst:components/zstd.bst
- freedesktop-sdk.bst:components/xz.bst
- freedesktop-sdk.bst:components/openssl.bst
- freedesktop-sdk.bst:components/sign-file.bst
- freedesktop-sdk.bst:components/findutils.bst

sources:
- kind: git_repo
  url: kernel:linux/kernel/git/stable/linux.git
  track: v*
  exclude:
  - '*-rc*'
  ref: v7.4-0-g87b69755cfd30f028f8f8822a7f1ea88036f7d88
- kind: git_repo
  url: gitlab:freedesktop-sdk/freedesktop-sdk.git
  ref: freedesktop-sdk-26.08.6-0-gc5c56bafc5ffd18a979e91622533d0b6bc1b9406
  directory: .fdsdk
- kind: local
  path: files/kernel
  directory: .rouge

environment:
  ARCH: '%{kernel_arch}'
  KBUILD_BUILD_TIMESTAMP: 'Thu Nov 10 15:00:00 UTC 2011'
  KBUILD_BUILD_USER: 'rouge'
  MAXJOBS: "%{max-jobs}"

environment-nocache:
- MAXJOBS

variables:
  kernel_arch: '%{arch}'
  image-name: '$(make -s image_name)'
  optimize-debug: False
  strip-binaries: ''
  kitdir: '%{prefix}/src/rouge-kernel-relink'
  # The fewest modules a build must give; a hardware variant with a slim
  # kernel sets its own (os/docs/hardware-variant.md).
  min-modules: '1000'
  (?):
  - arch == "aarch64":
      kernel_arch: arm64

config:
  # On aarch64 a thread's turn ends when it is over, and not at the next tick,
  # up to 4 ms later (T1588, D419; spec 34 section 9). Linux does this on
  # x86_64 by itself and leaves it off on aarch64; there is no option for it
  # and no word on the command line, so its default is changed here. The
  # x86_64 kernel is not touched. A Linux that switches it on by itself stops
  # the build here: drop both steps then.
  (?):
  - arch == "aarch64":
      install-commands:
        (<):
        - |
          set -e
          f=kernel/sched/features.h
          [ "$(grep -cx 'SCHED_FEAT(HRTICK, false)' "${f}")" = 1 ] || { echo "${f}: HRTICK's default is not where it was: look at this step again (T1588)" >&2; exit 1; }
          sed -i 's/^SCHED_FEAT(HRTICK, false)$/SCHED_FEAT(HRTICK, true)/' "${f}"
          grep -n 'SCHED_FEAT(HRTICK' "${f}"
        (>):
        - |
          set -e
          cfg=$(ls %{install-root}%{indep-libdir}/modules/*/config)
          grep -qx 'CONFIG_SCHED_HRTICK=y' "${cfg}"
          if grep -qx 'CONFIG_HRTIMER_REARM_DEFERRED=y' "${cfg}"; then
            echo "this Linux ends a turn on time on aarch64 by itself: drop the two steps (T1588)" >&2; exit 1
          fi
  install-commands:
  - |
    set -e
    # Configure: freedesktop-sdk's scripts, then ours.
    make defconfig
    . .fdsdk/files/linux/config-utils.sh
    rm -f expected-configs
    . .fdsdk/files/linux/fdsdk-config.sh "%{arch}"
    # fdsdk 26.08.6's scripts were written for Linux 7.3, and two options
    # they expect cannot be set on 7.4, so their own check below would
    # fail: MMC_VUB300, whose driver 7.4 removed, and, on aarch64, SPI_AMD,
    # which depends on X86 since 7.4. fdsdk's master does the same in its
    # move to 7.4 (commit 873cf15c). Drop these lines when the junction
    # moves to a release with that commit; the check says when (T363).
    gone=MMC_VUB300
    [ "%{arch}" != aarch64 ] || gone="${gone} SPI_AMD"
    for c in ${gone}; do
      grep -qx "${c}" expected-configs || { echo "fdsdk no longer expects ${c}: remove it from linux.bst" >&2; exit 1; }
      sed -i "/^${c}\$/d" expected-configs
    done
    # Module signing as fdsdk configures it when given a certificate, but
    # with no certificate and no key at build time: modules are signed
    # later, and the certificate goes into the reserved slot then.
    enable MODULE_SIG
    value_str MODULE_SIG_KEY ""
    remove MODULE_SIG_ALL
    remove MODULE_SIG_SHA1
    remove MODULE_SIG_SHA224
    remove MODULE_SIG_SHA256
    remove MODULE_SIG_SHA384
    enable MODULE_SIG_SHA512
    value_str MODULE_SIG_HASH "sha512"
    value_str SYSTEM_TRUSTED_KEYS ""
    enable SYSTEM_EXTRA_CERTIFICATE
    value SYSTEM_EXTRA_CERTIFICATE_SIZE 4096
    enable SECURITY_LOCKDOWN_LSM
    enable SECURITY_LOCKDOWN_LSM_EARLY
    # Refuse any module without a valid signature, whatever the command
    # line says (spec 21 section 2.4).
    enable MODULE_SIG_FORCE
    # Only a parent may attach to a running program (the sysctl is set by
    # files/hardening); CONFIG_LSM names yama already.
    enable SECURITY_YAMA
    # A thread may ask to be run fast, or on a fast core, however little
    # processor time it has used (sched_setattr's util_min; T1519). The
    # compositor asks for its drawing thread. It is the scheduler that hears
    # it: it places the thread, and the clock follows where the frequency
    # driver takes the scheduler's word (schedutil: aarch64 as it is; not
    # intel_pstate or amd-pstate in their active mode). Not per control group.
    # "has ||": a variant that sets it itself (variants/apple).
    has UCLAMP_TASK || enable UCLAMP_TASK
    # The framebuffer console takes the screen only when text is first written
    # to a virtual console, not as soon as a framebuffer appears (T217, D424).
    # Until then the screen keeps what the firmware and the boot stub put
    # there. The product's command line writes no ordinary text (quiet); the
    # TEST image's console=tty0 writes at once, as before. A panic before the
    # takeover is drawn by DRM_PANIC, not as text. "enable" records it, so the
    # check below stops the build if olddefconfig drops it (it needs FB built
    # in, the framebuffer console and the dummy console).
    enable FRAMEBUFFER_CONSOLE_DEFERRED_TAKEOVER
    # The kernel draws no logo of its own (T217): on the screen there is our
    # picture, then text when there is text. Checked below in .config, as a
    # variant's defconfig may turn it on.
    remove LOGO
    # Fast USB storage (UAS), built in as usb-storage is: with it as a module,
    # usb-storage leaves such drives to it, so an initramfs without it would
    # not find a root on one. "has ||" here and below keeps a variant that
    # already sets the driver its own way (variants/apple: a module).
    has USB_UAS || enable USB_UAS
    # Two common wired network chips, on aarch64 as fdsdk and the defconfig
    # have them on x86_64: Broadcom tg3 built in, Aquantia a module.
    if [ "%{arch}" = aarch64 ]; then
      has TIGON3 || enable TIGON3
      enable NET_VENDOR_AQUANTIA
      module AQTION
    fi
    # A table of routes for each link (specs/42-networks.md) and rules by
    # person (T1114), over IPv4 and IPv6; a router's word on how much it is
    # preferred, for a cable that is put back (IPV6_ROUTER_PREF, T2345); the
    # packet filter's match by control group (T1114). x86_64 has some of
    # these without us, aarch64 does not.
    enable IP_ADVANCED_ROUTER
    enable IP_MULTIPLE_TABLES
    enable IPV6_MULTIPLE_TABLES
    enable IPV6_ROUTER_PREF
    module NFT_SOCKET
    # Which app holds a socket, as the kernel says it: asked by what lets the
    # home network reach an app (os/person-net, T2334). Its TCP part follows.
    module INET_DIAG
    # Nothing of ours offers a network over a cable between two computers.
    # fdsdk builds it, so its wish for it is taken off the list checked below.
    sed -i '/^USB4_NET$/d' expected-configs
    remove USB4_NET
    # A 512 KiB kernel log (fdsdk keeps the 256 KiB default): a desktop with
    # many devices fills more of it at boot than a virtual machine does
    # (spec 25; also the lab's first update that changes the kernel).
    value LOG_BUF_SHIFT 19
    # The suspend watchdog (spec 22, "Evidence for a stuck suspend or
    # resume"): a device whose suspend or resume callback has not returned
    # after 10 s gets a warning with the stuck task's stack in the kernel
    # log; after 60 s the kernel panics naming the device, and the panic is
    # saved by pstore (efi_pstore on PCs). Both can be lowered at run time
    # (sysctl kernel.dpm_watchdog_timeout_secs and
    # kernel.dpm_watchdog_warning_timeout_secs); 60 s is also the most they
    # can be raised to. x86_64 only: fdsdk's aarch64 configuration has no
    # PM_DEBUG, which the watchdog needs.
    if [ "%{arch}" = x86_64 ]; then
      # The watchdog depends on EXPERT. EXPERT itself changes some defaults;
      # the lines after it put back every value it changed, so that the only
      # differences are EXPERT, the watchdog and two symbols that only make
      # menus visible (ARCH_HAS_ZONE_DMA_SET, MEDIA_HIDE_ANCILLARY_SUBDRV).
      # Checked against freedesktop-sdk 26.08.6 and Linux 7.4; recheck
      # with each kernel bump (spec 22).
      enable EXPERT
      enable DPM_WATCHDOG
      enable DPM_WATCHDOG_ENABLED
      value DPM_WATCHDOG_TIMEOUT 60
      value DPM_WATCHDOG_WARNING_TIMEOUT 10
      scripts/config --keep-case --set-val RANDOMIZE_MEMORY_PHYSICAL_PADDING 0xa
      scripts/config --keep-case -e I2C_MUX
      scripts/config --keep-case -d SND_SOC_SDW_MOCKUP
      for c in HID_PICOLCD_FB HID_PICOLCD_BACKLIGHT HID_PICOLCD_LEDS HID_PICOLCD_CIR \
               MEDIA_SUPPORT_FILTER MEDIA_SUBDRV_AUTOSELECT; do
        scripts/config --keep-case -e "$c"
      done
      for c in MEDIA_ANALOG_TV_SUPPORT MEDIA_DIGITAL_TV_SUPPORT MEDIA_SDR_SUPPORT \
               MEDIA_PLATFORM_SUPPORT MEDIA_TEST_SUPPORT; do
        scripts/config --keep-case -d "$c"
      done
    fi
    make -j1 olddefconfig
    missing_configs=0
    for config in $(cat expected-configs); do
      if ! has "${config}"; then
        echo "Missing ${config}" 1>&2
        missing_configs=1
      fi
    done
    [ "${missing_configs}" = 0 ]
    if grep -qx 'CONFIG_LOGO=y' .config; then echo "the kernel's own logo is on" >&2; exit 1; fi
    # What we asked for above, read in the settings that are built, on both
    # processors, so that none is lost without a word.
    for want in IP_ADVANCED_ROUTER=y IP_MULTIPLE_TABLES=y IPV6_MULTIPLE_TABLES=y \
                IPV6_ROUTER_PREF=y 'NFT_SOCKET=[ym]' 'INET_TCP_DIAG=[ym]' MAC80211_HWSIM=m; do
      grep -qx "CONFIG_${want}" .config || { echo "the kernel's settings lack CONFIG_${want}" >&2; exit 1; }
    done
    # sock_diag is for reading: it ends no socket.
    if grep -q '^CONFIG_INET_DIAG_DESTROY=' .config; then echo "CONFIG_INET_DIAG_DESTROY is on" >&2; exit 1; fi
    if grep -q '^CONFIG_USB4_NET=' .config; then echo "CONFIG_USB4_NET is on" >&2; exit 1; fi
    grep -E '^CONFIG_(MODULE_SIG|MODULE_SIG_FORCE|MODULE_SIG_ALL|MODULE_SIG_KEY|MODULE_SIG_SHA512|MODULE_SIG_HASH|SECURITY_LOCKDOWN_LSM|SECURITY_LOCKDOWN_LSM_EARLY|SYSTEM_TRUSTED_KEYS|SYSTEM_EXTRA_CERTIFICATE|SYSTEM_EXTRA_CERTIFICATE_SIZE|LOG_BUF_SHIFT|SECURITY_YAMA|UCLAMP_TASK|FRAMEBUFFER_CONSOLE_DEFERRED_TAKEOVER|LSM|USB_STORAGE|USB_UAS|TIGON3|AQTION|EXPERT|DPM_WATCHDOG[A-Z_]*|PANIC_TIMEOUT|KERNEL_[A-Z0-9]+|EFI_ZBOOT|MODULE_COMPRESS_[A-Z]+)=' .config

    # Build and install.
    make -j"${MAXJOBS}"
    release=$(make -s kernelrelease)
    image="%{image-name}"
    install -Dm644 "${image}" "%{install-root}%{indep-libdir}/modules/${release}/vmlinuz"
    install -Dm644 .config "%{install-root}%{indep-libdir}/modules/${release}/config"
    make -j1 INSTALL_MOD_PATH="%{install-root}%{prefix}" INSTALL_MOD_STRIP=1 modules_install
    rm -f "%{install-root}%{indep-libdir}/modules/${release}/build"
    if [ "%{arch}" = aarch64 ]; then
      make -j1 INSTALL_DTBS_PATH="%{install-root}%{indep-libdir}/modules/${release}/dtbs" dtbs_install
    fi
    # No module carries a signature: signing is the separate step. fdsdk's
    # configuration leaves modules uncompressed (.ko).
    n=$(find "%{install-root}%{indep-libdir}/modules" -name '*.ko' | wc -l)
    [ "${n}" -gt %{min-modules} ] || { echo "only ${n} uncompressed modules" >&2; exit 1; }
    if ! find "%{install-root}%{indep-libdir}/modules" -name '*.ko' -print0 | head -z -n 200 | \
        xargs -0 -n1 sh -c '! tail -c 28 "$1" | grep -q "Module signature appended"' _ ; then
      echo "a module is signed" >&2; exit 1
    fi

    # The kit that lets the signing step put the certificate into the
    # reserved slot and rebuild the boot image, checked bit for bit.
    kit="%{install-root}%{kitdir}/${release}"
    python3 .rouge/relink-kit record "${image}" "${kit}"
    python3 .rouge/relink-kit check "${image}" "${kit}"
    install -m755 .rouge/relink-kit "${kit}/relink-kit"
    # The kernel's table of exported symbols, for modules built outside the
    # tree against this kernel (Nvidia's, nvidia/kernel-modules.bst): their
    # build checks symbols against it, and Nvidia's configuration tests read
    # it to see which symbols the kernel exports. Never in the image.
    install -m644 Module.symvers "${kit}/Module.symvers"
    du -sh "${kit}"

    # The virtual Wi-Fi radio is for the test images alone (split domain
    # rouge-test, below). It stays where it is, so that they load it by name;
    # the check says when its place has changed.
    [ -f "%{install-root}%{indep-libdir}/modules/${release}/kernel/drivers/net/wireless/virtual/mac80211_hwsim.ko" ] ||
      { echo "mac80211_hwsim.ko is not where the split rules name it" >&2; exit 1; }

    # TEST IMAGE ONLY: a module with a device whose suspend or resume never
    # returns, for the VM tests of the suspend watchdog (spec 22). Built
    # against this tree, after the kit, installed outside the kernel's own
    # module directories and not listed by depmod (the tests load it by its
    # path). Split domain rouge-test: the product image excludes it.
    if [ "%{arch}" = x86_64 ]; then
      make -j"${MAXJOBS}" M="$(pwd)/.rouge/test-sleep-hang" modules
      install -Dm644 .rouge/test-sleep-hang/rouge_test_sleep_hang.ko \
        "%{install-root}%{indep-libdir}/modules/${release}/rouge-test/rouge_test_sleep_hang.ko"
      strip --strip-debug "%{install-root}%{indep-libdir}/modules/${release}/rouge-test/rouge_test_sleep_hang.ko"
    fi

public:
  bst:
    split-rules:
      devel:
        (>):
        - '%{kitdir}'
        - '%{kitdir}/**'
      rouge-test:
      - '%{indep-libdir}/modules/*/rouge-test'
      - '%{indep-libdir}/modules/*/rouge-test/**'
      - '%{indep-libdir}/modules/*/kernel/drivers/net/wireless/virtual/mac80211_hwsim.ko'
