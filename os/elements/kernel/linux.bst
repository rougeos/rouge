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
# image, and the riscv-only patch is not applied.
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
  ref: v7.3.8-0-g5c986616994475d0e5f56f22dfddd2fadcd2c07b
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
  (?):
  - arch == "aarch64":
      kernel_arch: arm64

config:
  install-commands:
  - |
    set -e
    # Configure: freedesktop-sdk's scripts, then ours.
    make defconfig
    . .fdsdk/files/linux/config-utils.sh
    rm -f expected-configs
    . .fdsdk/files/linux/fdsdk-config.sh "%{arch}"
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
    # A 512 KiB kernel log (fdsdk keeps the 256 KiB default): a desktop with
    # many devices fills more of it at boot than a virtual machine does
    # (spec 25; also the lab's first update that changes the kernel).
    value LOG_BUF_SHIFT 19
    make -j1 olddefconfig
    missing_configs=0
    for config in $(cat expected-configs); do
      if ! has "${config}"; then
        echo "Missing ${config}" 1>&2
        missing_configs=1
      fi
    done
    [ "${missing_configs}" = 0 ]
    grep -E '^CONFIG_(MODULE_SIG|MODULE_SIG_FORCE|MODULE_SIG_ALL|MODULE_SIG_KEY|MODULE_SIG_SHA512|MODULE_SIG_HASH|SECURITY_LOCKDOWN_LSM|SECURITY_LOCKDOWN_LSM_EARLY|SYSTEM_TRUSTED_KEYS|SYSTEM_EXTRA_CERTIFICATE|SYSTEM_EXTRA_CERTIFICATE_SIZE|LOG_BUF_SHIFT|KERNEL_[A-Z0-9]+|EFI_ZBOOT|MODULE_COMPRESS_[A-Z]+)=' .config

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
    [ "${n}" -gt 1000 ] || { echo "only ${n} uncompressed modules" >&2; exit 1; }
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

public:
  bst:
    split-rules:
      devel:
        (>):
        - '%{kitdir}'
        - '%{kitdir}/**'
